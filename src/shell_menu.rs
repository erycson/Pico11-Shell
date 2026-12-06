use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;

use crate::icons;

const HKEY_CLASSES_ROOT: isize = -2147483648isize; // 0x80000000
const KEY_READ: u32 = 0x20019;
const RRF_RT_REG_SZ: u32 = 0x0000_0002;
const RRF_RT_REG_EXPAND_SZ: u32 = 0x0000_0004;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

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

#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(
        hwnd: isize,
        lp_operation: *const u16,
        lp_file: *const u16,
        lp_parameters: *const u16,
        lp_directory: *const u16,
        n_show_cmd: i32,
    ) -> isize;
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
    cmd: String,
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
            verb: if is_std_verb { low } else { String::new() },
            cmd,
            icon,
        });
        if out.len() >= 10 {
            break;
        }
    }
}

/// Returns dynamic Windows Shell Context Menu items + default handler for a given file/dir/bg target!
pub fn query_context_verbs_json(kind: &str, path: &str, is_pt: bool) -> String {
    let mut items: Vec<ShellVerbItem> = Vec::new();
    let mut handler = String::new();

    match kind {
        "bg" => {
            collect_verbs_from_key(r"Directory\Background\shell", is_pt, &mut items);
        }
        "dir" => {
            collect_verbs_from_key(r"Directory\shell", is_pt, &mut items);
            collect_verbs_from_key(r"Folder\shell", is_pt, &mut items);
        }
        "drive" => {
            collect_verbs_from_key(r"Drive\shell", is_pt, &mut items);
        }
        _ => {
            // File: query default handler + ProgID shell verbs + SystemFileAssociations + * shell verbs
            handler = query_default_handler(path);
            if let Some(ext) = Path::new(path).extension().and_then(|e| e.to_str()) {
                let dot_ext = format!(".{}", ext.to_ascii_lowercase());
                if let Some(prog_id) = reg_get_str(HKEY_CLASSES_ROOT, &dot_ext, None) {
                    collect_verbs_from_key(&format!("{}\\shell", prog_id), is_pt, &mut items);
                }
                collect_verbs_from_key(
                    &format!("SystemFileAssociations\\{}\\shell", dot_ext),
                    is_pt,
                    &mut items,
                );
            }
            collect_verbs_from_key(r"*\shell", is_pt, &mut items);
        }
    }

    let rows: Vec<String> = items
        .into_iter()
        .map(|it| {
            format!(
                "{{\"label\":\"{}\",\"verb\":\"{}\",\"cmd\":\"{}\",\"icon\":\"{}\"}}",
                json_escape(&it.label),
                json_escape(&it.verb),
                json_escape(&it.cmd),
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

/// Executes a dynamic shell verb or Registry command template on `target_path`.
pub fn exec_shell_verb(verb: &str, cmd_template: &str, target_path: &str) {
    if !verb.is_empty() {
        let v_w = icons::to_wide(verb);
        let f_w = icons::to_wide(target_path);
        unsafe {
            ShellExecuteW(0, v_w.as_ptr(), f_w.as_ptr(), std::ptr::null(), std::ptr::null(), 1);
        }
        return;
    }
    if cmd_template.is_empty() {
        return;
    }
    let expanded = expand_env(cmd_template);
    // Replace Windows shell placeholders (%1, %V, %W, %L)
    let mut final_cmd = expanded
        .replace("\"%1\"", &format!("\"{}\"", target_path))
        .replace("\"%V\"", &format!("\"{}\"", target_path))
        .replace("\"%v\"", &format!("\"{}\"", target_path))
        .replace("\"%W\"", &format!("\"{}\"", target_path))
        .replace("\"%L\"", &format!("\"{}\"", target_path))
        .replace("%1", &format!("\"{}\"", target_path))
        .replace("%V", &format!("\"{}\"", target_path))
        .replace("%v", &format!("\"{}\"", target_path))
        .replace("%W", &format!("\"{}\"", target_path))
        .replace("%L", &format!("\"{}\"", target_path));
    if !final_cmd.contains(target_path) {
        final_cmd.push_str(&format!(" \"{}\"", target_path));
    }
    // Launch via cmd /C start "" <cmd> with CREATE_NO_WINDOW so GUI apps open cleanly with no console flash
    let _ = Command::new("cmd.exe")
        .raw_arg(format!("/C start \"\" {}", final_cmd))
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
}
