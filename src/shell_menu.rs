use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;

use crate::icons;

const HKEY_CLASSES_ROOT: isize = -2147483648isize; // 0x80000000
const KEY_READ: u32 = 0x20019;
const RRF_RT_REG_SZ: u32 = 0x0000_0002;
const RRF_RT_REG_EXPAND_SZ: u32 = 0x0000_0004;
/// The user dismissed the UAC prompt; nothing to fall back to.
const ERROR_CANCELLED: u32 = 1223;

#[link(name = "advapi32")]
extern "system" {
    fn RegOpenKeyExW(
        h_key: isize,
        lp_sub_key: *const u16,
        ul_options: u32,
        sam_desired: u32,
        phk_result: *mut isize,
    ) -> i32;
    fn RegEnumKeyExW(
        h_key: isize,
        dw_index: u32,
        lp_name: *mut u16,
        lpcch_name: *mut u32,
        lp_reserved: *mut u32,
        lp_class: *mut u16,
        lpcch_class: *mut u32,
        lpft_last_write_time: *mut u64,
    ) -> i32;
    fn RegGetValueW(
        hkey: isize,
        lp_sub_key: *const u16,
        lp_value: *const u16,
        dw_flags: u32,
        pdw_type: *mut u32,
        pv_data: *mut u8,
        pcb_data: *mut u32,
    ) -> i32;
    fn RegCloseKey(h_key: isize) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn ExpandEnvironmentStringsW(lp_src: *const u16, lp_dst: *mut u16, n_size: u32) -> u32;
    fn LoadLibraryW(lp_lib_file_name: *const u16) -> isize;
    fn GetProcAddress(h_module: isize, lp_proc_name: *const u8) -> isize;
}

unsafe fn dyn_assoc_query_string(
    flags: u32,
    str_type: u32,
    psz_assoc: *const u16,
    psz_extra: *const u16,
    psz_out: *mut u16,
    pcch_out: *mut u32,
) -> i32 {
    type FnType = unsafe extern "system" fn(u32, u32, *const u16, *const u16, *mut u16, *mut u32) -> i32;
    let lib = icons::to_wide("shlwapi.dll");
    let h = LoadLibraryW(lib.as_ptr());
    if h == 0 { return -1; }
    let p = GetProcAddress(h, b"AssocQueryStringW\0".as_ptr());
    if p == 0 { return -1; }
    let f: FnType = std::mem::transmute(p);
    f(flags, str_type, psz_assoc, psz_extra, psz_out, pcch_out)
}

unsafe fn dyn_sh_load_indirect_string(
    psz_source: *const u16,
    psz_out_buf: *mut u16,
    cch_out_buf: u32,
    ppv_reserved: isize,
) -> i32 {
    type FnType = unsafe extern "system" fn(*const u16, *mut u16, u32, isize) -> i32;
    let lib = icons::to_wide("shlwapi.dll");
    let h = LoadLibraryW(lib.as_ptr());
    if h == 0 { return -1; }
    let p = GetProcAddress(h, b"SHLoadIndirectString\0".as_ptr());
    if p == 0 { return -1; }
    let f: FnType = std::mem::transmute(p);
    f(psz_source, psz_out_buf, cch_out_buf, ppv_reserved)
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {}
            c => out.push(c),
        }
    }
    out
}

fn expand_env(s: &str) -> String {
    if !s.contains('%') {
        return s.to_string();
    }
    let w = icons::to_wide(s);
    let mut buf = [0u16; 512];
    let n = unsafe { ExpandEnvironmentStringsW(w.as_ptr(), buf.as_mut_ptr(), buf.len() as u32) };
    if n > 1 && (n as usize) <= buf.len() {
        String::from_utf16_lossy(&buf[..(n as usize - 1)])
    } else {
        s.to_string()
    }
}

fn resolve_mui_string(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.starts_with('@') {
        let w = icons::to_wide(trimmed);
        let mut out = [0u16; 256];
        let hr = unsafe { dyn_sh_load_indirect_string(w.as_ptr(), out.as_mut_ptr(), out.len() as u32, 0) };
        if hr == 0 {
            let len = out.iter().position(|&c| c == 0).unwrap_or(out.len());
            let s = String::from_utf16_lossy(&out[..len]);
            if !s.trim().is_empty() {
                return s.replace('&', "");
            }
        }
        return String::new();
    }
    trimmed.replace('&', "")
}

fn reg_get_str(root: isize, subkey: &str, value_name: Option<&str>) -> Option<String> {
    let sub_w = icons::to_wide(subkey);
    let val_w = value_name.map(icons::to_wide);
    let val_ptr = val_w.as_ref().map(|v| v.as_ptr()).unwrap_or(std::ptr::null());
    let mut buf = [0u16; 512];
    let mut cb = (buf.len() * 2) as u32;
    let rc = unsafe {
        RegGetValueW(
            root,
            sub_w.as_ptr(),
            val_ptr,
            RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ,
            std::ptr::null_mut(),
            buf.as_mut_ptr() as *mut u8,
            &mut cb,
        )
    };
    if rc == 0 && cb >= 2 {
        let chars = (cb as usize / 2).saturating_sub(1);
        let s = String::from_utf16_lossy(&buf[..chars.min(buf.len())]);
        let trimmed = s.trim_matches('\0').trim().to_string();
        if !trimmed.is_empty() {
            return Some(trimmed);
        }
    }
    None
}

fn reg_has_value(root: isize, subkey: &str, value_name: &str) -> bool {
    let sub_w = icons::to_wide(subkey);
    let val_w = icons::to_wide(value_name);
    let mut cb = 0u32;
    let rc = unsafe {
        RegGetValueW(
            root,
            sub_w.as_ptr(),
            val_w.as_ptr(),
            0x0000_FFFF, // RRF_RT_ANY
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut cb,
        )
    };
    rc == 0
}

fn reg_enum_subkeys(root: isize, subkey: &str) -> Vec<String> {
    let mut out = Vec::new();
    let sub_w = icons::to_wide(subkey);
    let mut hk: isize = 0;
    if unsafe { RegOpenKeyExW(root, sub_w.as_ptr(), 0, KEY_READ, &mut hk) } != 0 || hk == 0 {
        return out;
    }
    for idx in 0..80u32 {
        let mut buf = [0u16; 256];
        let mut len = buf.len() as u32;
        let mut ft = 0u64;
        let rc = unsafe {
            RegEnumKeyExW(
                hk,
                idx,
                buf.as_mut_ptr(),
                &mut len,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &mut ft,
            )
        };
        if rc != 0 {
            break;
        }
        if len > 0 {
            out.push(String::from_utf16_lossy(&buf[..len as usize]));
        }
    }
    unsafe { RegCloseKey(hk) };
    out
}

/// Queries Windows for the exact registered Friendly App Name that opens a file extension.
pub fn query_default_handler(path: &str) -> String {
    let ext = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{}", e.to_ascii_lowercase()));
    let Some(ext_s) = ext else {
        return String::new();
    };
    const ASSOCSTR_FRIENDLYAPPNAME: u32 = 4;
    let ext_w = icons::to_wide(&ext_s);
    let open_w = icons::to_wide("open");
    let mut buf = [0u16; 256];
    let mut cch = buf.len() as u32;
    let hr = unsafe {
        dyn_assoc_query_string(
            0,
            ASSOCSTR_FRIENDLYAPPNAME,
            ext_w.as_ptr(),
            open_w.as_ptr(),
            buf.as_mut_ptr(),
            &mut cch,
        )
    };
    if hr == 0 && cch > 1 {
        let len = (cch as usize).saturating_sub(1).min(buf.len());
        String::from_utf16_lossy(&buf[..len]).trim().to_string()
    } else {
        String::new()
    }
}

fn extract_verb_icon(icon_spec: &str, cmd_spec: &str) -> String {
    let spec = expand_env(icon_spec.trim().trim_matches('"'));
    if !spec.is_empty() {
        // Format: "C:\Path\app.exe,0" or "C:\Path\app.exe,-101" or "C:\Path\app.exe"
        if let Some((file_part, idx_part)) = spec.rsplit_once(',') {
            let clean_file = file_part.trim().trim_matches('"');
            if let Ok(idx) = idx_part.trim().parse::<i32>() {
                if idx != 0 {
                    let ic = icons::extract_dll_icon_sized(clean_file, idx, 32);
                    if !ic.is_empty() {
                        return ic;
                    }
                }
            }
            if Path::new(clean_file).exists() {
                let ic = icons::extract_file_icon_sized(clean_file, 32);
                if !ic.is_empty() {
                    return ic;
                }
            }
        } else if Path::new(&spec).exists() {
            let ic = icons::extract_file_icon_sized(&spec, 32);
            if !ic.is_empty() {
                return ic;
            }
        }
    }

    // Fallback: extract executable path from command string (e.g. `"C:\...\Code.exe" "%1"`)
    let cmd = expand_env(cmd_spec.trim());
    let exe = if let Some(rest) = cmd.strip_prefix('"') {
        rest.split('"').next().unwrap_or("")
    } else {
        cmd.split_whitespace().next().unwrap_or("")
    };
    if !exe.is_empty() && Path::new(exe).exists() {
        return icons::extract_file_icon_sized(exe, 32);
    }
    String::new()
}

struct ShellVerbItem {
    label: String,
    verb: String,
    icon: String,
}

fn collect_verbs_from_key(shell_key: &str, is_pt: bool, out: &mut Vec<ShellVerbItem>) {
    let subkeys = reg_enum_subkeys(HKEY_CLASSES_ROOT, shell_key);
    for sk in subkeys {
        let low = sk.to_ascii_lowercase();
        // Skip hidden/legacy/system-internal or duplicate built-in verbs
        if low == "open"
            || low == "opennewtab"
            || low == "opennewwindow"
            || low == "explore"
            || low == "find"
            || low == "pintohome"
            || low == "pintostartscreen"
            || low == "cmd"
            || low == "powershell"
            || low == "updateencryption"
            || low == "manage"
            || low == "sharing"
            || low == "runasuser"
        {
            continue;
        }
        let full_sk = format!("{}\\{}", shell_key, sk);
        if reg_has_value(HKEY_CLASSES_ROOT, &full_sk, "LegacyDisable")
            || reg_has_value(HKEY_CLASSES_ROOT, &full_sk, "ProgrammaticAccessOnly")
            || reg_has_value(HKEY_CLASSES_ROOT, &full_sk, "Extended")
        {
            continue;
        }

        let cmd_key = format!("{}\\command", full_sk);
        let cmd = reg_get_str(HKEY_CLASSES_ROOT, &cmd_key, None).unwrap_or_default();
        let is_std_verb = matches!(low.as_str(), "edit" | "print" | "runas");
        if cmd.is_empty() && !is_std_verb {
            continue;
        }

        let raw_label = reg_get_str(HKEY_CLASSES_ROOT, &full_sk, Some("MUIVerb"))
            .or_else(|| reg_get_str(HKEY_CLASSES_ROOT, &full_sk, None))
            .unwrap_or_else(|| sk.clone());

        let mut label = resolve_mui_string(&raw_label);
        if label.is_empty() {
            label = match low.as_str() {
                "edit" => (if is_pt { "Editar" } else { "Edit" }).to_string(),
                "print" => (if is_pt { "Imprimir" } else { "Print" }).to_string(),
                "runas" => (if is_pt { "Executar como administrador" } else { "Run as administrator" }).to_string(),
                _ => sk.clone(),
            };
        }
        // Clean localization for standard verbs
        if low == "edit" && label.eq_ignore_ascii_case("edit") && is_pt {
            label = "Editar".to_string();
        } else if low == "print" && label.eq_ignore_ascii_case("print") && is_pt {
            label = "Imprimir".to_string();
        } else if low == "runas" && is_pt && !label.to_ascii_lowercase().contains("administrador") {
            label = "Executar como administrador".to_string();
        }

        if label.is_empty()
            || out.iter().any(|x| x.label.eq_ignore_ascii_case(&label))
        {
            continue;
        }

        let icon_spec = reg_get_str(HKEY_CLASSES_ROOT, &full_sk, Some("Icon")).unwrap_or_default();
        let mut icon = extract_verb_icon(&icon_spec, &cmd);
        if icon.is_empty() && low == "runas" {
            icon = icons::extract_dll_icon_sized(r"C:\Windows\System32\imageres.dll", 73, 32);
        }

        out.push(ShellVerbItem {
            label,
            // The Registry key name, so execution can look the verb up again itself.
            verb: sk.clone(),
            icon,
        });
        if out.len() >= 10 {
            break;
        }
    }
}

/// Registry shell keys a context-menu kind may draw verbs from. Listing and
/// execution both go through here, so a verb name coming back from the UI can
/// only resolve under a key the menu itself was built from.
fn shell_keys_for(kind: &str, path: &str) -> Vec<String> {
    match kind {
        "bg" => vec![r"Directory\Background\shell".to_string()],
        "dir" => vec![r"Directory\shell".to_string(), r"Folder\shell".to_string()],
        "drive" => vec![r"Drive\shell".to_string()],
        _ => {
            // File: ProgID shell verbs + SystemFileAssociations + * shell verbs
            let mut keys = Vec::new();
            if let Some(ext) = Path::new(path).extension().and_then(|e| e.to_str()) {
                let dot_ext = format!(".{}", ext.to_ascii_lowercase());
                if let Some(prog_id) = reg_get_str(HKEY_CLASSES_ROOT, &dot_ext, None) {
                    keys.push(format!("{}\\shell", prog_id));
                }
                keys.push(format!("SystemFileAssociations\\{}\\shell", dot_ext));
            }
            keys.push(r"*\shell".to_string());
            keys
        }
    }
}

/// Returns dynamic Windows Shell Context Menu items + default handler for a given file/dir/bg target!
pub fn query_context_verbs_json(kind: &str, path: &str, is_pt: bool) -> String {
    let mut items: Vec<ShellVerbItem> = Vec::new();
    let mut handler = String::new();

    if !matches!(kind, "bg" | "dir" | "drive") {
        handler = query_default_handler(path);
    }
    for key in shell_keys_for(kind, path) {
        collect_verbs_from_key(&key, is_pt, &mut items);
    }

    let rows: Vec<String> = items
        .into_iter()
        .map(|it| {
            format!(
                "{{\"label\":\"{}\",\"verb\":\"{}\",\"icon\":\"{}\"}}",
                json_escape(&it.label),
                json_escape(&it.verb),
                json_escape(&it.icon)
            )
        })
        .collect();

    format!(
        "{{\"handler\":\"{}\",\"items\":[{}]}}",
        json_escape(&handler),
        rows.join(",")
    )
}

/// True when the Registry key exists under `root`.
fn reg_key_exists(root: isize, subkey: &str) -> bool {
    let w = icons::to_wide(subkey);
    let mut h: isize = 0;
    let rc = unsafe { RegOpenKeyExW(root, w.as_ptr(), 0, KEY_READ, &mut h) };
    if rc == 0 {
        unsafe { RegCloseKey(h) };
        true
    } else {
        false
    }
}

/// Splits a Registry command template into arguments, honouring double quotes.
/// Placeholders stay intact: they are substituted per argument afterwards, so a
/// target path can never add an argument or a shell operator to the command.
fn tokenize_template(template: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut started = false;
    for ch in template.chars() {
        match ch {
            '"' => {
                in_quotes = !in_quotes;
                started = true;
            }
            c if c.is_whitespace() && !in_quotes => {
                if started {
                    out.push(std::mem::take(&mut cur));
                    started = false;
                }
            }
            c => {
                cur.push(c);
                started = true;
            }
        }
    }
    if started {
        out.push(cur);
    }
    out
}

/// Rebuilds the program path when the Registry template left it unquoted and it
/// contains spaces (`C:\Program Files\App\app.exe "%1"`), the way CreateProcess
/// probes for one. Returns the program and how many tokens it used.
///
/// shortcut: an unquoted program that does not exist on disk falls back to the
/// first token, so its later tokens become arguments. Revisit if a real verb
/// turns out to point at a program behind a path that cannot be probed.
fn resolve_program(argv: &[String]) -> Option<(String, usize)> {
    for n in 1..=argv.len() {
        if argv[n - 1].contains('%') {
            break; // placeholders never belong to the program path
        }
        let cand = argv[..n].join(" ");
        if Path::new(&cand).is_file() {
            return Some((cand, n));
        }
        let exe = format!("{}.exe", cand);
        if Path::new(&exe).is_file() {
            return Some((exe, n));
        }
    }
    argv.first().map(|p| (p.clone(), 1))
}

/// Substitutes the Windows Shell verb placeholders in a single pass. The target
/// is written straight to the output and never read back, so `%` and the other
/// placeholder characters inside a file name stay literal.
///
/// Returns the argument, whether it received the target, and whether it received
/// any path at all (the target or the working directory).
fn substitute_placeholders(token: &str, target: &str, work_dir: &str) -> (String, bool, bool) {
    let mut out = String::with_capacity(token.len() + target.len());
    let mut got_target = false;
    let mut got_path = false;
    let mut chars = token.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        match chars.peek().copied() {
            // %1 %L %D %V all stand for the item the menu was opened on
            Some('1') | Some('l') | Some('L') | Some('d') | Some('D') | Some('v') | Some('V') => {
                chars.next();
                out.push_str(target);
                got_target = true;
                got_path = true;
            }
            Some('w') | Some('W') => {
                chars.next();
                out.push_str(work_dir);
                got_path = true;
            }
            Some('*') => {
                chars.next(); // further arguments: there are none
            }
            Some('%') => {
                chars.next();
                out.push('%');
            }
            _ => out.push('%'),
        }
    }
    (out, got_target, got_path)
}

/// Wraps an argument that carries a path in double quotes.
///
/// The template's own quotes are gone by the time the arguments are built, and
/// `Command::arg` only adds quotes when an argument contains whitespace. A
/// program that parses its own command line would then read an `&` in a file
/// name as a separator; `cmd.exe`, which plenty of Registry verbs invoke, is the
/// clear case. NTFS forbids `"` in a name, so wrapping cannot be escaped from.
/// Trailing backslashes are doubled so the closing quote is not escaped away by
/// the standard C command-line parser (`D:\` must not become `"D:\"`).
fn quote_path_arg(arg: &str) -> String {
    let trailing = arg.len() - arg.trim_end_matches('\\').len();
    format!("\"{}{}\"", arg, "\\".repeat(trailing))
}

/// Builds the arguments for a Registry command template. Each item is the
/// argument and whether it carries a path and so must be quoted.
fn verb_args(template: &str, target: &str, work_dir: &str) -> Option<(String, Vec<(String, bool)>)> {
    let argv = tokenize_template(template);
    let (program, used) = resolve_program(&argv)?;
    let mut args: Vec<(String, bool)> = Vec::new();
    let mut got_target = false;
    for token in &argv[used..] {
        let (arg, hit_target, hit_path) = substitute_placeholders(token, target, work_dir);
        got_target |= hit_target;
        if arg.is_empty() && !token.is_empty() {
            continue; // a placeholder with nothing to put in it
        }
        args.push((arg, hit_path));
    }
    if !got_target {
        args.push((target.to_string(), true));
    }
    Some((program, args))
}

/// Runs a Registry command template without a shell.
///
/// Each argument goes to CreateProcess on its own and every path is quoted, so
/// nothing in the target is read as syntax. Going through `cmd.exe` instead, as
/// this used to, would expand `%NAME%` in the path and let an `&` in it start a
/// second command.
fn run_verb_template(template: &str, target: &str, kind: &str) {
    let work_dir = if matches!(kind, "bg" | "dir" | "drive") {
        target.to_string()
    } else {
        Path::new(target)
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default()
    };
    let Some((program, args)) = verb_args(template, target, &work_dir) else {
        return;
    };
    let mut cmd = Command::new(&program);
    for (arg, is_path) in args {
        if is_path {
            cmd.raw_arg(quote_path_arg(&arg));
        } else {
            cmd.arg(arg);
        }
    }
    if Path::new(&work_dir).is_dir() {
        cmd.current_dir(&work_dir);
    }
    let _ = cmd.spawn();
}

/// Runs the Registry context-menu verb `verb` on `target_path`.
///
/// `kind` and `verb` are all the UI sends. The command line is read from the
/// Registry here, so the UI cannot ask for a command line of its own.
pub fn exec_shell_verb(kind: &str, verb: &str, target_path: &str) {
    if verb.is_empty() || target_path.is_empty() || verb.contains('\\') || verb.contains('/') {
        return;
    }
    let Some(verb_key) = shell_keys_for(kind, target_path)
        .into_iter()
        .map(|k| format!("{}\\{}", k, verb))
        .find(|k| reg_key_exists(HKEY_CLASSES_ROOT, k))
    else {
        return;
    };
    // Same gate as the menu: a verb Explorer hides stays hidden here too.
    if reg_has_value(HKEY_CLASSES_ROOT, &verb_key, "LegacyDisable")
        || reg_has_value(HKEY_CLASSES_ROOT, &verb_key, "ProgrammaticAccessOnly")
    {
        return;
    }

    // Preferred path: let Windows resolve and run the verb, as Explorer does.
    // Directory\Background\shell is not a class ShellExecuteEx consults, so
    // background verbs always go through the template.
    if kind != "bg" {
        match crate::sys::shell_execute_verb(verb, target_path) {
            // Ran it, or the user dismissed the UAC prompt: either way, done.
            Ok(()) | Err(ERROR_CANCELLED) => return,
            Err(_) => {}
        }
    }
    let Some(template) = reg_get_str(HKEY_CLASSES_ROOT, &format!("{}\\command", verb_key), None)
    else {
        return;
    };
    run_verb_template(&expand_env(&template), target_path, kind);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The command line `run_verb_template` would build: program first, then
    /// every argument exactly as CreateProcess receives it.
    fn build(template: &str, target: &str) -> Vec<String> {
        let (program, args) = verb_args(template, target, r"D:\x").unwrap();
        let mut out = vec![program];
        for (arg, is_path) in args {
            out.push(if is_path { quote_path_arg(&arg) } else { arg });
        }
        out
    }

    fn q(s: &str) -> String {
        format!("\"{}\"", s)
    }

    // Issue #4: a placeholder inside the file name must not be substituted a
    // second time, and an `&` in it must stay part of the one argument.
    #[test]
    fn placeholder_in_file_name_stays_literal() {
        let bad = r"D:\x\a%V&echo INJETADO&.txt";
        for tpl in [r#""C:\app.exe" "%1""#, r#""C:\app.exe" "%V""#, r"C:\app.exe %L"] {
            let argv = build(tpl, bad);
            assert_eq!(argv.len(), 2, "{}", tpl);
            assert_eq!(argv[1], q(bad), "{}", tpl);
        }
    }

    #[test]
    fn env_var_in_file_name_stays_literal() {
        let argv = build(r#""C:\app.exe" "%1""#, r"D:\x\%USERPROFILE%.txt");
        assert_eq!(argv[1], q(r"D:\x\%USERPROFILE%.txt"));
    }

    #[test]
    fn double_percent_is_one_percent_and_switches_survive() {
        let argv = build(r#""C:\app.exe" -p 100%% /edit:%1"#, r"D:\a.txt");
        assert_eq!(argv, vec![r"C:\app.exe", "-p", "100%", &q(r"/edit:D:\a.txt")]);
    }

    #[test]
    fn template_without_placeholder_gets_the_target_appended() {
        let argv = build(r#""C:\app.exe" --flag"#, r"D:\a.txt");
        assert_eq!(argv, vec![r"C:\app.exe", "--flag", &q(r"D:\a.txt")]);
    }

    #[test]
    fn unquoted_program_that_cannot_be_probed_still_keeps_one_target_argument() {
        let argv = build(r"C:\Program Files\App\app.exe %1", r"D:\a b.txt");
        assert_eq!(argv.last().unwrap(), &q(r"D:\a b.txt"));
    }

    #[test]
    fn work_dir_placeholder_is_filled_and_is_quoted_too() {
        let argv = build(r#""C:\app.exe" -cwd "%W""#, r"D:\x\a.txt");
        assert_eq!(argv, vec![r"C:\app.exe", "-cwd", &q(r"D:\x"), &q(r"D:\x\a.txt")]);
    }

    #[test]
    fn a_drive_root_keeps_its_backslash_inside_the_quotes() {
        assert_eq!(quote_path_arg(r"D:\"), r#""D:\\""#);
        assert_eq!(quote_path_arg(r"D:\x"), r#""D:\x""#);
    }

    // The fallback runs the template's own program, and plenty of Registry verbs
    // name cmd.exe. cmd.exe re-reads its command line, so the quoting has to hold
    // there, not only for programs that use the standard parser.
    #[test]
    fn an_ampersand_in_the_target_cannot_start_a_second_command() {
        // No space in the name: Command::arg only quotes an argument that has
        // whitespace, so this is the case its quoting does not cover.
        let target = r"D:\x&echo.INJETADO";

        // Unquoted, as Command::arg would leave it: cmd splits on the `&`.
        let bare = Command::new("cmd.exe")
            .arg("/c")
            .arg("echo")
            .arg(target)
            .output()
            .unwrap();
        let bare = String::from_utf8_lossy(&bare.stdout);
        assert!(bare.contains("INJETADO\r\n"), "control case did not inject: {:?}", bare);

        // Quoted the way run_verb_template does it: one argument, one line.
        let safe = Command::new("cmd.exe")
            .arg("/c")
            .arg("echo")
            .raw_arg(quote_path_arg(target))
            .output()
            .unwrap();
        let safe = String::from_utf8_lossy(&safe.stdout);
        assert_eq!(safe.lines().count(), 1, "{:?}", safe);
        assert!(safe.contains(target), "{:?}", safe);
    }

    /// Registers a verb under HKCU for the duration of a test and removes it
    /// again, panic included. HKCU\Software\Classes is part of HKCR, which is
    /// where `exec_shell_verb` looks, and needs no elevation.
    struct TempVerb(&'static str);

    impl TempVerb {
        fn new(key: &'static str, command: &str) -> Self {
            let out = Command::new("reg.exe")
                .args(["add", &format!(r"HKCU\Software\Classes\{}\command", key)])
                .args(["/ve", "/t", "REG_SZ", "/d", command, "/f"])
                .output()
                .unwrap();
            assert!(out.status.success(), "reg add: {}", String::from_utf8_lossy(&out.stderr));
            TempVerb(key)
        }
    }

    impl Drop for TempVerb {
        fn drop(&mut self) {
            let _ = Command::new("reg.exe")
                .args(["delete", &format!(r"HKCU\Software\Classes\{}", self.0), "/f"])
                .output();
        }
    }

    /// End to end against a real Registry verb on a real folder: the whole path
    /// from the key lookup to the spawned process. The verb's program is
    /// cmd.exe, which re-reads its own command line, so this is the case the
    /// quoting exists for. `&` in the folder name must not start a command.
    ///
    /// `bg` is used because `Directory\Background\shell` is the one class
    /// ShellExecuteEx cannot resolve, so this always takes the template path.
    #[test]
    fn a_real_registry_verb_receives_the_folder_path_as_one_argument() {
        let root = std::env::temp_dir().join("pico11-test-verbo");
        let _ = std::fs::remove_dir_all(&root);
        // No %NAME% here: a verb whose program is cmd.exe has its own command
        // line expanded by cmd, exactly as it does for Explorer.
        let folder = root.join("a&b c'd");
        std::fs::create_dir_all(&folder).unwrap();
        let out_file = root.join("saida.txt");

        let template = format!("cmd.exe /c echo %V > \"{}\"", out_file.display());
        let _verb = TempVerb::new(r"Directory\Background\shell\pico11test", &template);

        exec_shell_verb("bg", "pico11test", &folder.to_string_lossy());

        for _ in 0..200 {
            if out_file.is_file() && std::fs::metadata(&out_file).map(|m| m.len()).unwrap_or(0) > 0 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        let got = std::fs::read_to_string(&out_file).expect("the verb never ran");
        let got = got.trim().trim_matches('"');

        assert_eq!(
            std::fs::canonicalize(got).unwrap(),
            std::fs::canonicalize(&folder).unwrap(),
            "got {}",
            got
        );

        let _ = std::fs::remove_dir_all(&root);
    }
}
