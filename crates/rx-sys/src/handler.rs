//! RustExplorer as the program that opens folders: the current user's "open" of Directory (a
//! folder on disk) and Drive. Folder, the class the virtual places share (Control Panel, Recycle
//! Bin, This PC), stays Explorer's, so those open as before and nothing loops back to Explorer.
//! Windows names "none" Directory's and Drive's default verb, which hands a double click on to
//! Folder's "open": the user's default verb is set to "open" as well, or the command is never asked.
//! What the keys held first is kept in a file and put back exactly by restore.

use std::path::{Path, PathBuf};

/// The classes written under HKCU, each with its keys down to the command key.
const CLASSES: [&str; 2] = [r"Software\Classes\Directory", r"Software\Classes\Drive"];
const BELOW: [&str; 4] = ["", r"\shell", r"\shell\open", r"\shell\open\command"];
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

/// The command the keys get: this EXE with the folder.
pub fn command(exe: &Path) -> String {
    format!("\"{}\" \"%1\"", exe.display())
}

/// A registry string value: its type (REG_SZ 1, REG_EXPAND_SZ 2) and text.
#[derive(Debug, Clone, PartialEq)]
pub struct Value {
    pub kind: u32,
    pub data: String,
}

/// One class's keys as they were before the handler was set.
#[derive(Debug, Clone, PartialEq)]
pub struct Before {
    pub class: String,
    /// how many of the nested keys (class, shell, open, command) existed: always the first ones
    pub existing: usize,
    /// the shell key's default value (the default verb), when that key existed
    pub verb: Option<Value>,
    /// the command key's own values, when it existed
    pub default: Option<Value>,
    pub delegate: Option<Value>,
}

#[derive(Debug, PartialEq)]
pub enum Op {
    /// key, value name (None: the key's default value), value
    Set(String, Option<&'static str>, Value),
    DeleteValue(String, Option<&'static str>),
    /// a key with nothing below it
    DeleteKey(String),
}

fn key(class: &str, level: usize) -> String {
    format!("{class}{}", BELOW[level])
}

fn command_key(class: &str) -> String {
    key(class, BELOW.len() - 1)
}

fn shell_key(class: &str) -> String {
    key(class, 1)
}

/// What setting the handler does to a class's keys.
pub fn enable_ops(b: &Before, cmd: &str) -> Vec<Op> {
    let k = command_key(&b.class);
    let open = Value { kind: 1, data: "open".into() };
    let mut ops = vec![Op::Set(k.clone(), None, Value { kind: 1, data: cmd.into() }), Op::Set(shell_key(&b.class), None, open)];
    // a COM verb of the user's would run instead of the command
    if b.delegate.is_some() {
        ops.push(Op::DeleteValue(k, Some(DELEGATE)));
    }
    ops
}

/// What puts a class's keys back as `b` found them: its values if the command key was there,
/// else the keys made for it, deepest first.
pub fn restore_ops(b: &Before) -> Vec<Op> {
    let k = command_key(&b.class);
    let mut ops = if b.existing == BELOW.len() {
        let mut ops = vec![match &b.default {
            Some(v) => Op::Set(k.clone(), None, v.clone()),
            None => Op::DeleteValue(k.clone(), None),
        }];
        if let Some(v) = &b.delegate {
            ops.push(Op::Set(k, Some(DELEGATE), v.clone()));
        }
        ops
    } else {
        (b.existing..BELOW.len()).rev().map(|l| Op::DeleteKey(key(&b.class, l))).collect()
    };
    // the shell key, when it was there, gets its default verb back (one made goes with it above)
    if b.existing > 1 {
        ops.push(match &b.verb {
            Some(v) => Op::Set(shell_key(&b.class), None, v.clone()),
            None => Op::DeleteValue(shell_key(&b.class), None),
        });
    }
    ops
}

/// The backup as kept on disk: a block per class.
pub fn to_text(all: &[Before]) -> String {
    let val = |name: &str, v: &Option<Value>| v.as_ref().map(|v| format!("{name}={}:{}\n", v.kind, v.data)).unwrap_or_default();
    all.iter().map(|b| format!("class={}\nexisting={}\n{}{}{}\n", b.class, b.existing, val("verb", &b.verb), val("default", &b.default), val("delegate", &b.delegate))).collect()
}

/// to_text read back; None when the text is not one (a damaged file is never acted on).
pub fn from_text(text: &str) -> Option<Vec<Before>> {
    let val = |s: &str| {
        let (k, d) = s.split_once(':')?;
        Some(Value { kind: k.parse().ok()?, data: d.to_string() })
    };
    let mut out = vec![];
    for block in text.split("\n\n").map(str::trim).filter(|b| !b.is_empty()) {
        let mut b = Before { class: String::new(), existing: usize::MAX, verb: None, default: None, delegate: None };
        for line in block.lines() {
            match line.split_once('=')? {
                ("class", c) => b.class = c.into(),
                ("existing", n) => b.existing = n.parse().ok()?,
                ("verb", v) => b.verb = Some(val(v)?),
                ("default", v) => b.default = Some(val(v)?),
                ("delegate", v) => b.delegate = Some(val(v)?),
                _ => return None,
            }
        }
        if !CLASSES.contains(&b.class.as_str()) || b.existing > BELOW.len() {
            return None;
        }
        out.push(b);
    }
    (out.len() == CLASSES.len()).then_some(out)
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
        if kind != REG_SZ && kind != REG_EXPAND_SZ {
            return Err(format!("{k}: {}", rx_core::t!("rx_sys.handler_value_kind")));
        }
        buf.truncate(len as usize / 2);
        let data = String::from_utf16_lossy(&buf).trim_end_matches('\0').to_string();
        Ok(Some(Value { kind: kind.0, data }))
    }

    pub(super) fn read(class: &str) -> Result<Before, String> {
        let existing = (0..BELOW.len()).take_while(|&l| exists(&key(class, l))).count();
        let k = command_key(class);
        let there = existing == BELOW.len();
        let verb = if existing > 1 { get(&shell_key(class), None)? } else { None };
        Ok(Before { class: class.into(), existing, verb, default: if there { get(&k, None)? } else { None }, delegate: if there { get(&k, Some(DELEGATE))? } else { None } })
    }

    pub(super) fn apply(ops: &[Op]) -> Result<(), String> {
        for op in ops {
            let r = match op {
                Op::Set(k, n, v) => {
                    let data: Vec<u16> = v.data.encode_utf16().chain([0]).collect();
                    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(k.as_str()), &name(*n), v.kind, Some(data.as_ptr().cast()), (data.len() * 2) as u32) }
                }
                Op::DeleteValue(k, n) => unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(k.as_str()), &name(*n)) },
                // fails, and stays, when something was put below it since: that is not ours to remove
                Op::DeleteKey(k) => match unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, &HSTRING::from(k.as_str())) } {
                    e if e == ERROR_FILE_NOT_FOUND => continue,
                    e => e,
                },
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

/// Folders on disk and drives open in `exe` now.
#[cfg(windows)]
pub fn is_on(exe: &Path) -> bool {
    let cmd = command(exe);
    CLASSES.iter().all(|c| reg::read(c).is_ok_and(|b| b.default.is_some_and(|v| v.data.eq_ignore_ascii_case(&cmd)) && b.delegate.is_none() && b.verb.is_some_and(|v| v.data == "open")))
}

/// Makes `exe` open folders on disk and drives. The keys' first state is kept in `backup`
/// before anything changes; a backup already there (set before, by any copy) is that first state
/// and stays.
#[cfg(windows)]
pub fn enable(exe: &Path, backup: &Path) -> Result<(), String> {
    let before = CLASSES.iter().map(|c| reg::read(c)).collect::<Result<Vec<_>, _>>()?;
    if !backup.exists() {
        if let Some(d) = backup.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::write(backup, to_text(&before)).map_err(|e| e.to_string())?;
    }
    let cmd = command(exe);
    for b in &before {
        reg::apply(&enable_ops(b, &cmd))?;
    }
    reg::tell_shell();
    Ok(())
}

/// Puts the keys back as `backup` found them, then removes it.
#[cfg(windows)]
pub fn restore(backup: &Path) -> Result<(), String> {
    let text = std::fs::read_to_string(backup).map_err(|e| e.to_string())?;
    let before = from_text(&text).ok_or_else(|| rx_core::t!("rx_sys.handler_backup_damaged").to_string())?;
    for b in &before {
        reg::apply(&restore_ops(b))?;
    }
    reg::tell_shell();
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
    }

    fn dir_before(existing: usize, default: Option<&str>, delegate: Option<&str>) -> Before {
        let v = |s: &str| Value { kind: 2, data: s.into() };
        Before { class: CLASSES[0].into(), existing, verb: None, default: default.map(v), delegate: delegate.map(v) }
    }

    #[test]
    fn restore_removes_only_the_keys_it_made() {
        let k = |s: &str| format!(r"Software\Classes\Directory{s}");
        // nothing of the user's: the keys made go, deepest first; the class key stays when it was there
        assert_eq!(restore_ops(&dir_before(1, None, None)), [Op::DeleteKey(k(r"\shell\open\command")), Op::DeleteKey(k(r"\shell\open")), Op::DeleteKey(k(r"\shell"))]);
        assert_eq!(restore_ops(&dir_before(0, None, None)).len(), 4);
        // as on the test laptop: the shell key there with no default verb; it loses the one set
        assert_eq!(restore_ops(&dir_before(2, None, None)), [Op::DeleteKey(k(r"\shell\open\command")), Op::DeleteKey(k(r"\shell\open")), Op::DeleteValue(k(r"\shell"), None)]);
        // a verb of the user's comes back
        let theirs = Before { verb: Some(Value { kind: 1, data: "xy".into() }), ..dir_before(2, None, None) };
        assert_eq!(restore_ops(&theirs).last(), Some(&Op::Set(k(r"\shell"), None, Value { kind: 1, data: "xy".into() })));
        // a command of the user's: its values come back, type included; the keys stay
        let b = dir_before(4, Some("old.exe %1"), Some("{x}"));
        assert_eq!(restore_ops(&b)[..2], [Op::Set(k(r"\shell\open\command"), None, Value { kind: 2, data: "old.exe %1".into() }), Op::Set(k(r"\shell\open\command"), Some(DELEGATE), Value { kind: 2, data: "{x}".into() })]);
        // a command key with no default value: the one written goes
        assert_eq!(restore_ops(&dir_before(4, None, None))[0], Op::DeleteValue(k(r"\shell\open\command"), None));
        // enabling sets the command and "open" as the default verb, and takes away a COM verb that would run instead
        assert_eq!(enable_ops(&b, "x").len(), 3);
        assert_eq!(enable_ops(&dir_before(1, None, None), "x")[1], Op::Set(k(r"\shell"), None, Value { kind: 1, data: "open".into() }));
    }

    #[test]
    fn the_backup_reads_back_and_a_damaged_one_is_refused() {
        let all = vec![dir_before(4, Some(r#""C:\a b.exe" "%1""#), Some("")), Before { class: CLASSES[1].into(), existing: 2, verb: Some(Value { kind: 1, data: "none".into() }), default: None, delegate: None }];
        assert_eq!(from_text(&to_text(&all)), Some(all.clone()));
        assert_eq!(from_text(&to_text(&all[..1])), None, "a class missing");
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
                restore(&backup).unwrap();
                assert!(!backup.exists());
            }
            _ => panic!("RX_HANDLER_STEP=on|off"),
        }
    }

    #[test]
    fn the_command_quotes_the_exe_and_the_folder() {
        assert_eq!(command(Path::new(r"C:\Program Files\RX\rust-explorer.exe")), r#""C:\Program Files\RX\rust-explorer.exe" "%1""#);
    }
}
