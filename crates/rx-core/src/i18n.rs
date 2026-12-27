//! The UI's language: English, Polish or Italian, picked in Plik ▸ Ustawienia; a fresh install
//! takes Windows' own, English when that is another one. Every
//! text the window shows is a key in `locales/*.yml`, looked up with `t!` in the language chosen
//! now, so a switch shows at the next frame.
use std::fmt::Display;
use std::sync::atomic::{AtomicU8, Ordering};

// EN, PL and IT: (key, text) sorted by key, made from locales/*.yml by build.rs
include!(concat!(env!("OUT_DIR"), "/texts.rs"));

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lang {
    En,
    Pl,
    It,
}

impl Lang {
    pub const ALL: [Lang; 3] = [Lang::En, Lang::Pl, Lang::It];

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Pl => "pl",
            Lang::It => "it",
        }
    }

    pub fn from_code(code: &str) -> Option<Lang> {
        Lang::ALL.into_iter().find(|l| l.code() == code)
    }

    /// The language's own name, as the setting lists it.
    pub fn name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Pl => "Polski",
            Lang::It => "Italiano",
        }
    }

    /// Windows' own language by its LANGID (the low 10 bits, whatever the country); English for one
    /// the app does not speak.
    pub fn of_windows(langid: u16) -> Lang {
        match langid & 0x3ff {
            0x10 => Lang::It,
            0x15 => Lang::Pl,
            _ => Lang::En,
        }
    }
}

static LANG: AtomicU8 = AtomicU8::new(0);

// Tests run in parallel threads: each sets its own thread's language, and Polish is the one the
// older tests were written in.
#[cfg(test)]
thread_local! {
    static TEST_LANG: std::cell::Cell<Lang> = const { std::cell::Cell::new(Lang::Pl) };
}

#[cfg(not(test))]
pub fn lang() -> Lang {
    match LANG.load(Ordering::Relaxed) {
        1 => Lang::Pl,
        2 => Lang::It,
        _ => Lang::En,
    }
}

#[cfg(test)]
pub fn lang() -> Lang {
    TEST_LANG.with(|l| l.get())
}

pub fn set_lang(l: Lang) {
    #[cfg(test)]
    TEST_LANG.with(|c| c.set(l));
    LANG.store(l as u8, Ordering::Relaxed);
}

/// The language a start uses, from the stored layout ("uklad"): its `lang=` line; none in a
/// layout stored before there was a choice, which keeps such a user on Polish; `system` for a
/// fresh install (no layout at all); English for a language this build does not know.
pub fn lang_of_layout(layout: Option<&str>, system: Lang) -> Lang {
    match layout {
        None => system,
        Some(text) => match text.lines().find_map(|l| l.strip_prefix("lang=")) {
            Some(code) => Lang::from_code(code.trim()).unwrap_or(Lang::En),
            None => Lang::Pl,
        },
    }
}

/// The text of `key` in the chosen language (English when that has none; the key itself when no
/// language has it, which the tests rule out for every key in the sources).
pub fn tr(key: &'static str) -> &'static str {
    tr_in(lang(), key)
}

/// `tr` in a given language: for a text cached under the language it was made in, so a switch
/// between reading the language and the lookup cannot store one under the other.
pub fn tr_in(l: Lang, key: &'static str) -> &'static str {
    lookup(l, key).unwrap_or(key)
}

fn lookup(l: Lang, key: &str) -> Option<&'static str> {
    let find = |t: &'static [(&str, &'static str)]| t.binary_search_by_key(&key, |e| e.0).ok().map(|i| t[i].1);
    match l {
        Lang::En => find(EN),
        Lang::Pl => find(PL).or_else(|| find(EN)),
        Lang::It => find(IT).or_else(|| find(EN)),
    }
}

/// `text` with each `%{name}` replaced by its value.
pub fn fill(text: &str, args: &[(&str, &dyn Display)]) -> String {
    let (mut out, mut rest) = (String::with_capacity(text.len()), text);
    // left to right, so a value that itself holds "%{…}" (a file's name) stays as it is
    while let Some((before, name, after)) = rest.split_once("%{").and_then(|(b, r)| r.split_once('}').map(|(n, a)| (b, n, a))) {
        out += before;
        match args.iter().find(|a| a.0 == name) {
            Some(a) => out += &a.1.to_string(),
            None => out += &format!("%{{{name}}}"),
        }
        rest = after;
    }
    out + rest
}

/// The plural form of `n` in the chosen language: English and Italian `one`/`other`, Polish `one` (1),
/// `few` (2-4, 22-24…, not 12-14) and `many` (0, 5-21, 25…).
pub fn form(n: u64) -> &'static str {
    match lang() {
        Lang::En | Lang::It if n == 1 => "one",
        Lang::En | Lang::It => "other",
        Lang::Pl if n == 1 => "one",
        Lang::Pl if (2..=4).contains(&(n % 10)) && !(12..=14).contains(&(n % 100)) => "few",
        Lang::Pl => "many",
    }
}

/// `key.<form>` for `n` (see `form`): `plural("drives", 5)` is "dysków" in Polish, "drives" in English.
pub fn plural(key: &'static str, n: u64) -> &'static str {
    lookup(lang(), &format!("{key}.{}", form(n))).unwrap_or(key)
}

/// `t!("key")` is the key's text in the chosen language (`&'static str`); `t!("key", name = value, …)`
/// fills its `%{name}` places (`String`).
#[macro_export]
macro_rules! t {
    ($key:literal) => {
        $crate::i18n::tr($key)
    };
    ($key:literal, $($name:ident = $val:expr),+ $(,)?) => {
        $crate::i18n::fill($crate::i18n::tr($key), &[$((stringify!($name), &$val as &dyn ::std::fmt::Display)),+])
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::Path;

    fn table(l: Lang) -> BTreeMap<String, String> {
        [EN, PL, IT][l as usize].iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    fn forms(l: Lang) -> &'static [&'static str] {
        if l == Lang::Pl { &["one", "few", "many"] } else { &["one", "other"] }
    }

    /// Only the plural forms a language has may be missing from another.
    fn base(key: &str, l: Lang) -> Option<&str> {
        let own: &[&str] = if l == Lang::Pl { &["other"] } else { &["few", "many"] };
        match key.rsplit_once('.') {
            Some((_, f)) if own.contains(&f) => None,
            _ => Some(key),
        }
    }

    fn places(text: &str) -> BTreeSet<&str> {
        text.split("%{").skip(1).filter_map(|s| s.split_once('}')).map(|s| s.0).collect()
    }

    #[test]
    fn every_key_is_in_every_language_with_the_same_places() {
        for a in Lang::ALL {
            let (from, code) = (table(a), a.code());
            for (k, v) in &from {
                assert!(!v.trim().is_empty(), "{code}: {k} is empty");
            }
            for b in Lang::ALL {
                let to = table(b);
                let missing: Vec<_> = from.keys().filter_map(|k| base(k, b)).filter(|k| !to.contains_key(*k)).collect();
                assert!(missing.is_empty(), "in {code}, not in {}: {missing:?}", b.code());
                for (k, v) in &from {
                    if let Some(p) = to.get(k) {
                        assert_eq!(places(v), places(p), "{k}: the %{{…}} places of {code} and {} differ", b.code());
                    }
                }
            }
            // a plural key has every form of the language
            for k in from.keys().filter_map(|k| k.rsplit_once('.').filter(|(_, f)| ["few", "many", "other"].contains(f)).map(|s| s.0)) {
                for f in forms(a) {
                    assert!(from.contains_key(&format!("{k}.{f}")), "{code}: {k}.{f} is missing");
                }
            }
        }
    }

    /// Every `t!("…")`, `tr("…")` and `plural("…", …)` key in the app's sources is in the tables.
    #[test]
    fn every_key_in_the_sources_is_translated() {
        let (en, pl) = (table(Lang::En), table(Lang::Pl));
        let app = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut dirs = vec![app.join("src")];
        dirs.extend(std::fs::read_dir(app.join("crates")).unwrap().map(|e| e.unwrap().path().join("src")));
        let (mut seen, mut missing) = (0, vec![]);
        while let Some(d) = dirs.pop() {
            for e in std::fs::read_dir(&d).into_iter().flatten().map(|e| e.unwrap().path()) {
                if e.is_dir() {
                    dirs.push(e);
                    continue;
                }
                if e.extension().is_none_or(|x| x != "rs") {
                    continue;
                }
                let src: String = std::fs::read_to_string(&e).unwrap().lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n");
                // a call's first text (tr_in's after the language), and keys kept as data
                // ("undo.what.copy", "type.pdf"), whose text is looked up later with tr/tr_in
                let calls: [(&str, Option<[&str; 2]>); 6] = [
                    ("t!(\"", None),
                    ("tr(\"", None),
                    ("tr_in(", None),
                    ("plural(\"", Some(["one", "other"])),
                    ("\"undo.what.", None),
                    ("\"type.", None),
                ];
                for (call, forms) in calls {
                    // whole names only (not format!("…"))
                    for (at, _) in src.match_indices(call).filter(|(at, _)| !src[..*at].ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '\\')) {
                        let rest = match call {
                            // a literal right after the language argument ("tr_in(l, "), not the
                            // function's definition or this test's own list
                            "tr_in(" => match src[at + call.len()..].split_once('"') {
                                Some((before, rest)) if before.ends_with(", ") && before.chars().all(|c| c.is_alphanumeric() || "_:, ".contains(c)) => rest,
                                _ => continue,
                            },
                            c if c.starts_with('"') => &src[at + 1..],
                            _ => &src[at + call.len()..],
                        };
                        let key = rest.split('"').next().unwrap();
                        seen += 1;
                        let keys = match forms {
                            Some(f) => f.iter().map(|f| format!("{key}.{f}")).collect(),
                            None => vec![key.to_string()],
                        };
                        for k in keys {
                            if !en.contains_key(&k) || (forms.is_none() && !pl.contains_key(&k)) {
                                missing.push(format!("{}: {k}", e.file_name().unwrap().to_string_lossy()));
                            }
                        }
                    }
                }
            }
        }
        assert!(seen > 100, "only {seen} keys found: wrong folder?");
        assert!(missing.is_empty(), "keys with no text: {missing:#?}");
    }

    #[test]
    fn a_layout_from_before_the_choice_keeps_polish_and_a_fresh_install_gets_windows_language() {
        for system in Lang::ALL {
            let of = |layout| lang_of_layout(layout, system);
            assert_eq!(of(None), system);
            assert_eq!(of(Some("zoom=1\nwidths=90,210,140,80\ntabs=C:\\")), Lang::Pl);
            assert_eq!(of(Some("zoom=1\nlang=en\ntabs=C:\\")), Lang::En);
            assert_eq!(of(Some("zoom=1\nlang=pl")), Lang::Pl);
            assert_eq!(of(Some("zoom=1\nlang=it")), Lang::It);
            assert_eq!(of(Some("lang=xx")), Lang::En);
        }
        // Italian (Italy, Switzerland), Polish, English (US), German
        assert_eq!([0x410, 0x810, 0x415, 0x409, 0x407].map(Lang::of_windows), [Lang::It, Lang::It, Lang::Pl, Lang::En, Lang::En]);
    }

    #[test]
    fn plurals_in_every_language() {
        let words = |l| {
            set_lang(l);
            [0, 1, 2, 4, 5, 12, 14, 21, 22, 25, 101, 112].map(|n| plural("folders", n))
        };
        assert_eq!(words(Lang::Pl), ["folderów", "folder", "foldery", "foldery", "folderów", "folderów", "folderów", "folderów", "foldery", "folderów", "folderów", "folderów"]);
        assert_eq!(words(Lang::It)[..4], ["cartelle", "cartella", "cartelle", "cartelle"]);
        assert_eq!(words(Lang::En), ["folders", "folder", "folders", "folders", "folders", "folders", "folders", "folders", "folders", "folders", "folders", "folders"]);
    }

    #[test]
    fn texts_follow_the_language_and_fill_their_places() {
        set_lang(Lang::En);
        assert_eq!(t!("pc.this"), "This PC");
        assert_eq!(t!("ago.min", m = 40), "40 min ago");
        set_lang(Lang::It);
        assert_eq!(t!("pc.this"), "Questo PC");
        assert_eq!(tr("actions.bad_name_chars"), "Il nome non può contenere questi caratteri: \\ / : * ? \" < > |");
        set_lang(Lang::Pl);
        assert_eq!(t!("pc.this"), "Ten komputer");
        assert_eq!(t!("ago.min", m = 40), "40 min temu");
        assert_eq!(fill("%{a} %{b} %{c}", &[("a", &"%{b}"), ("b", &1)]), "%{b} 1 %{c}");
        set_lang(Lang::En);
        assert_eq!(tr("actions.bad_name_chars"), "A name can't contain these characters: \\ / : * ? \" < > |");
    }
}
