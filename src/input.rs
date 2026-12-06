use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicIsize, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

use crate::icons;

const GWLP_WNDPROC: i32 = -4;
const WM_KEYDOWN: u32 = 0x0100;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_RBUTTONUP: u32 = 0x0205;
const WM_MOUSEWHEEL: u32 = 0x020A;

const VK_BACK: i32 = 0x08;
const VK_RETURN: i32 = 0x0D;
const VK_SHIFT: i32 = 0x10;
const VK_CONTROL: i32 = 0x11;
const VK_MENU: i32 = 0x12;
const VK_ESCAPE: i32 = 0x1B;
const VK_DELETE: i32 = 0x2E;
const VK_F2: i32 = 0x71;
const VK_F5: i32 = 0x74;

const SRCCOPY: u32 = 0x00CC_0020;
const PS_SOLID: i32 = 0;
const NULL_BRUSH: i32 = 5;
const TRANSPARENT: i32 = 1;
const DT_SINGLELINE: u32 = 0x0020;
const DT_VCENTER: u32 = 0x0004;
const DT_CENTER: u32 = 0x0001;
const DT_LEFT: u32 = 0x0000;
const DT_END_ELLIPSIS: u32 = 0x8000;
const FW_NORMAL: i32 = 400;
const FW_SEMIBOLD: i32 = 600;
const CLEARTYPE_QUALITY: u32 = 5;

#[repr(C)]
#[derive(Clone, Copy)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
struct BlendFunction {
    blend_op: u8,
    blend_flags: u8,
    source_constant_alpha: u8,
    alpha_format: u8,
}

#[link(name = "user32")]
extern "system" {
    fn FindWindowW(lp_class_name: *const u16, lp_window_name: *const u16) -> isize;
    fn SetWindowLongPtrW(hwnd: isize, n_index: i32, dw_new_long: isize) -> isize;
    fn CallWindowProcW(
        lp_prev_wnd_func: isize,
        hwnd: isize,
        msg: u32,
        w_param: usize,
        l_param: isize,
    ) -> isize;
    fn GetAsyncKeyState(v_key: i32) -> i16;
    fn GetCursorPos(lp_point: *mut Point) -> i32;
    fn ScreenToClient(hwnd: isize, lp_point: *mut Point) -> i32;
    fn GetClientRect(hwnd: isize, lp_rect: *mut Rect) -> i32;
    fn GetDpiForWindow(hwnd: isize) -> u32;
    fn GetDoubleClickTime() -> u32;
    fn GetDC(hwnd: isize) -> isize;
    fn ReleaseDC(hwnd: isize, hdc: isize) -> i32;
    fn SetCapture(hwnd: isize) -> isize;
    fn ReleaseCapture() -> i32;
    fn InvalidateRect(hwnd: isize, lp_rect: *const Rect, b_erase: i32) -> i32;
    fn FillRect(hdc: isize, lprc: *const Rect, hbr: isize) -> i32;
    fn DrawTextW(hdc: isize, lpch_text: *const u16, cch_text: i32, lprc: *mut Rect, format: u32) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetTickCount64() -> u64;
    fn LoadLibraryW(lp_lib_file_name: *const u16) -> isize;
    fn GetProcAddress(h_module: isize, lp_proc_name: *const u8) -> isize;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(hdc: isize) -> isize;
    fn DeleteDC(hdc: isize) -> i32;
    fn CreateCompatibleBitmap(hdc: isize, cx: i32, cy: i32) -> isize;
    fn SelectObject(hdc: isize, h: isize) -> isize;
    fn DeleteObject(h: isize) -> i32;
    fn BitBlt(
        hdc: isize,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        hdc_src: isize,
        x1: i32,
        y1: i32,
        rop: u32,
    ) -> i32;
    fn CreateSolidBrush(color: u32) -> isize;
    fn CreatePen(i_style: i32, c_width: i32, color: u32) -> isize;
    fn GetStockObject(i: i32) -> isize;
    fn Rectangle(hdc: isize, left: i32, top: i32, right: i32, bottom: i32) -> i32;
    fn RoundRect(hdc: isize, left: i32, top: i32, right: i32, bottom: i32, w: i32, h: i32) -> i32;
    fn Ellipse(hdc: isize, left: i32, top: i32, right: i32, bottom: i32) -> i32;
    fn SetBkMode(hdc: isize, mode: i32) -> i32;
    fn SetTextColor(hdc: isize, color: u32) -> u32;
    fn CreateFontW(
        c_height: i32,
        c_width: i32,
        c_escapement: i32,
        c_orientation: i32,
        c_weight: i32,
        b_italic: u32,
        b_underline: u32,
        b_strike_out: u32,
        i_char_set: u32,
        i_out_precision: u32,
        i_clip_precision: u32,
        i_quality: u32,
        i_pitch_and_family: u32,
        psz_face_name: *const u16,
    ) -> isize;
}

unsafe fn dyn_alpha_blend(
    hdc_dest: isize,
    x_origin_dest: i32,
    y_origin_dest: i32,
    w_dest: i32,
    h_dest: i32,
    hdc_src: isize,
    x_origin_src: i32,
    y_origin_src: i32,
    w_src: i32,
    h_src: i32,
    ftn: BlendFunction,
) -> bool {
    type FnType = unsafe extern "system" fn(isize, i32, i32, i32, i32, isize, i32, i32, i32, i32, BlendFunction) -> i32;
    static FN_PTR: AtomicIsize = AtomicIsize::new(-1);
    let mut ptr = FN_PTR.load(Ordering::Relaxed);
    if ptr == -1 {
        let lib = icons::to_wide("msimg32.dll");
        let h = LoadLibraryW(lib.as_ptr());
        ptr = if h != 0 { GetProcAddress(h, b"AlphaBlend\0".as_ptr()) } else { 0 };
        FN_PTR.store(ptr, Ordering::Relaxed);
    }
    if ptr == 0 {
        return false;
    }
    let f: FnType = std::mem::transmute(ptr);
    f(hdc_dest, x_origin_dest, y_origin_dest, w_dest, h_dest, hdc_src, x_origin_src, y_origin_src, w_src, h_src, ftn) != 0
}

fn rgb(r: u8, g: u8, b: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

#[derive(Clone)]
struct HitItem {
    full: String,
    name: String,
    is_dir: bool,
    idx: usize,
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
}

#[derive(Clone)]
struct DropTarget {
    path: String,
    label: String,
    is_recycle: bool,
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
}

#[derive(Default)]
struct ExplorerLayout {
    active: bool,
    can_mod: bool,
    is_pt: bool,
    exp_x: i32,
    exp_y: i32,
    main_w: i32,
    is_grid: bool,
    has_popup: bool,
    scroll_y: i32,
    max_scroll_y: i32,
    selected: Vec<String>,
    items: Vec<HitItem>,
    sidebar: Vec<DropTarget>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DragMode {
    None,
    Marquee,
    DragFiles,
}

struct OverlaySession {
    mode: DragMode,
    snap_dc: isize,
    snap_bmp: isize,
    snap_old: isize,
    back_dc: isize,
    back_bmp: isize,
    back_old: isize,
    phys_w: i32,
    phys_h: i32,
    scale: f64,
    start_lx: i32,
    start_ly: i32,
    drag_paths: Vec<String>,
    drag_label: String,
}

impl Default for OverlaySession {
    fn default() -> Self {
        Self {
            mode: DragMode::None,
            snap_dc: 0,
            snap_bmp: 0,
            snap_old: 0,
            back_dc: 0,
            back_bmp: 0,
            back_old: 0,
            phys_w: 0,
            phys_h: 0,
            scale: 1.0,
            start_lx: 0,
            start_ly: 0,
            drag_paths: Vec::new(),
            drag_label: String::new(),
        }
    }
}

impl OverlaySession {
    fn cleanup(&mut self) {
        unsafe {
            if self.snap_dc != 0 {
                if self.snap_old != 0 {
                    SelectObject(self.snap_dc, self.snap_old);
                }
                if self.snap_bmp != 0 {
                    DeleteObject(self.snap_bmp);
                }
                DeleteDC(self.snap_dc);
            }
            if self.back_dc != 0 {
                if self.back_old != 0 {
                    SelectObject(self.back_dc, self.back_old);
                }
                if self.back_bmp != 0 {
                    DeleteObject(self.back_bmp);
                }
                DeleteDC(self.back_dc);
            }
        }
        self.mode = DragMode::None;
        self.snap_dc = 0;
        self.snap_bmp = 0;
        self.snap_old = 0;
        self.back_dc = 0;
        self.back_bmp = 0;
        self.back_old = 0;
        self.drag_paths.clear();
        self.drag_label.clear();
    }

    fn begin(&mut self, hwnd: isize, mode: DragMode, sx: i32, sy: i32, paths: Vec<String>, label: String) {
        self.cleanup();
        let mut cr = Rect { left: 0, top: 0, right: 0, bottom: 0 };
        unsafe {
            GetClientRect(hwnd, &mut cr);
        }
        let pw = (cr.right - cr.left).max(1);
        let ph = (cr.bottom - cr.top).max(1);
        let scale = dpi_scale(hwnd);
        unsafe {
            let hdc = GetDC(hwnd);
            if hdc != 0 {
                let sdc = CreateCompatibleDC(hdc);
                let sbmp = CreateCompatibleBitmap(hdc, pw, ph);
                let sold = SelectObject(sdc, sbmp);
                BitBlt(sdc, 0, 0, pw, ph, hdc, 0, 0, SRCCOPY);

                let bdc = CreateCompatibleDC(hdc);
                let bbmp = CreateCompatibleBitmap(hdc, pw, ph);
                let bold = SelectObject(bdc, bbmp);

                ReleaseDC(hwnd, hdc);

                self.snap_dc = sdc;
                self.snap_bmp = sbmp;
                self.snap_old = sold;
                self.back_dc = bdc;
                self.back_bmp = bbmp;
                self.back_old = bold;
                self.phys_w = pw;
                self.phys_h = ph;
                self.scale = scale;
                self.mode = mode;
                self.start_lx = sx;
                self.start_ly = sy;
                self.drag_paths = paths;
                self.drag_label = label;
            }
        }
    }
}

static TARGET_HWND: AtomicIsize = AtomicIsize::new(0);
static ORIG_WNDPROC: AtomicIsize = AtomicIsize::new(0);
static LBTN_DOWN: AtomicBool = AtomicBool::new(false);
static DOWN_IN_EXPLORER_PANE: AtomicBool = AtomicBool::new(false);
static START_X: AtomicI32 = AtomicI32::new(0);
static START_Y: AtomicI32 = AtomicI32::new(0);
static LAST_CLICK_MS: AtomicU64 = AtomicU64::new(0);
static LAST_CLICK_X: AtomicI32 = AtomicI32::new(-999);
static LAST_CLICK_Y: AtomicI32 = AtomicI32::new(-999);

fn event_queue() -> &'static Mutex<VecDeque<String>> {
    static Q: OnceLock<Mutex<VecDeque<String>>> = OnceLock::new();
    Q.get_or_init(|| Mutex::new(VecDeque::new()))
}

fn layout_state() -> &'static Mutex<ExplorerLayout> {
    static L: OnceLock<Mutex<ExplorerLayout>> = OnceLock::new();
    L.get_or_init(|| Mutex::new(ExplorerLayout::default()))
}

fn overlay_state() -> &'static Mutex<OverlaySession> {
    static O: OnceLock<Mutex<OverlaySession>> = OnceLock::new();
    O.get_or_init(|| Mutex::new(OverlaySession::default()))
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

fn push_event(ev: String) {
    if let Ok(mut q) = event_queue().lock() {
        if q.len() >= 64 {
            q.pop_front();
        }
        q.push_back(ev);
    }
}

fn dpi_scale(hwnd: isize) -> f64 {
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    if dpi >= 96 {
        dpi as f64 / 96.0
    } else {
        1.0
    }
}

fn live_explorer_origin(hwnd: isize) -> (i32, i32) {
    let mut cr = Rect { left: 0, top: 0, right: 0, bottom: 0 };
    unsafe {
        GetClientRect(hwnd, &mut cr);
    }
    let scale = dpi_scale(hwnd);
    let log_w = ((cr.right - cr.left) as f64 / scale).round() as i32;
    let log_h = ((cr.bottom - cr.top) as f64 / scale).round() as i32;
    (((log_w - 1040) / 2).max(0), (((log_h - 48) - 720) / 2).max(0))
}

fn cursor_client_logical(hwnd: isize) -> (i32, i32) {
    let mut pt = Point { x: 0, y: 0 };
    unsafe {
        GetCursorPos(&mut pt);
        ScreenToClient(hwnd, &mut pt);
    }
    let s = dpi_scale(hwnd);
    ((pt.x as f64 / s).round() as i32, (pt.y as f64 / s).round() as i32)
}

fn lparam_xy(hwnd: isize, l_param: isize) -> (i32, i32) {
    let px = (l_param as i16) as i32;
    let py = ((l_param >> 16) as i16) as i32;
    let scale = dpi_scale(hwnd);
    ((px as f64 / scale).round() as i32, (py as f64 / scale).round() as i32)
}

fn is_key_down(vk: i32) -> bool {
    unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 }
}

unsafe fn draw_alpha_rect(hdc: isize, x: i32, y: i32, w: i32, h: i32, color: u32, alpha: u8) {
    if w <= 0 || h <= 0 {
        return;
    }
    let mdc = CreateCompatibleDC(hdc);
    let bmp = CreateCompatibleBitmap(hdc, 1, 1);
    let old = SelectObject(mdc, bmp);
    let br = CreateSolidBrush(color);
    let r = Rect { left: 0, top: 0, right: 1, bottom: 1 };
    FillRect(mdc, &r, br);
    DeleteObject(br);
    let bf = BlendFunction {
        blend_op: 0, // AC_SRC_OVER
        blend_flags: 0,
        source_constant_alpha: alpha,
        alpha_format: 0,
    };
    let _ = dyn_alpha_blend(hdc, x, y, w, h, mdc, 0, 0, 1, 1, bf);
    SelectObject(mdc, old);
    DeleteObject(bmp);
    DeleteDC(mdc);
}

unsafe fn draw_border_rect(hdc: isize, x: i32, y: i32, w: i32, h: i32, color: u32, thickness: i32) {
    if w <= 0 || h <= 0 {
        return;
    }
    let pen = CreatePen(PS_SOLID, thickness, color);
    let old_pen = SelectObject(hdc, pen);
    let old_br = SelectObject(hdc, GetStockObject(NULL_BRUSH));
    Rectangle(hdc, x, y, x + w, y + h);
    SelectObject(hdc, old_br);
    SelectObject(hdc, old_pen);
    DeleteObject(pen);
}

fn find_item_at(layout: &ExplorerLayout, lx: i32, ly: i32) -> Option<HitItem> {
    if !layout.can_mod || lx < 232 || lx > 232 + layout.main_w || ly < 130 || ly > 690 {
        return None;
    }
    let sy = ly + layout.scroll_y;
    for it in &layout.items {
        if lx >= it.x1 && lx <= it.x2 && sy >= it.y1 && sy <= it.y2 {
            return Some(it.clone());
        }
    }
    None
}

fn find_marquee_items(layout: &ExplorerLayout, x1: i32, y1: i32, x2: i32, y2: i32) -> Vec<HitItem> {
    let left = x1.min(x2);
    let right = x1.max(x2);
    let top = y1.min(y2) + layout.scroll_y;
    let bottom = y1.max(y2) + layout.scroll_y;
    let mut hits = Vec::new();
    for it in &layout.items {
        if it.x1 <= right && it.x2 >= left && it.y1 <= bottom && it.y2 >= top {
            hits.push(it.clone());
        }
    }
    hits
}

fn find_drop_target(layout: &ExplorerLayout, lx: i32, ly: i32, drag_paths: &[String]) -> Option<DropTarget> {
    // 1. Check sidebar drop targets (Quick Access folders, Recycle Bin, Drives)
    for sb in &layout.sidebar {
        if lx >= sb.x1 && lx <= sb.x2 && ly >= sb.y1 && ly <= sb.y2 {
            return Some(sb.clone());
        }
    }
    // 2. Check folder rows/tiles in the center file pane
    if let Some(it) = find_item_at(layout, lx, ly) {
        if it.is_dir && !drag_paths.iter().any(|p| p.eq_ignore_ascii_case(&it.full)) {
            return Some(DropTarget {
                path: it.full,
                label: it.name,
                is_recycle: false,
                x1: it.x1,
                y1: (it.y1 - layout.scroll_y).max(132),
                x2: it.x2,
                y2: (it.y2 - layout.scroll_y).min(688),
            });
        }
    }
    None
}

fn paint_overlay(hwnd: isize, cur_lx: i32, cur_ly: i32, ctrl: bool) {
    let Ok(ov) = overlay_state().lock() else { return };
    if ov.mode == DragMode::None || ov.back_dc == 0 || ov.snap_dc == 0 {
        return;
    }
    let Ok(layout) = layout_state().lock() else { return };

    let s = ov.scale;
    let to_px = |v: i32| -> i32 { (v as f64 * s).round() as i32 };
    let (ox, oy) = live_explorer_origin(hwnd);

    unsafe {
        // 1. Restore clean background snapshot (0.1ms)
        BitBlt(ov.back_dc, 0, 0, ov.phys_w, ov.phys_h, ov.snap_dc, 0, 0, SRCCOPY);

        if ov.mode == DragMode::Marquee {
            // Clamp marquee to center content pane
            let sx = ov.start_lx.clamp(232, 232 + layout.main_w);
            let sy = ov.start_ly.clamp(132, 688);
            let ex = cur_lx.clamp(232, 232 + layout.main_w);
            let ey = cur_ly.clamp(132, 688);

            // Live-highlight every intersecting file/folder row at 144 FPS!
            let hits = find_marquee_items(&layout, sx, sy, ex, ey);
            for h in &hits {
                let vy1 = (h.y1 - layout.scroll_y).max(160);
                let vy2 = (h.y2 - layout.scroll_y).min(688);
                if vy2 > vy1 {
                    let hx = to_px(ox + h.x1);
                    let hy = to_px(oy + vy1);
                    let hw = to_px(h.x2 - h.x1);
                    let hh = to_px(vy2 - vy1);
                    draw_alpha_rect(ov.back_dc, hx, hy, hw, hh, rgb(0, 120, 212), 42);
                }
            }

            // Draw crisp Windows 11 translucent marquee box
            let rx = to_px(ox + sx.min(ex));
            let ry = to_px(oy + sy.min(ey));
            let rw = to_px((ex - sx).abs()).max(2);
            let rh = to_px((ey - sy).abs()).max(2);
            draw_alpha_rect(ov.back_dc, rx, ry, rw, rh, rgb(0, 120, 212), 52);
            draw_border_rect(ov.back_dc, rx, ry, rw, rh, rgb(0, 120, 212), (1.0 * s).round().max(1.0) as i32);
        } else if ov.mode == DragMode::DragFiles {
            let target = find_drop_target(&layout, cur_lx, cur_ly, &ov.drag_paths);

            // Highlight destination folder / sidebar / Recycle Bin target box!
            if let Some(ref tgt) = target {
                let tx = to_px(ox + tgt.x1);
                let ty = to_px(oy + tgt.y1);
                let tw = to_px(tgt.x2 - tgt.x1);
                let th = to_px(tgt.y2 - tgt.y1);
                let col = if tgt.is_recycle { rgb(218, 38, 38) } else { rgb(0, 120, 212) };
                draw_alpha_rect(ov.back_dc, tx, ty, tw, th, col, 48);
                draw_border_rect(ov.back_dc, tx, ty, tw, th, col, (2.0 * s).round().max(1.0) as i32);
            }

            // Draw smooth Windows 11 Floating Drag & Drop Ghost Card right beside cursor!
            let gx = to_px((ox + cur_lx + 16).clamp(8, (ov.phys_w as f64 / s) as i32 - 240));
            let gy = to_px((oy + cur_ly + 14).clamp(8, (ov.phys_h as f64 / s) as i32 - 78));
            let card_w = to_px(228);
            let card_h = to_px(if target.is_some() { 58 } else { 36 });
            let rad = to_px(8);

            // Soft translucent drop shadow
            draw_alpha_rect(ov.back_dc, gx + to_px(2), gy + to_px(3), card_w, card_h, rgb(15, 23, 42), 36);

            // Crisp translucent white rounded ghost card
            let br_bg = CreateSolidBrush(rgb(252, 253, 255));
            let pen_bg = CreatePen(PS_SOLID, (1.0 * s).round().max(1.0) as i32, rgb(0, 120, 212));
            let ob = SelectObject(ov.back_dc, br_bg);
            let op = SelectObject(ov.back_dc, pen_bg);
            RoundRect(ov.back_dc, gx, gy, gx + card_w, gy + card_h, rad, rad);
            SelectObject(ov.back_dc, ob);
            SelectObject(ov.back_dc, op);
            DeleteObject(br_bg);
            DeleteObject(pen_bg);

            // Item count badge circle on left
            let bx = gx + to_px(10);
            let by = gy + to_px(7);
            let bsz = to_px(22);
            let badge_col = if target.as_ref().map(|t| t.is_recycle).unwrap_or(false) {
                rgb(196, 43, 28)
            } else if ctrl {
                rgb(16, 124, 16)
            } else {
                rgb(0, 120, 212)
            };
            let br_badge = CreateSolidBrush(badge_col);
            let pen_badge = CreatePen(PS_SOLID, 1, badge_col);
            let ob2 = SelectObject(ov.back_dc, br_badge);
            let op2 = SelectObject(ov.back_dc, pen_badge);
            Ellipse(ov.back_dc, bx, by, bx + bsz, by + bsz);
            SelectObject(ov.back_dc, ob2);
            SelectObject(ov.back_dc, op2);
            DeleteObject(br_badge);
            DeleteObject(pen_badge);

            let face = icons::to_wide("Segoe UI");
            let font_bold = CreateFontW(
                -to_px(12), 0, 0, 0, FW_SEMIBOLD, 0, 0, 0, 1, 0, 0, CLEARTYPE_QUALITY, 0, face.as_ptr(),
            );
            let font_reg = CreateFontW(
                -to_px(11), 0, 0, 0, FW_NORMAL, 0, 0, 0, 1, 0, 0, CLEARTYPE_QUALITY, 0, face.as_ptr(),
            );
            SetBkMode(ov.back_dc, TRANSPARENT);

            // Count number inside badge
            let old_font = SelectObject(ov.back_dc, font_bold);
            SetTextColor(ov.back_dc, rgb(255, 255, 255));
            let count_txt = icons::to_wide(&ov.drag_paths.len().to_string());
            let mut br_rc = Rect { left: bx, top: by, right: bx + bsz, bottom: by + bsz };
            DrawTextW(ov.back_dc, count_txt.as_ptr(), -1, &mut br_rc, DT_SINGLELINE | DT_CENTER | DT_VCENTER);

            // Dragged filename / summary
            SetTextColor(ov.back_dc, rgb(27, 27, 27));
            let title_w = icons::to_wide(&ov.drag_label);
            let mut tr_rc = Rect {
                left: bx + bsz + to_px(8),
                top: gy + to_px(6),
                right: gx + card_w - to_px(10),
                bottom: gy + to_px(29),
            };
            DrawTextW(ov.back_dc, title_w.as_ptr(), -1, &mut tr_rc, DT_SINGLELINE | DT_LEFT | DT_VCENTER | DT_END_ELLIPSIS);

            // Action pill line ("Mover para Downloads" / "+ Copiar para ..." / "Mover para Lixeira")
            if let Some(ref tgt) = target {
                SelectObject(ov.back_dc, font_reg);
                SetTextColor(ov.back_dc, badge_col);
                let action_str = if tgt.is_recycle {
                    if layout.is_pt { format!("\u{2715} Mover para {}", tgt.label) } else { format!("\u{2715} Move to {}", tgt.label) }
                } else if ctrl {
                    if layout.is_pt { format!("+ Copiar para {}", tgt.label) } else { format!("+ Copy to {}", tgt.label) }
                } else {
                    if layout.is_pt { format!("\u{2192} Mover para {}", tgt.label) } else { format!("\u{2192} Move to {}", tgt.label) }
                };
                let act_w = icons::to_wide(&action_str);
                let mut ar_rc = Rect {
                    left: gx + to_px(12),
                    top: gy + to_px(32),
                    right: gx + card_w - to_px(10),
                    bottom: gy + card_h - to_px(5),
                };
                DrawTextW(ov.back_dc, act_w.as_ptr(), -1, &mut ar_rc, DT_SINGLELINE | DT_LEFT | DT_VCENTER | DT_END_ELLIPSIS);
            }

            SelectObject(ov.back_dc, old_font);
            DeleteObject(font_bold);
            DeleteObject(font_reg);
        }

        // 2. Single atomic blit to window DC -> 0% flicker, 144 FPS!
        let hdc = GetDC(hwnd);
        if hdc != 0 {
            BitBlt(hdc, 0, 0, ov.phys_w, ov.phys_h, ov.back_dc, 0, 0, SRCCOPY);
            ReleaseDC(hwnd, hdc);
        }
    }
}

unsafe extern "system" fn subclass_proc(
    hwnd: isize,
    msg: u32,
    w_param: usize,
    l_param: isize,
) -> isize {
    match msg {
        WM_MOUSEWHEEL => {
            let delta = ((w_param >> 16) as i16) as f64 / 120.0;
            let (cx, cy) = cursor_client_logical(hwnd);
            let (ox, oy) = live_explorer_origin(hwnd);
            if let Ok(mut layout) = layout_state().lock() {
                if layout.active && layout.can_mod && !layout.has_popup {
                    let lx = cx - ox;
                    let ly = cy - oy;
                    if lx >= 232 && lx <= 232 + layout.main_w && ly >= 130 && ly <= 690 {
                        // Match aura-pal-win32 scroll speed (40px per wheel detent)
                        let next = (layout.scroll_y - (delta * 40.0).round() as i32)
                            .clamp(0, layout.max_scroll_y.max(0));
                        layout.scroll_y = next;
                    }
                }
            }
        }
        WM_RBUTTONUP => {
            let (x, y) = lparam_xy(hwnd, l_param);
            let (ox, oy) = live_explorer_origin(hwnd);
            let sy = layout_state().lock().map(|l| l.scroll_y).unwrap_or(0);
            push_event(format!(
                "{{\"type\":\"rclick\",\"x\":{},\"y\":{},\"expX\":{},\"expY\":{},\"scrollY\":{}}}",
                x, y, ox, oy, sy
            ));
        }
        WM_LBUTTONDOWN => {
            let (x, y) = lparam_xy(hwnd, l_param);
            let (ox, oy) = live_explorer_origin(hwnd);
            LBTN_DOWN.store(true, Ordering::SeqCst);
            START_X.store(x, Ordering::SeqCst);
            START_Y.store(y, Ordering::SeqCst);

            let in_pane = layout_state()
                .lock()
                .map(|l| {
                    if !l.active || !l.can_mod || l.has_popup {
                        return false;
                    }
                    let lx = x - ox;
                    let ly = y - oy;
                    let top_bound = if l.is_grid { 132 } else { 160 };
                    lx >= 232 && lx <= 232 + l.main_w && ly >= top_bound && ly <= 690
                })
                .unwrap_or(false);
            DOWN_IN_EXPLORER_PANE.store(in_pane, Ordering::SeqCst);
            if in_pane {
                // Handle file-pane clicks/dblclicks/drags natively -> zero competition with Ract parent onClick!
                return 0;
            }
        }
        WM_MOUSEMOVE => {
            if LBTN_DOWN.load(Ordering::SeqCst) && DOWN_IN_EXPLORER_PANE.load(Ordering::SeqCst) {
                let (x, y) = lparam_xy(hwnd, l_param);
                let sx = START_X.load(Ordering::SeqCst);
                let sy = START_Y.load(Ordering::SeqCst);
                let ctrl = is_key_down(VK_CONTROL);

                let (exp_x, exp_y) = live_explorer_origin(hwnd);
                let cur_mode = overlay_state().lock().map(|o| o.mode).unwrap_or(DragMode::None);

                if cur_mode == DragMode::None && ((x - sx).abs() > 5 || (y - sy).abs() > 5) {
                    let slx = sx - exp_x;
                    let sly = sy - exp_y;
                    let init_info = layout_state().lock().ok().map(|l| {
                        let hit = find_item_at(&l, slx, sly);
                        // In Details view, dragging on filename/icon column (lx < 540) drags the file;
                        // dragging on empty right columns or empty space draws the Marquee box!
                        let start_drag = hit.as_ref().map(|_h| l.is_grid || slx < 540).unwrap_or(false);
                        if start_drag {
                            let h = hit.unwrap();
                            let paths = if l.selected.iter().any(|p| p.eq_ignore_ascii_case(&h.full)) {
                                l.selected.clone()
                            } else {
                                vec![h.full.clone()]
                            };
                            let label = if paths.len() > 1 {
                                format!(
                                    "{} {}",
                                    paths.len(),
                                    if l.is_pt { "itens" } else { "items" }
                                )
                            } else {
                                h.name
                            };
                            (DragMode::DragFiles, paths, label)
                        } else {
                            (DragMode::Marquee, Vec::new(), String::new())
                        }
                    });

                    if let Some((mode, paths, label)) = init_info {
                        if let Ok(mut ov) = overlay_state().lock() {
                            ov.begin(hwnd, mode, slx, sly, paths, label);
                        }
                        SetCapture(hwnd);
                    }
                }

                let active_mode = overlay_state().lock().map(|o| o.mode).unwrap_or(DragMode::None);
                if active_mode != DragMode::None {
                    paint_overlay(hwnd, x - exp_x, y - exp_y, ctrl);
                    return 0;
                }
            }
        }
        WM_LBUTTONUP => {
            let was_down = LBTN_DOWN.swap(false, Ordering::SeqCst);
            let was_in_pane = DOWN_IN_EXPLORER_PANE.swap(false, Ordering::SeqCst);
            if was_down && was_in_pane {
                let (x, y) = lparam_xy(hwnd, l_param);
                let ctrl = is_key_down(VK_CONTROL);
                let shift = is_key_down(VK_SHIFT);

                let finished = {
                    let mut ov = overlay_state().lock().ok();
                    if let Some(ref mut o) = ov {
                        if o.mode != DragMode::None {
                            let res = (o.mode, o.start_lx, o.start_ly, o.drag_paths.clone());
                            o.cleanup();
                            Some(res)
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                };

                if let Some((mode, slx, sly, drag_paths)) = finished {
                    ReleaseCapture();
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                    let (ox, oy) = live_explorer_origin(hwnd);
                    if let Ok(layout) = layout_state().lock() {
                        let lx = x - ox;
                        let ly = y - oy;
                        if mode == DragMode::Marquee {
                            let hits = find_marquee_items(&layout, slx, sly, lx, ly);
                            let arr: Vec<String> = hits
                                .into_iter()
                                .map(|h| format!("\"{}\"", json_escape(&h.full)))
                                .collect();
                            push_event(format!(
                                "{{\"type\":\"marquee_done\",\"paths\":[{}]}}",
                                arr.join(",")
                            ));
                        } else if mode == DragMode::DragFiles {
                            if let Some(tgt) = find_drop_target(&layout, lx, ly, &drag_paths) {
                                let arr: Vec<String> = drag_paths
                                    .into_iter()
                                    .map(|p| format!("\"{}\"", json_escape(&p)))
                                    .collect();
                                push_event(format!(
                                    "{{\"type\":\"drop_done\",\"paths\":[{}],\"targetPath\":\"{}\",\"isRecycle\":{},\"copy\":{}}}",
                                    arr.join(","),
                                    json_escape(&tgt.path),
                                    tgt.is_recycle,
                                    ctrl
                                ));
                            }
                        }
                    }
                    return 0;
                }

                // Pure click or native double-click inside file pane!
                let (ox, oy) = live_explorer_origin(hwnd);
                if let Ok(layout) = layout_state().lock() {
                    let lx = x - ox;
                    let ly = y - oy;
                    let now = GetTickCount64();
                    let dbl_ms = GetDoubleClickTime() as u64;
                    let prev_ms = LAST_CLICK_MS.swap(now, Ordering::SeqCst);
                    let prev_x = LAST_CLICK_X.swap(x, Ordering::SeqCst);
                    let prev_y = LAST_CLICK_Y.swap(y, Ordering::SeqCst);
                    let is_dbl = !ctrl
                        && !shift
                        && now.saturating_sub(prev_ms) <= dbl_ms
                        && (x - prev_x).abs() <= 6
                        && (y - prev_y).abs() <= 6;

                    if let Some(hit) = find_item_at(&layout, lx, ly) {
                        if is_dbl {
                            LAST_CLICK_MS.store(0, Ordering::SeqCst);
                            push_event(format!(
                                "{{\"type\":\"dblclick\",\"path\":\"{}\",\"isDir\":{}}}",
                                json_escape(&hit.full),
                                hit.is_dir
                            ));
                        } else {
                            push_event(format!(
                                "{{\"type\":\"click\",\"path\":\"{}\",\"idx\":{},\"ctrl\":{},\"shift\":{}}}",
                                json_escape(&hit.full),
                                hit.idx,
                                ctrl,
                                shift
                            ));
                        }
                    } else {
                        push_event("{\"type\":\"bg_click\"}".to_string());
                    }
                }
                return 0;
            }
        }
        WM_KEYDOWN => {
            let vk = w_param as i32;
            let ctrl = is_key_down(VK_CONTROL);
            let shift = is_key_down(VK_SHIFT);
            let alt = is_key_down(VK_MENU);
            let key_name: Option<&str> = match vk {
                0x41 if ctrl => Some("Ctrl+A"),
                0x43 if ctrl => Some("Ctrl+C"),
                0x58 if ctrl => Some("Ctrl+X"),
                0x56 if ctrl => Some("Ctrl+V"),
                0x5A if ctrl => Some("Ctrl+Z"),
                VK_DELETE if shift => Some("Shift+Delete"),
                VK_DELETE => Some("Delete"),
                VK_F2 => Some("F2"),
                VK_F5 => Some("F5"),
                VK_ESCAPE => Some("Escape"),
                VK_RETURN => Some("Enter"),
                VK_BACK => Some("Backspace"),
                0x25 if alt => Some("Alt+Left"),
                _ => None,
            };
            if let Some(k) = key_name {
                push_event(format!("{{\"type\":\"key\",\"key\":\"{}\"}}", k));
            }
        }
        _ => {}
    }

    let orig = ORIG_WNDPROC.load(Ordering::SeqCst);
    if orig != 0 {
        CallWindowProcW(orig, hwnd, msg, w_param, l_param)
    } else {
        0
    }
}

pub fn spawn_input_hook() {
    std::thread::spawn(|| {
        let title: Vec<u16> = "PicoShell\0".encode_utf16().collect();
        for _ in 0..160 {
            let hwnd = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
            if hwnd != 0 {
                TARGET_HWND.store(hwnd, Ordering::SeqCst);
                let prev = unsafe {
                    SetWindowLongPtrW(hwnd, GWLP_WNDPROC, subclass_proc as *const () as isize)
                };
                if prev != 0 {
                    ORIG_WNDPROC.store(prev, Ordering::SeqCst);
                }
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
    });
}

// Lightweight JSON parsers for Explorer layout sync
fn parse_i32_field(s: &str, key: &str, default: i32) -> i32 {
    let needle = format!("\"{}\":", key);
    let Some(pos) = s.find(&needle) else { return default };
    let rest = s[pos + needle.len()..].trim_start();
    let end = rest
        .find(|c: char| !c.is_ascii_digit() && c != '-')
        .unwrap_or(rest.len());
    rest[..end].parse::<i32>().unwrap_or(default)
}

fn parse_bool_field(s: &str, key: &str) -> bool {
    let needle = format!("\"{}\":", key);
    let Some(pos) = s.find(&needle) else { return false };
    s[pos + needle.len()..].trim_start().starts_with("true")
}

fn parse_str_field(s: &str, key: &str) -> String {
    let needle = format!("\"{}\":\"", key);
    let Some(pos) = s.find(&needle) else { return String::new() };
    let mut out = String::new();
    let mut chars = s[pos + needle.len()..].chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(n) = chars.next() {
                match n {
                    '\\' => out.push('\\'),
                    '"' => out.push('"'),
                    'n' => out.push('\n'),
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

fn extract_json_array_slice<'a>(s: &'a str, key: &str) -> &'a str {
    let needle = format!("\"{}\":[", key);
    let Some(start) = s.find(&needle) else { return "" };
    let body = &s[start + needle.len()..];
    let mut depth = 1i32;
    let mut in_str = false;
    let mut esc = false;
    for (i, ch) in body.char_indices() {
        if in_str {
            if esc {
                esc = false;
            } else if ch == '\\' {
                esc = true;
            } else if ch == '"' {
                in_str = false;
            }
        } else {
            match ch {
                '"' => in_str = true,
                '[' => depth += 1,
                ']' => {
                    depth -= 1;
                    if depth == 0 {
                        return &body[..i];
                    }
                }
                _ => {}
            }
        }
    }
    ""
}

fn split_json_objects(arr_slice: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut in_str = false;
    let mut esc = false;
    let mut obj_start = 0usize;
    for (i, ch) in arr_slice.char_indices() {
        if in_str {
            if esc {
                esc = false;
            } else if ch == '\\' {
                esc = true;
            } else if ch == '"' {
                in_str = false;
            }
        } else {
            match ch {
                '"' => in_str = true,
                '{' => {
                    if depth == 0 {
                        obj_start = i;
                    }
                    depth += 1;
                }
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        out.push(&arr_slice[obj_start..=i]);
                    }
                }
                _ => {}
            }
        }
    }
    out
}

fn parse_str_array(arr_slice: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut in_str = false;
    let mut esc = false;
    let mut cur = String::new();
    for ch in arr_slice.chars() {
        if !in_str {
            if ch == '"' {
                in_str = true;
                cur.clear();
            }
        } else if esc {
            esc = false;
            match ch {
                '\\' => cur.push('\\'),
                '"' => cur.push('"'),
                other => cur.push(other),
            }
        } else if ch == '\\' {
            esc = true;
        } else if ch == '"' {
            in_str = false;
            out.push(cur.clone());
        } else {
            cur.push(ch);
        }
    }
    out
}

/// Syncs Explorer's visible layout rects & selection to Rust so clicks, double-clicks,
/// 144 FPS marquee, and animated Drag & Drop hit-test with 100% accuracy!
pub fn update_explorer_layout(body: &str) -> String {
    if let Ok(mut l) = layout_state().lock() {
        let reset_scroll = parse_bool_field(body, "resetScroll");
        l.active = parse_bool_field(body, "active");
        l.can_mod = parse_bool_field(body, "canMod");
        l.is_pt = parse_bool_field(body, "isPt");
        l.exp_x = parse_i32_field(body, "expX", 70);
        l.exp_y = parse_i32_field(body, "expY", 46);
        l.main_w = parse_i32_field(body, "mainW", 806);
        l.is_grid = parse_bool_field(body, "isGrid");
        l.has_popup = parse_bool_field(body, "hasPopup");
        l.max_scroll_y = parse_i32_field(body, "maxScrollY", 0);
        if reset_scroll {
            l.scroll_y = 0;
        } else {
            l.scroll_y = l.scroll_y.clamp(0, l.max_scroll_y.max(0));
        }

        l.selected = parse_str_array(extract_json_array_slice(body, "selected"));

        let items_slice = extract_json_array_slice(body, "items");
        let mut items = Vec::new();
        for (idx, obj) in split_json_objects(items_slice).into_iter().enumerate() {
            items.push(HitItem {
                full: parse_str_field(obj, "full"),
                name: parse_str_field(obj, "name"),
                is_dir: parse_bool_field(obj, "isDir"),
                idx,
                x1: parse_i32_field(obj, "x1", 0),
                y1: parse_i32_field(obj, "y1", 0),
                x2: parse_i32_field(obj, "x2", 0),
                y2: parse_i32_field(obj, "y2", 0),
            });
        }
        l.items = items;

        let sb_slice = extract_json_array_slice(body, "sidebar");
        let mut sidebar = Vec::new();
        for obj in split_json_objects(sb_slice) {
            sidebar.push(DropTarget {
                path: parse_str_field(obj, "path"),
                label: parse_str_field(obj, "label"),
                is_recycle: parse_bool_field(obj, "isRecycle"),
                x1: parse_i32_field(obj, "x1", 0),
                y1: parse_i32_field(obj, "y1", 0),
                x2: parse_i32_field(obj, "x2", 0),
                y2: parse_i32_field(obj, "y2", 0),
            });
        }
        l.sidebar = sidebar;
    }
    "{\"ok\":true}".to_string()
}

pub fn query_mods_json() -> String {
    let ctrl = is_key_down(VK_CONTROL);
    let shift = is_key_down(VK_SHIFT);
    let alt = is_key_down(VK_MENU);
    let hwnd = TARGET_HWND.load(Ordering::SeqCst);
    let (cx, cy) = if hwnd != 0 {
        let mut pt = Point { x: 0, y: 0 };
        unsafe {
            GetCursorPos(&mut pt);
            ScreenToClient(hwnd, &mut pt);
        }
        let s = dpi_scale(hwnd);
        ((pt.x as f64 / s).round() as i32, (pt.y as f64 / s).round() as i32)
    } else {
        (0, 0)
    };
    format!(
        "{{\"ctrl\":{},\"shift\":{},\"alt\":{},\"x\":{},\"y\":{}}}",
        ctrl, shift, alt, cx, cy
    )
}

pub fn drain_events_json() -> String {
    let mut items = Vec::new();
    if let Ok(mut q) = event_queue().lock() {
        while let Some(ev) = q.pop_front() {
            items.push(ev);
        }
    }
    format!("[{}]", items.join(","))
}
