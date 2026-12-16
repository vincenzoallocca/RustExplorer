//! RustExplorer as the program that opens folders: the current user's "open" of Directory (a
//! folder on disk) and Drive, and Win+E. Folder, the class the virtual places share (Control
//! Panel, Recycle Bin, This PC), stays Explorer's, so those open as before and nothing loops back
//! to Explorer. Windows names "none" Directory's and Drive's default verb, which hands a double
//! click on to Folder's "open": the user's default verb is set to "open" as well, or the command
//! is never asked. Win+E runs the Home folder's ({52205fd8-…}) OpenNewWindow, a COM verb: an
//! empty DelegateExecute of the user's hides it, so the command runs instead (its "open", used
//! inside Explorer, is left alone: Win+E alone was measured to need only this one).
//! What the keys held first is kept in a file and put back exactly by restore.

use std::path::{Path, PathBuf};

/// One verb written under HKCU.
pub struct Entry {
    /// the class's key; the verb is `<base>\shell\<verb>\command`
    pub base: &'static str,
    pub verb: &'static str,
    /// whether the class's default verb is made this one (see the top)
    pub default_verb: bool,
    /// whether the command is given the folder (%1)
    pub with_folder: bool,
}

const HOME: &str = r"Software\Classes\CLSID\{52205fd8-5dfb-447d-801a-d0b52f2e83e1}";
pub const ENTRIES: [Entry; 3] = [
    Entry { base: r"Software\Classes\Directory", verb: "open", default_verb: true, with_folder: true },
    Entry { base: r"Software\Classes\Drive", verb: "open", default_verb: true, with_folder: true },
    Entry { base: HOME, verb: "OpenNewWindow", default_verb: false, with_folder: false },
];
/// The value that, when set, the shell runs instead of the command (a COM verb)
const DELEGATE: &str = "DelegateExecute";
/// This PC as the shell names it
const THIS_PC: &str = "{20d04fe0-3aea-1069-a2d8-08002b30309d}";

/// What a start of the app was given, as the folder handler or a person passes it.
#[derive(Debug, PartialEq)]
pub enum Target {
    Folder(PathBuf),
    ThisPc,
    /// a place only Explorer opens (shell:…, ::{CLSID}): handed on to it as given
    Explorer(String),
    /// not a place: some other argument
    Other,
}

pub fn start_target(arg: &str) -> Target {
    // "%1" of a drive's root comes as `C:"`: the shell's `"C:\"` read by the C runtime's rules
    let a = arg.trim_end_matches('"');
    let low = a.to_lowercase();
    let clsid = low.strip_prefix("shell:").unwrap_or(&low);
    if clsid == format!("::{THIS_PC}") || low == "shell:mycomputerfolder" {
        return Target::ThisPc;
    }
    if low.starts_with("shell:") || low.starts_with("::") {
        return Target::Explorer(a.to_string());
    }
    let b = a.as_bytes();
    if b.len() == 2 && b[0].is_ascii_alphabetic() && b[1] == b':' {
        return Target::Folder(PathBuf::from(format!("{a}\\")));
    }
    let p = PathBuf::from(a);
    if p.is_absolute() { Target::Folder(p) } else { Target::Other }
}

/// The command an entry gets: this EXE, with the folder where the entry has one.
pub fn command(exe: &Path, e: &Entry) -> String {
    if e.with_folder { format!("\"{}\" \"%1\"", exe.display()) } else { format!("\"{}\"", exe.display()) }
}

/// A registry string value: its type (REG_SZ 1, REG_EXPAND_SZ 2) and text.
#[derive(Debug, Clone, PartialEq)]
pub struct Value {
    pub kind: u32,
    pub data: String,
}

fn sz(s: &str) -> Value {
    Value { kind: 1, data: s.into() }
}

/// One entry's keys as they were before the handler was set.
#[derive(Debug, Clone, PartialEq)]
pub struct Before {
    /// which of ENTRIES
    pub entry: usize,
    /// how many of the nested keys (base, shell, verb, command) existed: always the first ones
    pub existing: usize,
    /// the shell key's default value (the default verb), when that key existed
    pub shell_default: Option<Value>,
    /// the command key's own values, when it existed
    pub default: Option<Value>,
    pub delegate: Option<Value>,
}

#[derive(Debug, PartialEq, Clone)]
pub enum Op {
    /// key, value name (None: the key's default value), value
    Set(String, Option<&'static str>, Value),
    DeleteValue(String, Option<&'static str>),
    /// a key with nothing below it
    DeleteKey(String),
}

/// The entry's keys from the class down: base, shell, verb, command.
fn keys(e: &Entry) -> [String; 4] {
    let shell = format!(r"{}\shell", e.base);
    let verb = format!(r"{shell}\{}", e.verb);
    [e.base.into(), shell, verb.clone(), format!(r"{verb}\command")]
}

/// What setting the handler does to an entry's keys: the command, an empty COM verb over the
/// system's, and the default verb where the entry needs it.
pub fn enable_ops(b: &Before, exe: &Path) -> Vec<Op> {
    let e = &ENTRIES[b.entry];
    let [_, shell, _, cmd] = keys(e);
    let mut ops = vec![Op::Set(cmd.clone(), None, sz(&command(exe, e))), Op::Set(cmd, Some(DELEGATE), sz(""))];
    if e.default_verb {
        ops.push(Op::Set(shell, None, sz(e.verb)));
    }
    ops
}

/// What puts every entry's keys back as `all` found them: the values of keys that were there,
/// then the keys made, each once and deepest first (entries share their upper keys).
pub fn restore_ops(all: &[Before]) -> Vec<Op> {
    let back = |k: &str, n: Option<&'static str>, v: &Option<Value>| match v {
        Some(v) => Op::Set(k.into(), n, v.clone()),
        None => Op::DeleteValue(k.into(), n),
    };
    let (mut values, mut made) = (vec![], vec![]);
    for b in all {
        let e = &ENTRIES[b.entry];
        let k = keys(e);
        if b.existing == k.len() {
            values.push(back(&k[3], None, &b.default));
            values.push(back(&k[3], Some(DELEGATE), &b.delegate));
        }
        // the shell key, when it was there, gets its default verb back
        if e.default_verb && b.existing > 1 {
            values.push(back(&k[1], None, &b.shell_default));
        }
        made.extend(k[b.existing..].iter().cloned());
    }
    // deepest first; by name within a depth, so a key two entries made sits next to itself
    made.sort_by(|a, b| b.matches('\\').count().cmp(&a.matches('\\').count()).then(a.cmp(b)));
    made.dedup();
    values.into_iter().chain(made.into_iter().map(Op::DeleteKey)).collect()
}

/// What turns the handler off when its backup is gone: only the values still as `exe` wrote
/// them go (the keys stay, empty, which is how Windows has them anyway).
pub fn forget_ops(now: &[Before], exe: &Path) -> Vec<Op> {
    let mut ops = vec![];
    for b in now {
        let e = &ENTRIES[b.entry];
        let [_, shell, _, cmd] = keys(e);
        if b.default.as_ref().is_some_and(|v| v.data.eq_ignore_ascii_case(&command(exe, e))) {
            ops.push(Op::DeleteValue(cmd.clone(), None));
            if b.delegate.as_ref().is_some_and(|v| v.data.is_empty()) {
                ops.push(Op::DeleteValue(cmd, Some(DELEGATE)));
            }
            if e.default_verb && b.shell_default.as_ref().is_some_and(|v| v.data == e.verb) {
                ops.push(Op::DeleteValue(shell, None));
            }
        }
    }
    ops
}

/// The backup as kept on disk: a block per entry, named by its verb's key.
pub fn to_text(all: &[Before]) -> String {
    let val = |name: &str, v: &Option<Value>| v.as_ref().map(|v| format!("{name}={}:{}\n", v.kind, v.data)).unwrap_or_default();
    all.iter().map(|b| format!("entry={}\nexisting={}\n{}{}{}\n", keys(&ENTRIES[b.entry])[2], b.existing, val("shell", &b.shell_default), val("default", &b.default), val("delegate", &b.delegate))).collect()
}

/// to_text read back; None when the text is not one (a damaged file is never acted on).
pub fn from_text(text: &str) -> Option<Vec<Before>> {
    let val = |s: &str| {
        let (k, d) = s.split_once(':')?;
        Some(Value { kind: k.parse().ok()?, data: d.to_string() })
    };
    let mut out = vec![];
    for block in text.split("\n\n").map(str::trim).filter(|b| !b.is_empty()) {
        let mut b = Before { entry: usize::MAX, existing: usize::MAX, shell_default: None, default: None, delegate: None };
        for line in block.lines() {
            match line.split_once('=')? {
                // only our own keys are ever touched
                ("entry", k) => b.entry = ENTRIES.iter().position(|e| keys(e)[2] == k)?,
                ("existing", n) => b.existing = n.parse().ok()?,
                ("shell", v) => b.shell_default = Some(val(v)?),
                ("default", v) => b.default = Some(val(v)?),
                ("delegate", v) => b.delegate = Some(val(v)?),
                _ => return None,
            }
        }
        if b.entry != out.len() || b.existing > 4 {
            return None;
        }
        out.push(b);
    }
    (out.len() == ENTRIES.len()).then_some(out)
}

/// Where the keys' first state is kept while the handler is set.
pub fn backup_file() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("RustExplorer").join("folder-handler-backup.txt"))
}

#[cfg(windows)]
mod reg {
    use super::*;
    use windows::core::HSTRING;
    use windows::Win32::Foundation::ERROR_FILE_NOT_FOUND;
    use windows::Win32::System::Registry::*;

    fn name(n: Option<&str>) -> HSTRING {
        HSTRING::from(n.unwrap_or(""))
    }

    fn exists(k: &str) -> bool {
        let mut h = HKEY::default();
        let ok = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from(k), None, KEY_READ, &mut h) }.is_ok();
        if ok {
            let _ = unsafe { RegCloseKey(h) };
        }
        ok
    }

    /// A string value, Err for a value of another type (it could not be put back as it was).
    fn get(k: &str, n: Option<&str>) -> Result<Option<Value>, String> {
        let mut buf = vec![0u16; 4096];
        let (mut kind, mut len) = (REG_VALUE_TYPE(0), (buf.len() * 2) as u32);
        let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, &HSTRING::from(k), &name(n), RRF_RT_ANY | RRF_NOEXPAND, Some(&mut kind), Some(buf.as_mut_ptr().cast()), Some(&mut len)) };
        if r == ERROR_FILE_NOT_FOUND {
            return Ok(None);
        }
        r.ok().map_err(|e| e.message())?;
        // a line break would not survive the backup's lines
        if kind != REG_SZ && kind != REG_EXPAND_SZ || buf[..len as usize / 2].iter().any(|&c| c == '\n' as u16 || c == '\r' as u16) {
            return Err(format!("{k}: {}", rx_core::t!("rx_sys.handler_value_kind")));
        }
        buf.truncate(len as usize / 2);
        let data = String::from_utf16_lossy(&buf).trim_end_matches('\0').to_string();
        Ok(Some(Value { kind: kind.0, data }))
    }

    pub(super) fn read(entry: usize) -> Result<Before, String> {
        let k = keys(&ENTRIES[entry]);
        let existing = k.iter().take_while(|k| exists(k)).count();
        let there = existing == k.len();
        let shell_default = if existing > 1 { get(&k[1], None)? } else { None };
        Ok(Before { entry, existing, shell_default, default: if there { get(&k[3], None)? } else { None }, delegate: if there { get(&k[3], Some(DELEGATE))? } else { None } })
    }

    /// Every op in turn, stopping at the first that fails; a key that will not go (something was
    /// put below it since: not ours to remove) stays, and the rest goes on.
    pub(super) fn apply(ops: &[Op]) -> Result<(), String> {
        for op in ops {
            let r = match op {
                Op::Set(k, n, v) => {
                    let data: Vec<u16> = v.data.encode_utf16().chain([0]).collect();
                    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(k.as_str()), &name(*n), v.kind, Some(data.as_ptr().cast()), (data.len() * 2) as u32) }
                }
                Op::DeleteValue(k, n) => unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(k.as_str()), &name(*n)) },
                Op::DeleteKey(k) => {
                    let _ = unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, &HSTRING::from(k.as_str())) };
                    continue;
                }
            };
            if r != ERROR_FILE_NOT_FOUND {
                r.ok().map_err(|e| rx_core::t!("rx_sys.registry", e = e.message()))?;
            }
        }
        Ok(())
    }

    /// Explorer reads the associations again.
    pub(super) fn tell_shell() {
        use windows::Win32::UI::Shell::{SHChangeNotify, SHCNE_ASSOCCHANGED, SHCNF_IDLIST};
        unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None) };
    }
}

/// Folders on disk, drives and Win+E open in `exe` now.
#[cfg(windows)]
pub fn is_on(exe: &Path) -> bool {
    (0..ENTRIES.len()).all(|i| {
        let e = &ENTRIES[i];
        reg::read(i).is_ok_and(|b| {
            b.default.is_some_and(|v| v.data.eq_ignore_ascii_case(&command(exe, e)))
                && b.delegate.is_some_and(|v| v.data.is_empty())
                && (!e.default_verb || b.shell_default.is_some_and(|v| v.data == e.verb))
        })
    })
}

/// Makes `exe` open folders on disk, drives and Win+E. The keys' first state is kept in `backup`
/// before anything changes; a backup already there (set before, by any copy) is that first state
/// and stays. When a write fails halfway, what this call changed is put back.
#[cfg(windows)]
pub fn enable(exe: &Path, backup: &Path) -> Result<(), String> {
    let before = (0..ENTRIES.len()).map(reg::read).collect::<Result<Vec<_>, _>>()?;
    let ours = !backup.exists();
    if ours {
        if let Some(d) = backup.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::write(backup, to_text(&before)).map_err(|e| e.to_string())?;
    }
    let r = before.iter().try_for_each(|b| reg::apply(&enable_ops(b, exe)));
    if r.is_err() && ours {
        let _ = reg::apply(&restore_ops(&before));
        let _ = std::fs::remove_file(backup);
    }
    reg::tell_shell();
    r
}

/// Turns the handler off: the keys as `backup` found them, then the backup goes. With no backup
/// (its folder cleared), only the values `exe` wrote go.
#[cfg(windows)]
pub fn restore(exe: &Path, backup: &Path) -> Result<(), String> {
    if !backup.exists() {
        let now = (0..ENTRIES.len()).map(reg::read).collect::<Result<Vec<_>, _>>()?;
        let r = reg::apply(&forget_ops(&now, exe));
        reg::tell_shell();
        return r;
    }
    let text = std::fs::read_to_string(backup).map_err(|e| e.to_string())?;
    let before = from_text(&text).ok_or_else(|| rx_core::t!("rx_sys.handler_backup_damaged").to_string())?;
    let r = reg::apply(&restore_ops(&before));
    reg::tell_shell();
    r?;
    std::fs::remove_file(backup).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_start_argument_goes_where_it_can_be_opened() {
        assert_eq!(start_target(r"C:\Users"), Target::Folder(r"C:\Users".into()));
        assert_eq!(start_target(r"\\server\share\x"), Target::Folder(r"\\server\share\x".into()));
        // "%1" of a drive's root, as the C runtime splits `"C:\"`
        assert_eq!(start_target("C:\""), Target::Folder(r"C:\".into()));
        assert_eq!(start_target("d:"), Target::Folder(r"d:\".into()));
        assert_eq!(start_target("::{20D04FE0-3AEA-1069-A2D8-08002B30309D}"), Target::ThisPc);
        assert_eq!(start_target("shell:::{20D04FE0-3AEA-1069-A2D8-08002B30309D}"), Target::ThisPc);
        assert_eq!(start_target("shell:MyComputerFolder"), Target::ThisPc);
        // the Recycle Bin, Control Panel, a known folder: Explorer's, as given
        assert_eq!(start_target("::{645FF040-5081-101B-9F08-00AA002F954E}"), Target::Explorer("::{645FF040-5081-101B-9F08-00AA002F954E}".into()));
        assert_eq!(start_target("shell:Downloads"), Target::Explorer("shell:Downloads".into()));
        assert_eq!(start_target("--tray"), Target::Other);
        assert_eq!(start_target("plik.txt"), Target::Other);
        assert_eq!(start_target(r"\\?\C:\x"), Target::Folder(r"\\?\C:\x".into()));
        // relative to the drive's current folder: no place of its own
        assert_eq!(start_target("C:foo"), Target::Other);
    }

    fn before(entry: usize, existing: usize) -> Before {
        Before { entry, existing, shell_default: None, default: None, delegate: None }
    }

    /// As on the test laptop: Directory\shell and Drive\shell there with no default verb, no
    /// CLSID key of the user's.
    fn laptop() -> Vec<Before> {
        vec![before(0, 2), before(1, 2), before(2, 0)]
    }

    #[test]
    fn restore_removes_only_the_keys_it_made() {
        let d = |s: &str| format!(r"Software\Classes\Directory{s}");
        let h = |s: &str| format!(r"{HOME}{s}");
        let ops = restore_ops(&laptop());
        // values first: the default verb set on the user's shell keys goes
        assert_eq!(ops[0], Op::DeleteValue(d(r"\shell"), None));
        // the keys made, each once, and every key before the one above it
        let gone: Vec<String> = ops.iter().filter_map(|o| if let Op::DeleteKey(k) = o { Some(k.clone()) } else { None }).collect();
        assert_eq!(gone.iter().filter(|k| **k == h(r"\shell")).count(), 1);
        assert!(gone.contains(&h("")) && gone.contains(&d(r"\shell\open")) && !gone.contains(&d(r"\shell")));
        for (i, k) in gone.iter().enumerate() {
            assert!(gone[i + 1..].iter().all(|later| !later.starts_with(&format!(r"{k}\"))), "{k} before a key below it");
        }
        // a command of the user's: its values come back, type included, and no key goes
        let v = |s: &str| Value { kind: 2, data: s.into() };
        let theirs = Before { default: Some(v("old.exe %1")), delegate: Some(v("{x}")), shell_default: Some(v("xy")), ..before(0, 4) };
        assert_eq!(restore_ops(&[theirs]), [Op::Set(d(r"\shell\open\command"), None, v("old.exe %1")), Op::Set(d(r"\shell\open\command"), Some(DELEGATE), v("{x}")), Op::Set(d(r"\shell"), None, v("xy"))]);
        // a command key with no values: the ones written go
        assert_eq!(restore_ops(&[before(0, 4)])[..2], [Op::DeleteValue(d(r"\shell\open\command"), None), Op::DeleteValue(d(r"\shell\open\command"), Some(DELEGATE))]);
    }

    #[test]
    fn enabling_sets_the_command_an_empty_com_verb_and_the_default_verb() {
        let exe = Path::new(r"C:\RX\rust-explorer.exe");
        let ops = enable_ops(&before(0, 2), exe);
        assert_eq!(ops[0], Op::Set(r"Software\Classes\Directory\shell\open\command".into(), None, sz(r#""C:\RX\rust-explorer.exe" "%1""#)));
        assert_eq!(ops[1], Op::Set(r"Software\Classes\Directory\shell\open\command".into(), Some(DELEGATE), sz("")));
        assert_eq!(ops[2], Op::Set(r"Software\Classes\Directory\shell".into(), None, sz("open")));
        // Win+E: the EXE alone, and the Home folder's default verb left alone
        let ops = enable_ops(&before(2, 0), exe);
        assert_eq!(ops.len(), 2);
        assert_eq!(ops[0], Op::Set(format!(r"{HOME}\shell\OpenNewWindow\command"), None, sz(r#""C:\RX\rust-explorer.exe""#)));
    }

    #[test]
    fn with_no_backup_only_our_own_values_go() {
        let exe = Path::new(r"C:\RX\rust-explorer.exe");
        let ours = |e: usize| Before { default: Some(sz(&command(exe, &ENTRIES[e]))), delegate: Some(sz("")), shell_default: Some(sz(ENTRIES[e].verb)), ..before(e, 4) };
        let ops = forget_ops(&[ours(0), ours(2)], exe);
        assert_eq!(ops.len(), 5, "command, empty COM verb, and the default verb where the entry set one");
        // another program's command, or another copy's: left alone
        let theirs = Before { default: Some(sz("other.exe %1")), ..ours(1) };
        assert!(forget_ops(&[theirs], exe).is_empty());
        assert!(forget_ops(&[ours(0)], Path::new(r"D:\other\rust-explorer.exe")).is_empty());
    }

    #[test]
    fn the_backup_reads_back_and_a_damaged_one_is_refused() {
        let mut all = laptop();
        all[0] = Before { default: Some(Value { kind: 2, data: r#""C:\a b.exe" "%1""#.into() }), delegate: Some(sz("")), shell_default: Some(sz("none")), ..before(0, 4) };
        assert_eq!(from_text(&to_text(&all)), Some(all.clone()));
        assert_eq!(from_text(&to_text(&all[..2])), None, "an entry missing");
        assert_eq!(from_text(&to_text(&all).replace("existing=2", "existing=9")), None);
        assert_eq!(from_text(&to_text(&all).replace(r"Software\Classes\Drive", r"Software\Classes\exefile")), None, "only our own keys are ever touched");
        assert_eq!(from_text(""), None);
    }

    /// On the real registry, so by hand only: RX_HANDLER_STEP=on sets the EXE in RX_HANDLER_EXE as
    /// the folder handler, =off puts the keys back. Between them, check with a ShellExecute of a
    /// folder, and compare `reg export` before and after.
    #[test]
    #[ignore]
    fn live_folder_handler_step() {
        let backup = backup_file().unwrap();
        match std::env::var("RX_HANDLER_STEP").as_deref() {
            Ok("on") => {
                let exe = PathBuf::from(std::env::var("RX_HANDLER_EXE").expect("RX_HANDLER_EXE"));
                enable(&exe, &backup).unwrap();
                assert!(is_on(&exe));
            }
            Ok("off") => {
                let exe = PathBuf::from(std::env::var("RX_HANDLER_EXE").unwrap_or_default());
                restore(&exe, &backup).unwrap();
                assert!(!backup.exists());
            }
            _ => panic!("RX_HANDLER_STEP=on|off"),
        }
    }
}
