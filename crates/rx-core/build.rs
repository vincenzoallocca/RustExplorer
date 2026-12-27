//! Makes the text tables of src/i18n.rs from locales/*.yml: one sorted (key, text) list per language.
use std::collections::BTreeMap;

fn main() {
    println!("cargo:rerun-if-changed=locales");
    let mut tables: [BTreeMap<String, String>; 3] = Default::default();
    for file in std::fs::read_dir("locales").unwrap().map(|e| e.unwrap().path()) {
        let mut key = String::new();
        for (n, line) in std::fs::read_to_string(&file).unwrap().lines().enumerate() {
            // only what the files use: "key:", then "  en: text", "  pl: text" and "  it: text"; anything else stops the build
            let bad = |why: &str| -> ! { panic!("{}:{}: {why}: {line}", file.display(), n + 1) };
            if line.trim().is_empty() || line.starts_with('#') || line == "_version: 2" {
                continue;
            }
            let lang = match line.get(..6) {
                Some("  en: ") => 0,
                Some("  pl: ") => 1,
                Some("  it: ") => 2,
                _ => match line.strip_suffix(':').filter(|k| !k.contains([' ', ':', '"'])) {
                    Some(k) => {
                        key = k.to_string();
                        continue;
                    }
                    None => bad("neither a key nor an en/pl/it text"),
                },
            };
            let text = text(&line[6..]).unwrap_or_else(|why| bad(why));
            if key.is_empty() || tables[lang].insert(key.clone(), text).is_some() {
                bad("no key, or this key twice");
            }
        }
    }
    let [en, pl, it] = tables.map(|t| t.into_iter().collect::<Vec<_>>());
    let code = format!("static EN: &[(&str, &str)] = &{en:?};\nstatic PL: &[(&str, &str)] = &{pl:?};\nstatic IT: &[(&str, &str)] = &{it:?};\n");
    std::fs::write(std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("texts.rs"), code).unwrap();
}

/// A YAML value on one line: plain, 'single' ('' is ') or "double" (\\, \" and \n) quoted.
fn text(v: &str) -> Result<String, &'static str> {
    if let Some(s) = v.strip_prefix('\'') {
        let s = s.strip_suffix('\'').ok_or("no closing '")?;
        return if s.replace("''", "").contains('\'') { Err("a lone ' in a quoted text") } else { Ok(s.replace("''", "'")) };
    }
    if let Some(s) = v.strip_prefix('"') {
        let (mut out, mut rest) = (String::new(), s.chars());
        loop {
            match rest.next().ok_or("no closing \"")? {
                '"' if rest.as_str().is_empty() => return Ok(out),
                '"' => return Err("text after the closing \""),
                '\\' => out.push(match rest.next() {
                    Some('n') => '\n',
                    Some(c @ ('\\' | '"')) => c,
                    _ => return Err("an escape this reader does not know"),
                }),
                c => out.push(c),
            }
        }
    }
    let plain = !v.is_empty() && v.trim() == v && !v.contains(": ") && !v.contains(" #") && !v.ends_with(':') && !v.starts_with(|c| "|>&*!%@`[]{},#?".contains(c)) && !v.starts_with("- ");
    if plain { Ok(v.to_string()) } else { Err("needs quotes") }
}
