//! Helper Win32 untuk "minim ke tray" yang tetap menjaga event loop hidup,
//! serta popup peringatan desktop mandiri bergaya Material Design 3 yang
//! otomatis mengikuti mode Terang/Gelap, palet warna, dan jenis font aktif.

#![cfg(windows)]

use crate::theme::{ThemeConfig, ThemeFont};
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::Once;

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

impl Rect {
    fn contains(self, x: i32, y: i32) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
struct WndClassW {
    style: u32,
    lpfn_wnd_proc: Option<unsafe extern "system" fn(isize, u32, usize, isize) -> isize>,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: isize,
    h_icon: isize,
    h_cursor: isize,
    hbr_background: isize,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
}

#[repr(C)]
#[derive(Default)]
struct Msg {
    hwnd: isize,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    pt_x: i32,
    pt_y: i32,
}

#[repr(C)]
struct PaintStruct {
    hdc: isize,
    f_erase: i32,
    rc_paint: Rect,
    f_restore: i32,
    f_inc_update: i32,
    rgb_reserved: [u8; 32],
}

#[repr(C)]
struct TrackMouseEventStruct {
    cb_size: u32,
    dw_flags: u32,
    hwnd_track: isize,
    dw_hover_time: u32,
}

#[link(name = "user32")]
extern "system" {
    fn GetWindowRect(hwnd: isize, rect: *mut Rect) -> i32;
    fn GetClientRect(hwnd: isize, rect: *mut Rect) -> i32;
    fn GetWindowLongPtrW(hwnd: isize, index: i32) -> isize;
    fn SetWindowLongPtrW(hwnd: isize, index: i32, value: isize) -> isize;
    fn SetWindowPos(
        hwnd: isize,
        after: isize,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        flags: u32,
    ) -> i32;
    fn ShowWindow(hwnd: isize, cmd_show: i32) -> i32;
    fn UpdateWindow(hwnd: isize) -> i32;
    fn IsIconic(hwnd: isize) -> i32;
    fn BringWindowToTop(hwnd: isize) -> i32;
    fn SetForegroundWindow(hwnd: isize) -> i32;
    fn DestroyWindow(hwnd: isize) -> i32;
    fn RegisterClassW(wc: *const WndClassW) -> u16;
    fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: isize,
        menu: isize,
        instance: isize,
        param: *mut std::ffi::c_void,
    ) -> isize;
    fn DefWindowProcW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize;
    fn PostMessageW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> i32;
    fn GetMessageW(msg: *mut Msg, hwnd: isize, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> isize;
    fn PostQuitMessage(exit_code: i32);
    fn BeginPaint(hwnd: isize, ps: *mut PaintStruct) -> isize;
    fn EndPaint(hwnd: isize, ps: *const PaintStruct) -> i32;
    fn FillRect(hdc: isize, rect: *const Rect, brush: isize) -> i32;
    fn DrawTextW(hdc: isize, text: *const u16, len: i32, rect: *mut Rect, format: u32) -> i32;
    fn SystemParametersInfoW(action: u32, param: u32, pv_param: *mut Rect, win_ini: u32) -> i32;
    fn LoadCursorW(instance: isize, cursor_name: *const u16) -> isize;
    fn SetCursor(cursor: isize) -> isize;
    fn GetDC(hwnd: isize) -> isize;
    fn ReleaseDC(hwnd: isize, hdc: isize) -> i32;
    fn InvalidateRect(hwnd: isize, rect: *const Rect, erase: i32) -> i32;
    fn TrackMouseEvent(tme: *mut TrackMouseEventStruct) -> i32;
    fn ScreenToClient(hwnd: isize, pt: *mut Point) -> i32;
    fn AllowSetForegroundWindow(process_id: u32) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateFontW(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strikeout: u32,
        charset: u32,
        out_precision: u32,
        clip_precision: u32,
        quality: u32,
        pitch_and_family: u32,
        face_name: *const u16,
    ) -> isize;
    fn CreateSolidBrush(color: u32) -> isize;
    fn CreatePen(style: i32, width: i32, color: u32) -> isize;
    fn SelectObject(hdc: isize, obj: isize) -> isize;
    fn DeleteObject(obj: isize) -> i32;
    fn SetBkMode(hdc: isize, mode: i32) -> i32;
    fn SetTextColor(hdc: isize, color: u32) -> u32;
    fn GetDeviceCaps(hdc: isize, index: i32) -> i32;
    fn RoundRect(
        hdc: isize,
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
        width: i32,
        height: i32,
    ) -> i32;
    fn MoveToEx(hdc: isize, x: i32, y: i32, prev: *mut Point) -> i32;
    fn LineTo(hdc: isize, x: i32, y: i32) -> i32;
    fn CreateCompatibleDC(hdc: isize) -> isize;
    fn DeleteDC(hdc: isize) -> i32;
    fn CreateDIBSection(
        hdc: isize,
        pbmi: *const BitmapInfo,
        usage: u32,
        ppv_bits: *mut *mut u8,
        h_section: isize,
        offset: u32,
    ) -> isize;
    fn GdiFlush() -> i32;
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
    header: BitmapInfoHeader,
    colors: [u32; 1],
}

#[link(name = "dwmapi")]
extern "system" {
    fn DwmSetWindowAttribute(
        hwnd: isize,
        attr: u32,
        pv_attr: *const std::ffi::c_void,
        cb_attr: u32,
    ) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(module_name: *const u16) -> isize;
    fn GetLastError() -> u32;
    fn CloseHandle(handle: isize) -> i32;
    fn CreateMutexW(
        security_attrs: *mut std::ffi::c_void,
        initial_owner: i32,
        name: *const u16,
    ) -> isize;
    fn CreateEventW(
        security_attrs: *mut std::ffi::c_void,
        manual_reset: i32,
        initial_state: i32,
        name: *const u16,
    ) -> isize;
    fn OpenEventW(desired_access: u32, inherit_handle: i32, name: *const u16) -> isize;
    fn SetEvent(handle: isize) -> i32;
    fn WaitForSingleObject(handle: isize, millis: u32) -> u32;
}

const GWL_STYLE: i32 = -16;
const GWL_EXSTYLE: i32 = -20;
const GWLP_USERDATA: i32 = -21;
const WS_MAXIMIZE: isize = 0x0100_0000;
const WS_EX_TOOLWINDOW: isize = 0x0000_0080;
const WS_EX_APPWINDOW: isize = 0x0004_0000;
const HWND_TOP: isize = 0;
const HWND_TOPMOST: isize = -1;
const HWND_NOTOPMOST: isize = -2;
const SWP_NOSIZE: u32 = 0x0001;
const SWP_NOMOVE: u32 = 0x0002;
const SWP_NOZORDER: u32 = 0x0004;
const SWP_NOACTIVATE: u32 = 0x0010;
const SWP_FRAMECHANGED: u32 = 0x0020;
const SWP_SHOWWINDOW: u32 = 0x0040;
const SW_HIDE: i32 = 0;
const SW_SHOW: i32 = 5;
const SW_SHOWNA: i32 = 8;
const SW_RESTORE: i32 = 9;
const OFFSCREEN_POS: i32 = -32000;
const DEFAULT_RECT: (i32, i32, i32, i32) = (100, 100, 1020, 660);

const CS_DROPSHADOW: u32 = 0x0002_0000;
const WS_POPUP_U32: u32 = 0x8000_0000;
const WS_CLIPCHILDREN_U32: u32 = 0x0200_0000;
const WS_EX_TOPMOST_U32: u32 = 0x0000_0008;
const WS_EX_TOOLWINDOW_U32: u32 = 0x0000_0080;

const WM_DESTROY: u32 = 0x0002;
const WM_PAINT: u32 = 0x000F;
const WM_CLOSE: u32 = 0x0010;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_SETCURSOR: u32 = 0x0020;
const WM_NCDESTROY: u32 = 0x0082;
const WM_NCHITTEST: u32 = 0x0084;
const WM_KEYDOWN: u32 = 0x0100;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_MOUSELEAVE: u32 = 0x02A3;

const HTCLIENT: isize = 1;
const HTCAPTION: isize = 2;
const VK_RETURN: usize = 0x0D;
const VK_ESCAPE: usize = 0x1B;
const TME_LEAVE: u32 = 0x0000_0002;

const SPI_GETWORKAREA: u32 = 0x0030;
const LOGPIXELSY: i32 = 90;
const TRANSPARENT: i32 = 1;
const PS_SOLID: i32 = 0;
const DT_CENTER: u32 = 0x0001;
const DT_VCENTER: u32 = 0x0004;
const DT_WORDBREAK: u32 = 0x0010;
const DT_SINGLELINE: u32 = 0x0020;
const DT_NOPREFIX: u32 = 0x0800;
const CLEARTYPE_QUALITY: u32 = 5;
const DEFAULT_CHARSET: u32 = 1;
const FW_NORMAL: i32 = 400;
const FW_SEMIBOLD: i32 = 600;
const FW_BOLD: i32 = 700;
const IDC_ARROW: usize = 32512;
const IDC_HAND: usize = 32649;

const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
const DWMWA_BORDER_COLOR: u32 = 34;
const DWMWCP_ROUND: u32 = 2;

const ERROR_ALREADY_EXISTS: u32 = 183;
const EVENT_MODIFY_STATE: u32 = 0x0002;
const WAIT_OBJECT_0: u32 = 0;
const INFINITE_MS: u32 = 0xFFFF_FFFF;
const ASFW_ANY: u32 = 0xFFFF_FFFF;
const SINGLE_INSTANCE_MUTEX_NAME: &str = "Local\\BelSekolahSingleInstanceMutex";
const SINGLE_INSTANCE_WAKE_EVENT_NAME: &str = "Local\\BelSekolahShowWindowEvent";

static POPUP_CLASS_ONCE: Once = Once::new();
static WARNING_HWND: AtomicIsize = AtomicIsize::new(0);

/// Penjaga agar hanya satu proses `bel-sekolah.exe` berjalan per sesi user Windows.
/// Jika aplikasi sudah berjalan (termasuk saat tersembunyi di System Tray), instance
/// baru mengirim sinyal bangun agar jendela lama ditampilkan kembali lalu langsung keluar.
pub struct SingleInstanceGuard {
    mutex: isize,
    wake_event: isize,
}

impl SingleInstanceGuard {
    pub fn acquire() -> Option<Self> {
        Self::acquire_named(SINGLE_INSTANCE_MUTEX_NAME, SINGLE_INSTANCE_WAKE_EVENT_NAME)
    }

    pub fn acquire_named(mutex_name: &str, event_name: &str) -> Option<Self> {
        let mutex_w = to_wide(mutex_name);
        let event_w = to_wide(event_name);
        unsafe {
            let mutex = CreateMutexW(std::ptr::null_mut(), 0, mutex_w.as_ptr());
            let last_err = GetLastError();
            if mutex == 0 {
                // Jika pembuatan mutex ditolak (mis. kepemilikan sesi lain), anggap ada instance lain.
                AllowSetForegroundWindow(ASFW_ANY);
                let ev = OpenEventW(EVENT_MODIFY_STATE, 0, event_w.as_ptr());
                if ev != 0 {
                    SetEvent(ev);
                    CloseHandle(ev);
                }
                return None;
            }
            if last_err == ERROR_ALREADY_EXISTS {
                AllowSetForegroundWindow(ASFW_ANY);
                let ev = OpenEventW(EVENT_MODIFY_STATE, 0, event_w.as_ptr());
                let ev = if ev != 0 {
                    ev
                } else {
                    CreateEventW(std::ptr::null_mut(), 0, 0, event_w.as_ptr())
                };
                if ev != 0 {
                    SetEvent(ev);
                    CloseHandle(ev);
                }
                CloseHandle(mutex);
                return None;
            }
            let wake_event = CreateEventW(std::ptr::null_mut(), 0, 0, event_w.as_ptr());
            Some(Self { mutex, wake_event })
        }
    }

    /// Tunggu sinyal dari instance baru (`true` jika dibangunkan, `false` jika handle kosong/gagal).
    pub fn wait_for_wake(&self) -> bool {
        if self.wake_event == 0 {
            return false;
        }
        unsafe { WaitForSingleObject(self.wake_event, INFINITE_MS) == WAIT_OBJECT_0 }
    }

    /// Bangunkan thread listener secara manual (mis. saat aplikasi hendak keluar bersih).
    pub fn signal_wake(&self) {
        if self.wake_event != 0 {
            unsafe {
                SetEvent(self.wake_event);
            }
        }
    }
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        unsafe {
            if self.wake_event != 0 {
                CloseHandle(self.wake_event);
            }
            if self.mutex != 0 {
                CloseHandle(self.mutex);
            }
        }
    }
}

fn is_valid_onscreen_rect((x, y, cx, cy): (i32, i32, i32, i32)) -> bool {
    x > -16000 && y > -16000 && cx >= 200 && cy >= 150
}

fn colorref(c: egui::Color32) -> u32 {
    (c.r() as u32) | ((c.g() as u32) << 8) | ((c.b() as u32) << 16)
}

/// Sembunyikan jendela ke tray. Mengembalikan posisi on-screen aslinya untuk dipulihkan.
pub fn hide_to_tray(hwnd: isize) -> Option<(i32, i32, i32, i32)> {
    unsafe {
        let mut rect = Rect::default();
        let saved = if IsIconic(hwnd) == 0 && GetWindowRect(hwnd, &mut rect) != 0 {
            let r = (
                rect.left,
                rect.top,
                rect.right - rect.left,
                rect.bottom - rect.top,
            );
            is_valid_onscreen_rect(r).then_some(r)
        } else {
            None
        };

        ShowWindow(hwnd, SW_HIDE);
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
        if (style & WS_MAXIMIZE) != 0 {
            SetWindowLongPtrW(hwnd, GWL_STYLE, style & !WS_MAXIMIZE);
        }
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(
            hwnd,
            GWL_EXSTYLE,
            (ex_style & !WS_EX_APPWINDOW) | WS_EX_TOOLWINDOW,
        );
        SetWindowPos(
            hwnd,
            0,
            OFFSCREEN_POS,
            OFFSCREEN_POS,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
        ShowWindow(hwnd, SW_SHOWNA);
        saved
    }
}

/// Tampilkan lagi jendela dari menu tray "Buka", pulihkan tombol taskbar & bawa ke depan.
pub fn show_from_tray(hwnd: isize, saved: Option<(i32, i32, i32, i32)>) {
    unsafe {
        let (x, y, cx, cy) = saved
            .filter(|&r| is_valid_onscreen_rect(r))
            .unwrap_or(DEFAULT_RECT);

        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let is_tool = (ex_style & WS_EX_TOOLWINDOW) != 0;

        if is_tool {
            ShowWindow(hwnd, SW_HIDE);
            SetWindowLongPtrW(
                hwnd,
                GWL_EXSTYLE,
                (ex_style & !WS_EX_TOOLWINDOW) | WS_EX_APPWINDOW,
            );
            SetWindowPos(
                hwnd,
                HWND_TOP,
                x,
                y,
                cx,
                cy,
                SWP_FRAMECHANGED | SWP_SHOWWINDOW,
            );
            ShowWindow(hwnd, SW_SHOW);
        } else {
            if IsIconic(hwnd) != 0 {
                ShowWindow(hwnd, SW_RESTORE);
            } else {
                ShowWindow(hwnd, SW_SHOW);
            }
            let mut cur = Rect::default();
            let on_screen = GetWindowRect(hwnd, &mut cur) != 0
                && is_valid_onscreen_rect((
                    cur.left,
                    cur.top,
                    cur.right - cur.left,
                    cur.bottom - cur.top,
                ));
            if on_screen {
                SetWindowPos(
                    hwnd,
                    HWND_TOP,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
                );
            } else {
                SetWindowPos(
                    hwnd,
                    HWND_TOP,
                    x,
                    y,
                    cx,
                    cy,
                    SWP_FRAMECHANGED | SWP_SHOWWINDOW,
                );
            }
        }

        BringWindowToTop(hwnd);
        if SetForegroundWindow(hwnd) == 0 {
            SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
            );
            SetWindowPos(
                hwnd,
                HWND_NOTOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
            );
            SetForegroundWindow(hwnd);
        }
    }
}

/// Hancurkan window utama agar eframe keluar bersih saat "Keluar" diklik dari tray.
pub fn close_for_quit(hwnd: isize) {
    unsafe {
        DestroyWindow(hwnd);
    }
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn scale_px(px: i32, dpi: i32) -> i32 {
    (px * dpi + 48) / 96
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum HoverTarget {
    None,
    CloseIcon,
    CloseButton,
}

struct PopupData {
    badge: Vec<u16>,
    app_label: Vec<u16>,
    headline: Vec<u16>,
    subtitle: Vec<u16>,
    close_x: Vec<u16>,
    btn_label: Vec<u16>,
    font_badge: isize,
    font_title: isize,
    font_body: isize,
    font_btn: isize,
    // Warna tema Material Design 3 aktif
    col_surface: u32,
    col_surface_cont: u32,
    col_surface_high: u32,
    col_border: u32,
    col_text: u32,
    col_text_muted: u32,
    col_primary: u32,
    col_primary_hover: u32,
    col_on_primary: u32,
    col_warn_bg: u32,
    col_warn_fg: u32,
    dpi: i32,
    hover: HoverTarget,
    tracking_mouse: bool,
    rect_x: Rect,
    rect_btn: Rect,
}

impl PopupData {
    fn compute_hit_rects(&mut self, client: Rect) {
        let pad = scale_px(20, self.dpi);
        let x_size = scale_px(28, self.dpi);
        self.rect_x = Rect {
            left: client.right - pad - x_size,
            top: scale_px(14, self.dpi),
            right: client.right - pad,
            bottom: scale_px(14, self.dpi) + x_size,
        };
        let btn_w = scale_px(96, self.dpi);
        let btn_h = scale_px(34, self.dpi);
        self.rect_btn = Rect {
            left: client.right - pad - btn_w,
            top: client.bottom - scale_px(16, self.dpi) - btn_h,
            right: client.right - pad,
            bottom: client.bottom - scale_px(16, self.dpi),
        };
    }

    fn hit_test_button(&self, x: i32, y: i32) -> HoverTarget {
        if self.rect_btn.contains(x, y) {
            HoverTarget::CloseButton
        } else if self.rect_x.contains(x, y) {
            HoverTarget::CloseIcon
        } else {
            HoverTarget::None
        }
    }
}

impl Drop for PopupData {
    fn drop(&mut self) {
        unsafe {
            for obj in [
                self.font_badge,
                self.font_title,
                self.font_body,
                self.font_btn,
            ] {
                if obj != 0 {
                    DeleteObject(obj);
                }
            }
        }
    }
}

unsafe fn draw_round_box(
    hdc: isize,
    r: Rect,
    radius: i32,
    fill_color: u32,
    border_color: u32,
) {
    let brush = CreateSolidBrush(fill_color);
    let pen = CreatePen(PS_SOLID, 1, border_color);
    let old_b = SelectObject(hdc, brush);
    let old_p = SelectObject(hdc, pen);
    RoundRect(hdc, r.left, r.top, r.right, r.bottom, radius, radius);
    SelectObject(hdc, old_b);
    SelectObject(hdc, old_p);
    DeleteObject(brush);
    DeleteObject(pen);
}

unsafe fn draw_hline(hdc: isize, left: i32, right: i32, y: i32, color: u32) {
    let pen = CreatePen(PS_SOLID, 1, color);
    let old_p = SelectObject(hdc, pen);
    MoveToEx(hdc, left, y, std::ptr::null_mut());
    LineTo(hdc, right, y);
    SelectObject(hdc, old_p);
    DeleteObject(pen);
}

unsafe extern "system" fn warning_popup_proc(
    hwnd: isize,
    msg: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    match msg {
        WM_ERASEBKGND => 1,
        WM_CLOSE => {
            DestroyWindow(hwnd);
            0
        }
        WM_KEYDOWN => {
            if wparam == VK_ESCAPE || wparam == VK_RETURN {
                DestroyWindow(hwnd);
                return 0;
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_NCHITTEST => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const PopupData;
            if !ptr.is_null() {
                let data = &*ptr;
                let mut pt = Point {
                    x: (lparam & 0xFFFF) as i16 as i32,
                    y: ((lparam >> 16) & 0xFFFF) as i16 as i32,
                };
                ScreenToClient(hwnd, &mut pt);
                if data.hit_test_button(pt.x, pt.y) != HoverTarget::None {
                    return HTCLIENT;
                }
                // Area di luar tombol bisa diseret seperti kartu dialog modern.
                if pt.y < scale_px(54, data.dpi) {
                    return HTCAPTION;
                }
            }
            HTCLIENT
        }
        WM_SETCURSOR => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const PopupData;
            if !ptr.is_null() {
                let data = &*ptr;
                let cursor_id = if data.hover != HoverTarget::None {
                    IDC_HAND
                } else {
                    IDC_ARROW
                };
                SetCursor(LoadCursorW(0, cursor_id as *const u16));
                return 1;
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_MOUSEMOVE => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut PopupData;
            if !ptr.is_null() {
                let data = &mut *ptr;
                let x = (lparam & 0xFFFF) as i16 as i32;
                let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
                let next = data.hit_test_button(x, y);
                if !data.tracking_mouse {
                    let mut tme = TrackMouseEventStruct {
                        cb_size: std::mem::size_of::<TrackMouseEventStruct>() as u32,
                        dw_flags: TME_LEAVE,
                        hwnd_track: hwnd,
                        dw_hover_time: 0,
                    };
                    TrackMouseEvent(&mut tme);
                    data.tracking_mouse = true;
                }
                if next != data.hover {
                    data.hover = next;
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
            }
            0
        }
        WM_MOUSELEAVE => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut PopupData;
            if !ptr.is_null() {
                let data = &mut *ptr;
                data.tracking_mouse = false;
                if data.hover != HoverTarget::None {
                    data.hover = HoverTarget::None;
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
            }
            0
        }
        WM_LBUTTONUP => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const PopupData;
            if !ptr.is_null() {
                let data = &*ptr;
                let x = (lparam & 0xFFFF) as i16 as i32;
                let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
                if data.hit_test_button(x, y) != HoverTarget::None {
                    DestroyWindow(hwnd);
                    return 0;
                }
            }
            0
        }
        WM_PAINT => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut PopupData;
            let mut ps: PaintStruct = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            if !ptr.is_null() {
                let data = &mut *ptr;
                let mut client = Rect::default();
                GetClientRect(hwnd, &mut client);
                data.compute_hit_rects(client);

                // Permukaan kartu Material 3 + bingkai 1px selaras tema aktif
                let bg_brush = CreateSolidBrush(data.col_surface);
                FillRect(hdc, &client, bg_brush);
                DeleteObject(bg_brush);

                let border_pen = CreatePen(PS_SOLID, 1, data.col_border);
                let old_p = SelectObject(hdc, border_pen);
                MoveToEx(hdc, 0, 0, std::ptr::null_mut());
                LineTo(hdc, client.right - 1, 0);
                LineTo(hdc, client.right - 1, client.bottom - 1);
                LineTo(hdc, 0, client.bottom - 1);
                LineTo(hdc, 0, 0);
                SelectObject(hdc, old_p);
                DeleteObject(border_pen);

                SetBkMode(hdc, TRANSPARENT);
                let pad = scale_px(20, data.dpi);

                // --- Header: chip status Peringatan + nama aplikasi + tombol × ---
                let chip_r = Rect {
                    left: pad,
                    top: scale_px(16, data.dpi),
                    right: pad + scale_px(108, data.dpi),
                    bottom: scale_px(40, data.dpi),
                };
                draw_round_box(
                    hdc,
                    chip_r,
                    scale_px(8, data.dpi),
                    data.col_warn_bg,
                    data.col_warn_bg,
                );
                let old_font = SelectObject(hdc, data.font_badge);
                SetTextColor(hdc, data.col_warn_fg);
                let mut r_badge = chip_r;
                DrawTextW(
                    hdc,
                    data.badge.as_ptr(),
                    -1,
                    &mut r_badge,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                );

                SelectObject(hdc, data.font_body);
                SetTextColor(hdc, data.col_text_muted);
                let mut r_app = Rect {
                    left: chip_r.right + scale_px(10, data.dpi),
                    top: chip_r.top,
                    right: data.rect_x.left - scale_px(8, data.dpi),
                    bottom: chip_r.bottom,
                };
                DrawTextW(
                    hdc,
                    data.app_label.as_ptr(),
                    -1,
                    &mut r_app,
                    DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                );

                // Tombol × sudut kanan atas bergaya pil Material 3
                let (x_fill, x_border) = if data.hover == HoverTarget::CloseIcon {
                    (data.col_surface_high, data.col_primary)
                } else {
                    (data.col_surface_cont, data.col_border)
                };
                draw_round_box(
                    hdc,
                    data.rect_x,
                    scale_px(22, data.dpi),
                    x_fill,
                    x_border,
                );
                SelectObject(hdc, data.font_btn);
                SetTextColor(hdc, data.col_text);
                let mut r_x = data.rect_x;
                DrawTextW(
                    hdc,
                    data.close_x.as_ptr(),
                    -1,
                    &mut r_x,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                );

                // Garis pemisah header
                let hdr_line_y = scale_px(54, data.dpi);
                draw_hline(hdc, pad, client.right - pad, hdr_line_y, data.col_border);

                // --- Isi: Judul bel + keterangan ---
                SelectObject(hdc, data.font_title);
                SetTextColor(hdc, data.col_text);
                let mut r_title = Rect {
                    left: pad,
                    top: scale_px(68, data.dpi),
                    right: client.right - pad,
                    bottom: scale_px(116, data.dpi),
                };
                DrawTextW(
                    hdc,
                    data.headline.as_ptr(),
                    -1,
                    &mut r_title,
                    DT_WORDBREAK | DT_NOPREFIX,
                );

                SelectObject(hdc, data.font_body);
                SetTextColor(hdc, data.col_text_muted);
                let mut r_sub = Rect {
                    left: pad,
                    top: scale_px(114, data.dpi),
                    right: client.right - pad,
                    bottom: client.bottom - scale_px(68, data.dpi),
                };
                DrawTextW(
                    hdc,
                    data.subtitle.as_ptr(),
                    -1,
                    &mut r_sub,
                    DT_WORDBREAK | DT_NOPREFIX,
                );

                // Garis pemisah footer
                let foot_line_y = client.bottom - scale_px(62, data.dpi);
                draw_hline(hdc, pad, client.right - pad, foot_line_y, data.col_border);

                // --- Tombol Tutup (Material 3 Filled Primary Button) ---
                let btn_fill = if data.hover == HoverTarget::CloseButton {
                    data.col_primary_hover
                } else {
                    data.col_primary
                };
                draw_round_box(
                    hdc,
                    data.rect_btn,
                    scale_px(12, data.dpi),
                    btn_fill,
                    btn_fill,
                );
                SelectObject(hdc, data.font_btn);
                SetTextColor(hdc, data.col_on_primary);
                let mut r_btn = data.rect_btn;
                DrawTextW(
                    hdc,
                    data.btn_label.as_ptr(),
                    -1,
                    &mut r_btn,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                );

                SelectObject(hdc, old_font);
            }
            EndPaint(hwnd, &ps);
            0
        }
        WM_DESTROY => {
            let _ = WARNING_HWND.compare_exchange(hwnd, 0, Ordering::SeqCst, Ordering::SeqCst);
            PostQuitMessage(0);
            0
        }
        WM_NCDESTROY => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA);
            if ptr != 0 {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                drop(Box::from_raw(ptr as *mut PopupData));
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

/// Tutup popup peringatan desktop yang sedang tampil (jika ada).
/// Aman dipanggil dari thread mana saja (dipanggil saat bel utama bunyi atau saat keluar).
pub fn close_warning_popup() {
    let hwnd = WARNING_HWND.swap(0, Ordering::SeqCst);
    if hwnd != 0 {
        unsafe {
            PostMessageW(hwnd, WM_CLOSE, 0, 0);
        }
    }
}

/// Tampilkan popup peringatan desktop mandiri bergaya Material Design 3 yang serasi
/// dengan tema aktif (mode Terang/Gelap, palet warna, dan jenis font di `data/theme.json`).
/// Non-modal, always-on-top, tetap jalan saat jendela utama di-tray.
pub fn show_warning_popup(text: String) {
    close_warning_popup();

    let cfg = ThemeConfig::load();
    let tokens = cfg.tokens();
    let font_name = match cfg.font {
        ThemeFont::Roboto => "Roboto",
        ThemeFont::Bahnschrift => "Bahnschrift",
        ThemeFont::Lato => "Lato",
        ThemeFont::SegoeUi => "Segoe UI",
    };

    let _ = std::thread::Builder::new()
        .name("bel-warning-popup".to_string())
        .spawn(move || unsafe {
            let hinst = GetModuleHandleW(std::ptr::null());
            let class_name = to_wide("BelSekolahWarningPopupM3");

            POPUP_CLASS_ONCE.call_once(|| {
                let wc = WndClassW {
                    style: CS_DROPSHADOW,
                    lpfn_wnd_proc: Some(warning_popup_proc),
                    cb_cls_extra: 0,
                    cb_wnd_extra: 0,
                    h_instance: hinst,
                    h_icon: 0,
                    h_cursor: LoadCursorW(0, IDC_ARROW as *const u16),
                    hbr_background: 0,
                    lpsz_menu_name: std::ptr::null(),
                    lpsz_class_name: class_name.as_ptr(),
                };
                RegisterClassW(&wc);
            });

            let screen_dc = GetDC(0);
            let dpi = if screen_dc != 0 {
                let d = GetDeviceCaps(screen_dc, LOGPIXELSY);
                ReleaseDC(0, screen_dc);
                if d > 0 { d } else { 96 }
            } else {
                96
            };

            let font_face = to_wide(font_name);
            let make_font = |pt: i32, weight: i32| {
                CreateFontW(
                    -scale_px(pt, dpi),
                    0,
                    0,
                    0,
                    weight,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET,
                    0,
                    0,
                    CLEARTYPE_QUALITY,
                    0,
                    font_face.as_ptr(),
                )
            };

            let font_badge = make_font(12, FW_BOLD);
            let font_title = make_font(17, FW_BOLD);
            let font_body = make_font(13, FW_NORMAL);
            let font_btn = make_font(13, FW_SEMIBOLD);

            let mut data = Box::new(PopupData {
                badge: to_wide("Peringatan Bel"),
                app_label: to_wide("Bel Sekolah"),
                headline: to_wide(&text),
                subtitle: to_wide("Bel utama tetap bunyi di jamnya, walau popup ini ditutup."),
                close_x: to_wide("×"),
                btn_label: to_wide("Tutup"),
                font_badge,
                font_title,
                font_body,
                font_btn,
                col_surface: colorref(tokens.surface_container_low),
                col_surface_cont: colorref(tokens.surface_container),
                col_surface_high: colorref(tokens.surface_container_high),
                col_border: colorref(tokens.outline_variant),
                col_text: colorref(tokens.on_surface),
                col_text_muted: colorref(tokens.on_surface_variant),
                col_primary: colorref(tokens.primary),
                col_primary_hover: colorref(tokens.primary_hover),
                col_on_primary: colorref(tokens.on_primary),
                col_warn_bg: colorref(tokens.warning_container),
                col_warn_fg: colorref(tokens.on_warning_container),
                dpi,
                hover: HoverTarget::None,
                tracking_mouse: false,
                rect_x: Rect::default(),
                rect_btn: Rect::default(),
            });

            let win_w = scale_px(430, dpi);
            let win_h = scale_px(216, dpi);
            let margin = scale_px(18, dpi);
            let mut work = Rect::default();
            let (x, y) = if SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut work, 0) != 0 {
                (
                    (work.right - win_w - margin).max(work.left),
                    (work.bottom - win_h - margin).max(work.top),
                )
            } else {
                (120, 120)
            };

            let title = to_wide("Peringatan Bel Sekolah");
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST_U32 | WS_EX_TOOLWINDOW_U32,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_POPUP_U32 | WS_CLIPCHILDREN_U32,
                x,
                y,
                win_w,
                win_h,
                0,
                0,
                hinst,
                std::ptr::null_mut(),
            );
            if hwnd == 0 {
                return;
            }

            // Aktifkan sudut membulat + warna border DWM pada Windows 11 (diabaikan aman di Win 10).
            let corner_pref = DWMWCP_ROUND;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                &corner_pref as *const u32 as *const std::ffi::c_void,
                std::mem::size_of::<u32>() as u32,
            );
            let dwm_border = data.col_border;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_BORDER_COLOR,
                &dwm_border as *const u32 as *const std::ffi::c_void,
                std::mem::size_of::<u32>() as u32,
            );

            let mut client = Rect::default();
            GetClientRect(hwnd, &mut client);
            data.compute_hit_rects(client);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(data) as isize);

            let prev = WARNING_HWND.swap(hwnd, Ordering::SeqCst);
            if prev != 0 {
                PostMessageW(prev, WM_CLOSE, 0, 0);
            }

            ShowWindow(hwnd, SW_SHOWNA);
            UpdateWindow(hwnd);

            let mut msg = Msg::default();
            while GetMessageW(&mut msg, 0, 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        });
}

/// Render teks Arab (RTL, sambung huruf kontekstual, harakat, & word-wrap penuh lewat
/// Windows GDI/Uniscribe `DrawTextW`) ke buffer RGBA 32-bit untuk ditampilkan di `egui`.
/// Menggunakan font `Calibri` bawaan Windows 10/11 yang mendukung harakat Al-Qur'an rapi.
pub fn render_arabic_rgba(
    text: &str,
    max_width_px: u32,
    font_height_px: i32,
    fg_rgb: (u8, u8, u8),
    bg_rgb: (u8, u8, u8),
) -> Option<(usize, usize, Vec<u8>)> {
    let trimmed = text.trim();
    if trimmed.is_empty() || max_width_px < 48 || font_height_px < 12 {
        return None;
    }

    fn wide_nul(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    const DT_RIGHT_FLAG: u32 = 0x0002;
    const DT_WORDBREAK_FLAG: u32 = 0x0010;
    const DT_CALCRECT_FLAG: u32 = 0x0400;
    const DT_NOPREFIX_FLAG: u32 = 0x0800;
    const DT_RTLREADING_FLAG: u32 = 0x0002_0000;
    const TRANSPARENT_MODE: i32 = 1;
    const ANTIALIASED_QUALITY: u32 = 4;

    let text_w = wide_nul(trimmed);
    let face_w = wide_nul("Calibri");
    let width_i32 = max_width_px.min(2400) as i32;
    let pad_y: i32 = (font_height_px / 5).clamp(4, 12);

    unsafe {
        let hdc = CreateCompatibleDC(0);
        if hdc == 0 {
            return None;
        }
        let hfont = CreateFontW(
            -font_height_px,
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            1, // DEFAULT_CHARSET
            0,
            0,
            ANTIALIASED_QUALITY,
            0,
            face_w.as_ptr(),
        );
        if hfont == 0 {
            DeleteDC(hdc);
            return None;
        }
        let old_font = SelectObject(hdc, hfont);

        // 1) Ukur tinggi hasil word-wrap RTL
        let mut calc = Rect {
            left: 0,
            top: 0,
            right: width_i32,
            bottom: 0,
        };
        DrawTextW(
            hdc,
            text_w.as_ptr(),
            -1,
            &mut calc,
            DT_CALCRECT_FLAG
                | DT_RIGHT_FLAG
                | DT_WORDBREAK_FLAG
                | DT_NOPREFIX_FLAG
                | DT_RTLREADING_FLAG,
        );
        let measured_h = calc.bottom.clamp(font_height_px, 1200);
        let height_i32 = measured_h + pad_y * 2;

        // 2) Buat top-down 32-bit BGRA DIB section
        let bmi = BitmapInfo {
            header: BitmapInfoHeader {
                bi_size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                bi_width: width_i32,
                bi_height: -height_i32, // negatif = top-down
                bi_planes: 1,
                bi_bit_count: 32,
                bi_compression: 0, // BI_RGB
                bi_size_image: 0,
                bi_x_pels_per_meter: 0,
                bi_y_pels_per_meter: 0,
                bi_clr_used: 0,
                bi_clr_important: 0,
            },
            colors: [0],
        };
        let mut bits_ptr: *mut u8 = std::ptr::null_mut();
        let hbmp = CreateDIBSection(hdc, &bmi, 0, &mut bits_ptr, 0, 0);
        if hbmp == 0 || bits_ptr.is_null() {
            SelectObject(hdc, old_font);
            DeleteObject(hfont);
            DeleteDC(hdc);
            return None;
        }
        let old_bmp = SelectObject(hdc, hbmp);

        // 3) Isi latar sesuai warna kartu tema lalu gambar teks Arab RTL
        let bg_colorref =
            (bg_rgb.0 as u32) | ((bg_rgb.1 as u32) << 8) | ((bg_rgb.2 as u32) << 16);
        let fg_colorref =
            (fg_rgb.0 as u32) | ((fg_rgb.1 as u32) << 8) | ((fg_rgb.2 as u32) << 16);
        let hbrush = CreateSolidBrush(bg_colorref);
        let full_rc = Rect {
            left: 0,
            top: 0,
            right: width_i32,
            bottom: height_i32,
        };
        FillRect(hdc, &full_rc, hbrush);
        DeleteObject(hbrush);

        SetBkMode(hdc, TRANSPARENT_MODE);
        SetTextColor(hdc, fg_colorref);

        let mut draw_rc = Rect {
            left: 0,
            top: pad_y,
            right: width_i32,
            bottom: height_i32 - pad_y,
        };
        DrawTextW(
            hdc,
            text_w.as_ptr(),
            -1,
            &mut draw_rc,
            DT_RIGHT_FLAG | DT_WORDBREAK_FLAG | DT_NOPREFIX_FLAG | DT_RTLREADING_FLAG,
        );
        GdiFlush();

        let w = width_i32 as usize;
        let h = height_i32 as usize;
        let total_px = w * h;
        let src = std::slice::from_raw_parts(bits_ptr, total_px * 4);
        let mut rgba = vec![0u8; total_px * 4];
        for i in 0..total_px {
            let off = i * 4;
            rgba[off] = src[off + 2]; // R
            rgba[off + 1] = src[off + 1]; // G
            rgba[off + 2] = src[off]; // B
            rgba[off + 3] = 255; // Opaque sesuai warna kartu tema
        }

        SelectObject(hdc, old_bmp);
        SelectObject(hdc, old_font);
        DeleteObject(hbmp);
        DeleteObject(hfont);
        DeleteDC(hdc);

        Some((w, h, rgba))
    }
}

#[cfg(test)]
mod tests {
    use super::{SingleInstanceGuard, render_arabic_rgba};
    use std::sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    };

    #[test]
    fn single_instance_guard_blocks_duplicate_signals_wake_and_releases_on_drop() {
        let pid = std::process::id();
        let mutex_name = format!("Local\\BelSekolahTestMutex_{pid}");
        let event_name = format!("Local\\BelSekolahTestEvent_{pid}");

        let primary = Arc::new(
            SingleInstanceGuard::acquire_named(&mutex_name, &event_name)
                .expect("instance pertama harus berhasil memegang mutex"),
        );

        let woken = Arc::new(AtomicBool::new(false));
        let primary_listener = Arc::clone(&primary);
        let woken_listener = Arc::clone(&woken);
        let handle = std::thread::spawn(move || {
            if primary_listener.wait_for_wake() {
                woken_listener.store(true, Ordering::SeqCst);
            }
        });

        // Pastikan thread listener sudah masuk WaitForSingleObject sebelum sinyal dikirim.
        std::thread::sleep(std::time::Duration::from_millis(30));

        // Instance kedua harus ditolak dan otomatis membangunkan listener instance pertama.
        assert!(SingleInstanceGuard::acquire_named(&mutex_name, &event_name).is_none());
        handle.join().unwrap();
        assert!(
            woken.load(Ordering::SeqCst),
            "instance kedua harus mengirim sinyal bangun ke instance pertama"
        );

        // Setelah instance pertama ditutup/drop, instance baru boleh mengambil alih kembali.
        drop(primary);
        let reacquired = SingleInstanceGuard::acquire_named(&mutex_name, &event_name);
        assert!(reacquired.is_some());
    }

    #[test]
    fn arabic_gdi_renderer_draws_visible_rtl_pixels() {
        let (w, h, rgba) = render_arabic_rgba(
            "بِسْمِ اللّٰهِ الرَّحْمٰنِ الرَّحِيْمِ",
            480,
            30,
            (24, 24, 24),
            (245, 238, 235),
        )
        .expect("render_arabic_rgba harus mengembalikan gambar");
        assert_eq!(w, 480);
        assert!(h >= 30);
        assert_eq!(rgba.len(), w * h * 4);
        let ink_pixels = rgba
            .chunks_exact(4)
            .filter(|px| px[0] < 180 || px[1] < 180 || px[2] < 180)
            .count();
        assert!(
            ink_pixels > 80,
            "harus ada piksel huruf Arab yang tergambar (terdeteksi {ink_pixels})"
        );
    }
}
