#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(not(target_os = "windows"))]
compile_error!("uicuaminhtri-desktop is a native Windows application");

use std::{
    collections::HashSet,
    ffi::c_void,
    fs::File,
    io::Read,
    os::windows::ffi::OsStringExt,
    path::{Path, PathBuf},
    ptr,
    sync::{Mutex, OnceLock},
};

const WINDOW_CLASS: &str = "UicuaminhtriNativeDock";
const WINDOW_TITLE: &str = "Uicuaminhtri Desktop";
const WINDOW_WIDTH: i32 = 760;
const WINDOW_HEIGHT: i32 = 244;
const MAX_PREVIEW_BYTES: usize = 64 * 1024;
const MAX_PREVIEW_LINES: usize = 5;
const MAX_LINE_CHARS: usize = 54;
const TIMER_ID: usize = 1;
const TIMER_INTERVAL_MS: u32 = 33;

const WS_EX_TOPMOST: u32 = 0x0000_0008;
const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
const WS_POPUP: u32 = 0x8000_0000;
const SW_SHOW: i32 = 5;
const HWND_TOPMOST: Hwnd = -1_isize as Hwnd;
const SWP_NOACTIVATE: u32 = 0x0010;
const SWP_SHOWWINDOW: u32 = 0x0040;
const SM_CXSCREEN: i32 = 0;
const SM_CYSCREEN: i32 = 1;

const WM_CREATE: u32 = 0x0001;
const WM_DESTROY: u32 = 0x0002;
const WM_CLOSE: u32 = 0x0010;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_PAINT: u32 = 0x000F;
const WM_TIMER: u32 = 0x0113;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_DROPFILES: u32 = 0x0233;

const TME_LEAVE: u32 = 0x0000_0002;
const IDC_ARROW: *const u16 = 32512_usize as *const u16;
const DEFAULT_GUI_FONT: i32 = 17;
const NULL_BRUSH: i32 = 5;
const NULL_PEN: i32 = 8;
const PS_SOLID: i32 = 0;
const TRANSPARENT: i32 = 1;
const DT_CENTER: u32 = 0x0000_0001;
const DT_VCENTER: u32 = 0x0000_0004;
const DT_SINGLELINE: u32 = 0x0000_0020;
const DT_NOPREFIX: u32 = 0x0000_0800;
const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
const DWMWA_SYSTEMBACKDROP_TYPE: u32 = 38;
const DWMWCP_ROUND: i32 = 2;
const DWMSBT_MAINWINDOW: i32 = 2;
const MB_OK: u32 = 0;
const MB_ICONERROR: u32 = 0x0000_0010;

type Hwnd = *mut c_void;
type Hinstance = *mut c_void;
type Hmenu = *mut c_void;
type Hicon = *mut c_void;
type Hcursor = *mut c_void;
type Hdc = *mut c_void;
type Hbrush = *mut c_void;
type Hpen = *mut c_void;
type Hgdiobj = *mut c_void;
type Hdrop = *mut c_void;
type ColorRef = u32;
type WndProc = Option<unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize>;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Point {
    x: i32,
    y: i32,
}

fn preview_from_bytes(bytes: &[u8]) -> Result<Vec<String>, String> {
    if bytes.len() > MAX_PREVIEW_BYTES {
        return Err("Tệp vượt giới hạn xem trước 64 KiB.".to_owned());
    }
    Ok(decode_text(bytes)
        .lines()
        .take(MAX_PREVIEW_LINES)
        .map(truncate_line)
        .collect())
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct WndClassW {
    style: u32,
    lpfn_wnd_proc: WndProc,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: Hinstance,
    h_icon: Hicon,
    h_cursor: Hcursor,
    hbr_background: Hbrush,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
}

#[repr(C)]
struct Msg {
    hwnd: Hwnd,
    message: u32,
    w_param: usize,
    l_param: isize,
    time: u32,
    point: Point,
    private: u32,
}

#[repr(C)]
struct PaintStruct {
    hdc: Hdc,
    erase: i32,
    paint: Rect,
    restore: i32,
    inc_update: i32,
    reserved: [u8; 32],
}

#[repr(C)]
struct Margins {
    left: i32,
    right: i32,
    top: i32,
    bottom: i32,
}

#[repr(C)]
struct TrackMouseEvent {
    size: u32,
    flags: u32,
    hwnd: Hwnd,
    hover_time: u32,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassW(class: *const WndClassW) -> u16;
    fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Hwnd,
        menu: Hmenu,
        instance: Hinstance,
        parameter: *const c_void,
    ) -> Hwnd;
    fn DefWindowProcW(hwnd: Hwnd, message: u32, w_param: usize, l_param: isize) -> isize;
    fn GetMessageW(message: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
    fn TranslateMessage(message: *const Msg) -> i32;
    fn DispatchMessageW(message: *const Msg) -> isize;
    fn LoadCursorW(instance: Hinstance, cursor_name: *const u16) -> Hcursor;
    fn ShowWindow(hwnd: Hwnd, command: i32) -> i32;
    fn UpdateWindow(hwnd: Hwnd) -> i32;
    fn SetWindowPos(
        hwnd: Hwnd,
        insert_after: Hwnd,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        flags: u32,
    ) -> i32;
    fn GetSystemMetrics(index: i32) -> i32;
    fn SetTimer(hwnd: Hwnd, timer_id: usize, interval: u32, callback: *const c_void) -> usize;
    fn KillTimer(hwnd: Hwnd, timer_id: usize) -> i32;
    fn InvalidateRect(hwnd: Hwnd, rect: *const Rect, erase: i32) -> i32;
    fn BeginPaint(hwnd: Hwnd, paint: *mut PaintStruct) -> Hdc;
    fn EndPaint(hwnd: Hwnd, paint: *const PaintStruct) -> i32;
    fn SetBkMode(dc: Hdc, mode: i32) -> i32;
    fn SetTextColor(dc: Hdc, color: ColorRef) -> ColorRef;
    fn DrawTextW(dc: Hdc, text: *const u16, count: i32, rect: *mut Rect, format: u32) -> i32;
    fn GetStockObject(object: i32) -> Hgdiobj;
    fn SelectObject(dc: Hdc, object: Hgdiobj) -> Hgdiobj;
    fn CreateSolidBrush(color: ColorRef) -> Hbrush;
    fn CreatePen(style: i32, width: i32, color: ColorRef) -> Hpen;
    fn DeleteObject(object: Hgdiobj) -> i32;
    fn RoundRect(
        dc: Hdc,
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
        width: i32,
        height: i32,
    ) -> i32;
    fn Ellipse(dc: Hdc, left: i32, top: i32, right: i32, bottom: i32) -> i32;
    fn TrackMouseEvent(event: *mut TrackMouseEvent) -> i32;
    fn PostQuitMessage(exit_code: i32);
    fn DestroyWindow(hwnd: Hwnd) -> i32;
    fn MessageBoxW(hwnd: Hwnd, text: *const u16, caption: *const u16, kind: u32) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(module_name: *const u16) -> Hinstance;
}

#[link(name = "dwmapi")]
unsafe extern "system" {
    fn DwmSetWindowAttribute(hwnd: Hwnd, attribute: u32, value: *const c_void, size: u32) -> i32;
    fn DwmExtendFrameIntoClientArea(hwnd: Hwnd, margins: *const Margins) -> i32;
}

#[link(name = "shell32")]
unsafe extern "system" {
    fn ShellExecuteW(
        hwnd: Hwnd,
        operation: *const u16,
        file: *const u16,
        parameters: *const u16,
        directory: *const u16,
        show_command: i32,
    ) -> isize;
    fn DragAcceptFiles(hwnd: Hwnd, accept: i32);
    fn DragQueryFileW(drop: Hdrop, index: u32, path: *mut u16, capacity: u32) -> u32;
    fn DragFinish(drop: Hdrop);
}

struct AppState {
    frame: u64,
    hover: Option<usize>,
    launched: HashSet<usize>,
    glass_available: bool,
    note_name: String,
    note_lines: Vec<String>,
    status: String,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            frame: 0,
            hover: None,
            launched: HashSet::new(),
            glass_available: false,
            note_name: String::new(),
            note_lines: Vec::new(),
            status: String::new(),
        }
    }
}

static APP: OnceLock<Mutex<AppState>> = OnceLock::new();

struct Launcher {
    label: &'static str,
    initials: &'static str,
    color: ColorRef,
}

const LAUNCHERS: [Launcher; 6] = [
    Launcher {
        label: "GitHub",
        initials: "GH",
        color: 0x00D2_7557,
    },
    Launcher {
        label: "VS Code",
        initials: "VS",
        color: 0x00DA_8B22,
    },
    Launcher {
        label: "Antigravity",
        initials: "AG",
        color: 0x00E2_649C,
    },
    Launcher {
        label: "Claude",
        initials: "CL",
        color: 0x004F_7AC5,
    },
    Launcher {
        label: "Copilot",
        initials: "CP",
        color: 0x00D2_7557,
    },
    Launcher {
        label: "Copilot CLI",
        initials: ">_",
        color: 0x00D2_7557,
    },
];

fn app_state() -> &'static Mutex<AppState> {
    APP.get()
        .expect("app state is initialized before creating the window")
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn color(red: u8, green: u8, blue: u8) -> ColorRef {
    u32::from(red) | (u32::from(green) << 8) | (u32::from(blue) << 16)
}

unsafe fn draw_text(dc: Hdc, text: &str, mut rect: Rect, tint: ColorRef, centered: bool) {
    if text.is_empty() {
        return;
    }
    SetTextColor(dc, tint);
    let text = wide(text);
    let mut format = DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX;
    if centered {
        format |= DT_CENTER;
    }
    DrawTextW(dc, text.as_ptr(), -1, &mut rect, format);
}

unsafe fn draw_rounded(
    dc: Hdc,
    rect: Rect,
    fill: Option<ColorRef>,
    border: Option<(ColorRef, i32)>,
) {
    let brush = fill.map(|value| CreateSolidBrush(value));
    let pen = border.map(|(tint, width)| CreatePen(PS_SOLID, width, tint));
    let old_brush = SelectObject(
        dc,
        brush
            .map(|value| value as Hgdiobj)
            .unwrap_or_else(|| GetStockObject(NULL_BRUSH)),
    );
    let old_pen = SelectObject(
        dc,
        pen.map(|value| value as Hgdiobj)
            .unwrap_or_else(|| GetStockObject(NULL_PEN)),
    );
    RoundRect(dc, rect.left, rect.top, rect.right, rect.bottom, 22, 22);
    SelectObject(dc, old_brush);
    SelectObject(dc, old_pen);
    if let Some(brush) = brush {
        DeleteObject(brush as Hgdiobj);
    }
    if let Some(pen) = pen {
        DeleteObject(pen as Hgdiobj);
    }
}

unsafe fn draw_circle(dc: Hdc, center: Point, radius: i32, tint: ColorRef) {
    let brush = CreateSolidBrush(tint);
    let pen = CreatePen(PS_SOLID, 1, tint);
    let old_brush = SelectObject(dc, brush as Hgdiobj);
    let old_pen = SelectObject(dc, pen as Hgdiobj);
    Ellipse(
        dc,
        center.x - radius,
        center.y - radius,
        center.x + radius,
        center.y + radius,
    );
    SelectObject(dc, old_brush);
    SelectObject(dc, old_pen);
    DeleteObject(brush as Hgdiobj);
    DeleteObject(pen as Hgdiobj);
}

unsafe fn draw_background(dc: Hdc, frame: u64, glass_available: bool) {
    if !glass_available {
        let brush = CreateSolidBrush(color(18, 24, 39));
        let rect = Rect {
            left: 0,
            top: 0,
            right: WINDOW_WIDTH,
            bottom: WINDOW_HEIGHT,
        };
        FillRect(dc, &rect, brush);
        DeleteObject(brush as Hgdiobj);
    }

    let movement = (frame % 120) as i32;
    let first = Point {
        x: 120 + movement * 2,
        y: 38,
    };
    let second = Point {
        x: 660 - movement,
        y: 54,
    };
    for (center, base) in [(first, (58, 71, 142)), (second, (31, 92, 96))] {
        for layer in (1..=4).rev() {
            let tint = color(
                (base.0 + layer * 3) as u8,
                (base.1 + layer * 3) as u8,
                (base.2 + layer * 3) as u8,
            );
            draw_circle(dc, center, 8 + layer * 8, tint);
        }
    }
}

unsafe fn paint_window(hwnd: Hwnd) {
    let mut paint: PaintStruct = std::mem::zeroed();
    let dc = BeginPaint(hwnd, &mut paint);
    if dc.is_null() {
        return;
    }
    let (frame, hover, launched, glass_available, note_name, note_lines, status) = {
        let state = app_state()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        (
            state.frame,
            state.hover,
            state.launched.clone(),
            state.glass_available,
            state.note_name.clone(),
            state.note_lines.clone(),
            state.status.clone(),
        )
    };

    let font = GetStockObject(DEFAULT_GUI_FONT);
    let previous_font = SelectObject(dc, font);
    SetBkMode(dc, TRANSPARENT);
    draw_background(dc, frame, glass_available);

    draw_rounded(
        dc,
        Rect {
            left: 18,
            top: 108,
            right: 742,
            bottom: 228,
        },
        None,
        Some((color(128, 150, 192), 1)),
    );
    draw_rounded(
        dc,
        Rect {
            left: 24,
            top: 20,
            right: 236,
            bottom: 98,
        },
        Some(color(29, 36, 55)),
        Some((color(80, 95, 127), 1)),
    );
    draw_rounded(
        dc,
        Rect {
            left: 244,
            top: 20,
            right: 736,
            bottom: 98,
        },
        Some(color(25, 34, 50)),
        Some((color(80, 95, 127), 1)),
    );

    draw_text(
        dc,
        "UICUAMINHTRI",
        Rect {
            left: 40,
            top: 30,
            right: 222,
            bottom: 54,
        },
        color(225, 233, 255),
        false,
    );
    draw_text(
        dc,
        "NATIVE WINDOWS DESKTOP",
        Rect {
            left: 40,
            top: 54,
            right: 220,
            bottom: 74,
        },
        color(164, 181, 211),
        false,
    );
    draw_text(
        dc,
        if status.is_empty() {
            "Rust · Win32 · DWM"
        } else {
            &status
        },
        Rect {
            left: 40,
            top: 74,
            right: 224,
            bottom: 94,
        },
        color(148, 222, 189),
        false,
    );

    draw_text(
        dc,
        if note_name.is_empty() {
            "GHI CHU NHANH  ·  DROP .TXT"
        } else {
            &note_name
        },
        Rect {
            left: 260,
            top: 24,
            right: 722,
            bottom: 44,
        },
        color(185, 204, 255),
        false,
    );
    if note_lines.is_empty() {
        draw_text(
            dc,
            "Thả tệp .txt lên pill hoặc dock để xem trước tối đa 5 dòng (64 KiB).",
            Rect {
                left: 260,
                top: 48,
                right: 722,
                bottom: 80,
            },
            color(184, 195, 216),
            false,
        );
    } else {
        for (index, line) in note_lines.iter().take(MAX_PREVIEW_LINES).enumerate() {
            let top = 43 + index as i32 * 11;
            draw_text(
                dc,
                line,
                Rect {
                    left: 260,
                    top,
                    right: 722,
                    bottom: top + 12,
                },
                color(219, 226, 239),
                false,
            );
        }
    }

    for (index, launcher) in LAUNCHERS.iter().enumerate() {
        let center = Point {
            x: 78 + index as i32 * 120,
            y: 151,
        };
        let radius = if hover == Some(index) { 31 } else { 24 };
        draw_circle(dc, center, radius, launcher.color);
        draw_text(
            dc,
            launcher.initials,
            Rect {
                left: center.x - radius,
                top: center.y - 12,
                right: center.x + radius,
                bottom: center.y + 12,
            },
            color(255, 255, 255),
            true,
        );
        draw_text(
            dc,
            launcher.label,
            Rect {
                left: center.x - 56,
                top: 182,
                right: center.x + 56,
                bottom: 207,
            },
            color(218, 226, 241),
            true,
        );
        if launched.contains(&index) {
            draw_circle(
                dc,
                Point {
                    x: center.x + radius - 4,
                    y: center.y + radius - 3,
                },
                4,
                color(91, 225, 160),
            );
        }
    }

    SelectObject(dc, previous_font);
    EndPaint(hwnd, &paint);
}

fn hovered_launcher(x: i32, y: i32) -> Option<usize> {
    if !(108..=228).contains(&y) {
        return None;
    }
    LAUNCHERS
        .iter()
        .enumerate()
        .find(|(index, _)| (x - (78 + *index as i32 * 120)).abs() <= 54)
        .map(|(index, _)| index)
}

fn launch_target(index: usize) -> (&'static str, Option<&'static str>, &'static str) {
    match index {
        0 => ("https://github.com", None, "Đã mở GitHub"),
        1 => ("code", None, "Đã mở VS Code"),
        2 => ("antigravity", None, "Đã mở Antigravity"),
        3 => ("https://claude.ai", None, "Đã mở Claude"),
        4 => (
            "https://github.com/features/copilot",
            None,
            "Đã mở GitHub Copilot",
        ),
        _ => (
            "wt.exe",
            Some("new-tab copilot"),
            "Đã mở Copilot CLI trong Windows Terminal",
        ),
    }
}

unsafe fn launch(index: usize, hwnd: Hwnd) {
    let (target, parameters, success_message) = launch_target(index);
    let operation = wide("open");
    let target = wide(target);
    let parameters = parameters.map(wide);
    let result = ShellExecuteW(
        hwnd,
        operation.as_ptr(),
        target.as_ptr(),
        parameters
            .as_ref()
            .map_or(ptr::null(), |value| value.as_ptr()),
        ptr::null(),
        SW_SHOW,
    );

    if result > 32 {
        let mut state = app_state()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        state.launched.insert(index);
        state.status = success_message.to_owned();
    } else if index == 1 || index == 2 {
        let url = if index == 1 {
            "https://code.visualstudio.com"
        } else {
            "https://antigravity.google"
        };
        let url = wide(url);
        let result = ShellExecuteW(
            hwnd,
            operation.as_ptr(),
            url.as_ptr(),
            ptr::null(),
            ptr::null(),
            SW_SHOW,
        );
        let mut state = app_state()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if result > 32 {
            state.status = format!(
                "Ứng dụng chưa cài; đã mở trang tải: {}",
                launch_target(index).2
            );
        } else {
            state.status = format!("Không mở được {}.", LAUNCHERS[index].label);
        }
    } else {
        let mut state = app_state()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        state.status = format!("Không mở được {}.", LAUNCHERS[index].label);
    }
    InvalidateRect(hwnd, ptr::null(), 0);
}

fn read_text_preview(path: &Path) -> Result<(String, Vec<String>), String> {
    if !path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| extension.eq_ignore_ascii_case("txt"))
        .unwrap_or(false)
    {
        return Err("Chỉ hỗ trợ tệp .txt.".to_owned());
    }

    let mut file = File::open(path).map_err(|error| format!("Không mở được tệp: {error}"))?;
    let mut bytes = Vec::new();
    file.by_ref()
        .take((MAX_PREVIEW_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("Không đọc được tệp: {error}"))?;
    let lines = preview_from_bytes(&bytes)?;
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("Ghi chú")
        .to_owned();
    Ok((name, lines))
}

fn decode_text(bytes: &[u8]) -> String {
    if let Some(content) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        decode_utf16(content, true)
    } else if let Some(content) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        decode_utf16(content, false)
    } else {
        String::from_utf8_lossy(bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes))
            .into_owned()
    }
}

fn decode_utf16(bytes: &[u8], little_endian: bool) -> String {
    let units = bytes
        .chunks_exact(2)
        .map(|pair| {
            if little_endian {
                u16::from_le_bytes([pair[0], pair[1]])
            } else {
                u16::from_be_bytes([pair[0], pair[1]])
            }
        })
        .collect::<Vec<_>>();
    let mut decoded = String::from_utf16_lossy(&units);
    if bytes.len() % 2 != 0 {
        decoded.push('\u{FFFD}');
    }
    decoded
}

fn truncate_line(line: &str) -> String {
    let mut characters = line.chars();
    let mut clipped = characters.by_ref().take(MAX_LINE_CHARS).collect::<String>();
    if characters.next().is_some() {
        clipped.push_str("...");
    }
    clipped
}

unsafe fn accept_dropped_files(drop: Hdrop, hwnd: Hwnd) {
    let count = DragQueryFileW(drop, u32::MAX, ptr::null_mut(), 0);
    for index in 0..count {
        let length = DragQueryFileW(drop, index, ptr::null_mut(), 0) as usize;
        if length == 0 || length > 32_768 {
            continue;
        }
        let mut buffer = vec![0_u16; length + 1];
        let written = DragQueryFileW(drop, index, buffer.as_mut_ptr(), buffer.len() as u32);
        if written == 0 {
            continue;
        }
        let path = PathBuf::from(std::ffi::OsString::from_wide(&buffer[..written as usize]));
        match read_text_preview(&path) {
            Ok((name, lines)) => {
                let mut state = app_state()
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                state.note_name = name;
                state.note_lines = if lines.is_empty() {
                    vec!["Tệp văn bản trống.".to_owned()]
                } else {
                    lines
                };
                state.status = "Đã tải bản xem trước.".to_owned();
            }
            Err(error) => {
                let mut state = app_state()
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                state.status = error;
            }
        }
    }
    DragFinish(drop);
    InvalidateRect(hwnd, ptr::null(), 0);
}

unsafe fn enable_glass(hwnd: Hwnd) -> bool {
    let dark_mode = 1_i32;
    DwmSetWindowAttribute(
        hwnd,
        DWMWA_USE_IMMERSIVE_DARK_MODE,
        &dark_mode as *const _ as *const c_void,
        std::mem::size_of_val(&dark_mode) as u32,
    );
    let corner = DWMWCP_ROUND;
    DwmSetWindowAttribute(
        hwnd,
        DWMWA_WINDOW_CORNER_PREFERENCE,
        &corner as *const _ as *const c_void,
        std::mem::size_of_val(&corner) as u32,
    );
    let backdrop = DWMSBT_MAINWINDOW;
    let backdrop_result = DwmSetWindowAttribute(
        hwnd,
        DWMWA_SYSTEMBACKDROP_TYPE,
        &backdrop as *const _ as *const c_void,
        std::mem::size_of_val(&backdrop) as u32,
    );
    let margins = Margins {
        left: -1,
        right: -1,
        top: -1,
        bottom: -1,
    };
    DwmExtendFrameIntoClientArea(hwnd, &margins);
    backdrop_result >= 0
}

unsafe extern "system" fn window_proc(
    hwnd: Hwnd,
    message: u32,
    w_param: usize,
    l_param: isize,
) -> isize {
    match message {
        WM_CREATE => {
            let glass_available = enable_glass(hwnd);
            app_state()
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .glass_available = glass_available;
            DragAcceptFiles(hwnd, 1);
            SetTimer(hwnd, TIMER_ID, TIMER_INTERVAL_MS, ptr::null());
            0
        }
        WM_TIMER => {
            if w_param == TIMER_ID {
                app_state()
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .frame += 1;
                InvalidateRect(hwnd, ptr::null(), 0);
            }
            0
        }
        WM_PAINT => {
            paint_window(hwnd);
            0
        }
        WM_ERASEBKGND => 1,
        WM_MOUSEMOVE => {
            let x = (l_param as u32 & 0xFFFF) as u16 as i16 as i32;
            let y = ((l_param as u32 >> 16) & 0xFFFF) as u16 as i16 as i32;
            let hover = hovered_launcher(x, y);
            let changed = {
                let mut state = app_state()
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                let changed = state.hover != hover;
                state.hover = hover;
                changed
            };
            let mut tracking = TrackMouseEvent {
                size: std::mem::size_of::<TrackMouseEvent>() as u32,
                flags: TME_LEAVE,
                hwnd,
                hover_time: 0,
            };
            TrackMouseEvent(&mut tracking);
            if changed {
                InvalidateRect(hwnd, ptr::null(), 0);
            }
            0
        }
        WM_MOUSELEAVE => {
            app_state()
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .hover = None;
            InvalidateRect(hwnd, ptr::null(), 0);
            0
        }
        WM_LBUTTONUP => {
            let x = (l_param as u32 & 0xFFFF) as u16 as i16 as i32;
            let y = ((l_param as u32 >> 16) & 0xFFFF) as u16 as i16 as i32;
            if let Some(index) = hovered_launcher(x, y) {
                launch(index, hwnd);
            }
            0
        }
        WM_DROPFILES => {
            accept_dropped_files(w_param as Hdrop, hwnd);
            0
        }
        WM_CLOSE => {
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, TIMER_ID);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, message, w_param, l_param),
    }
}

fn run() -> Result<(), String> {
    APP.set(Mutex::new(AppState::default()))
        .map_err(|_| "Application state was initialized more than once.".to_owned())?;

    unsafe {
        let instance = GetModuleHandleW(ptr::null());
        if instance.is_null() {
            return Err("Could not get the current Windows module handle.".to_owned());
        }
        let class_name = wide(WINDOW_CLASS);
        let window_title = wide(WINDOW_TITLE);
        let class = WndClassW {
            style: 0x0002 | 0x0001,
            lpfn_wnd_proc: Some(window_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: instance,
            h_icon: ptr::null_mut(),
            h_cursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
            hbr_background: ptr::null_mut(),
            lpsz_menu_name: ptr::null(),
            lpsz_class_name: class_name.as_ptr(),
        };
        if RegisterClassW(&class) == 0 {
            return Err("Could not register the native window class.".to_owned());
        }

        let screen_width = GetSystemMetrics(SM_CXSCREEN);
        let screen_height = GetSystemMetrics(SM_CYSCREEN);
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            class_name.as_ptr(),
            window_title.as_ptr(),
            WS_POPUP,
            (screen_width - WINDOW_WIDTH) / 2,
            screen_height - WINDOW_HEIGHT - 28,
            WINDOW_WIDTH,
            WINDOW_HEIGHT,
            ptr::null_mut(),
            ptr::null_mut(),
            instance,
            ptr::null(),
        );
        if hwnd.is_null() {
            return Err("Could not create the native Windows dock window.".to_owned());
        }
        SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            (screen_width - WINDOW_WIDTH) / 2,
            screen_height - WINDOW_HEIGHT - 28,
            WINDOW_WIDTH,
            WINDOW_HEIGHT,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);

        let mut message: Msg = std::mem::zeroed();
        loop {
            let result = GetMessageW(&mut message, ptr::null_mut(), 0, 0);
            if result == 0 {
                break;
            }
            if result == -1 {
                return Err("The Windows message loop failed.".to_owned());
            }
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        let message = wide(&error);
        let title = wide(WINDOW_TITLE);
        unsafe {
            MessageBoxW(
                ptr::null_mut(),
                message.as_ptr(),
                title.as_ptr(),
                MB_OK | MB_ICONERROR,
            );
        }
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf8_preview_is_limited_to_five_lines_and_clips_long_lines() {
        let input = format!(
            "{}\none\ntwo\nthree\nfour\nfive\nsix",
            "x".repeat(MAX_LINE_CHARS + 4)
        );
        let lines = preview_from_bytes(input.as_bytes()).unwrap();
        assert_eq!(lines.len(), MAX_PREVIEW_LINES);
        assert_eq!(lines[0].chars().count(), MAX_LINE_CHARS + 3);
    }

    #[test]
    fn text_preview_rejects_files_over_the_byte_limit() {
        let bytes = vec![b'x'; MAX_PREVIEW_BYTES + 1];
        assert!(preview_from_bytes(&bytes).unwrap_err().contains("64 KiB"));
    }

    #[test]
    fn utf16_bom_variants_decode_and_replace_invalid_data() {
        let mut little_endian = vec![0xFF, 0xFE];
        for unit in "one\ntwo".encode_utf16() {
            little_endian.extend_from_slice(&unit.to_le_bytes());
        }
        assert_eq!(decode_text(&little_endian), "one\ntwo");

        let mut big_endian = vec![0xFE, 0xFF, 0, b'o', 0xD8, 0];
        assert!(decode_text(&big_endian).contains('\u{FFFD}'));
        big_endian.push(0xFF);
        assert!(decode_text(&big_endian).ends_with('\u{FFFD}'));
        assert_eq!(decode_text(&[b'a', 0xFF]), "a\u{FFFD}");
    }

    #[test]
    fn launcher_hit_test_only_selects_icons_in_the_dock() {
        assert_eq!(hovered_launcher(78, 151), Some(0));
        assert_eq!(hovered_launcher(678, 151), Some(5));
        assert_eq!(hovered_launcher(78, 80), None);
        assert_eq!(hovered_launcher(10, 151), None);
    }
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn FillRect(dc: Hdc, rect: *const Rect, brush: Hbrush) -> i32;
}
