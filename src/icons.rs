use std::collections::HashMap;
use std::ffi::OsStr;
use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

#[repr(C)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

const IID_ISHELLITEMIMAGEFACTORY: Guid = Guid {
    data1: 0xBCC1_8B79,
    data2: 0xBA16,
    data3: 0x442F,
    data4: [0x80, 0xC4, 0x8A, 0x59, 0xC3, 0x0C, 0x46, 0x3B],
};

#[repr(C)]
struct IShellItemImageFactoryVtbl {
    query_interface: unsafe extern "system" fn(*mut IShellItemImageFactory, *const Guid, *mut *mut std::ffi::c_void) -> i32,
    add_ref: unsafe extern "system" fn(*mut IShellItemImageFactory) -> u32,
    release: unsafe extern "system" fn(*mut IShellItemImageFactory) -> u32,
    // SIZE { cx: i32, cy: i32 } is an 8-byte struct passed in a single register on Windows x64 ABI
    get_image: unsafe extern "system" fn(*mut IShellItemImageFactory, u64, u32, *mut isize) -> i32,
}

#[repr(C)]
struct IShellItemImageFactory {
    vtbl: *const IShellItemImageFactoryVtbl,
}

#[repr(C)]
struct Bitmap {
    bm_type: i32,
    bm_width: i32,
    bm_height: i32,
    bm_width_bytes: i32,
    bm_planes: u16,
    bm_bits_pixel: u16,
    bm_bits: *mut u8,
}

#[repr(C)]
struct ShFileInfoW {
    h_icon: isize,
    i_icon: i32,
    dw_attributes: u32,
    sz_display_name: [u16; 260],
    sz_type_name: [u16; 80],
}

#[repr(C)]
struct BitmapInfoHeader {
    bi_size: u32,
    bi_width: i32,
    bi_height: i32,
    bi_planes: u16,
    bi_bit_count: u16,
    bi_compression: u32,
    bi_size_image: u32,
    bi_x_pels_per_meter: i32,
    bi_y_pels_per_meter: i32,
    bi_clr_used: u32,
    bi_clr_important: u32,
}

#[repr(C)]
struct BitmapInfo {
    bmi_header: BitmapInfoHeader,
    bmi_colors: [u32; 1],
}

#[link(name = "shell32")]
extern "system" {
    fn SHCreateItemFromParsingName(
        psz_path: *const u16,
        pbc: isize,
        riid: *const Guid,
        ppv: *mut *mut std::ffi::c_void,
    ) -> i32;
    fn SHGetFileInfoW(
        psz_path: *const u16,
        dw_file_attributes: u32,
        psfi: *mut ShFileInfoW,
        cb_file_info: u32,
        u_flags: u32,
    ) -> isize;
    fn SHParseDisplayName(
        psz_name: *const u16,
        pbc: isize,
        ppidl: *mut isize,
        sfgao_in: u32,
        psfgao_out: *mut u32,
    ) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(lp_lib_file_name: *const u16) -> isize;
    fn GetProcAddress(h_module: isize, lp_proc_name: *const u8) -> isize;
}

unsafe fn dyn_image_list_get_icon(himl: isize, i: i32, flags: u32) -> isize {
    type FnType = unsafe extern "system" fn(isize, i32, u32) -> isize;
    let lib = to_wide("comctl32.dll");
    let h = LoadLibraryW(lib.as_ptr());
    if h == 0 {
        return 0;
    }
    let p = GetProcAddress(h, b"ImageList_GetIcon\0".as_ptr());
    if p == 0 {
        return 0;
    }
    let f: FnType = std::mem::transmute(p);
    f(himl, i, flags)
}

#[link(name = "ole32")]
extern "system" {
    fn CoInitializeEx(pv_reserved: isize, dw_co_init: u32) -> i32;
    fn CoTaskMemFree(pv: isize);
}

#[link(name = "user32")]
extern "system" {
    fn DestroyIcon(h_icon: isize) -> i32;
    fn PrivateExtractIconsW(
        sz_file_name: *const u16,
        n_icon_index: i32,
        cx_icon: i32,
        cy_icon: i32,
        phicon: *mut isize,
        piconid: *mut u32,
        n_icons: u32,
        flags: u32,
    ) -> u32;
    fn DrawIconEx(
        hdc: isize,
        x_left: i32,
        y_top: i32,
        h_icon: isize,
        cx_width: i32,
        cy_width: i32,
        i_step: u32,
        hbr_flicker: isize,
        di_flags: u32,
    ) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(hdc: isize) -> isize;
    fn DeleteDC(hdc: isize) -> i32;
    fn GetObjectW(h: isize, c: i32, pv: *mut std::ffi::c_void) -> i32;
    fn GetDIBits(
        hdc: isize,
        hbm: isize,
        start: u32,
        c_lines: u32,
        lpv_bits: *mut u8,
        lpbmi: *mut BitmapInfo,
        usage: u32,
    ) -> i32;
    fn CreateDIBSection(
        hdc: isize,
        pbmi: *const BitmapInfo,
        usage: u32,
        ppv_bits: *mut *mut u8,
        h_section: isize,
        offset: u32,
    ) -> isize;
    fn SelectObject(hdc: isize, h: isize) -> isize;
    fn DeleteObject(h: isize) -> i32;
}

pub fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

fn crc32(data: &[u8]) -> u32 {
    let mut c: u32 = 0xFFFF_FFFF;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = if (c & 1) != 0 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 };
        }
    }
    !c
}

fn adler32(data: &[u8]) -> u32 {
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &byte in data {
        a = (a + byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

fn push_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let start = out.len();
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let crc = crc32(&out[start..]);
    out.extend_from_slice(&crc.to_be_bytes());
}

/// Multi-block lossless RGBA PNG encoder (handles arbitrary icon sizes including 128x128 and 256x256).
fn encode_rgba_png(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(rgba.len() + 256);
    out.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    push_chunk(&mut out, b"IHDR", &ihdr);

    let stride = (w * 4) as usize;
    let mut raw = Vec::with_capacity((stride + 1) * h as usize);
    for y in 0..h as usize {
        raw.push(0);
        raw.extend_from_slice(&rgba[y * stride..(y + 1) * stride]);
    }

    let mut z = Vec::with_capacity(raw.len() + 64);
    z.push(0x78);
    z.push(0x01);

    // Split raw scanlines into <= 65535 byte stored DEFLATE blocks
    const MAX_BLOCK: usize = 65535;
    let mut offset = 0usize;
    while offset < raw.len() {
        let end = (offset + MAX_BLOCK).min(raw.len());
        let is_last = end == raw.len();
        let block = &raw[offset..end];
        let len = block.len() as u16;
        z.push(if is_last { 0x01 } else { 0x00 });
        z.extend_from_slice(&len.to_le_bytes());
        z.extend_from_slice(&(!len).to_le_bytes());
        z.extend_from_slice(block);
        offset = end;
    }
    z.extend_from_slice(&adler32(&raw).to_be_bytes());

    push_chunk(&mut out, b"IDAT", &z);
    push_chunk(&mut out, b"IEND", &[]);
    out
}

pub fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(((input.len() + 2) / 3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { TABLE[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[(n & 63) as usize] as char } else { '=' });
    }
    out
}

fn bgra_to_png_data_uri(w: u32, h: u32, bgra: &[u8]) -> Option<String> {
    if w == 0 || h == 0 || bgra.len() < (w * h * 4) as usize {
        return None;
    }
    let n = (w * h * 4) as usize;
    let slice = &bgra[..n];
    let mut has_alpha = false;
    let mut has_non_zero = false;
    for px in slice.chunks_exact(4) {
        if px[3] != 0 {
            has_alpha = true;
            has_non_zero = true;
            break;
        }
        if px[0] != 0 || px[1] != 0 || px[2] != 0 {
            has_non_zero = true;
        }
    }
    if !has_non_zero {
        return None;
    }
    let mut rgba = vec![0u8; n];
    for (dst, src) in rgba.chunks_exact_mut(4).zip(slice.chunks_exact(4)) {
        dst[0] = src[2];
        dst[1] = src[1];
        dst[2] = src[0];
        dst[3] = if has_alpha {
            src[3]
        } else if src[0] != 0 || src[1] != 0 || src[2] != 0 {
            255
        } else {
            0
        };
    }
    let png = encode_rgba_png(w, h, &rgba);
    Some(format!("data:image/png;base64,{}", base64_encode(&png)))
}

fn hbitmap_to_data_uri(hbm: isize) -> Option<String> {
    if hbm == 0 {
        return None;
    }
    const BI_RGB: u32 = 0;
    const DIB_RGB_COLORS: u32 = 0;
    unsafe {
        let mut bm = Bitmap {
            bm_type: 0,
            bm_width: 0,
            bm_height: 0,
            bm_width_bytes: 0,
            bm_planes: 0,
            bm_bits_pixel: 0,
            bm_bits: std::ptr::null_mut(),
        };
        if GetObjectW(hbm, std::mem::size_of::<Bitmap>() as i32, &mut bm as *mut _ as *mut _) == 0 {
            return None;
        }
        let w = bm.bm_width.unsigned_abs();
        let h = bm.bm_height.unsigned_abs();
        if w == 0 || h == 0 || w > 512 || h > 512 {
            return None;
        }
        let hdc = CreateCompatibleDC(0);
        if hdc == 0 {
            return None;
        }
        let mut bmi = BitmapInfo {
            bmi_header: BitmapInfoHeader {
                bi_size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                bi_width: w as i32,
                bi_height: -(h as i32), // top-down
                bi_planes: 1,
                bi_bit_count: 32,
                bi_compression: BI_RGB,
                bi_size_image: 0,
                bi_x_pels_per_meter: 0,
                bi_y_pels_per_meter: 0,
                bi_clr_used: 0,
                bi_clr_important: 0,
            },
            bmi_colors: [0],
        };
        let mut bgra = vec![0u8; (w * h * 4) as usize];
        let lines = GetDIBits(hdc, hbm, 0, h, bgra.as_mut_ptr(), &mut bmi, DIB_RGB_COLORS);
        DeleteDC(hdc);
        if lines == 0 {
            return None;
        }
        bgra_to_png_data_uri(w, h, &bgra)
    }
}

fn hicon_to_data_uri(hicon: isize, size: i32) -> Option<String> {
    if hicon == 0 {
        return None;
    }
    const BI_RGB: u32 = 0;
    const DIB_RGB_COLORS: u32 = 0;
    const DI_NORMAL: u32 = 0x0003;

    unsafe {
        let hdc = CreateCompatibleDC(0);
        if hdc == 0 {
            return None;
        }
        let bmi = BitmapInfo {
            bmi_header: BitmapInfoHeader {
                bi_size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                bi_width: size,
                bi_height: -size,
                bi_planes: 1,
                bi_bit_count: 32,
                bi_compression: BI_RGB,
                bi_size_image: 0,
                bi_x_pels_per_meter: 0,
                bi_y_pels_per_meter: 0,
                bi_clr_used: 0,
                bi_clr_important: 0,
            },
            bmi_colors: [0],
        };
        let mut bits: *mut u8 = std::ptr::null_mut();
        let hbm = CreateDIBSection(hdc, &bmi, DIB_RGB_COLORS, &mut bits, 0, 0);
        if hbm == 0 || bits.is_null() {
            DeleteDC(hdc);
            return None;
        }
        let n_bytes = (size * size * 4) as usize;
        std::ptr::write_bytes(bits, 0, n_bytes);
        let old = SelectObject(hdc, hbm);
        DrawIconEx(hdc, 0, 0, hicon, size, size, 0, 0, DI_NORMAL);
        let slice = std::slice::from_raw_parts(bits, n_bytes);
        let res = bgra_to_png_data_uri(size as u32, size as u32, slice);
        SelectObject(hdc, old);
        DeleteObject(hbm);
        DeleteDC(hdc);
        res
    }
}

fn cache() -> &'static Mutex<HashMap<String, String>> {
    static CACHE: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Extracts razor-sharp native Windows 11 bitmap directly from Shell via IShellItemImageFactory::GetImage.
/// Works for ANY file, folder, drive, .lnk, .exe, virtual shell folder (shell:MyComputerFolder,
/// shell:RecycleBinFolder, shell:::{...}), AND UWP/MSIX apps (shell:AppsFolder\<AUMID>)!
pub fn extract_shell_image(parsing_name: &str, size: i32) -> String {
    let key = format!("si:{}:{}", size, parsing_name.to_ascii_lowercase());
    if let Ok(c) = cache().lock() {
        if let Some(v) = c.get(&key) {
            return v.clone();
        }
    }

    const SIIGBF_BIGGERSIZEOK: u32 = 0x0000_0001;
    const SIIGBF_ICONONLY: u32 = 0x0000_0004;

    let wide = to_wide(parsing_name);
    let sz_packed: u64 = (size as u32 as u64) | ((size as u32 as u64) << 32);

    let uri = unsafe {
        CoInitializeEx(0, 0x2);
        let mut raw_ptr: *mut std::ffi::c_void = std::ptr::null_mut();
        let hr = SHCreateItemFromParsingName(
            wide.as_ptr(),
            0,
            &IID_ISHELLITEMIMAGEFACTORY,
            &mut raw_ptr,
        );
        if hr == 0 && !raw_ptr.is_null() {
            let factory = raw_ptr as *mut IShellItemImageFactory;
            let vtbl = &*(*factory).vtbl;
            let mut hbm: isize = 0;
            let mut hr_img = (vtbl.get_image)(factory, sz_packed, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK, &mut hbm);
            if hr_img != 0 || hbm == 0 {
                hbm = 0;
                hr_img = (vtbl.get_image)(factory, sz_packed, SIIGBF_BIGGERSIZEOK, &mut hbm);
            }
            let res = if hr_img == 0 && hbm != 0 {
                let out = hbitmap_to_data_uri(hbm).unwrap_or_default();
                DeleteObject(hbm);
                out
            } else {
                String::new()
            };
            (vtbl.release)(factory);
            res
        } else {
            String::new()
        }
    };

    if let Ok(mut c) = cache().lock() {
        c.insert(key, uri.clone());
    }
    uri
}

/// Returns true on standard Windows 11 where SystemApps/UWP shell COM is intact;
/// returns false on ultra-trimmed Pico11 OS where AppXSvc/StateRepository are disabled.
pub fn has_uwp_shell() -> bool {
    Path::new(r"C:\Windows\SystemApps\MicrosoftWindows.Client.Core_cw5n1h2txyewy").exists()
}

/// Extracts clean high-resolution Windows icon WITHOUT shortcut overlay arrow at requested pixel size.
pub fn extract_file_icon_sized(path: &str, size: i32) -> String {
    let key = format!("fs:{}:{}", size, path.to_ascii_lowercase());
    if let Ok(c) = cache().lock() {
        if let Some(v) = c.get(&key) {
            return v.clone();
        }
    }

    // 1. Primary on full Windows 11: Native high-DPI IShellItemImageFactory (64x64 / 128x128 crisp ARGB).
    // On trimmed Pico11 (without UWP/StateRepository), avoid COM IShellItemImageFactory hangs on virtual paths
    // and use direct PrivateExtractIconsW for .exe/.dll first!
    let mut uri = if has_uwp_shell() {
        extract_shell_image(path, size)
    } else {
        let low = path.to_ascii_lowercase();
        if low.ends_with(".exe") || low.ends_with(".dll") || low.ends_with(".ico") {
            extract_dll_icon_sized(path, 0, size.min(64))
        } else {
            String::new()
        }
    };

    // 2. Fallback: System Image List via SHGetFileInfoW (if path is virtual/inaccessible)
    if uri.is_empty() {
        const SHGFI_SYSICONINDEX: u32 = 0x0000_4000;
        const SHGFI_LARGEICON: u32 = 0x0000_0000;
        const ILD_TRANSPARENT: u32 = 0x0000_0001;
        let wide = to_wide(path);
        let mut shfi = ShFileInfoW {
            h_icon: 0,
            i_icon: 0,
            dw_attributes: 0,
            sz_display_name: [0; 260],
            sz_type_name: [0; 80],
        };
        uri = unsafe {
            CoInitializeEx(0, 0x2);
            let himl = SHGetFileInfoW(
                wide.as_ptr(),
                0,
                &mut shfi,
                std::mem::size_of::<ShFileInfoW>() as u32,
                SHGFI_SYSICONINDEX | SHGFI_LARGEICON,
            );
            let hicon = if himl != 0 {
                dyn_image_list_get_icon(himl, shfi.i_icon, ILD_TRANSPARENT)
            } else {
                0
            };
            let res = hicon_to_data_uri(hicon, 32).unwrap_or_default();
            if hicon != 0 {
                DestroyIcon(hicon);
            }
            res
        };
    }

    if let Ok(mut c) = cache().lock() {
        c.insert(key, uri.clone());
    }
    uri
}

pub fn extract_file_icon(path: &str) -> String {
    extract_file_icon_sized(path, 64)
}

/// Extracts cached icon for any file extension (e.g. ".txt", ".pdf", ".png") at 64x64 via SHGFI_USEFILEATTRIBUTES.
pub fn extract_ext_icon(ext_or_name: &str) -> String {
    let ext = Path::new(ext_or_name)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{}", e.to_ascii_lowercase()))
        .unwrap_or_else(|| ".bin".to_string());
    let key = format!("ext:{}", ext);
    if let Ok(c) = cache().lock() {
        if let Some(v) = c.get(&key) {
            return v.clone();
        }
    }

    const SHGFI_SYSICONINDEX: u32 = 0x0000_4000;
    const SHGFI_LARGEICON: u32 = 0x0000_0000;
    const SHGFI_USEFILEATTRIBUTES: u32 = 0x0000_0010;
    const FILE_ATTRIBUTE_NORMAL: u32 = 0x0000_0080;
    const ILD_TRANSPARENT: u32 = 0x0000_0001;

    let dummy = format!("file{}", ext);
    let wide = to_wide(&dummy);
    let mut shfi = ShFileInfoW {
        h_icon: 0,
        i_icon: 0,
        dw_attributes: 0,
        sz_display_name: [0; 260],
        sz_type_name: [0; 80],
    };
    let uri = unsafe {
        CoInitializeEx(0, 0x2);
        let himl = SHGetFileInfoW(
            wide.as_ptr(),
            FILE_ATTRIBUTE_NORMAL,
            &mut shfi,
            std::mem::size_of::<ShFileInfoW>() as u32,
            SHGFI_SYSICONINDEX | SHGFI_LARGEICON | SHGFI_USEFILEATTRIBUTES,
        );
        let hicon = if himl != 0 {
            dyn_image_list_get_icon(himl, shfi.i_icon, ILD_TRANSPARENT)
        } else {
            0
        };
        let res = hicon_to_data_uri(hicon, 32).unwrap_or_default();
        if hicon != 0 {
            DestroyIcon(hicon);
        }
        res
    };

    if let Ok(mut c) = cache().lock() {
        c.insert(key, uri.clone());
    }
    uri
}

/// Extracts official high-res (64x64) icon for any `shell:AppsFolder\<AppId>` UWP/MSIX or Win32 app!
pub fn extract_appsfolder_icon_sized(app_id: &str, size: i32) -> String {
    let key = format!("app:{}:{}", size, app_id.to_ascii_lowercase());
    if let Ok(c) = cache().lock() {
        if let Some(v) = c.get(&key) {
            return v.clone();
        }
    }
    if app_id.len() > 2 && app_id.as_bytes()[1] == b':' {
        return extract_file_icon_sized(app_id, size);
    }
    if !has_uwp_shell() {
        return String::new();
    }

    let parsing = format!("shell:AppsFolder\\{}", app_id);
    // 1. Primary: Native IShellItemImageFactory at 64x64 / 128x128!
    let mut uri = extract_shell_image(&parsing, size);

    // 2. Fallback: SHParseDisplayName + System Image List
    if uri.is_empty() {
        const SHGFI_PIDL: u32 = 0x0000_0008;
        const SHGFI_SYSICONINDEX: u32 = 0x0000_4000;
        const SHGFI_LARGEICON: u32 = 0x0000_0000;
        const ILD_TRANSPARENT: u32 = 0x0000_0001;
        let wide = to_wide(&parsing);
        uri = unsafe {
            CoInitializeEx(0, 0x2);
            let mut pidl: isize = 0;
            let mut attrs: u32 = 0;
            let hr = SHParseDisplayName(wide.as_ptr(), 0, &mut pidl, 0, &mut attrs);
            if hr == 0 && pidl != 0 {
                let mut shfi = ShFileInfoW {
                    h_icon: 0,
                    i_icon: 0,
                    dw_attributes: 0,
                    sz_display_name: [0; 260],
                    sz_type_name: [0; 80],
                };
                let himl = SHGetFileInfoW(
                    pidl as *const u16,
                    0,
                    &mut shfi,
                    std::mem::size_of::<ShFileInfoW>() as u32,
                    SHGFI_PIDL | SHGFI_SYSICONINDEX | SHGFI_LARGEICON,
                );
                let hicon = if himl != 0 {
                    dyn_image_list_get_icon(himl, shfi.i_icon, ILD_TRANSPARENT)
                } else {
                    0
                };
                let res = hicon_to_data_uri(hicon, 32).unwrap_or_default();
                if hicon != 0 {
                    DestroyIcon(hicon);
                }
                CoTaskMemFree(pidl);
                res
            } else {
                String::new()
            }
        };
    }

    if let Ok(mut c) = cache().lock() {
        c.insert(key, uri.clone());
    }
    uri
}

pub fn extract_appsfolder_icon(app_id: &str) -> String {
    extract_appsfolder_icon_sized(app_id, 64)
}

/// Extracts exact high-res layer (64x64 or 128x128) directly from a Windows DLL (imageres.dll, shell32.dll).
pub fn extract_dll_icon_sized(dll_path: &str, index: i32, size: i32) -> String {
    let key = format!("d:{}:{}:{}", size, dll_path.to_ascii_lowercase(), index);
    if let Ok(c) = cache().lock() {
        if let Some(v) = c.get(&key) {
            return v.clone();
        }
    }
    let wide = to_wide(dll_path);
    let mut hicon: isize = 0;
    let mut icon_id: u32 = 0;
    let uri = unsafe {
        let count = PrivateExtractIconsW(
            wide.as_ptr(),
            index,
            size,
            size,
            &mut hicon,
            &mut icon_id,
            1,
            0,
        );
        let res = if count > 0 && hicon != 0 {
            hicon_to_data_uri(hicon, size).unwrap_or_default()
        } else {
            String::new()
        };
        if hicon != 0 {
            DestroyIcon(hicon);
        }
        res
    };
    if let Ok(mut c) = cache().lock() {
        c.insert(key, uri.clone());
    }
    uri
}

pub fn extract_dll_icon(dll_path: &str, index: i32) -> String {
    extract_dll_icon_sized(dll_path, index, 64)
}

/// Reads Microsoft's official Windows 11 Start Logo SVG directly from Windows SystemApps when available.
pub fn load_official_windows_logo_uri() -> String {
    let candidates = [
        r"C:\Windows\SystemApps\MicrosoftWindows.Client.Core_cw5n1h2txyewy\Icons\WindowsLogo.svg",
    ];
    for p in candidates {
        if let Ok(bytes) = fs::read(p) {
            if !bytes.is_empty() {
                return format!("data:image/svg+xml;base64,{}", base64_encode(&bytes));
            }
        }
    }
    String::new()
}
