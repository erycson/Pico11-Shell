#![windows_subsystem = "windows"]

mod icons;
mod input;
mod shell_menu;
mod sys;

use aura_core::{Backdrop, WindowConfig};
use ract_dom::run_react_tsx_app_with_setup;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x08000000;
const SHELL_CSS: &str = include_str!("../ui/dist/shell.css");
const SHELL_JS: &str = include_str!("../ui/dist/shell.js");

#[link(name = "user32")]
extern "system" {
    fn FindWindowW(lpClassName: *const u16, lpWindowName: *const u16) -> isize;
    fn GetWindowLongW(hWnd: isize, nIndex: i32) -> i32;
    fn SetWindowLongW(hWnd: isize, nIndex: i32, dwNewLong: i32) -> i32;
    fn SetWindowPos(
        hWnd: isize,
        hWndInsertAfter: isize,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        uFlags: u32,
    ) -> i32;
    fn GetSystemMetrics(nIndex: i32) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcess() -> isize;
    fn SetProcessWorkingSetSize(hProcess: isize, minSize: usize, maxSize: usize) -> i32;
}

fn spawn_shell_window_enforcer() {
    std::thread::spawn(|| {
        const GWL_STYLE: i32 = -16;
        const GWL_EXSTYLE: i32 = -20;
        const WS_POPUP: i32 = -2147483648; // 0x80000000u32 as i32
        const WS_VISIBLE: i32 = 0x10000000;
        const WS_CLIPSIBLINGS: i32 = 0x04000000;
        const WS_CLIPCHILDREN: i32 = 0x02000000;
        const WS_EX_TOOLWINDOW: i32 = 0x00000080;
        const WS_EX_APPWINDOW: i32 = 0x00040000;
        const HWND_BOTTOM: isize = 1;
        const SWP_FRAMECHANGED: u32 = 0x0020;
        const SWP_SHOWWINDOW: u32 = 0x0040;
        const SWP_NOACTIVATE: u32 = 0x0010;

        let title: Vec<u16> = "PicoShell\0".encode_utf16().collect();
        unsafe {
            for _ in 0..120 {
                let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
                if hwnd != 0 {
                    // Strip titlebar, borders, minimize/maximize/close buttons completely
                    let style = WS_POPUP | WS_VISIBLE | WS_CLIPSIBLINGS | WS_CLIPCHILDREN;
                    SetWindowLongW(hwnd, GWL_STYLE, style);

                    // Hide from Alt+Tab as a normal app window
                    let ex = (GetWindowLongW(hwnd, GWL_EXSTYLE) & !WS_EX_APPWINDOW) | WS_EX_TOOLWINDOW;
                    SetWindowLongW(hwnd, GWL_EXSTYLE, ex);

                    let sw = GetSystemMetrics(0).max(1024);
                    let sh = GetSystemMetrics(1).max(720);
                    SetWindowPos(
                        hwnd,
                        HWND_BOTTOM,
                        0,
                        0,
                        sw,
                        sh,
                        SWP_FRAMECHANGED | SWP_SHOWWINDOW | SWP_NOACTIVATE,
                    );
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
        }
    });
}

fn spawn_ram_trim_loop() {
    std::thread::spawn(|| {
        let ramtrim = Path::new(r"C:\Windows\RamTrim.exe");
        if ramtrim.exists() {
            let _ = Command::new(ramtrim)
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
        }
        // Trim our own working set after initial UI settle and periodically
        std::thread::sleep(std::time::Duration::from_secs(6));
        loop {
            unsafe {
                SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
            }
            if ramtrim.exists() {
                let _ = Command::new(ramtrim)
                    .arg("--once")
                    .creation_flags(CREATE_NO_WINDOW)
                    .spawn();
            }
            std::thread::sleep(std::time::Duration::from_secs(45));
        }
    });
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let preview = args.iter().any(|a| a.starts_with("--preview"));
    let preview_flag = args.iter().find(|a| a.starts_with("--preview")).map(|s| s.as_str()).unwrap_or("");

    input::spawn_input_hook();
    if !preview {
        spawn_shell_window_enforcer();
        spawn_ram_trim_loop();
    } else {
        std::thread::spawn(|| {
            std::thread::sleep(std::time::Duration::from_millis(800));
            unsafe {
                SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
            }
        });
    }

    let (w, h) = if preview { (1180, 860) } else { sys::screen_size() };
    let config = WindowConfig {
        title: "PicoShell".to_string(),
        width: w,
        height: h,
        dark_titlebar: true,
        backdrop: Backdrop::None,
        sans_serif_family: Some("Segoe UI".to_string()),
        ..Default::default()
    };

    let lang_override = args
        .iter()
        .find_map(|a| a.strip_prefix("--lang="))
        .unwrap_or("");
    let lang_js = if !lang_override.is_empty() {
        format!("globalThis.__PICO_LANG__ = '{lang_override}';\n")
    } else {
        String::new()
    };
    let init_prefix = match preview_flag {
        "--preview-start" => format!("{lang_js}globalThis.__PICO_INIT_START__ = true;\n"),
        "--preview-start-list" => format!("{lang_js}globalThis.__PICO_INIT_START__ = true; globalThis.__PICO_START_VIEW__ = 'list';\n"),
        "--preview-start-grid" => format!("{lang_js}globalThis.__PICO_INIT_START__ = true; globalThis.__PICO_START_VIEW__ = 'grid';\n"),
        "--preview-start-catmodal" => format!("{lang_js}globalThis.__PICO_INIT_START__ = true; globalThis.__PICO_START_CATMODAL__ = '__FIRST__';\n"),
        "--preview-start-recent" => format!("{lang_js}globalThis.__PICO_INIT_START__ = true; globalThis.__PICO_START_RECENT__ = true;\n"),
        "--preview-start-search" => format!("{lang_js}globalThis.__PICO_INIT_START__ = true; globalThis.__PICO_START_QUERY__ = 'p';\n"),
        "--preview-sys" => format!("{lang_js}globalThis.__PICO_INIT_WIN__ = 'settings'; globalThis.__PICO_INIT_CAT__ = 'system';\n"),
        "--preview-settings" => format!("{lang_js}globalThis.__PICO_INIT_WIN__ = 'settings';\n"),
        "--preview-exp-details" => format!("{lang_js}globalThis.__PICO_INIT_WIN__ = 'explorer'; globalThis.__PICO_EXP_DETAILS__ = true; globalThis.__PICO_EXP_SEL_DRIVE__ = 'C:\\\\';\n"),
        "--preview-exp-xl" => format!("{lang_js}globalThis.__PICO_INIT_WIN__ = 'explorer'; globalThis.__PICO_EXP_DETAILS__ = true; globalThis.__PICO_EXP_VIEW__ = 'xl';\n"),
        "--preview-exp-viewmenu" => format!("{lang_js}globalThis.__PICO_INIT_WIN__ = 'explorer'; globalThis.__PICO_EXP_DETAILS__ = true; globalThis.__PICO_EXP_VIEW__ = 'xl'; globalThis.__PICO_EXP_MENU__ = 'view';\n"),
        "--preview-exp-ctx" => format!("{lang_js}globalThis.__PICO_INIT_WIN__ = 'explorer'; globalThis.__PICO_EXP_PATH__ = 'C:\\\\Windows'; globalThis.__PICO_EXP_CTX__ = 'file';\n"),
        "--preview-exp-bgctx" => format!("{lang_js}globalThis.__PICO_INIT_WIN__ = 'explorer'; globalThis.__PICO_EXP_PATH__ = 'C:\\\\Windows'; globalThis.__PICO_EXP_CTX__ = 'bg';\n"),
        s if s.starts_with("--preview") => format!("{lang_js}globalThis.__PICO_INIT_WIN__ = 'explorer';\n"),
        _ => lang_js,
    };
    let dim_js = format!("globalThis.__PICO_WIN_W__ = {w}; globalThis.__PICO_WIN_H__ = {h};\n");
    let js_code = format!("{dim_js}{init_prefix}{SHELL_JS}");

    let res = run_react_tsx_app_with_setup(
        config,
        SHELL_CSS.to_string(),
        js_code,
        "shell.js",
        |engine| {
            sys::register_commands(engine);
            Ok(())
        },
    );
    if let Err(err) = res {
        eprintln!("PicoShell error: {err}");
        std::process::exit(1);
    }
}
