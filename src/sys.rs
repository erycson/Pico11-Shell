use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::FileTypeExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};
use std::time::UNIX_EPOCH;

use crate::{icons, input, shell_menu};
use ract_dom::{JsEngine, NativeValue};

const CREATE_NO_WINDOW: u32 = 0x08000000;

#[repr(C)]
struct MemoryStatusEx {
    dw_length: u32,
    dw_memory_load: u32,
    ull_total_phys: u64,
    ull_avail_phys: u64,
    ull_total_page_file: u64,
    ull_avail_page_file: u64,
    ull_total_virtual: u64,
    ull_avail_virtual: u64,
    ull_avail_extended_virtual: u64,
}

#[repr(C)]
struct ProcessMemoryCounters {
    cb: u32,
    page_fault_count: u32,
    peak_working_set_size: usize,
    working_set_size: usize,
    quota_peak_paged_pool_usage: usize,
    quota_paged_pool_usage: usize,
    quota_peak_non_paged_pool_usage: usize,
    quota_non_paged_pool_usage: usize,
    pagefile_usage: usize,
    peak_pagefile_usage: usize,
}

#[repr(C)]
struct UserInfo2 {
    usri2_name: *const u16,
    usri2_password: *const u16,
    usri2_password_age: u32,
    usri2_priv: u32,
    usri2_home_dir: *const u16,
    usri2_comment: *const u16,
    usri2_flags: u32,
    usri2_script_path: *const u16,
    usri2_auth_flags: u32,
    usri2_full_name: *const u16,
}

#[link(name = "user32")]
extern "system" {
    fn GetSystemMetrics(index: i32) -> i32;
    fn LockWorkStation() -> i32;
    fn FindWindowW(lp_class_name: *const u16, lp_window_name: *const u16) -> isize;
}

/// The shell's own window, so a system dialog is owned by it instead of opening
/// behind a borderless full-screen shell and looking like a hang. 0 while the
/// window is not up yet, which is what these calls passed before.
fn shell_hwnd() -> isize {
    let title: Vec<u16> = "PicoShell\0".encode_utf16().collect();
    unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) }
}

#[repr(C)]
struct ShellExecuteInfoW {
    cb_size: u32,
    f_mask: u32,
    hwnd: isize,
    lp_verb: *const u16,
    lp_file: *const u16,
    lp_parameters: *const u16,
    lp_directory: *const u16,
    n_show: i32,
    h_inst_app: isize,
    lp_id_list: isize,
    lp_class: *const u16,
    hkey_class: isize,
    dw_hot_key: u32,
    h_icon: isize,
    h_process: isize,
}

#[repr(C)]
struct ShFileOpStructW {
    hwnd: isize,
    w_func: u32,
    p_from: *const u16,
    p_to: *const u16,
    f_flags: u16,
    f_any_operations_aborted: i32,
    h_name_mappings: isize,
    lpsz_progress_title: *const u16,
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
    fn ShellExecuteExW(p_exec_info: *mut ShellExecuteInfoW) -> i32;
    fn SHFileOperationW(lp_file_op: *mut ShFileOpStructW) -> i32;
}

#[link(name = "user32")]
extern "system" {
    fn OpenClipboard(hwnd_new_owner: isize) -> i32;
    fn EmptyClipboard() -> i32;
    fn SetClipboardData(u_format: u32, h_mem: isize) -> isize;
    fn CloseClipboard() -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GlobalAlloc(u_flags: u32, dw_bytes: usize) -> isize;
    fn GlobalLock(h_mem: isize) -> *mut u8;
    fn GlobalUnlock(h_mem: isize) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(lp_lib_file_name: *const u16) -> isize;
    fn GetProcAddress(h_module: isize, lp_proc_name: *const u8) -> isize;
    fn GetLastError() -> u32;
}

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
    fn GlobalMemoryStatusEx(lp_buffer: *mut MemoryStatusEx) -> i32;
    fn GetLogicalDrives() -> u32;
    fn GetDriveTypeW(lp_root_path_name: *const u16) -> u32;
    fn GetDiskFreeSpaceExW(
        dir: *const u16,
        free_avail: *mut u64,
        total_bytes: *mut u64,
        total_free: *mut u64,
    ) -> i32;
    fn GetVolumeInformationW(
        root_path_name: *const u16,
        volume_name_buffer: *mut u16,
        volume_name_size: u32,
        volume_serial_number: *mut u32,
        maximum_component_length: *mut u32,
        file_system_flags: *mut u32,
        file_system_name_buffer: *mut u16,
        file_system_name_size: u32,
    ) -> i32;
    fn GetCurrentProcess() -> isize;
    fn GetUserDefaultUILanguage() -> u16;
    fn K32GetProcessMemoryInfo(
        process: isize,
        counters: *mut ProcessMemoryCounters,
        cb: u32,
    ) -> i32;
}

pub fn screen_size() -> (u32, u32) {
    unsafe {
        let w = GetSystemMetrics(0).max(1024) as u32;
        let h = GetSystemMetrics(1).max(720) as u32;
        (w, h)
    }
}

unsafe fn wide_ptr_to_string(ptr: *const u16) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let mut len = 0usize;
    while *ptr.add(len) != 0 {
        len += 1;
    }
    String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len))
}

struct CachedMeta {
    display_name: String,
    email: String,
    avatar_uri: String,
    product_name: String,
    net_name: String,
}

static META_CACHE: OnceLock<Mutex<CachedMeta>> = OnceLock::new();
static APPS_CACHE: OnceLock<Mutex<Vec<(String, String, String, String)>>> = OnceLock::new();

fn read_user_full_name(username: &str) -> String {
    type FnGet = unsafe extern "system" fn(*const u16, *const u16, u32, *mut *mut u8) -> u32;
    type FnFree = unsafe extern "system" fn(*mut u8) -> u32;
    let wide = icons::to_wide(username);
    unsafe {
        let lib = icons::to_wide("netapi32.dll");
        let h = LoadLibraryW(lib.as_ptr());
        if h != 0 {
            let pg = GetProcAddress(h, b"NetUserGetInfo\0".as_ptr());
            let pf = GetProcAddress(h, b"NetApiBufferFree\0".as_ptr());
            if pg != 0 && pf != 0 {
                let get_fn: FnGet = std::mem::transmute(pg);
                let free_fn: FnFree = std::mem::transmute(pf);
                let mut buf: *mut u8 = std::ptr::null_mut();
                if get_fn(std::ptr::null(), wide.as_ptr(), 2, &mut buf) == 0 && !buf.is_null() {
                    let info = &*(buf as *const UserInfo2);
                    let full = wide_ptr_to_string(info.usri2_full_name).trim().to_string();
                    free_fn(buf);
                    if !full.is_empty() {
                        return full;
                    }
                }
            }
        }
    }
    username.to_string()
}

fn read_ms_account_email() -> String {
    const HKEY_CURRENT_USER: isize = -2147483647isize; // 0x80000001
    const KEY_READ: u32 = 0x20019;
    let sub = icons::to_wide(r"Software\Microsoft\IdentityCRL\UserExtendedProperties");
    unsafe {
        let mut hk: isize = 0;
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_READ, &mut hk) == 0 && hk != 0 {
            let mut buf = [0u16; 260];
            let mut len = 260u32;
            let mut ft = 0u64;
            let rc = RegEnumKeyExW(
                hk,
                0,
                buf.as_mut_ptr(),
                &mut len,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &mut ft,
            );
            RegCloseKey(hk);
            if rc == 0 && len > 0 {
                let s = String::from_utf16_lossy(&buf[..len as usize]);
                if s.contains('@') {
                    return s;
                }
            }
        }
    }
    String::new()
}

fn read_bios_product() -> String {
    const HKEY_LOCAL_MACHINE: isize = -2147483646isize; // 0x80000002
    const RRF_RT_REG_SZ: u32 = 0x0000_0002;
    let sub = icons::to_wide(r"HARDWARE\DESCRIPTION\System\BIOS");
    let val = icons::to_wide("SystemProductName");
    unsafe {
        let mut buf = [0u16; 256];
        let mut cb = (buf.len() * 2) as u32;
        if RegGetValueW(
            HKEY_LOCAL_MACHINE,
            sub.as_ptr(),
            val.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buf.as_mut_ptr() as *mut u8,
            &mut cb,
        ) == 0
        {
            let s = wide_ptr_to_string(buf.as_ptr()).trim().to_string();
            if !s.is_empty() {
                return s;
            }
        }
    }
    "Pico11 PC".to_string()
}

fn find_account_avatar_uri() -> String {
    let root = Path::new(r"C:\Users\Public\AccountPictures");
    if let Ok(sids) = fs::read_dir(root) {
        for sid in sids.flatten() {
            if let Ok(pics) = fs::read_dir(sid.path()) {
                let mut best: Option<PathBuf> = None;
                for p in pics.flatten() {
                    let name = p.file_name().to_string_lossy().to_ascii_lowercase();
                    if name.ends_with("-image96.jpg") || name.ends_with("-image192.jpg") {
                        best = Some(p.path());
                        if name.ends_with("-image96.jpg") {
                            break;
                        }
                    }
                }
                if let Some(img_path) = best {
                    if let Ok(bytes) = fs::read(&img_path) {
                        return format!("data:image/jpeg;base64,{}", icons::base64_encode(&bytes));
                    }
                }
            }
        }
    }
    String::new()
}

fn ensure_background_discovery() {
    if META_CACHE.get().is_some() {
        return;
    }
    let username = std::env::var("USERNAME").unwrap_or_else(|_| "Administrador".to_string());
    let init = CachedMeta {
        display_name: read_user_full_name(&username),
        email: read_ms_account_email(),
        avatar_uri: find_account_avatar_uri(),
        product_name: read_bios_product(),
        net_name: "Ethernet".to_string(),
    };
    let _ = META_CACHE.set(Mutex::new(init));
    let _ = APPS_CACHE.set(Mutex::new(Vec::new()));

    // Non-blocking background discovery: NEVER block window creation on COM/PowerShell!
    std::thread::spawn(|| {
        let fast = seed_fast_apps();
        if let Some(ac) = APPS_CACHE.get() {
            if let Ok(mut guard) = ac.lock() {
                *guard = fast;
            }
        }
        if !icons::has_uwp_shell() {
            return;
        }
        if let Ok(out) = Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-Command",
                "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; $n = (Get-NetConnectionProfile -ErrorAction SilentlyContinue | Select-Object -First 1).Name; Write-Output \"NET:$n\"; $s = New-Object -ComObject Shell.Application; foreach ($i in $s.NameSpace('shell:AppsFolder').Items()) { Write-Output (\"APP:\" + $i.Name + \"|\" + $i.Path) }",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            let text = String::from_utf8_lossy(&out.stdout);
            let mut raw_apps: Vec<(String, String)> = Vec::new();
            for line in text.lines() {
                if let Some(net) = line.strip_prefix("NET:") {
                    let n = net.trim();
                    if !n.is_empty() {
                        if let Some(m) = META_CACHE.get() {
                            if let Ok(mut guard) = m.lock() {
                                guard.net_name = n.to_string();
                            }
                        }
                    }
                } else if let Some(app) = line.strip_prefix("APP:") {
                    if let Some((name, path)) = app.split_once('|') {
                        let nm = name.trim();
                        let pt = path.trim();
                        let low = nm.to_ascii_lowercase();
                        if !nm.is_empty()
                            && !pt.is_empty()
                            && !low.contains("uninstall")
                            && !low.contains("desinstalar")
                            && !low.contains("redistributable")
                            && !low.contains("manuals")
                            && !low.contains("documentation")
                            && !low.contains("readme")
                            && !pt.to_ascii_lowercase().ends_with(".html")
                            && !pt.to_ascii_lowercase().ends_with(".url")
                        {
                            raw_apps.push((nm.to_string(), pt.to_string()));
                        }
                    }
                }
            }

            if !raw_apps.is_empty() {
                // Prioritize iconic everyday apps first (just like Windows 11 Pinned order!)
                let priority = [
                    "outlook", "store", "configura", "settings", "paint", "calc",
                    "captura", "snipping", "explorador", "file explorer", "whatsapp",
                    "postman", "navicat", "gitkraken", "winscp", "chatgpt", "wand", "wemod",
                    "chrome", "edge", "code", "notepad", "bloco de notas", "terminal",
                    "powershell", "prompt", "gerenciador de tarefas", "task manager",
                ];
                raw_apps.sort_by(|a, b| {
                    let al = a.0.to_ascii_lowercase();
                    let bl = b.0.to_ascii_lowercase();
                    let pa = priority.iter().position(|k| al.contains(k)).unwrap_or(999);
                    let pb = priority.iter().position(|k| bl.contains(k)).unwrap_or(999);
                    pa.cmp(&pb).then_with(|| al.cmp(&bl))
                });
                raw_apps.dedup_by(|a, b| a.0.eq_ignore_ascii_case(&b.0));

                let mut enriched = Vec::new();
                for (nm, pt) in raw_apps.into_iter().take(72) {
                    let nl = nm.to_ascii_lowercase();
                    let (target, kind) = if nl == "explorador de arquivos" || nl == "file explorer" {
                        ("explorer_internal".to_string(), "builtin".to_string())
                    } else if nl == "configurações" || nl == "settings" {
                        ("settings_internal".to_string(), "builtin".to_string())
                    } else {
                        (pt.clone(), "appsfolder".to_string())
                    };
                    let ic = icons::extract_appsfolder_icon(&pt);
                    if !ic.is_empty() {
                        enriched.push((nm, target, kind, ic));
                    }
                }
                if !enriched.is_empty() {
                    if let Some(ac) = APPS_CACHE.get() {
                        if let Ok(mut guard) = ac.lock() {
                            *guard = enriched;
                        }
                    }
                }
            }
        }
    });
}

fn collect_lnk_files(dir: &Path, depth: usize, out: &mut Vec<(String, String)>) {
    if depth > 3 || out.len() >= 60 {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else { return };
    for ent in rd.flatten() {
        let p = ent.path();
        if p.is_dir() {
            collect_lnk_files(&p, depth + 1, out);
        } else if p.extension().and_then(|e| e.to_str()).map(|e| e.eq_ignore_ascii_case("lnk")).unwrap_or(false) {
            if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                let low = stem.to_ascii_lowercase();
                if !low.contains("uninstall")
                    && !low.contains("desinstalar")
                    && !low.contains("readme")
                    && !low.contains("help")
                    && !low.contains("manual")
                    && !low.contains("website")
                {
                    out.push((stem.to_string(), p.to_string_lossy().to_string()));
                }
            }
        }
    }
}

fn seed_fast_apps() -> Vec<(String, String, String, String)> {
    let is_pt = unsafe { (GetUserDefaultUILanguage() & 0x3FF) == 0x16 };
    let mut apps = Vec::new();

    // 1. Core Windows 11 apps (including UWP/MSIX via shell:AppsFolder when present!)
    let uwp_candidates: [(&str, &str, &str); 5] = [
        ("Microsoft Store", "Microsoft Store", "Microsoft.WindowsStore_8wekyb3d8bbwe!App"),
        ("Calculadora", "Calculator", "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"),
        ("Ferramenta de Captura", "Snipping Tool", "Microsoft.ScreenSketch_8wekyb3d8bbwe!App"),
        ("Paint", "Paint", "Microsoft.Paint_8wekyb3d8bbwe!App"),
        ("Bloco de Notas", "Notepad", "Microsoft.WindowsNotepad_8wekyb3d8bbwe!App"),
    ];
    // Settings & File Explorer first (native high-res UWP / Shell icons!)
    let mut ic_cfg = icons::extract_appsfolder_icon("windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel");
    if ic_cfg.is_empty() {
        ic_cfg = icons::extract_dll_icon(r"C:\Windows\System32\shell32.dll", 314);
    }
    apps.push((
        (if is_pt { "Configurações" } else { "Settings" }).to_string(),
        "settings_internal".to_string(),
        "builtin".to_string(),
        ic_cfg,
    ));
    for (pt_n, en_n, aumid) in uwp_candidates {
        let ic = icons::extract_appsfolder_icon(aumid);
        if !ic.is_empty() {
            apps.push(((if is_pt { pt_n } else { en_n }).to_string(), aumid.to_string(), "appsfolder".to_string(), ic));
        }
    }
    let mut ic_exp = icons::extract_appsfolder_icon("Microsoft.Windows.Explorer");
    if ic_exp.is_empty() {
        ic_exp = icons::extract_file_icon(r"C:\Windows\explorer.exe");
    }
    apps.push((
        (if is_pt { "Explorador de Arquivos" } else { "File Explorer" }).to_string(),
        "explorer_internal".to_string(),
        "builtin".to_string(),
        ic_exp,
    ));

    // 2. Real Start Menu & Desktop .lnk shortcuts installed on this machine!
    let mut lnks = Vec::new();
    if let Ok(appdata) = std::env::var("APPDATA") {
        collect_lnk_files(&PathBuf::from(appdata).join(r"Microsoft\Windows\Start Menu\Programs"), 0, &mut lnks);
    }
    collect_lnk_files(Path::new(r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs"), 0, &mut lnks);
    if let Ok(prof) = std::env::var("USERPROFILE") {
        collect_lnk_files(&PathBuf::from(prof).join("Desktop"), 0, &mut lnks);
    }
    let fav = ["chrome", "postman", "navicat", "gitkraken", "winscp", "chatgpt", "wand", "wemod", "code", "whatsapp", "outlook", "steam", "edge", "7-zip", "anydesk"];
    lnks.sort_by(|a, b| {
        let al = a.0.to_ascii_lowercase();
        let bl = b.0.to_ascii_lowercase();
        let pa = fav.iter().position(|k| al.contains(k)).unwrap_or(999);
        let pb = fav.iter().position(|k| bl.contains(k)).unwrap_or(999);
        pa.cmp(&pb).then_with(|| al.cmp(&bl))
    });
    for (nm, path) in lnks {
        if apps.iter().any(|x| x.0.eq_ignore_ascii_case(&nm)) {
            continue;
        }
        let ic = icons::extract_file_icon(&path);
        if !ic.is_empty() {
            apps.push((nm, path, "appsfolder".to_string(), ic));
        }
        if apps.len() >= 36 {
            break;
        }
    }

    // 3. System Win32 fallbacks (so minimal Pico11 VMs always have a rich grid too!)
    let builtins: [(&str, &str, &str, &str); 6] = [
        ("Paint", "Paint", "mspaint", r"C:\Windows\System32\mspaint.exe"),
        ("Bloco de Notas", "Notepad", "notepad", r"C:\Windows\System32\notepad.exe"),
        ("Prompt de Comando", "Command Prompt", "cmd", r"C:\Windows\System32\cmd.exe"),
        ("Windows PowerShell", "Windows PowerShell", "powershell", r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe"),
        ("Gerenciador de Tarefas", "Task Manager", "taskmgr", r"C:\Windows\System32\taskmgr.exe"),
        ("Painel de Controle", "Control Panel", "control", r"C:\Windows\System32\control.exe"),
    ];
    for (pt_n, en_n, cmd, exe) in builtins {
        let label = if is_pt { pt_n } else { en_n };
        if !apps.iter().any(|x| x.0.eq_ignore_ascii_case(label)) && Path::new(exe).exists() {
            let ic = icons::extract_file_icon(exe);
            apps.push((label.to_string(), cmd.to_string(), "builtin".to_string(), ic));
        }
    }
    apps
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

fn json_get_str(body: &str, key: &str) -> String {
    let needle = format!("\"{}\"", key);
    let Some(pos) = body.find(&needle) else { return String::new() };
    let rest = &body[pos + needle.len()..];
    let Some(colon) = rest.find(':') else { return String::new() };
    let rest = rest[colon + 1..].trim_start();
    if !rest.starts_with('"') { return String::new(); }
    let mut out = String::new();
    let mut chars = rest[1..].chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(n) = chars.next() {
                match n {
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    '\\' => out.push('\\'),
                    '"' => out.push('"'),
                    other => out.push(other),
                }
            }
        } else if c == '"' {
            break;
        } else {
            out.push(c);
        }
    }
    out
}

fn json_get_bool(body: &str, key: &str) -> bool {
    let needle = format!("\"{}\"", key);
    let Some(pos) = body.find(&needle) else { return false };
    let rest = &body[pos + needle.len()..];
    let Some(colon) = rest.find(':') else { return false };
    rest[colon + 1..].trim_start().starts_with("true")
}

fn get_drives_json() -> String {
    let is_pt = unsafe { (GetUserDefaultUILanguage() & 0x3FF) == 0x16 };
    let mask = unsafe { GetLogicalDrives() };
    let mut items = Vec::new();
    for i in 0..26u8 {
        if mask & (1 << i) != 0 {
            let letter = (b'A' + i) as char;
            let root = format!("{}:\\", letter);
            let wide: Vec<u16> = Path::new(&root).as_os_str().encode_wide().chain(Some(0)).collect();
            let mut free_b = 0u64;
            let mut tot_b = 0u64;
            let mut _tot_free = 0u64;
            let mut vol_buf = [0u16; 128];
            let mut fs_buf = [0u16; 64];
            let (vol_label, fs_name, drive_kind) = unsafe {
                GetDiskFreeSpaceExW(wide.as_ptr(), &mut free_b, &mut tot_b, &mut _tot_free);
                let dtype = GetDriveTypeW(wide.as_ptr());
                let kind_str = match dtype {
                    2 => if is_pt { "Unidade USB" } else { "Removable Disk" },
                    4 => if is_pt { "Unidade de Rede" } else { "Network Drive" },
                    5 => "CD/DVD",
                    _ => if is_pt { "Disco Local" } else { "Local Disk" },
                };
                let ok = GetVolumeInformationW(
                    wide.as_ptr(),
                    vol_buf.as_mut_ptr(),
                    vol_buf.len() as u32,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    fs_buf.as_mut_ptr(),
                    fs_buf.len() as u32,
                );
                if ok != 0 {
                    (
                        wide_ptr_to_string(vol_buf.as_ptr()).trim().to_string(),
                        wide_ptr_to_string(fs_buf.as_ptr()).trim().to_string(),
                        kind_str,
                    )
                } else {
                    (String::new(), "NTFS".to_string(), kind_str)
                }
            };
            if tot_b == 0 {
                continue;
            }
            let display_vol = if !vol_label.is_empty() {
                format!("{} ({}:)", vol_label, letter)
            } else if is_pt {
                format!("Disco Local ({}:)", letter)
            } else {
                format!("Local Disk ({}:)", letter)
            };
            let ic = if icons::has_uwp_shell() {
                icons::extract_file_icon_sized(&root, 128)
            } else {
                icons::extract_dll_icon_sized(r"C:\Windows\System32\imageres.dll", if letter == 'C' { 31 } else { 30 }, 64)
            };
            let used_ratio = if tot_b > 0 {
                (tot_b.saturating_sub(free_b) as f64) / (tot_b as f64)
            } else {
                0.0
            };
            items.push(format!(
                "{{\"path\":\"{}\",\"label\":\"{}\",\"fsType\":\"{}\",\"driveType\":\"{}\",\"freeGB\":{:.2},\"totalGB\":{:.2},\"usedRatio\":{:.4},\"icon\":\"{}\"}}",
                json_escape(&root),
                json_escape(&display_vol),
                json_escape(if fs_name.is_empty() { "NTFS" } else { &fs_name }),
                json_escape(drive_kind),
                free_b as f64 / (1024.0 * 1024.0 * 1024.0),
                tot_b as f64 / (1024.0 * 1024.0 * 1024.0),
                used_ratio,
                json_escape(&ic)
            ));
        }
    }
    format!("[{}]", items.join(","))
}

fn handle_sysinfo() -> String {
    ensure_background_discovery();
    let mut ms = MemoryStatusEx {
        dw_length: std::mem::size_of::<MemoryStatusEx>() as u32,
        dw_memory_load: 0,
        ull_total_phys: 0,
        ull_avail_phys: 0,
        ull_total_page_file: 0,
        ull_avail_page_file: 0,
        ull_total_virtual: 0,
        ull_avail_virtual: 0,
        ull_avail_extended_virtual: 0,
    };
    let mut pmc = ProcessMemoryCounters {
        cb: std::mem::size_of::<ProcessMemoryCounters>() as u32,
        page_fault_count: 0,
        peak_working_set_size: 0,
        working_set_size: 0,
        quota_peak_paged_pool_usage: 0,
        quota_paged_pool_usage: 0,
        quota_peak_non_paged_pool_usage: 0,
        quota_non_paged_pool_usage: 0,
        pagefile_usage: 0,
        peak_pagefile_usage: 0,
    };
    unsafe {
        GlobalMemoryStatusEx(&mut ms);
        K32GetProcessMemoryInfo(GetCurrentProcess(), &mut pmc, pmc.cb);
    }
    let total_mb = ms.ull_total_phys / (1024 * 1024);
    let used_mb = ms.ull_total_phys.saturating_sub(ms.ull_avail_phys) / (1024 * 1024);
    let self_ws_mb = pmc.working_set_size as f64 / (1024.0 * 1024.0);
    let self_priv_mb = pmc.pagefile_usage as f64 / (1024.0 * 1024.0);
    let user = std::env::var("USERNAME").unwrap_or_else(|_| "Administrador".to_string());
    let host = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "PICO11-PC".to_string());
    let profile = std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\Users\\Administrador".to_string());
    let has_edge = Path::new(r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe").exists();
    let chrome_exe = r"C:\Program Files\Google\Chrome\Application\chrome.exe";
    let has_chrome = Path::new(chrome_exe).exists();
    let has_defender = Path::new(r"C:\Program Files\Windows Defender\MpCmdRun.exe").exists();
    let (sw, sh) = screen_size();
    let drives = get_drives_json();
    let lang = unsafe {
        let lid = GetUserDefaultUILanguage();
        if (lid & 0x3FF) == 0x16 { "pt" } else { "en" }
    };

    let (display_name, email, avatar_uri, product_name, net_name) = if let Some(m) = META_CACHE.get() {
        if let Ok(g) = m.lock() {
            (
                g.display_name.clone(),
                g.email.clone(),
                g.avatar_uri.clone(),
                g.product_name.clone(),
                g.net_name.clone(),
            )
        } else {
            (user.clone(), String::new(), String::new(), "System Product Name".to_string(), "Ethernet".to_string())
        }
    } else {
        (user.clone(), String::new(), String::new(), "System Product Name".to_string(), "Ethernet".to_string())
    };

    let uwp = icons::has_uwp_shell();
    let ic_win_logo = icons::load_official_windows_logo_uri();
    let mut ic_explorer = if uwp { icons::extract_appsfolder_icon("Microsoft.Windows.Explorer") } else { String::new() };
    if ic_explorer.is_empty() {
        ic_explorer = icons::extract_dll_icon(r"C:\Windows\System32\imageres.dll", 3);
    }
    let ic_folder = if uwp {
        icons::extract_file_icon(r"C:\Windows")
    } else {
        icons::extract_dll_icon(r"C:\Windows\System32\imageres.dll", 3)
    };
    let mut ic_desktop = if uwp { icons::extract_shell_image("shell:Desktop", 64) } else { String::new() };
    if ic_desktop.is_empty() { ic_desktop = icons::extract_dll_icon(r"C:\Windows\System32\imageres.dll", 105); }
    let mut ic_downloads = if uwp { icons::extract_shell_image("shell:Downloads", 64) } else { String::new() };
    if ic_downloads.is_empty() { ic_downloads = icons::extract_dll_icon(r"C:\Windows\System32\imageres.dll", 175); }
    let mut ic_documents = if uwp { icons::extract_shell_image("shell:Personal", 64) } else { String::new() };
    if ic_documents.is_empty() { ic_documents = icons::extract_dll_icon(r"C:\Windows\System32\imageres.dll", 107); }
    let mut ic_pictures = if uwp { icons::extract_shell_image("shell:My Pictures", 64) } else { String::new() };
    if ic_pictures.is_empty() { ic_pictures = icons::extract_dll_icon(r"C:\Windows\System32\imageres.dll", 108); }
    let mut ic_music = if uwp { icons::extract_shell_image("shell:My Music", 64) } else { String::new() };
    if ic_music.is_empty() { ic_music = icons::extract_dll_icon(r"C:\Windows\System32\imageres.dll", 103); }
    let mut ic_videos = if uwp { icons::extract_shell_image("shell:My Video", 64) } else { String::new() };
    if ic_videos.is_empty() { ic_videos = icons::extract_dll_icon(r"C:\Windows\System32\imageres.dll", 178); }
    let mut ic_thispc = if uwp { icons::extract_shell_image("shell:MyComputerFolder", 128) } else { String::new() };
    if ic_thispc.is_empty() {
        ic_thispc = icons::extract_dll_icon_sized(r"C:\Windows\System32\imageres.dll", 104, 64);
    }
    let ic_home = if uwp { icons::extract_shell_image("shell:::{F874310E-B6B7-47DC-BC84-B9E6B38F5903}", 64) } else { String::new() };
    let ic_gallery = if uwp { icons::extract_shell_image("shell:::{E88865EA-0E1C-4E20-9AA6-EDCD0212C87C}", 64) } else { String::new() };
    let mut ic_recycle = if uwp { icons::extract_shell_image("shell:RecycleBinFolder", 64) } else { String::new() };
    if ic_recycle.is_empty() {
        ic_recycle = icons::extract_dll_icon(r"C:\Windows\System32\imageres.dll", 49);
    }
    let mut ic_settings = if uwp { icons::extract_appsfolder_icon("windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel") } else { String::new() };
    if ic_settings.is_empty() {
        ic_settings = icons::extract_dll_icon(r"C:\Windows\System32\shell32.dll", 314);
    }
    let mut ic_terminal = if uwp { icons::extract_appsfolder_icon("Microsoft.WindowsTerminal_8wekyb3d8bbwe!App") } else { String::new() };
    if ic_terminal.is_empty() {
        ic_terminal = icons::extract_file_icon(r"C:\Windows\System32\cmd.exe");
    }
    let ic_taskmgr = icons::extract_file_icon(r"C:\Windows\System32\taskmgr.exe");
    let ic_browser = if has_chrome {
        icons::extract_file_icon(chrome_exe)
    } else if has_edge {
        icons::extract_file_icon(r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe")
    } else {
        String::new()
    };

    format!(
        "{{\"user\":\"{}\",\"displayName\":\"{}\",\"email\":\"{}\",\"avatar\":\"{}\",\"productName\":\"{}\",\"netName\":\"{}\",\"host\":\"{}\",\"profile\":\"{}\",\"lang\":\"{}\",\"usedRamMB\":{},\"totalRamMB\":{},\"ramPct\":{},\"selfWsMB\":{:.2},\"selfPrivMB\":{:.2},\"hasEdge\":{},\"hasChrome\":{},\"hasDefender\":{},\"screenW\":{},\"screenH\":{},\"drives\":{},\"icons\":{{\"winLogo\":\"{}\",\"explorer\":\"{}\",\"folder\":\"{}\",\"desktop\":\"{}\",\"downloads\":\"{}\",\"documents\":\"{}\",\"pictures\":\"{}\",\"music\":\"{}\",\"videos\":\"{}\",\"thispc\":\"{}\",\"home\":\"{}\",\"gallery\":\"{}\",\"recycle\":\"{}\",\"settings\":\"{}\",\"terminal\":\"{}\",\"taskmgr\":\"{}\",\"browser\":\"{}\"}}}}",
        json_escape(&user),
        json_escape(&display_name),
        json_escape(&email),
        json_escape(&avatar_uri),
        json_escape(&product_name),
        json_escape(&net_name),
        json_escape(&host),
        json_escape(&profile),
        lang,
        used_mb,
        total_mb,
        ms.dw_memory_load,
        self_ws_mb,
        self_priv_mb,
        has_edge,
        has_chrome,
        has_defender,
        sw,
        sh,
        drives,
        json_escape(&ic_win_logo),
        json_escape(&ic_explorer),
        json_escape(&ic_folder),
        json_escape(&ic_desktop),
        json_escape(&ic_downloads),
        json_escape(&ic_documents),
        json_escape(&ic_pictures),
        json_escape(&ic_music),
        json_escape(&ic_videos),
        json_escape(&ic_thispc),
        json_escape(&ic_home),
        json_escape(&ic_gallery),
        json_escape(&ic_recycle),
        json_escape(&ic_settings),
        json_escape(&ic_terminal),
        json_escape(&ic_taskmgr),
        json_escape(&ic_browser)
    )
}

fn friendly_type(name: &str, is_dir: bool) -> String {
    if is_dir {
        return "Pasta de arquivos".to_string();
    }
    let ext = Path::new(name).extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "exe" => "Aplicativo".to_string(),
        "dll" => "Biblioteca DLL".to_string(),
        "txt" | "log" => "Documento de Texto".to_string(),
        "cmd" | "bat" => "Script de Comando".to_string(),
        "ps1" => "Script PowerShell".to_string(),
        "zip" => "Pasta Compactada (ZIP)".to_string(),
        "png" | "jpg" | "jpeg" | "bmp" | "webp" => "Imagem".to_string(),
        "pdf" => "Documento PDF".to_string(),
        "iso" => "Imagem de Disco (ISO)".to_string(),
        "json" | "xml" | "ini" => "Arquivo de Configuracao".to_string(),
        "" => "Arquivo".to_string(),
        other => format!("Arquivo {}", other.to_ascii_uppercase()),
    }
}

fn handle_sys_stats() -> String {
    let mut ms = MemoryStatusEx {
        dw_length: std::mem::size_of::<MemoryStatusEx>() as u32,
        dw_memory_load: 0,
        ull_total_phys: 0,
        ull_avail_phys: 0,
        ull_total_page_file: 0,
        ull_avail_page_file: 0,
        ull_total_virtual: 0,
        ull_avail_virtual: 0,
        ull_avail_extended_virtual: 0,
    };
    let mut pmc = ProcessMemoryCounters {
        cb: std::mem::size_of::<ProcessMemoryCounters>() as u32,
        page_fault_count: 0,
        peak_working_set_size: 0,
        working_set_size: 0,
        quota_peak_paged_pool_usage: 0,
        quota_paged_pool_usage: 0,
        quota_peak_non_paged_pool_usage: 0,
        quota_non_paged_pool_usage: 0,
        pagefile_usage: 0,
        peak_pagefile_usage: 0,
    };
    unsafe {
        GlobalMemoryStatusEx(&mut ms);
        K32GetProcessMemoryInfo(GetCurrentProcess(), &mut pmc, pmc.cb);
    }
    let total_mb = ms.ull_total_phys / (1024 * 1024);
    let used_mb = ms.ull_total_phys.saturating_sub(ms.ull_avail_phys) / (1024 * 1024);
    let self_ws_mb = pmc.working_set_size as f64 / (1024.0 * 1024.0);
    let self_priv_mb = pmc.pagefile_usage as f64 / (1024.0 * 1024.0);
    format!(
        "{{\"usedRamMB\":{},\"totalRamMB\":{},\"ramPct\":{},\"selfWsMB\":{:.2},\"selfPrivMB\":{:.2}}}",
        used_mb, total_mb, ms.dw_memory_load, self_ws_mb, self_priv_mb
    )
}

fn handle_fs_list(body: &str) -> String {
    let dir = json_get_str(body, "path");
    let show_hidden = json_get_bool(body, "showHidden");
    let Ok(rd) = fs::read_dir(&dir) else {
        return "{\"entries\":[],\"iconMap\":{},\"error\":\"Sem acesso a pasta\"}".to_string();
    };
    let mut icon_map: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    let mut rows = Vec::new();
    let mut custom_icons = 0usize;
    for ent in rd.flatten() {
        let name = ent.file_name().to_string_lossy().to_string();
        let hidden = name.starts_with('.') || name.eq_ignore_ascii_case("desktop.ini");
        if hidden && !show_hidden {
            continue;
        }
        let full = ent.path().to_string_lossy().to_string();
        let meta = ent.metadata().ok();
        let is_dir = meta.as_ref().map(|m| m.is_dir()).unwrap_or(false);
        let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
        let mtime = meta
            .as_ref()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let kind = friendly_type(&name, is_dir);
        let icon_key = if is_dir {
            String::new()
        } else {
            let ext_low = Path::new(&name)
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if (ext_low == "exe" || ext_low == "lnk" || ext_low == "ico") && custom_icons < 48 {
                let k = format!("f:{}", name.to_ascii_lowercase());
                if !icon_map.contains_key(&k) {
                    let ic = icons::extract_file_icon_sized(&full, 32);
                    if !ic.is_empty() {
                        icon_map.insert(k.clone(), ic);
                        custom_icons += 1;
                    }
                }
                k
            } else {
                let k = format!(".{}", ext_low);
                if !icon_map.contains_key(&k) {
                    let ic = icons::extract_ext_icon(&name);
                    if !ic.is_empty() {
                        icon_map.insert(k.clone(), ic);
                    }
                }
                k
            }
        };
        rows.push(format!(
            "{{\"name\":\"{}\",\"full\":\"{}\",\"isDir\":{},\"size\":{},\"mtime\":{},\"type\":\"{}\",\"iconKey\":\"{}\"}}",
            json_escape(&name),
            json_escape(&full),
            is_dir,
            size,
            mtime,
            json_escape(&kind),
            json_escape(&icon_key)
        ));
        if rows.len() >= 350 {
            break;
        }
    }
    let icon_entries: Vec<String> = icon_map
        .into_iter()
        .map(|(k, v)| format!("\"{}\":\"{}\"", json_escape(&k), json_escape(&v)))
        .collect();
    format!(
        "{{\"entries\":[{}],\"iconMap\":{{{}}}}}",
        rows.join(","),
        icon_entries.join(",")
    )
}

/// Copies `src` to `dst` and returns the number of folder links it skipped.
///
/// Does not enter folder symlinks or junctions. A link that points to one of its
/// parent folders would make the copy recurse until the disk is full or the stack
/// overflows. File symlinks are copied as the content of their target.
fn copy_recursive(src: &Path, dst: &Path) -> std::io::Result<usize> {
    let ft = fs::symlink_metadata(src)?.file_type();
    if ft.is_symlink_dir() {
        return Ok(1);
    }
    if ft.is_dir() {
        fs::create_dir_all(dst)?;
        let mut skipped = 0usize;
        for entry in fs::read_dir(src)? {
            let entry = entry?;
            skipped += copy_recursive(&entry.path(), &dst.join(entry.file_name()))?;
        }
        Ok(skipped)
    } else {
        fs::copy(src, dst)?;
        Ok(0)
    }
}

/// Moves `src` to `dst`. If a rename is not possible (for example across drives),
/// copies and then deletes the source. Keeps the source if the copy skipped a
/// folder link, because deleting the source would also delete that link.
fn move_path(src: &Path, dst: &Path) -> std::io::Result<()> {
    if fs::rename(src, dst).is_ok() {
        return Ok(());
    }
    move_by_copy(src, dst)
}

/// Removes what a failed copy had already written. `dst` always comes from
/// `unique_dest`, so it is a name nothing else owns.
fn remove_partial(dst: &Path) {
    let _ = if dst.is_dir() {
        fs::remove_dir_all(dst)
    } else {
        fs::remove_file(dst)
    };
}

/// The move a rename cannot do, across drives: copy, then delete the source.
/// Keeps the source if the copy skipped a folder link, because deleting it
/// would take the link with it, and clears the half-written destination so a
/// failed move leaves nothing behind on either side.
fn move_by_copy(src: &Path, dst: &Path) -> std::io::Result<()> {
    let skipped = match copy_recursive(src, dst) {
        Ok(n) => n,
        Err(e) => {
            remove_partial(dst);
            return Err(e);
        }
    };
    if skipped > 0 {
        remove_partial(dst);
        return Err(std::io::Error::new(
            std::io::ErrorKind::Other,
            format!("{} link(s) de pasta nao copiado(s); origem mantida em {}", skipped, src.display()),
        ));
    }
    if src.is_dir() { fs::remove_dir_all(src) } else { fs::remove_file(src) }
}

/// True for a folder symlink or junction, which a copy must not enter.
fn is_folder_link(p: &Path) -> bool {
    fs::symlink_metadata(p)
        .map(|m| m.file_type().is_symlink_dir())
        .unwrap_or(false)
}

/// True if `dst` is `src` or a folder inside `src`. Windows paths do not depend on case.
fn is_same_or_inside(dst: &Path, src: &Path) -> bool {
    let s = src.to_string_lossy().trim_end_matches(['\\', '/']).to_lowercase();
    let d = dst.to_string_lossy().to_lowercase();
    d == s || d.starts_with(&format!("{}\\", s)) || d.starts_with(&format!("{}/", s))
}

fn unique_dest(dir: &Path, name: &str) -> PathBuf {
    let cand = dir.join(name);
    if !cand.exists() {
        return cand;
    }
    let stem = Path::new(name).file_stem().and_then(|s| s.to_str()).unwrap_or(name);
    let ext = Path::new(name).extension().and_then(|s| s.to_str()).map(|e| format!(".{}", e)).unwrap_or_default();
    for i in 1..999 {
        let p = dir.join(format!("{} - Copia ({}){}", stem, i, ext));
        if !p.exists() {
            return p;
        }
    }
    cand
}

fn json_get_str_array(body: &str, key: &str) -> Vec<String> {
    let needle = format!("\"{}\"", key);
    let Some(pos) = body.find(&needle) else { return Vec::new() };
    let rest = &body[pos + needle.len()..];
    let Some(open) = rest.find('[') else { return Vec::new() };
    let mut out = Vec::new();
    let mut chars = rest[open + 1..].chars();
    let mut in_str = false;
    let mut cur = String::new();
    while let Some(c) = chars.next() {
        if !in_str {
            if c == '"' {
                in_str = true;
                cur.clear();
            } else if c == ']' {
                break;
            }
        } else if c == '\\' {
            if let Some(n) = chars.next() {
                match n {
                    'n' => cur.push('\n'),
                    'r' => cur.push('\r'),
                    't' => cur.push('\t'),
                    '\\' => cur.push('\\'),
                    '"' => cur.push('"'),
                    other => cur.push(other),
                }
            }
        } else if c == '"' {
            in_str = false;
            out.push(cur.clone());
        } else {
            cur.push(c);
        }
    }
    out
}

const FO_DELETE: u32 = 0x0003;
const FOF_SILENT: u16 = 0x0004;
const FOF_NOCONFIRMATION: u16 = 0x0010;
const FOF_ALLOWUNDO: u16 = 0x0040;
const FOF_NOERRORUI: u16 = 0x0400;

/// Flags for a delete. A permanent delete leaves out FOF_NOCONFIRMATION on
/// purpose, so Windows asks first the way Explorer does for Shift+Delete, and
/// FOF_ALLOWUNDO, so the items do not go to the Recycle Bin.
fn delete_flags(permanent: bool) -> u16 {
    if permanent {
        FOF_SILENT | FOF_NOERRORUI
    } else {
        FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI
    }
}

/// Turns the SHFileOperationW outcome into a message. `aborted` wins over the
/// return code: the user cancelling is not a failure to report as one.
fn delete_result(rc: i32, aborted: bool, permanent: bool) -> Result<(), String> {
    if aborted {
        Err("Exclusao cancelada".to_string())
    } else if rc == 0 {
        Ok(())
    } else if permanent {
        Err(format!("Falha ao excluir permanentemente (erro {})", rc))
    } else {
        Err(format!("Falha ao enviar para Lixeira (erro {})", rc))
    }
}

/// Deletes `paths` through the Windows shell. With `permanent` false the items go
/// to the Recycle Bin without a prompt. With `permanent` true Windows shows its
/// own "permanently delete" confirmation first, as Explorer does for Shift+Delete.
fn shell_delete(paths: &[String], permanent: bool) -> Result<(), String> {
    let mut wide_list: Vec<u16> = Vec::new();
    for p in paths {
        wide_list.extend(std::ffi::OsStr::new(p).encode_wide());
        wide_list.push(0);
    }
    wide_list.push(0); // double null-terminated

    let mut op = ShFileOpStructW {
        hwnd: shell_hwnd(),
        w_func: FO_DELETE,
        p_from: wide_list.as_ptr(),
        p_to: std::ptr::null(),
        f_flags: delete_flags(permanent),
        f_any_operations_aborted: 0,
        h_name_mappings: 0,
        lpsz_progress_title: std::ptr::null(),
    };
    let rc = unsafe { SHFileOperationW(&mut op) };
    delete_result(rc, op.f_any_operations_aborted != 0, permanent)
}

fn set_clipboard_text(text: &str) {
    const CF_UNICODETEXT: u32 = 13;
    const GMEM_MOVEABLE: u32 = 0x0002;
    let wide = icons::to_wide(text);
    let nbytes = wide.len() * 2;
    unsafe {
        if OpenClipboard(0) != 0 {
            EmptyClipboard();
            let hmem = GlobalAlloc(GMEM_MOVEABLE, nbytes);
            if hmem != 0 {
                let dst = GlobalLock(hmem);
                if !dst.is_null() {
                    std::ptr::copy_nonoverlapping(wide.as_ptr() as *const u8, dst, nbytes);
                    GlobalUnlock(hmem);
                    SetClipboardData(CF_UNICODETEXT, hmem);
                }
            }
            CloseClipboard();
        }
    }
}

fn handle_fs_action(action: &str, body: &str) -> String {
    let res: Result<String, String> = match action {
        "copy_many" | "move_many" => {
            let paths = json_get_str_array(body, "paths");
            let dst_dir = PathBuf::from(json_get_str(body, "dstDir"));
            if paths.is_empty() || !dst_dir.is_dir() {
                Err("Destino ou itens invalidos".to_string())
            } else {
                let mut count = 0usize;
                let mut skipped_links = 0usize;
                let mut last_err = String::new();
                for p in paths {
                    let src = PathBuf::from(&p);
                    if is_same_or_inside(&dst_dir, &src) {
                        continue;
                    }
                    let base = src.file_name().and_then(|s| s.to_str()).unwrap_or("item");
                    let dst = unique_dest(&dst_dir, base);
                    let r = if action == "move_many" {
                        // A rename moves the link itself, which is what a move
                        // of a folder link should do.
                        move_path(&src, &dst).map(|_| 1usize)
                    } else if is_folder_link(&src) {
                        // Nothing is copied for a folder link, so it is not an item.
                        skipped_links += 1;
                        Ok(0usize)
                    } else {
                        copy_recursive(&src, &dst).map(|n| {
                            skipped_links += n;
                            1usize
                        })
                    };
                    match r {
                        Ok(n) => count += n,
                        Err(e) => last_err = e.to_string(),
                    }
                }
                if count > 0 {
                    let links_note = if skipped_links > 0 {
                        format!(" ({} link(s) de pasta ignorado(s))", skipped_links)
                    } else {
                        String::new()
                    };
                    Ok(format!(
                        "{}: {} {}{}",
                        if action == "move_many" { "Movido" } else { "Copiado" },
                        count,
                        if count == 1 { "item" } else { "itens" },
                        links_note
                    ))
                } else if skipped_links > 0 && last_err.is_empty() {
                    Err(format!("Nada copiado: {} link(s) de pasta ignorado(s)", skipped_links))
                } else {
                    Err(if last_err.is_empty() { "Nenhum item alterado".to_string() } else { last_err })
                }
            }
        }
        "delete_many" => {
            let paths = json_get_str_array(body, "paths");
            let permanent = json_get_bool(body, "permanent");
            if paths.is_empty() {
                Err("Nenhum item selecionado".to_string())
            } else {
                let n = paths.len();
                let label = if permanent { "Excluido permanentemente" } else { "Enviado para Lixeira" };
                shell_delete(&paths, permanent)
                    .map(|_| format!("{}: {} {}", label, n, if n == 1 { "item" } else { "itens" }))
            }
        }
        "copy_text" => {
            let text = json_get_str(body, "text");
            set_clipboard_text(&text);
            Ok("Caminho copiado".to_string())
        }
        "mkdir" => {
            let dir = PathBuf::from(json_get_str(body, "dir"));
            let name = json_get_str(body, "name");
            let target = unique_dest(&dir, if name.is_empty() { "Nova pasta" } else { &name });
            fs::create_dir_all(&target)
                .map(|_| format!("Pasta criada: {}", target.file_name().unwrap_or_default().to_string_lossy()))
                .map_err(|e| e.to_string())
        }
        "newfile" => {
            let dir = PathBuf::from(json_get_str(body, "dir"));
            let name = json_get_str(body, "name");
            let content = json_get_str(body, "content");
            let target = unique_dest(&dir, if name.is_empty() { "Novo Documento.txt" } else { &name });
            fs::write(&target, content.as_bytes())
                .map(|_| format!("Arquivo criado: {}", target.file_name().unwrap_or_default().to_string_lossy()))
                .map_err(|e| e.to_string())
        }
        "rename" => {
            let from = PathBuf::from(json_get_str(body, "from"));
            let new_name = json_get_str(body, "newName");
            if let Some(parent) = from.parent() {
                let to = parent.join(&new_name);
                fs::rename(&from, &to).map(|_| format!("Renomeado para {}", new_name)).map_err(|e| e.to_string())
            } else {
                Err("Caminho invalido".to_string())
            }
        }
        "copy" | "move" => {
            let src = PathBuf::from(json_get_str(body, "src"));
            let dst_dir = PathBuf::from(json_get_str(body, "dstDir"));
            let base = src.file_name().and_then(|s| s.to_str()).unwrap_or("item");
            let dst = unique_dest(&dst_dir, base);
            if is_same_or_inside(&dst_dir, &src) {
                Err("Destino esta dentro da origem".to_string())
            } else if action == "move" {
                move_path(&src, &dst)
                    .map(|_| format!("Movido: {}", base))
                    .map_err(|e| e.to_string())
            } else {
                if is_folder_link(&src) {
                    Err(format!("{} e um link de pasta; nada copiado", base))
                } else {
                    copy_recursive(&src, &dst)
                        .map(|_| format!("Copiado: {}", base))
                        .map_err(|e| e.to_string())
                }
            }
        }
        "delete" => {
            let target = PathBuf::from(json_get_str(body, "path"));
            let r = if target.is_dir() { fs::remove_dir_all(&target) } else { fs::remove_file(&target) };
            r.map(|_| "Excluido com sucesso".to_string()).map_err(|e| e.to_string())
        }
        _ => Err("Acao desconhecida".to_string()),
    };
    match res {
        Ok(msg) => format!("{{\"ok\":true,\"msg\":\"{}\"}}", json_escape(&msg)),
        Err(err) => format!("{{\"ok\":false,\"error\":\"{}\"}}", json_escape(&err)),
    }
}

fn spawn_detached(exe: &str, args: &[&str], hidden: bool) {
    let mut cmd = Command::new(exe);
    cmd.args(args);
    if hidden {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let _ = cmd.spawn();
}

/// Builds a console process that starts in `dir`. The folder is handed to
/// CreateProcess as the working directory and never put into a command string:
/// a folder name can contain ' ; & or %, which cmd.exe and PowerShell read as
/// syntax. An empty or missing folder leaves the default working directory.
fn console_command(exe: &str, args: &[&str], dir: &str) -> Command {
    let mut cmd = Command::new(exe);
    cmd.args(args);
    if !dir.is_empty() && Path::new(dir).is_dir() {
        cmd.current_dir(dir);
    }
    cmd
}

fn spawn_in_dir(exe: &str, args: &[&str], dir: &str) {
    let _ = console_command(exe, args, dir).spawn();
}

fn shell_execute_open(uri: &str) {
    let op = icons::to_wide("open");
    let file = icons::to_wide(uri);
    unsafe {
        ShellExecuteW(0, op.as_ptr(), file.as_ptr(), std::ptr::null(), std::ptr::null(), 1);
    }
}

fn shell_execute_properties(path: &str) {
    const SEE_MASK_INVOKEIDLIST: u32 = 0x0000_000C;
    let verb = icons::to_wide("properties");
    let file = icons::to_wide(path);
    let mut sei = ShellExecuteInfoW {
        cb_size: std::mem::size_of::<ShellExecuteInfoW>() as u32,
        f_mask: SEE_MASK_INVOKEIDLIST,
        hwnd: shell_hwnd(),
        lp_verb: verb.as_ptr(),
        lp_file: file.as_ptr(),
        lp_parameters: std::ptr::null(),
        lp_directory: std::ptr::null(),
        n_show: 1,
        h_inst_app: 0,
        lp_id_list: 0,
        lp_class: std::ptr::null(),
        hkey_class: 0,
        dw_hot_key: 0,
        h_icon: 0,
        h_process: 0,
    };
    unsafe {
        ShellExecuteExW(&mut sei);
    }
}

/// Invokes the Registry context-menu verb `verb` on `path`, the way Explorer does.
/// SEE_MASK_INVOKEIDLIST routes through the item's own context menu, so verbs
/// under SystemFileAssociations, `*\shell` and DelegateExecute all resolve.
/// On failure returns the Win32 error, so the caller can tell a verb Windows
/// could not resolve from one the user cancelled at the UAC prompt.
pub(crate) fn shell_execute_verb(verb: &str, path: &str) -> Result<(), u32> {
    const SEE_MASK_INVOKEIDLIST: u32 = 0x0000_000C;
    const SEE_MASK_FLAG_NO_UI: u32 = 0x0000_0400;
    let verb_w = icons::to_wide(verb);
    let file_w = icons::to_wide(path);
    let mut sei = ShellExecuteInfoW {
        cb_size: std::mem::size_of::<ShellExecuteInfoW>() as u32,
        // NO_UI: a failure must stay silent, the caller still has the template.
        f_mask: SEE_MASK_INVOKEIDLIST | SEE_MASK_FLAG_NO_UI,
        hwnd: shell_hwnd(),
        lp_verb: verb_w.as_ptr(),
        lp_file: file_w.as_ptr(),
        lp_parameters: std::ptr::null(),
        lp_directory: std::ptr::null(),
        n_show: 1,
        h_inst_app: 0,
        lp_id_list: 0,
        lp_class: std::ptr::null(),
        hkey_class: 0,
        dw_hot_key: 0,
        h_icon: 0,
        h_process: 0,
    };
    unsafe {
        if ShellExecuteExW(&mut sei) != 0 {
            Ok(())
        } else {
            Err(GetLastError())
        }
    }
}

fn handle_launch(body: &str) -> String {
    let app = json_get_str(body, "app");
    let target = json_get_str(body, "target");
    match app.as_str() {
        "open" => shell_execute_open(&target),
        "properties" => shell_execute_properties(&target),
        "recycle" => shell_execute_open("shell:RecycleBinFolder"),
        "appsfolder" => {
            if target.len() > 2 && target.as_bytes()[1] == b':' {
                shell_execute_open(&target);
            } else {
                shell_execute_open(&format!("shell:AppsFolder\\{}", target));
            }
        }
        "chrome" => spawn_detached(r"C:\Program Files\Google\Chrome\Application\chrome.exe", &[], false),
        "edge" => spawn_detached(r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe", &["--no-first-run"], false),
        // Start the console in the folder as its working directory. Do not put the
        // folder path into a command string: a folder name can contain ' ; & or %,
        // which cmd.exe and PowerShell then parse as syntax.
        "cmd" => spawn_in_dir("cmd.exe", &[], &target),
        "powershell" => spawn_in_dir("powershell.exe", &["-NoExit"], &target),
        "taskmgr" => spawn_detached("taskmgr.exe", &[], false),
        "notepad" => spawn_detached("notepad.exe", &[], false),
        "mspaint" => spawn_detached("mspaint.exe", &[], false),
        "regedit" => spawn_detached("regedit.exe", &[], false),
        "control" => spawn_detached("control.exe", &[], false),
        "msconfig" => spawn_detached("msconfig.exe", &[], false),
        "sysdm" => spawn_detached("cmd.exe", &["/c", "start", "", "sysdm.cpl"], true),
        "sndvol" => spawn_detached("sndvol.exe", &[], false),
        "ncpa" => spawn_detached("cmd.exe", &["/c", "start", "", "ncpa.cpl"], true),
        "timedate" => spawn_detached("cmd.exe", &["/c", "start", "", "timedate.cpl"], true),
        "intl" => spawn_detached("cmd.exe", &["/c", "start", "", "intl.cpl"], true),
        "powercfg" => spawn_detached("cmd.exe", &["/c", "start", "", "powercfg.cpl"], true),
        "ramtrim" => spawn_detached(r"C:\Windows\RamTrim.exe", &["--once"], true),
        "lock" => unsafe {
            LockWorkStation();
        },
        "defender-quick" => spawn_detached("cmd.exe", &["/K", r#""C:\Program Files\Windows Defender\MpCmdRun.exe" -Scan -ScanType 1"#], false),
        "defender-full" => spawn_detached("cmd.exe", &["/K", r#""C:\Program Files\Windows Defender\MpCmdRun.exe" -Scan -ScanType 2"#], false),
        "defender-update" => spawn_detached("cmd.exe", &["/K", r#""C:\Program Files\Windows Defender\MpCmdRun.exe" -SignatureUpdate"#], false),
        "defender-file" => {
            let line = format!(r#""C:\Program Files\Windows Defender\MpCmdRun.exe" -Scan -ScanType 3 -File "{}""#, target);
            spawn_detached("cmd.exe", &["/K", &line], false);
        }
        "restart" => spawn_detached("shutdown.exe", &["/r", "/t", "0"], true),
        "shutdown" => spawn_detached("shutdown.exe", &["/s", "/t", "0"], true),
        _ => {}
    }
    "{\"ok\":true}".to_string()
}

fn classify_app(name: &str) -> (&'static str, bool) {
    let l = name.to_ascii_lowercase();
    let is_sys = l.contains("configura")
        || l == "settings"
        || l.contains("explorador")
        || l.contains("file explorer")
        || l.contains("backup")
        || l.contains("seguran")
        || l.contains("gerenciador")
        || l.contains("task manager")
        || l.contains("painel de controle")
        || l.contains("control panel");
    let cat = if l.contains("code")
        || l.contains("studio")
        || l.contains("git")
        || l.contains("postman")
        || l.contains("navicat")
        || l.contains("docker")
        || l.contains("terminal")
        || l.contains("powershell")
        || l.contains("prompt")
        || l.contains("python")
        || l.contains("node")
        || l.contains("chatgpt")
        || l.contains("notepad++")
        || l.contains("antigravity")
        || l.contains("opencode")
        || l.contains("putty")
        || l.contains("wsl")
    {
        "dev"
    } else if l.contains("paint")
        || l.contains("câmera")
        || l.contains("camera")
        || l.contains("clipchamp")
        || l.contains("fotos")
        || l.contains("photos")
        || l.contains("gimp")
        || l.contains("blender")
        || l.contains("obs")
    {
        "creative"
    } else if l.contains("steam")
        || l.contains("epic")
        || l.contains("ubisoft")
        || l.contains("xbox")
        || l.contains("spotify")
        || l.contains("vlc")
        || l.contains("media")
        || l.contains("reprodutor")
        || l.contains("wand")
        || l.contains("wemod")
        || l.contains("game")
    {
        "entertainment"
    } else if l.contains("acessib")
        || l.contains("narrador")
        || l.contains("narrator")
        || l.contains("lupa")
        || l.contains("magnifier")
        || l.contains("teclado virtual")
        || l.contains("on-screen")
        || l.contains("acesso por voz")
        || l.contains("legendas")
    {
        "accessibility"
    } else if l.contains("chrome")
        || l.contains("edge")
        || l.contains("firefox")
        || l.contains("outlook")
        || l.contains("word")
        || l.contains("excel")
        || l.contains("powerpoint")
        || l.contains("bloco de notas")
        || l.contains("notepad")
        || l.contains("explorador")
        || l.contains("file explorer")
        || l.contains("office")
        || l.contains("onenote")
        || l.contains("teams")
    {
        "productivity"
    } else if l.contains("calc")
        || l.contains("captura")
        || l.contains("snipping")
        || l.contains("winscp")
        || l.contains("winrar")
        || l.contains("7-zip")
        || l.contains("configura")
        || l.contains("settings")
        || l.contains("gerenciador")
        || l.contains("task manager")
        || l.contains("painel de controle")
        || l.contains("control panel")
        || l.contains("regedit")
        || l.contains("msconfig")
        || l.contains("crystal")
        || l.contains("anydesk")
        || l.contains("assistência")
        || l.contains("relógio")
        || l.contains("clock")
    {
        "utilities"
    } else {
        "other"
    };
    (cat, is_sys)
}

fn handle_installed_apps() -> String {
    ensure_background_discovery();
    let list = if let Some(ac) = APPS_CACHE.get() {
        ac.lock().map(|g| g.clone()).unwrap_or_default()
    } else {
        seed_fast_apps()
    };
    let rows: Vec<String> = list
        .into_iter()
        .map(|(n, t, k, ic)| {
            let (cat, is_sys) = classify_app(&n);
            format!(
                "{{\"name\":\"{}\",\"target\":\"{}\",\"kind\":\"{}\",\"category\":\"{}\",\"isSystem\":{},\"icon\":\"{}\"}}",
                json_escape(&n),
                json_escape(&t),
                json_escape(&k),
                cat,
                is_sys,
                json_escape(&ic)
            )
        })
        .collect();
    format!("{{\"apps\":[{}]}}", rows.join(","))
}

/// Lightweight parser to read the local target parent folder directly from a Windows .lnk binary file.
fn lnk_target_parent(lnk_path: &Path) -> Option<String> {
    let bytes = fs::read(lnk_path).ok()?;
    // Search for ASCII drive path pattern like "C:\" or "D:\" inside LinkInfo
    for i in 0..bytes.len().saturating_sub(6) {
        let b0 = bytes[i];
        if b0.is_ascii_alphabetic() && bytes[i + 1] == b':' && bytes[i + 2] == b'\\' {
            let mut end = i;
            while end < bytes.len() && bytes[end] >= 0x20 && bytes[end] < 0x7F {
                end += 1;
            }
            if let Ok(s) = std::str::from_utf8(&bytes[i..end]) {
                let p = Path::new(s);
                if let Some(parent) = p.parent().and_then(|x| x.to_str()) {
                    if parent.len() >= 3 {
                        return Some(parent.to_string());
                    }
                }
            }
        }
    }
    None
}

fn handle_recent_files() -> String {
    let profile = std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\Users\\Administrador".to_string());
    let mut found: Vec<(u64, String, String, String, bool)> = Vec::new();

    // 1. Real Windows Recent items (%APPDATA%\Microsoft\Windows\Recent)
    if let Ok(appdata) = std::env::var("APPDATA") {
        let rec_dir = PathBuf::from(appdata).join(r"Microsoft\Windows\Recent");
        if let Ok(rd) = fs::read_dir(&rec_dir) {
            for ent in rd.flatten() {
                let raw_name = ent.file_name().to_string_lossy().to_string();
                let low = raw_name.to_ascii_lowercase();
                if !low.ends_with(".lnk")
                    || low.starts_with("ms-")
                    || low.starts_with("http")
                    || low == "docs.lnk"
                    || low.starts_with("downloads")
                    || low.starts_with("desktop")
                {
                    continue;
                }
                let clean = raw_name.trim_end_matches(".lnk").trim_end_matches(".LNK").to_string();
                if !clean.contains('.') && clean.len() < 4 {
                    continue;
                }
                let mtime = ent
                    .metadata()
                    .ok()
                    .and_then(|m| m.modified().ok())
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let parent_dir = lnk_target_parent(&ent.path())
                    .unwrap_or_else(|| format!(r"{}\Downloads", profile));
                found.push((mtime, clean, ent.path().to_string_lossy().to_string(), parent_dir, false));
            }
        }
    }

    // 2. Fallback / supplement from Desktop & Downloads
    for (_label, dir) in [
        ("Desktop", PathBuf::from(&profile).join("Desktop")),
        ("Downloads", PathBuf::from(&profile).join("Downloads")),
    ] {
        if let Ok(rd) = fs::read_dir(&dir) {
            let dir_str = dir.to_string_lossy().to_string();
            for ent in rd.flatten() {
                let name = ent.file_name().to_string_lossy().to_string();
                if name.starts_with('.') || name.eq_ignore_ascii_case("desktop.ini") {
                    continue;
                }
                let clean = name.trim_end_matches(".lnk").trim_end_matches(".url").to_string();
                let meta = ent.metadata().ok();
                let is_dir = meta.as_ref().map(|m| m.is_dir()).unwrap_or(false);
                let mtime = meta
                    .as_ref()
                    .and_then(|m| m.modified().ok())
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                found.push((mtime, clean, ent.path().to_string_lossy().to_string(), dir_str.clone(), is_dir));
            }
        }
    }

    found.sort_by(|a, b| b.0.cmp(&a.0));
    let mut seen = Vec::new();
    let mut unique = Vec::new();
    for item in found {
        let key = item.1.to_ascii_lowercase();
        if !seen.contains(&key) {
            seen.push(key);
            unique.push(item);
        }
        if unique.len() >= 18 {
            break;
        }
    }

    let rows: Vec<String> = unique
        .into_iter()
        .map(|(mtime, name, full, folder, is_dir)| {
            let ic = icons::extract_file_icon(&full);
            format!(
                "{{\"name\":\"{}\",\"full\":\"{}\",\"folder\":\"{}\",\"mtime\":{},\"isDir\":{},\"icon\":\"{}\"}}",
                json_escape(&name),
                json_escape(&full),
                json_escape(&folder),
                mtime,
                is_dir,
                json_escape(&ic)
            )
        })
        .collect();
    format!("{{\"files\":[{}]}}", rows.join(","))
}

fn val_to_json_str(v: NativeValue) -> String {
    match v {
        NativeValue::Json(s) | NativeValue::String(s) => s,
        _ => String::new(),
    }
}

pub fn register_commands(engine: &mut JsEngine) {
    ensure_background_discovery();
    engine.register_command("sysinfo", |_| Ok(NativeValue::Json(handle_sysinfo())));
    engine.register_command("sys_stats", |_| Ok(NativeValue::Json(handle_sys_stats())));
    engine.register_async_command("installed_apps", |_| Ok(NativeValue::Json(handle_installed_apps())));
    engine.register_async_command("recent_files", |_| Ok(NativeValue::Json(handle_recent_files())));
    engine.register_async_command("fs_list", |v| {
        Ok(NativeValue::Json(handle_fs_list(&val_to_json_str(v))))
    });
    engine.register_async_command("fs_mkdir", |v| {
        Ok(NativeValue::Json(handle_fs_action("mkdir", &val_to_json_str(v))))
    });
    engine.register_async_command("fs_newfile", |v| {
        Ok(NativeValue::Json(handle_fs_action("newfile", &val_to_json_str(v))))
    });
    engine.register_async_command("fs_rename", |v| {
        Ok(NativeValue::Json(handle_fs_action("rename", &val_to_json_str(v))))
    });
    engine.register_async_command("fs_copy", |v| {
        Ok(NativeValue::Json(handle_fs_action("copy", &val_to_json_str(v))))
    });
    engine.register_async_command("fs_move", |v| {
        Ok(NativeValue::Json(handle_fs_action("move", &val_to_json_str(v))))
    });
    engine.register_async_command("fs_delete", |v| {
        Ok(NativeValue::Json(handle_fs_action("delete", &val_to_json_str(v))))
    });
    engine.register_command("input_mods", |_| Ok(NativeValue::Json(input::query_mods_json())));
    engine.register_command("poll_events", |_| Ok(NativeValue::Json(input::drain_events_json())));
    engine.register_command("set_explorer_layout", |v| {
        Ok(NativeValue::Json(input::update_explorer_layout(&val_to_json_str(v))))
    });
    engine.register_async_command("context_verbs", |v| {
        let body = val_to_json_str(v);
        let kind = json_get_str(&body, "kind");
        let path = json_get_str(&body, "path");
        let is_pt = unsafe { (GetUserDefaultUILanguage() & 0x3FF) == 0x16 };
        Ok(NativeValue::Json(shell_menu::query_context_verbs_json(&kind, &path, is_pt)))
    });
    engine.register_command("exec_verb", |v| {
        let body = val_to_json_str(v);
        let kind = json_get_str(&body, "kind");
        let verb = json_get_str(&body, "verb");
        let target = json_get_str(&body, "target");
        shell_menu::exec_shell_verb(&kind, &verb, &target);
        Ok(NativeValue::Json("{\"ok\":true}".to_string()))
    });
    engine.register_async_command("fs_copy_many", |v| {
        Ok(NativeValue::Json(handle_fs_action("copy_many", &val_to_json_str(v))))
    });
    engine.register_async_command("fs_move_many", |v| {
        Ok(NativeValue::Json(handle_fs_action("move_many", &val_to_json_str(v))))
    });
    engine.register_async_command("fs_delete_many", |v| {
        Ok(NativeValue::Json(handle_fs_action("delete_many", &val_to_json_str(v))))
    });
    engine.register_command("copy_text", |v| {
        Ok(NativeValue::Json(handle_fs_action("copy_text", &val_to_json_str(v))))
    });
    engine.register_command("launch", |v| {
        Ok(NativeValue::Json(handle_launch(&val_to_json_str(v))))
    });
}

#[cfg(test)]
mod console_tests {
    use super::*;

    /// Every character that broke the old command strings: `'` closed the
    /// PowerShell literal, `&` and `;` started a second command, and `%NAME%`
    /// was expanded by cmd.exe.
    const NASTY: &str = "pico11-test a'b&c;d%USERPROFILE%e";

    /// The CI runner's temp path comes back as an 8.3 short name
    /// (`RUNNER~1`), while PowerShell reports the long one, so compare the
    /// paths resolved rather than as text.
    fn assert_same_path(stdout: &[u8], expected: &Path) {
        let got = String::from_utf8_lossy(stdout).trim().to_string();
        assert!(!got.is_empty(), "the child printed nothing");
        assert_eq!(
            fs::canonicalize(&got).unwrap(),
            fs::canonicalize(expected).unwrap(),
            "got {}",
            got
        );
    }

    /// True when `got` names the same existing folder as `expected`. Empty
    /// output or a path that does not exist is not the same folder.
    fn same_path(got: &str, expected: &Path) -> bool {
        match (fs::canonicalize(got), fs::canonicalize(expected)) {
            (Ok(a), Ok(b)) => a == b,
            _ => false,
        }
    }

    /// A new folder for one test. The tests run in parallel and each removes
    /// its folder at the end, so a shared folder can go away while a slower
    /// test (PowerShell) still needs it.
    fn nasty_dir(test: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("{NASTY} {test}"));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn cmd_starts_in_a_folder_whose_name_is_shell_syntax() {
        let dir = nasty_dir("cmd");
        // `cd` with no argument prints the working directory it was given.
        let out = console_command("cmd.exe", &["/c", "cd"], &dir.to_string_lossy())
            .output()
            .unwrap();
        assert_same_path(&out.stdout, &dir);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn powershell_starts_in_a_folder_whose_name_is_shell_syntax() {
        // The shell launches `powershell.exe -NoExit`, which never returns, so
        // the test drives the same builder with a command that does.
        let dir = nasty_dir("powershell");
        let out = console_command(
            "powershell.exe",
            &["-NoProfile", "-Command", "(Get-Location).Path"],
            &dir.to_string_lossy(),
        )
        .output()
        .unwrap();
        assert_same_path(&out.stdout, &dir);
        let _ = fs::remove_dir_all(&dir);
    }

    /// Control case: the command string this PR removes cannot handle the same
    /// folder. The `'` closes the literal and PowerShell fails to parse the rest.
    #[test]
    fn the_old_command_string_cannot_reach_that_folder() {
        let dir = nasty_dir("old-string");
        let script = format!(
            "Set-Location -LiteralPath '{}'; (Get-Location).Path",
            dir.to_string_lossy()
        );
        let out = Command::new("powershell.exe")
            .args(["-NoProfile", "-Command", &script])
            .output()
            .unwrap();
        let got = String::from_utf8_lossy(&out.stdout).trim().to_string();
        // Compare resolved paths: as text, the 8.3 temp path on the CI runner
        // never matches the long one, and this check could not fail.
        assert!(!same_path(&got, &dir), "the old string reached {}", got);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_folder_that_does_not_exist_leaves_the_default_working_directory() {
        let missing = std::env::temp_dir().join("pico11-test-nao-existe-123");
        let _ = fs::remove_dir_all(&missing);
        let out = console_command("cmd.exe", &["/c", "cd"], &missing.to_string_lossy())
            .output()
            .unwrap();
        assert_same_path(&out.stdout, &std::env::current_dir().unwrap());
    }
}

#[cfg(test)]
mod delete_tests {
    use super::*;

    #[test]
    fn a_permanent_delete_keeps_the_windows_confirmation() {
        let f = delete_flags(true);
        assert_eq!(f & FOF_NOCONFIRMATION, 0, "Windows must ask before a permanent delete");
        assert_eq!(f & FOF_ALLOWUNDO, 0, "a permanent delete must not reach the Recycle Bin");
    }

    #[test]
    fn a_recycle_bin_delete_stays_silent_and_undoable() {
        let f = delete_flags(false);
        assert_ne!(f & FOF_ALLOWUNDO, 0);
        assert_ne!(f & FOF_NOCONFIRMATION, 0);
    }

    #[test]
    fn cancelling_is_not_reported_as_a_failure() {
        assert_eq!(delete_result(0, true, true), Err("Exclusao cancelada".to_string()));
        // A cancel can come back with a non-zero code as well.
        assert_eq!(delete_result(1223, true, true), Err("Exclusao cancelada".to_string()));
    }

    #[test]
    fn each_message_names_the_operation_that_failed() {
        assert!(delete_result(5, false, true).unwrap_err().contains("permanentemente"));
        assert!(delete_result(5, false, false).unwrap_err().contains("Lixeira"));
        assert!(delete_result(0, false, false).is_ok());
    }

    /// End to end on the Recycle Bin path, the one that runs without a dialog.
    /// The permanent path is deliberately not run here: it opens the modal
    /// confirmation this PR adds, which would hang the test run.
    #[test]
    fn a_recycle_bin_delete_removes_the_file() {
        let f = std::env::temp_dir().join("pico11-test-lixeira.txt");
        fs::write(&f, b"x").unwrap();
        assert!(f.exists());
        shell_delete(&[f.to_string_lossy().to_string()], false).unwrap();
        assert!(!f.exists());
    }
}

#[cfg(test)]
mod fs_tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(name);
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    /// A junction needs no privilege, unlike a symlink, so this runs anywhere.
    fn junction(link: &Path, target: &Path) {
        let out = Command::new("cmd.exe")
            .args(["/c", "mklink", "/J"])
            .arg(link)
            .arg(target)
            .output()
            .unwrap();
        assert!(
            link.exists(),
            "mklink /J failed: {}",
            String::from_utf8_lossy(&out.stdout)
        );
    }

    #[test]
    fn a_junction_is_seen_as_a_folder_link() {
        let root = scratch("pico11-test-junction");
        let target = root.join("alvo");
        fs::create_dir_all(&target).unwrap();
        let link = root.join("link");
        junction(&link, &target);

        let ft = fs::symlink_metadata(&link).unwrap().file_type();
        assert!(ft.is_symlink_dir(), "the rest of the fix rests on this");

        let _ = fs::remove_dir_all(&root);
    }

    /// The bug this PR fixes: a folder holding a link back to one of its own
    /// parents made the copy descend for ever. There is no control case here on
    /// purpose, because running the old code would fill the disk.
    #[test]
    fn a_link_loop_does_not_make_the_copy_recurse() {
        let root = scratch("pico11-test-loop");
        let src = root.join("src");
        fs::create_dir_all(src.join("sub")).unwrap();
        fs::write(src.join("sub").join("a.txt"), b"a").unwrap();
        junction(&src.join("volta"), &src);

        let dst = root.join("dst");
        let skipped = copy_recursive(&src, &dst).unwrap();

        assert_eq!(skipped, 1, "the folder link should be reported as skipped");
        assert!(
            dst.join("sub").join("a.txt").is_file(),
            "real content must still be copied"
        );
        assert!(!dst.join("volta").exists(), "the link must not be followed");

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_tree_without_links_is_copied_whole() {
        let root = scratch("pico11-test-copia");
        let src = root.join("src");
        fs::create_dir_all(src.join("a").join("b")).unwrap();
        fs::write(src.join("a").join("b").join("f.txt"), b"conteudo").unwrap();

        let dst = root.join("dst");
        assert_eq!(copy_recursive(&src, &dst).unwrap(), 0);
        assert_eq!(
            fs::read(dst.join("a").join("b").join("f.txt")).unwrap(),
            b"conteudo".to_vec()
        );

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_move_on_the_same_volume_leaves_nothing_behind() {
        // The cross-volume branch, which copies and then deletes, needs a
        // second drive and is not covered here.
        let root = scratch("pico11-test-move");
        let src = root.join("src.txt");
        fs::write(&src, b"x").unwrap();
        let dst = root.join("dst.txt");

        move_path(&src, &dst).unwrap();

        assert!(!src.exists());
        assert_eq!(fs::read(&dst).unwrap(), b"x".to_vec());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn pasting_into_the_folder_being_copied_is_refused_whatever_the_case() {
        let inside = |d: &str, s: &str| is_same_or_inside(Path::new(d), Path::new(s));

        assert!(inside(r"C:\Foo", r"c:\foo"));
        assert!(inside(r"c:\foo\bar", r"C:\Foo"));
        assert!(inside(r"C:\Foo\bar", r"C:\Foo\"));
        assert!(inside(r"C:\qualquer", r"C:\"));

        // A sibling whose name merely starts the same is a different folder.
        assert!(!inside(r"C:\Foobar", r"C:\Foo"));
        assert!(!inside(r"D:\Foo", r"C:\Foo"));
    }

    /// `move_by_copy` is the branch a rename cannot take, the one a move across
    /// drives falls into. Calling it directly exercises it without a second
    /// volume on the machine.
    #[test]
    fn a_cross_drive_move_copies_then_removes_the_source() {
        let root = scratch("pico11-test-crossdrive");
        let src = root.join("src");
        fs::create_dir_all(src.join("a")).unwrap();
        fs::write(src.join("a").join("f.txt"), b"x").unwrap();
        let dst = root.join("dst");

        move_by_copy(&src, &dst).unwrap();

        assert!(!src.exists(), "the source must be gone");
        assert_eq!(fs::read(dst.join("a").join("f.txt")).unwrap(), b"x".to_vec());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_cross_drive_move_with_a_folder_link_keeps_the_source_and_clears_the_destination() {
        let root = scratch("pico11-test-crossdrive-link");
        let src = root.join("src");
        fs::create_dir_all(src.join("a")).unwrap();
        fs::write(src.join("a").join("f.txt"), b"x").unwrap();
        junction(&src.join("volta"), &src);
        let dst = root.join("dst");

        let err = move_by_copy(&src, &dst).unwrap_err();

        assert!(err.to_string().contains("origem mantida"), "{}", err);
        assert!(
            src.join("a").join("f.txt").is_file(),
            "the source must be kept when a link was skipped"
        );
        assert!(!dst.exists(), "the half-written destination must be cleared");

        let _ = fs::remove_dir_all(&root);
    }

    /// Pasting a folder link copies nothing, so the status line must not claim
    /// an item was copied.
    #[test]
    fn a_folder_link_in_a_paste_is_reported_and_not_counted_as_copied() {
        let root = scratch("pico11-test-topo-link");
        let target = root.join("alvo");
        fs::create_dir_all(&target).unwrap();
        let link = root.join("link");
        junction(&link, &target);
        let dst_dir = root.join("dst");
        fs::create_dir_all(&dst_dir).unwrap();

        let esc = |p: &Path| p.to_string_lossy().replace('\\', "\\\\");
        let body = format!(
            "{{\"paths\":[\"{}\"],\"dstDir\":\"{}\"}}",
            esc(&link),
            esc(&dst_dir)
        );
        let out = handle_fs_action("copy_many", &body);

        assert!(out.contains("\"ok\":false"), "{}", out);
        assert!(out.contains("link"), "{}", out);
        assert!(!dst_dir.join("link").exists());

        let _ = fs::remove_dir_all(&root);
    }
}
