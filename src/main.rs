#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod crypto;
mod flags;
mod import;
mod memory;
mod shield;
mod single;
mod ui;
mod updater;

use config::{AppConfig, CustomUserScript, FilterSubscription};
use memory::MemoryController;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event::{Event, StartCause, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::window::{Window, WindowBuilder};
use wry::dpi::{LogicalPosition as WryLogicalPosition, LogicalSize as WryLogicalSize};
use wry::{Rect, WebContext, WebView, WebViewBuilder};

#[derive(Debug, Clone)]
pub enum UserEvent {
    IpcMessage(String),
    ToastExpired(u64),
    UpdateReady {
        version: String,
        force: bool,
    },
    UpdateStatus {
        status: String,
    },
    ExternalUrl(String),
    Quit,
    DownloadStarted {
        name: String,
    },
    DownloadDone {
        name: String,
        size: u64,
    },
    DownloadExpired(u64),
    FiltersUpdated {
        subscriptions: Vec<FilterSubscription>,
        domains: Vec<String>,
        total_rules: usize,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum TabTier {
    Active,
    Warm,
    Cryo,
}

pub struct TabState {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub scroll_y: f64,
    pub is_pinned: bool,
    pub tier: TabTier,
    pub last_active: Instant,
    pub loading_since: Option<Instant>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TabDto {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub tier: String,
    pub idle_secs: u64,
    pub is_pinned: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ShellStateDto {
    pub active_id: u64,
    pub active_url: String,
    pub tabs: Vec<TabDto>,
    pub history: Vec<config::HistoryEntry>,
    pub update_status: String,
    pub update_version: String,
    pub update_ready: bool,
    pub media_title: String,
    pub media_playing: bool,
    pub download_name: String,
    pub download_active: bool,
    pub download_done: bool,
    pub split_active: bool,
    pub workspace: usize,
    pub blocked_count: usize,
    pub config: Option<AppConfig>,
}

#[derive(Debug, Deserialize)]
struct IpcPayload {
    cmd: String,
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    path: Option<String>,
    #[serde(default)]
    tab_id: Option<u64>,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    scroll_y: Option<f64>,
    #[serde(default)]
    count: Option<usize>,
    #[serde(default)]
    items: Option<serde_json::Value>,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    target: Option<String>,
    #[serde(default)]
    kinds: Option<String>,
    #[serde(default)]
    action: Option<String>,
    #[serde(default)]
    engine: Option<String>,
    #[serde(default)]
    config: Option<AppConfig>,
}

fn base64_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 63) as usize] as char);
        out.push(TABLE[((triple >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((triple >> 6) & 63) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(triple & 63) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

fn load_wallpaper_data_url(path: &str) -> String {
    let clean = path.trim();
    if clean.is_empty() {
        return String::new();
    }
    let bytes = match fs::read(clean) {
        Ok(b) => b,
        Err(_) => return String::new(),
    };
    if bytes.is_empty() || bytes.len() > 8 * 1024 * 1024 {
        return String::new();
    }
    let lower = clean.to_lowercase();
    let mime = if lower.ends_with(".png") {
        "image/png"
    } else if lower.ends_with(".gif") {
        "image/gif"
    } else if lower.ends_with(".webp") {
        "image/webp"
    } else if lower.ends_with(".bmp") {
        "image/bmp"
    } else {
        "image/jpeg"
    };
    format!("data:{};base64,{}", mime, base64_encode(&bytes))
}

#[cfg(target_os = "windows")]
#[repr(C)]
#[allow(non_snake_case)]
struct OpenFileNameW {
    lStructSize: u32,
    hwndOwner: *mut std::ffi::c_void,
    hInstance: *mut std::ffi::c_void,
    lpstrFilter: *const u16,
    lpstrCustomFilter: *mut u16,
    nMaxCustFilter: u32,
    nFilterIndex: u32,
    lpstrFile: *mut u16,
    nMaxFile: u32,
    lpstrFileTitle: *mut u16,
    nMaxFileTitle: u32,
    lpstrInitialDir: *const u16,
    lpstrTitle: *const u16,
    Flags: u32,
    nFileOffset: u16,
    nFileExtension: u16,
    lpstrDefExt: *const u16,
    lCustData: isize,
    lpfnHook: *mut std::ffi::c_void,
    lpTemplateName: *const u16,
    pvReserved: *mut std::ffi::c_void,
    dwReserved: u32,
    FlagsEx: u32,
}

#[cfg(target_os = "windows")]
#[link(name = "comdlg32")]
extern "system" {
    fn GetOpenFileNameW(ofn: *mut OpenFileNameW) -> i32;
}

fn pick_file_dialog(display: &str, pattern: &str, title: &str) -> Option<String> {
    #[cfg(target_os = "windows")]
    {
        const OFN_EXPLORER: u32 = 0x0008_0000;
        const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;
        const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
        const OFN_NOCHANGEDIR: u32 = 0x0000_0008;

        let mut buffer = vec![0u16; 2048];
        let filter_wide: Vec<u16> = format!("{}\0{}\0\0", display, pattern).encode_utf16().collect();
        let title_wide: Vec<u16> = format!("{}\0", title).encode_utf16().collect();

        let mut ofn = OpenFileNameW {
            lStructSize: std::mem::size_of::<OpenFileNameW>() as u32,
            hwndOwner: std::ptr::null_mut(),
            hInstance: std::ptr::null_mut(),
            lpstrFilter: filter_wide.as_ptr(),
            lpstrCustomFilter: std::ptr::null_mut(),
            nMaxCustFilter: 0,
            nFilterIndex: 1,
            lpstrFile: buffer.as_mut_ptr(),
            nMaxFile: buffer.len() as u32,
            lpstrFileTitle: std::ptr::null_mut(),
            nMaxFileTitle: 0,
            lpstrInitialDir: std::ptr::null(),
            lpstrTitle: title_wide.as_ptr(),
            Flags: OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
            nFileOffset: 0,
            nFileExtension: 0,
            lpstrDefExt: std::ptr::null(),
            lCustData: 0,
            lpfnHook: std::ptr::null_mut(),
            lpTemplateName: std::ptr::null(),
            pvReserved: std::ptr::null_mut(),
            dwReserved: 0,
            FlagsEx: 0,
        };

        let ok = unsafe { GetOpenFileNameW(&mut ofn) };
        if ok == 0 {
            return None;
        }
        let end = buffer.iter().position(|&c| c == 0).unwrap_or(0);
        if end == 0 {
            return None;
        }
        Some(String::from_utf16_lossy(&buffer[..end]))
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (display, pattern, title);
        None
    }
}

fn pick_wallpaper_dialog() -> Option<String> {
    #[cfg(target_os = "windows")]
    {
        const OFN_EXPLORER: u32 = 0x0008_0000;
        const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;
        const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
        const OFN_NOCHANGEDIR: u32 = 0x0000_0008;

        let mut buffer = vec![0u16; 2048];
        let filter: Vec<u16> =
            "Изображения\0*.jpg;*.jpeg;*.png;*.bmp;*.gif;*.webp\0Все файлы\0*.*\0\0"
                .encode_utf16()
                .collect();
        let title: Vec<u16> = "Выберите фон\0".encode_utf16().collect();

        let mut ofn = OpenFileNameW {
            lStructSize: std::mem::size_of::<OpenFileNameW>() as u32,
            hwndOwner: std::ptr::null_mut(),
            hInstance: std::ptr::null_mut(),
            lpstrFilter: filter.as_ptr(),
            lpstrCustomFilter: std::ptr::null_mut(),
            nMaxCustFilter: 0,
            nFilterIndex: 1,
            lpstrFile: buffer.as_mut_ptr(),
            nMaxFile: buffer.len() as u32,
            lpstrFileTitle: std::ptr::null_mut(),
            nMaxFileTitle: 0,
            lpstrInitialDir: std::ptr::null(),
            lpstrTitle: title.as_ptr(),
            Flags: OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
            nFileOffset: 0,
            nFileExtension: 0,
            lpstrDefExt: std::ptr::null(),
            lCustData: 0,
            lpfnHook: std::ptr::null_mut(),
            lpTemplateName: std::ptr::null(),
            pvReserved: std::ptr::null_mut(),
            dwReserved: 0,
            FlagsEx: 0,
        };

        let ok = unsafe { GetOpenFileNameW(&mut ofn) };
        if ok == 0 {
            return None;
        }
        let end = buffer.iter().position(|&c| c == 0).unwrap_or(0);
        if end == 0 {
            return None;
        }
        Some(String::from_utf16_lossy(&buffer[..end]))
    }
    #[cfg(not(target_os = "windows"))]
    {
        None
    }
}

#[cfg(target_os = "windows")]
#[link(name = "gdi32")]
extern "system" {
    fn CreateSolidBrush(color: u32) -> *mut std::ffi::c_void;
}

#[cfg(target_os = "windows")]
#[link(name = "user32")]
extern "system" {
    fn SetClassLongPtrW(
        hwnd: *mut std::ffi::c_void,
        index: i32,
        value: isize,
    ) -> isize;
    fn InvalidateRect(hwnd: *mut std::ffi::c_void, rect: *const std::ffi::c_void, erase: i32) -> i32;
}

#[cfg(target_os = "windows")]
#[repr(C)]
struct WinPoint {
    x: i32,
    y: i32,
}

#[cfg(target_os = "windows")]
#[repr(C)]
struct WinRect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[cfg(target_os = "windows")]
#[link(name = "user32")]
extern "system" {
    fn GetCursorPos(pt: *mut WinPoint) -> i32;
    fn GetWindowRect(hwnd: *mut std::ffi::c_void, rect: *mut WinRect) -> i32;
    fn IsZoomed(hwnd: *mut std::ffi::c_void) -> i32;
    fn ReleaseCapture() -> i32;
    fn SendMessageW(
        hwnd: *mut std::ffi::c_void,
        msg: u32,
        wparam: usize,
        lparam: isize,
    ) -> isize;
    fn SetWindowLongPtrW(hwnd: *mut std::ffi::c_void, index: i32, value: isize) -> isize;
    fn CallWindowProcW(
        prev: *const std::ffi::c_void,
        hwnd: *mut std::ffi::c_void,
        msg: u32,
        wparam: usize,
        lparam: isize,
    ) -> isize;
    fn DefWindowProcW(
        hwnd: *mut std::ffi::c_void,
        msg: u32,
        wparam: usize,
        lparam: isize,
    ) -> isize;
}

#[cfg(target_os = "windows")]
static OLD_WNDPROC: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

#[cfg(target_os = "windows")]
unsafe fn border_hit(hwnd: *mut std::ffi::c_void) -> Option<isize> {
    if IsZoomed(hwnd) != 0 {
        return None;
    }
    let mut pt = WinPoint { x: 0, y: 0 };
    if GetCursorPos(&mut pt) == 0 {
        return None;
    }
    let mut rect = WinRect {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    if GetWindowRect(hwnd, &mut rect) == 0 {
        return None;
    }
    let border = 6;
    let on_left = pt.x >= rect.left && pt.x < rect.left + border;
    let on_right = pt.x <= rect.right && pt.x > rect.right - border;
    let on_top = pt.y >= rect.top && pt.y < rect.top + border;
    let on_bottom = pt.y <= rect.bottom && pt.y > rect.bottom - border;

    if on_top && on_left {
        return Some(13);
    }
    if on_top && on_right {
        return Some(14);
    }
    if on_bottom && on_left {
        return Some(16);
    }
    if on_bottom && on_right {
        return Some(17);
    }
    if on_left {
        return Some(10);
    }
    if on_right {
        return Some(11);
    }
    if on_top {
        return Some(12);
    }
    if on_bottom {
        return Some(15);
    }
    None
}

#[cfg(target_os = "windows")]
unsafe extern "system" fn onyx_wndproc(
    hwnd: *mut std::ffi::c_void,
    msg: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    if msg == 0x0084 {
        if let Some(hit) = border_hit(hwnd) {
            return hit;
        }
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let old = OLD_WNDPROC.load(std::sync::atomic::Ordering::SeqCst);
    if old == 0 {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    CallWindowProcW(
        old as *const std::ffi::c_void,
        hwnd,
        msg,
        wparam,
        lparam,
    )
}

fn install_frame_proc(window: &Window) {
    #[cfg(target_os = "windows")]
    {
        use tao::platform::windows::WindowExtWindows;
        let hwnd = window.hwnd() as *mut std::ffi::c_void;
        unsafe {
            let previous = SetWindowLongPtrW(hwnd, -4, onyx_wndproc as *const () as usize as isize);
            OLD_WNDPROC.store(previous, std::sync::atomic::Ordering::SeqCst);
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = window;
    }
}

fn window_screen_bounds(window: &Window) -> Option<(i32, i32)> {
    #[cfg(target_os = "windows")]
    {
        use tao::platform::windows::WindowExtWindows;
        let hwnd = window.hwnd() as *mut std::ffi::c_void;
        let mut rect = WinRect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        unsafe {
            if GetWindowRect(hwnd, &mut rect) == 0 {
                return None;
            }
        }
        let width = rect.right - rect.left;
        if width <= 0 {
            return None;
        }
        Some((rect.left, width))
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = window;
        None
    }
}

fn read_clipboard() -> Option<String> {
    let mut command = Command::new("powershell");
    command.args([
        "-NoProfile",
        "-WindowStyle",
        "Hidden",
        "-Command",
        "Get-Clipboard -Raw",
    ]);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let output = command.output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

fn reg_add(key: &str, name: Option<&str>, value: &str) {
    let mut command = Command::new("reg");
    command.args(["add", key]);
    match name {
        Some(field) => {
            command.args(["/v", field, "/t", "REG_SZ", "/d", value, "/f"]);
        }
        None => {
            command.args(["/ve", "/t", "REG_SZ", "/d", value, "/f"]);
        }
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let _ = command.output();
}

fn register_default_browser() {
    let exe = std::env::current_exe()
        .map(|path| path.to_string_lossy().to_string())
        .unwrap_or_default();
    let command = format!("\"{}\" \"%1\"", exe);
    reg_add(
        r"HKCU\Software\Classes\OnyxHTML",
        None,
        "Onyx HTML Document",
    );
    reg_add(
        r"HKCU\Software\Classes\OnyxHTML\shell\open\command",
        None,
        &command,
    );
    reg_add(
        r"HKCU\Software\Classes\OnyxURL",
        None,
        "Onyx URL Handler",
    );
    reg_add(
        r"HKCU\Software\Classes\OnyxURL\shell\open\command",
        None,
        &command,
    );
    reg_add(
        r"HKCU\Software\Onyx\Capabilities",
        Some("ApplicationName"),
        "Onyx",
    );
    reg_add(
        r"HKCU\Software\Onyx\Capabilities",
        Some("ApplicationDescription"),
        "Onyx Browser",
    );
    reg_add(
        r"HKCU\Software\Onyx\Capabilities",
        Some("ApplicationIcon"),
        &format!("{},0", exe),
    );
    reg_add(
        r"HKCU\Software\Onyx\Capabilities\URLAssociations",
        Some("http"),
        "OnyxURL",
    );
    reg_add(
        r"HKCU\Software\Onyx\Capabilities\URLAssociations",
        Some("https"),
        "OnyxURL",
    );
    for ext in [".html", ".htm", ".pdf", ".svg"] {
        reg_add(
            r"HKCU\Software\Onyx\Capabilities\FileAssociations",
            Some(ext),
            "OnyxHTML",
        );
    }
    reg_add(
        r"HKCU\Software\RegisteredApplications",
        Some("Onyx"),
        r"Software\Onyx\Capabilities",
    );
    let _ = Command::new("cmd")
        .args(["/c", "start", "", "ms-settings:defaultapps"])
        .spawn();
}

fn start_window_drag(window: &Window) {
    #[cfg(target_os = "windows")]
    {
        use tao::platform::windows::WindowExtWindows;
        let hwnd = window.hwnd() as *mut std::ffi::c_void;
        unsafe {
            ReleaseCapture();
            SendMessageW(hwnd, 0x00A1, 2, 0);
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = window;
    }
}

#[cfg(target_os = "windows")]
#[link(name = "shell32")]
extern "system" {
    fn SetCurrentProcessExplicitAppUserModelID(app_id: *const u16) -> i32;
}

fn apply_app_id() {
    #[cfg(target_os = "windows")]
    {
        let app_id: Vec<u16> = "Onyx.Browser"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        unsafe {
            SetCurrentProcessExplicitAppUserModelID(app_id.as_ptr());
        }
    }
}

#[cfg(target_os = "windows")]
#[link(name = "user32")]
extern "system" {
    fn LoadImageW(
        instance: *mut std::ffi::c_void,
        name: *const u16,
        image_type: u32,
        cx: i32,
        cy: i32,
        load: u32,
    ) -> *mut std::ffi::c_void;
}

fn apply_window_icon(window: &Window) {
    #[cfg(target_os = "windows")]
    {
        use tao::platform::windows::WindowExtWindows;
        const ICON_BYTES: &[u8] = include_bytes!("../assets/logo.ico");
        let mut icon_path = std::env::temp_dir();
        icon_path.push("onyx-window-icon.ico");
        let _ = fs::write(&icon_path, ICON_BYTES);
        let wide_path: Vec<u16> = icon_path
            .to_string_lossy()
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let hwnd = window.hwnd() as *mut std::ffi::c_void;
        unsafe {
            let big = LoadImageW(
                std::ptr::null_mut(),
                wide_path.as_ptr(),
                1,
                256,
                256,
                0x0000_0010,
            );
            let small = LoadImageW(
                std::ptr::null_mut(),
                wide_path.as_ptr(),
                1,
                32,
                32,
                0x0000_0010,
            );
            if !big.is_null() {
                SendMessageW(hwnd, 0x0080, 1, big as isize);
            }
            if !small.is_null() {
                SendMessageW(hwnd, 0x0080, 0, small as isize);
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = window;
    }
}

fn paint_window_black(window: &Window) {
    #[cfg(target_os = "windows")]
    {
        use tao::platform::windows::WindowExtWindows;
        let hwnd = window.hwnd() as *mut std::ffi::c_void;
        unsafe {
            let brush = CreateSolidBrush(0x0000_0000);
            SetClassLongPtrW(hwnd, -10, brush as isize);
            InvalidateRect(hwnd, std::ptr::null(), 1);
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = window;
    }
}

fn internal_title_for(url: &str) -> String {    if url.starts_with("onyx://extensions") {
        "Расширения".to_string()
    } else if url.starts_with("onyx://history") {
        "Журнал".to_string()
    } else if url.starts_with("onyx://settings")
        || url.starts_with("onyx://customize")
        || url.starts_with("onyx://memory")
    {
        "Настройки".to_string()
    } else {
        "Новая вкладка".to_string()
    }
}

struct BrowserApp {
    config: AppConfig,
    remote_domains: Arc<Vec<String>>,
    web_context: WebContext,
    shell_webview: WebView,
    tab_webviews: HashMap<u64, WebView>,
    tabs: Vec<TabState>,
    active_tab_id: u64,
    next_tab_id: u64,
    dropdown_webview: Option<WebView>,
    menu_webview: Option<WebView>,
    toast_webview: Option<WebView>,
    toast_seq: u64,
    download_webview: Option<WebView>,
    download_seq: u64,
    spotlight_webview: Option<WebView>,
    closed_tabs: Vec<String>,
    zen_peek: bool,
    update_status: String,
    update_version: String,
    update_ready: bool,
    last_state_signature: String,
    last_config_json: String,
    media_tab: Option<u64>,
    media_title: String,
    media_playing: bool,
    download_active: bool,
    download_name: String,
    download_done: bool,
    split: Option<(u64, u64)>,
    split_ratio: f64,
    split_handle: Option<WebView>,
    panic_tab: Option<u64>,
    panic_prev: u64,
    peek_content: Option<WebView>,
    peek_backdrop: Option<WebView>,
    intro_webview: Option<WebView>,
    peek_bar: Option<WebView>,
    peek_url: String,
    reader_tab: Option<u64>,
    workspace: usize,
    dropdown_epoch: u64,
    tabs_epoch: u64,
    pending_dropdown: Option<serde_json::Value>,
    wallpaper_url: String,
    mem_ctrl: MemoryController,
    blocked_counter: Arc<AtomicUsize>,
    proxy: EventLoopProxy<UserEvent>,
    last_tick: Instant,
    last_auto_trim: Instant,
}

impl BrowserApp {
    fn new(window: &Window, proxy: EventLoopProxy<UserEvent>) -> Self {
        let mut config = AppConfig::load();
        let remote_domains = Arc::new(AppConfig::load_remote_domains());
        flags::apply_environment_flags(&config);

        let profile_path = AppConfig::profile_dir_for(config.workspace);
        let mut web_context = WebContext::new(Some(profile_path));

        let scale = window.scale_factor();
        let win_size = window.inner_size().to_logical::<f64>(scale);
        let bar_h = config.bar_height();

        let shell_html = ui::build_shell_html(&config);
        let p_clone = proxy.clone();
        let shell_webview = WebViewBuilder::with_web_context(&mut web_context)
            .with_bounds(Rect {
                position: WryLogicalPosition::new(0.0, 0.0).into(),
                size: WryLogicalSize::new(win_size.width.max(400.0), bar_h).into(),
            })
            .with_html(shell_html)
            .with_ipc_handler(move |req| {
                let _ = p_clone.send_event(UserEvent::IpcMessage(req.body().to_string()));
            })
            .build_as_child(window)
            .expect("Failed to build shell webview");

        let mem_ctrl = MemoryController::new();
        let wallpaper_url = load_wallpaper_data_url(&config.home_wallpaper);
        updater::cleanup_old();
        let pending_session = std::mem::take(&mut config.pending_session);
        let workspace_index = config.workspace;
        let updater_proxy = proxy.clone();

        let mut app = Self {
            config,
            remote_domains,
            web_context,
            shell_webview,
            tab_webviews: HashMap::new(),
            tabs: Vec::new(),
            active_tab_id: 1,
            next_tab_id: 1,
            dropdown_webview: None,
            menu_webview: None,
            toast_webview: None,
            toast_seq: 0,
            download_webview: None,
            download_seq: 0,
            spotlight_webview: None,
            closed_tabs: Vec::new(),
            zen_peek: false,
            update_status: String::from("Проверка обновлений..."),
            update_version: String::new(),
            update_ready: false,
            last_state_signature: String::new(),
            last_config_json: String::new(),
            media_tab: None,
            media_title: String::new(),
            media_playing: false,
            download_active: false,
            download_name: String::new(),
            download_done: false,
            split: None,
            split_ratio: 0.5,
            split_handle: None,
            panic_tab: None,
            panic_prev: 0,
            peek_content: None,
            peek_backdrop: None,
            intro_webview: None,
            peek_bar: None,
            peek_url: String::new(),
            reader_tab: None,
            workspace: workspace_index,
            dropdown_epoch: 0,
            tabs_epoch: 0,
            pending_dropdown: None,
            wallpaper_url,
            mem_ctrl,
            blocked_counter: Arc::new(AtomicUsize::new(0)),
            proxy,
            last_tick: Instant::now(),
            last_auto_trim: Instant::now(),
        };

        let mut opened = false;
        if !pending_session.is_empty() {
            app.config.save();
            for url in pending_session {
                app.create_new_tab(window, &url);
                opened = true;
            }
        }
        if !opened {
            let space = app.workspace;
            if let Some(urls) = app.config.space_sessions.get(space).cloned() {
                if !urls.is_empty() {
                    for url in urls {
                        app.create_new_tab(window, &url);
                        opened = true;
                    }
                }
            }
        }
        if !opened && app.config.restore_session && !app.config.last_session_urls.is_empty() {
            let urls = app.config.last_session_urls.clone();
            for u in urls {
                app.create_new_tab(window, &u);
                opened = true;
            }
        }
        if !opened {
            if app.config.startup_mode == "custom"
                && !app.config.custom_homepage.trim().is_empty()
            {
                let target = app.config.custom_homepage.clone();
                app.create_new_tab(window, &target);
            } else {
                app.create_new_tab(window, "onyx://home");
            }
        }

        let force_intro = std::env::args().any(|arg| arg == "--intro");
        if app.config.first_run || force_intro {
            app.show_intro(window);
            if !force_intro {
                app.config.first_run = false;
                app.config.save();
            }
        }

        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(30));
            loop {
                if let Some(info) = updater::check() {
                    let target = updater::pending_path();
                    if updater::download(&info, &target) {
                        let _ = updater_proxy.send_event(UserEvent::UpdateReady {
                            version: info.version,
                            force: info.force,
                        });
                    } else {
                        let _ = updater_proxy.send_event(UserEvent::UpdateStatus {
                            status: String::from("Ошибка загрузки обновления"),
                        });
                    }
                } else {
                    let _ = updater_proxy.send_event(UserEvent::UpdateStatus {
                        status: String::from("Установлена последняя версия"),
                    });
                }
                std::thread::sleep(Duration::from_secs(30 * 60));
            }
        });

        app
    }

    fn save_session_state(&mut self) {
        if self.config.restore_session {
            self.config.last_session_urls = self.tabs.iter().map(|t| t.url.clone()).collect();
            self.config.save();
        }
    }

    fn bar_h(&self) -> f64 {
        if self.config.zen_mode && !self.zen_peek {
            0.0
        } else if self.config.compact_tabs {
            74.0
        } else {
            86.0
        }
    }

    fn content_rect(&self, window: &Window) -> Rect {
        let scale = window.scale_factor();
        let size = window.inner_size().to_logical::<f64>(scale);
        let bar_h = self.bar_h();
        let content_h = (size.height - bar_h).max(100.0);
        Rect {
            position: WryLogicalPosition::new(0.0, bar_h).into(),
            size: WryLogicalSize::new(size.width.max(400.0), content_h).into(),
        }
    }

    fn shell_rect(&self, window: &Window) -> Rect {
        let scale = window.scale_factor();
        let size = window.inner_size().to_logical::<f64>(scale);
        let bar_h = self.bar_h();
        Rect {
            position: WryLogicalPosition::new(0.0, 0.0).into(),
            size: WryLogicalSize::new(size.width.max(400.0), bar_h.max(1.0)).into(),
        }
    }

    fn dropdown_rect(&self, window: &Window, count: usize) -> Rect {
        let scale = window.scale_factor();
        let size = window.inner_size().to_logical::<f64>(scale);
        let width = (size.width - 320.0).clamp(260.0, 600.0);
        let height = count.clamp(1, 6) as f64 * 38.0 + 18.0;
        Rect {
            position: WryLogicalPosition::new(150.0, self.bar_h()).into(),
            size: WryLogicalSize::new(width, height).into(),
        }
    }

    fn hide_dropdown(&mut self) {
        self.pending_dropdown = None;
        if let Some(wv) = &self.dropdown_webview {
            let _ = wv.set_visible(false);
        }
    }

    fn menu_rect(&self, window: &Window) -> Rect {
        let scale = window.scale_factor();
        let size = window.inner_size().to_logical::<f64>(scale);
        let width = 344.0;
        let height = (size.height - self.bar_h() - 24.0)
            .clamp(240.0, 420.0);
        let x = (size.width - width - 12.0).max(12.0);
        Rect {
            position: WryLogicalPosition::new(x, self.bar_h() + 4.0).into(),
            size: WryLogicalSize::new(width, height).into(),
        }
    }

    fn close_menu(&mut self) {
        self.menu_webview = None;
    }

    fn open_menu(&mut self, window: &Window) {
        self.menu_webview = None;
        let html = ui::build_menu_html(&self.config);
        let p = self.proxy.clone();
        let rect = self.menu_rect(window);
        self.menu_webview = WebViewBuilder::with_web_context(&mut self.web_context)
            .with_bounds(rect)
            .with_transparent(true)
            .with_html(html)
            .with_ipc_handler(move |req| {
                let _ = p.send_event(UserEvent::IpcMessage(req.body().to_string()));
            })
            .build_as_child(window)
            .ok();
    }

    fn toggle_menu(&mut self, window: &Window) {
        if self.menu_webview.is_some() {
            self.close_menu();
        } else {
            self.open_menu(window);
        }
    }

    fn apply_zoom(&mut self) {
        let zoom = (self.config.default_zoom_percent.clamp(50, 200) as f64) / 100.0;
        for wv in self.tab_webviews.values() {
            let _ = wv.zoom(zoom);
        }
    }

    fn show_dropdown(&mut self, window: &Window, count: usize, items: serde_json::Value) {
        if count == 0 {
            self.hide_dropdown();
            return;
        }
        let count = count.clamp(1, 6);
        let rebuild =
            self.dropdown_webview.is_none() || self.dropdown_epoch < self.tabs_epoch;

        if rebuild {
            self.dropdown_webview = None;
            let html = ui::build_dropdown_html();
            let p = self.proxy.clone();
            let rect = self.dropdown_rect(window, count);
            let built = WebViewBuilder::with_web_context(&mut self.web_context)
                .with_bounds(rect)
                .with_transparent(true)
                .with_html(html)
                .with_ipc_handler(move |req| {
                    let _ =
                        p.send_event(UserEvent::IpcMessage(req.body().to_string()));
                })
                .build_as_child(window)
                .ok();
            self.dropdown_webview = built;
            self.dropdown_epoch = self.tabs_epoch + 1;
        }

        self.pending_dropdown = Some(items.clone());

        if let Some(wv) = &self.dropdown_webview {
            let _ = wv.set_bounds(self.dropdown_rect(window, count));
            let _ = wv.set_visible(true);
            let script = format!(
                "if(window.__onyxSetItems) window.__onyxSetItems({});",
                items
            );
            let _ = wv.evaluate_script(&script);
        }
    }

    fn offscreen_rect(&self, window: &Window) -> Rect {
        let scale = window.scale_factor();
        let size = window.inner_size().to_logical::<f64>(scale);
        Rect {
            position: WryLogicalPosition::new(-20000.0, 0.0).into(),
            size: WryLogicalSize::new(size.width.max(400.0), 400.0).into(),
        }
    }

    fn state_signature(&self) -> String {
        let mut signature = String::with_capacity(256);
        signature.push_str(&self.active_tab_id.to_string());
        signature.push_str("|");
        signature.push_str(&self.blocked_counter.load(Ordering::Relaxed).to_string());
        signature.push_str("|");
        signature.push_str(if self.media_playing { "1" } else { "0" });
        signature.push_str(&self.media_title);
        signature.push_str("|");
        signature.push_str(if self.download_active { "1" } else { "0" });
        signature.push_str(if self.download_done { "1" } else { "0" });
        signature.push_str(&self.download_name);
        signature.push_str("|");
        signature.push_str(&self.update_status);
        signature.push_str(&self.update_version);
        signature.push_str("|");
        signature.push_str(&self.workspace.to_string());
        for tab in &self.tabs {
            signature.push_str("#");
            signature.push_str(&tab.id.to_string());
            signature.push_str(":");
            signature.push_str(&tab.title);
            signature.push_str("@");
            signature.push_str(&tab.url);
            signature.push_str(match tab.tier {
                TabTier::Active => "A",
                TabTier::Warm => "W",
                TabTier::Cryo => "C",
            });
            if tab.is_pinned {
                signature.push_str("P");
            }
        }
        signature
    }

    fn build_state_dto(&self, include_config: bool) -> ShellStateDto {
        let now = Instant::now();
        let active_url = self
            .tabs
            .iter()
            .find(|t| t.id == self.active_tab_id)
            .map(|t| t.url.clone())
            .unwrap_or_else(|| "onyx://home".to_string());

        let tabs = self
            .tabs
            .iter()
            .map(|t| TabDto {
                id: t.id,
                title: t.title.clone(),
                url: t.url.clone(),
                tier: match t.tier {
                    TabTier::Active => "Active".to_string(),
                    TabTier::Warm => "Warm".to_string(),
                    TabTier::Cryo => "Cryo".to_string(),
                },
                idle_secs: now.duration_since(t.last_active).as_secs(),
                is_pinned: t.is_pinned,
            })
            .collect();

        ShellStateDto {
            active_id: self.active_tab_id,
            active_url,
            tabs,
            history: self.config.history_for_ui(),
            update_status: self.update_status.clone(),
            update_version: self.update_version.clone(),
            update_ready: self.update_ready,
            media_title: self.media_title.clone(),
            media_playing: self.media_playing,
            download_name: self.download_name.clone(),
            download_active: self.download_active,
            download_done: self.download_done,
            split_active: self.split.is_some(),
            workspace: self.workspace,
            blocked_count: self.blocked_counter.load(Ordering::Relaxed),
            config: if include_config {
                Some(self.config.clone())
            } else {
                None
            },
        }
    }

    fn spawn_tab_webview(
        &mut self,
        window: &Window,
        tab_id: u64,
        target_url: &str,
        scroll_y: f64,
    ) -> Option<WebView> {
        let rect = self.content_rect(window);
        let init_script = shield::build_site_init_script(
            &self.config,
            &self.remote_domains,
            tab_id,
            scroll_y,
        );
        let p_ipc = self.proxy.clone();
        let custom_blocked = self.config.custom_blocked_domains.clone();
        let remote_blocked = self.remote_domains.clone();
        let blocked_cnt = self.blocked_counter.clone();

        let internal_html = if target_url.starts_with("onyx://") {
            let dto = self.build_state_dto(true);
            let state_json = serde_json::to_string(&dto).unwrap_or_else(|_| "{}".to_string());
            Some(ui::build_internal_page_html(
                target_url,
                &self.config,
                &state_json,
            ))
        } else {
            None
        };

        let ua_override = self.config.resolved_user_agent();

        let download_dir = self.config.download_directory.clone();
        let proxy_started = self.proxy.clone();
        let proxy_done = self.proxy.clone();

        let mut builder = WebViewBuilder::with_web_context(&mut self.web_context)
            .with_bounds(rect)
            .with_background_color((0, 0, 0, 255))
            .with_initialization_script(&init_script)
            .with_ipc_handler(move |req| {
                let _ = p_ipc.send_event(UserEvent::IpcMessage(req.body().to_string()));
            })
            .with_download_started_handler(move |url: String, path: &mut PathBuf| {
                let dir = if download_dir.trim().is_empty() {
                    AppConfig::default_downloads_dir()
                } else {
                    download_dir.clone()
                };
                let _ = fs::create_dir_all(&dir);
                let raw_name = url
                    .rsplit('/')
                    .next()
                    .unwrap_or("download")
                    .split('?')
                    .next()
                    .unwrap_or("download")
                    .to_string();
                let name = if raw_name.is_empty() {
                    "download".to_string()
                } else {
                    raw_name
                };
                let mut target = PathBuf::from(&dir);
                target.push(&name);
                *path = target;
                let _ = proxy_started.send_event(UserEvent::DownloadStarted {
                    name: name.clone(),
                });
                true
            })
            .with_download_completed_handler(move |_url: String, path: Option<PathBuf>, ok: bool| {
                if !ok {
                    return;
                }
                if let Some(p) = path {
                    let name = p
                        .file_name()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_else(|| "download".to_string());
                    let size = fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
                    let _ = proxy_done.send_event(UserEvent::DownloadDone { name, size });
                }
            })
            .with_navigation_handler(move |nav_url: String| {
                if shield::should_block_url(&nav_url, &custom_blocked, &remote_blocked) {
                    blocked_cnt.fetch_add(1, Ordering::Relaxed);
                    false
                } else {
                    true
                }
            });

        if let Some(ua) = ua_override {
            builder = builder.with_user_agent(&ua);
        }

        if let Some(html) = internal_html {
            builder = builder.with_html(html);
        } else {
            builder = builder.with_url(target_url);
        }

        let built = builder.build_as_child(window).ok();
        if let Some(wv) = &built {
            let zoom = (self.config.default_zoom_percent.clamp(50, 200) as f64) / 100.0;
            let _ = wv.zoom(zoom);
            self.tabs_epoch = self.tabs_epoch.wrapping_add(1);
        }
        built
    }

    fn create_new_tab(&mut self, window: &Window, raw_url: &str) {
        self.hide_dropdown();
        self.close_menu();
        self.close_spotlight();
        let (clean_url, stripped) = shield::sanitize_url(raw_url, &self.config);
        if stripped > 0 {
            self.blocked_counter.fetch_add(stripped, Ordering::Relaxed);
        }

        let id = self.next_tab_id;
        self.next_tab_id += 1;

        let title = if clean_url.starts_with("onyx://") {
            internal_title_for(&clean_url)
        } else {
            clean_url.clone()
        };

        let tab = TabState {
            id,
            title,
            url: clean_url.clone(),
            scroll_y: 0.0,
            is_pinned: false,
            tier: TabTier::Active,
            last_active: Instant::now(),
            loading_since: if clean_url.starts_with("onyx://") {
                None
            } else {
                Some(Instant::now())
            },
        };
        self.tabs.push(tab);

        if let Some(wv) = self.spawn_tab_webview(window, id, &clean_url, 0.0) {
            self.tab_webviews.insert(id, wv);
        }

        self.switch_to_tab(window, id);
        self.save_session_state();
    }

    fn switch_to_tab(&mut self, window: &Window, target_id: u64) {
        if !self.tabs.iter().any(|t| t.id == target_id) {
            return;
        }
        self.hide_dropdown();
        self.close_menu();
        self.close_spotlight();

        for t in &mut self.tabs {
            if t.id == target_id {
                t.tier = TabTier::Active;
                t.last_active = Instant::now();
            } else if t.tier == TabTier::Active {
                t.tier = TabTier::Warm;
                t.last_active = Instant::now();
            }
        }
        self.active_tab_id = target_id;

        if !self.tab_webviews.contains_key(&target_id) {
            let (url, scroll_y) = self
                .tabs
                .iter()
                .find(|t| t.id == target_id)
                .map(|t| (t.url.clone(), t.scroll_y))
                .unwrap_or_else(|| ("onyx://home".to_string(), 0.0));

            if let Some(wv) = self.spawn_tab_webview(window, target_id, &url, scroll_y) {
                self.tab_webviews.insert(target_id, wv);
            }
        }

        self.apply_layout(window);

        self.enforce_warm_pool_limit();
        self.sync_all_views();
    }

    fn enforce_warm_pool_limit(&mut self) {
        let limit = self.config.warm_pool_limit;
        let mut warm_tabs: Vec<(u64, Instant)> = self
            .tabs
            .iter()
            .filter(|t| t.tier == TabTier::Warm && !t.is_pinned)
            .map(|t| (t.id, t.last_active))
            .collect();

        warm_tabs.sort_by_key(|&(_, ts)| ts);

        while warm_tabs.len() > limit {
            let (oldest_id, _) = warm_tabs.remove(0);
            self.freeze_tab(oldest_id);
        }
    }

    fn freeze_tab(&mut self, tab_id: u64) {
        if tab_id == self.active_tab_id {
            return;
        }
        self.clear_media_if_tab(tab_id);
        if let Some(t) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
            t.tier = TabTier::Cryo;
        }
        if let Some(wv) = self.tab_webviews.remove(&tab_id) {
            drop(wv);
        }
        self.sync_all_views();
    }

    fn freeze_all_background_tabs(&mut self) -> usize {
        let bg_ids: Vec<u64> = self
            .tabs
            .iter()
            .filter(|t| t.id != self.active_tab_id && t.tier != TabTier::Cryo)
            .map(|t| t.id)
            .collect();

        let count = bg_ids.len();
        for id in bg_ids {
            self.clear_media_if_tab(id);
            if let Some(t) = self.tabs.iter_mut().find(|t| t.id == id) {
                t.tier = TabTier::Cryo;
            }
            if let Some(wv) = self.tab_webviews.remove(&id) {
                drop(wv);
            }
        }
        self.sync_all_views();
        count
    }

    fn close_tab(&mut self, window: &Window, tab_id: u64) {
        if self.config.isolate_tab_storage {
            if let Some(wv) = self.tab_webviews.get(&tab_id) {
                let _ = wv.evaluate_script(
                    "try { localStorage.clear(); sessionStorage.clear(); } catch(_) {}",
                );
            }
        }
        if self.tabs.len() <= 1 {
            self.navigate_active(window, "onyx://home");
            return;
        }
        let idx = match self.tabs.iter().position(|t| t.id == tab_id) {
            Some(i) => i,
            None => return,
        };
        let was_active = self.active_tab_id == tab_id;
        if let Some(tab) = self.tabs.get(idx) {
            let url = tab.url.clone();
            if !url.is_empty() {
                self.closed_tabs.push(url);
                if self.closed_tabs.len() > 20 {
                    self.closed_tabs.remove(0);
                }
            }
        }
        self.tabs.remove(idx);

        if was_active {
            let next_idx = idx.min(self.tabs.len() - 1);
            let next_id = self.tabs[next_idx].id;
            self.switch_to_tab(window, next_id);
        }

        if let Some(wv) = self.tab_webviews.remove(&tab_id) {
            drop(wv);
        }

        if !was_active {
            self.sync_all_views();
        }
        self.save_session_state();
    }

    fn navigate_active(&mut self, window: &Window, raw_url: &str) {
        self.hide_dropdown();
        self.close_menu();
        self.close_spotlight();
        let (clean_url, stripped) = shield::sanitize_url(raw_url, &self.config);
        if stripped > 0 {
            self.blocked_counter.fetch_add(stripped, Ordering::Relaxed);
        }

        let active_id = self.active_tab_id;
        self.clear_media_if_tab(active_id);
        if let Some(t) = self.tabs.iter_mut().find(|t| t.id == active_id) {
            t.url = clean_url.clone();
            t.scroll_y = 0.0;
            t.last_active = Instant::now();
            t.loading_since = if clean_url.starts_with("onyx://") {
                None
            } else {
                Some(Instant::now())
            };
            if clean_url.starts_with("onyx://") {
                t.title = internal_title_for(&clean_url);
            } else {
                t.title = clean_url.clone();
            }
        }

        let is_internal = clean_url.starts_with("onyx://");

        if let Some(wv) = self.tab_webviews.get(&active_id) {
            if is_internal {
                let dto = self.build_state_dto(true);
                let state_json = serde_json::to_string(&dto).unwrap_or_else(|_| "{}".to_string());
                let html = ui::build_internal_page_html(
                    &clean_url,
                    &self.config,
                    &state_json,
                );
                let _ = wv.load_html(&html);
            } else {
                let _ = wv.load_url(&clean_url);
            }
            let _ = wv.set_visible(true);
            let _ = wv.set_bounds(self.content_rect(window));
            self.sync_all_views();
            self.save_session_state();
            return;
        }

        if let Some(new_wv) = self.spawn_tab_webview(window, active_id, &clean_url, 0.0) {
            let _ = new_wv.set_visible(true);
            self.tab_webviews.insert(active_id, new_wv);
        }
        self.sync_all_views();
        self.save_session_state();
    }

    fn resize_all(&mut self, window: &Window) {
        self.close_menu();
        self.close_spotlight();
        self.toast_webview = None;
        self.download_webview = None;
        let s_rect = self.shell_rect(window);
        let _ = self.shell_webview.set_bounds(s_rect);

        if let Some(wv) = &self.dropdown_webview {
            let _ = wv.set_visible(false);
        }

        self.apply_layout(window);
    }

    fn sync_all_views(&mut self) {
        let signature = self.state_signature();
        let config_json = serde_json::to_string(&self.config).unwrap_or_default();
        let config_changed = config_json != self.last_config_json;
        if signature == self.last_state_signature && !config_changed {
            return;
        }
        self.last_state_signature = signature;
        self.last_config_json = config_json;
        let dto = self.build_state_dto(config_changed);
        if let Ok(json) = serde_json::to_string(&dto) {
            let script = format!(
                "if(window.__onyxUpdateShell) window.__onyxUpdateShell({});",
                json
            );
            let _ = self.shell_webview.evaluate_script(&script);

            if let Some(active_tab) = self.tabs.iter().find(|t| t.id == self.active_tab_id) {
                if active_tab.url.starts_with("onyx://") {
                    if let Some(wv) = self.tab_webviews.get(&self.active_tab_id) {
                        let int_script = format!(
                            "if(window.__onyxUpdateInternal) window.__onyxUpdateInternal({});",
                            json
                        );
                        let _ = wv.evaluate_script(&int_script);
                    }
                }
            }
        }
    }

    fn show_toast(&mut self, window: &Window, msg: &str) {
        self.toast_seq = self.toast_seq.wrapping_add(1);
        let seq = self.toast_seq;
        self.toast_webview = None;

        let html = ui::build_toast_html(msg);
        let scale = window.scale_factor();
        let size = window.inner_size().to_logical::<f64>(scale);
        let width = 420.0_f64.min((size.width - 32.0).max(200.0));
        let height = 76.0;
        let x = (size.width - width - 16.0).max(8.0);
        let y = (size.height - height - 16.0).max(8.0);

        self.toast_webview = WebViewBuilder::with_web_context(&mut self.web_context)
            .with_bounds(Rect {
                position: WryLogicalPosition::new(x, y).into(),
                size: WryLogicalSize::new(width, height).into(),
            })
            .with_transparent(true)
            .with_focused(false)
            .with_html(html)
            .build_as_child(window)
            .ok();

        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(2500));
            let _ = proxy.send_event(UserEvent::ToastExpired(seq));
        });
    }

    fn show_download_popup(&mut self, window: &Window, name: &str, size: u64) {
        self.download_seq = self.download_seq.wrapping_add(1);
        let seq = self.download_seq;
        self.download_webview = None;

        let size_text = if size >= 1024 * 1024 {
            format!("{:.1} МБ", size as f64 / (1024.0 * 1024.0))
        } else if size >= 1024 {
            format!("{:.1} КБ", size as f64 / 1024.0)
        } else {
            format!("{} Б", size)
        };

        let html = ui::build_download_html(name, &size_text);
        let scale = window.scale_factor();
        let win = window.inner_size().to_logical::<f64>(scale);
        let width = 400.0_f64.min((win.width - 32.0).max(220.0));
        let height = 132.0;
        let x = (win.width - width - 16.0).max(8.0);
        let y = (win.height - height - 16.0).max(8.0);

        let p = self.proxy.clone();
        self.download_webview = WebViewBuilder::with_web_context(&mut self.web_context)
            .with_bounds(Rect {
                position: WryLogicalPosition::new(x, y).into(),
                size: WryLogicalSize::new(width, height).into(),
            })
            .with_transparent(true)
            .with_focused(false)
            .with_html(html)
            .with_ipc_handler(move |req| {
                let _ = p.send_event(UserEvent::IpcMessage(req.body().to_string()));
            })
            .build_as_child(window)
            .ok();

        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(8000));
            let _ = proxy.send_event(UserEvent::DownloadExpired(seq));
        });
    }

    fn purge_and_trim_ram(&mut self, window: &Window) {        let frozen = self.freeze_all_background_tabs();
        let (freed_mb, after_mb) = self.mem_ctrl.trim_working_set();
        self.sync_all_views();
        let msg = format!(
            "Выгружено вкладок: {} · Освобождено {:.1} МБ (ОЗУ: {:.1} МБ)",
            frozen, freed_mb, after_mb
        );
        self.show_toast(window, &msg);
    }

    fn open_downloads_folder(&mut self, window: &Window) {
        let dir = if self.config.download_directory.trim().is_empty() {
            AppConfig::default_downloads_dir()
        } else {
            self.config.download_directory.clone()
        };
        let _ = fs::create_dir_all(&dir);
        let _ = Command::new("explorer.exe").arg(&dir).spawn();
        self.show_toast(window, "Открыта папка загрузок");
    }

    fn clear_browsing_data(&mut self, window: &Window) {
        let clear_js = "try { localStorage.clear(); sessionStorage.clear(); document.cookie.split(';').forEach(function(c){ document.cookie = c.replace(/^ +/, '').replace(/=.*/, '=;expires=' + new Date(0).toUTCString() + ';path=/'); }); } catch(_) {}";
        for wv in self.tab_webviews.values() {
            let _ = wv.evaluate_script(clear_js);
        }
        let profile = AppConfig::profile_dir();
        for sub in ["Cache", "Code Cache", "GPUCache"] {
            let mut p = profile.clone();
            p.push("EBWebView");
            p.push("Default");
            p.push(sub);
            let _ = fs::remove_dir_all(p);
        }
        self.config.last_session_urls.clear();
        self.config.save();
        self.show_toast(window, "Кэш, Cookies и локальные данные очищены");
    }

    fn load_unpacked_extension(&mut self, window: &Window, raw_path: &str) {
        let p = PathBuf::from(raw_path.trim());
        let manifest_path = p.join("manifest.json");
        if !self.config.unpacked_extension_paths.contains(&raw_path.to_string()) {
            self.config.unpacked_extension_paths.push(raw_path.to_string());
        }
        if let Ok(raw_manifest) = fs::read_to_string(&manifest_path) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw_manifest) {
                let ext_name = val
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Unpacked Extension")
                    .to_string();
                let mut js_acc = String::new();
                let mut css_acc = String::new();
                if let Some(cs_arr) = val.get("content_scripts").and_then(|v| v.as_array()) {
                    for cs in cs_arr {
                        if let Some(js_files) = cs.get("js").and_then(|v| v.as_array()) {
                            for jf in js_files {
                                if let Some(rel) = jf.as_str() {
                                    if let Ok(code) = fs::read_to_string(p.join(rel)) {
                                        js_acc.push_str(&code);
                                        js_acc.push('\n');
                                    }
                                }
                            }
                        }
                        if let Some(css_files) = cs.get("css").and_then(|v| v.as_array()) {
                            for cf in css_files {
                                if let Some(rel) = cf.as_str() {
                                    if let Ok(code) = fs::read_to_string(p.join(rel)) {
                                        css_acc.push_str(&code);
                                        css_acc.push('\n');
                                    }
                                }
                            }
                        }
                    }
                }
                if !js_acc.is_empty() || !css_acc.is_empty() {
                    self.config.custom_userscripts.push(CustomUserScript {
                        id: self.next_tab_id + 1000,
                        name: ext_name,
                        domain_pattern: "*".to_string(),
                        enabled: true,
                        js_code: js_acc,
                        css_code: css_acc,
                    });
                }
            }
        }
        self.config.save();
        flags::apply_environment_flags(&self.config);
        self.sync_all_views();
        self.show_toast(window, "Расширение подключено");
    }

    fn spawn_remote_filter_update(&mut self) {
        let subs = self.config.filter_subscriptions.clone();
        let proxy = self.proxy.clone();


        std::thread::spawn(move || {
            let mut updated_subs = Vec::new();
            let mut combined_domains = HashSet::new();

            for mut sub in subs {
                if !sub.enabled {
                    updated_subs.push(sub);
                    continue;
                }

                let ps_cmd = format!(
                    "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; (Invoke-WebRequest -Uri '{}' -UseBasicParsing -TimeoutSec 12).Content",
                    sub.url.replace('\'', "")
                );

                if let Ok(output) = Command::new("powershell")
                    .args(["-NoProfile", "-NonInteractive", "-Command", &ps_cmd])
                    .output()
                {
                    if output.status.success() {
                        let body = String::from_utf8_lossy(&output.stdout);
                        let parsed = shield::parse_filter_list_domains(&body);
                        if !parsed.is_empty() {
                            sub.rule_count = parsed.len();
                            sub.last_updated = "Обновлено по сети".to_string();
                            for d in parsed {
                                combined_domains.insert(d);
                            }
                        } else {
                            sub.last_updated = "Активно".to_string();
                        }
                    } else {
                        sub.last_updated = "Ошибка сети".to_string();
                    }
                } else {
                    sub.last_updated = "Ошибка запуска".to_string();
                }

                updated_subs.push(sub);
            }

            let mut domains_vec: Vec<String> = combined_domains.into_iter().collect();
            domains_vec.sort();
            let total_rules = domains_vec.len();
            AppConfig::save_remote_domains(&domains_vec);

            let _ = proxy.send_event(UserEvent::FiltersUpdated {
                subscriptions: updated_subs,
                domains: domains_vec,
                total_rules,
            });
        });
    }

    fn reload_internal_page(&mut self, window: &Window) {
        let url = match self.tabs.iter().find(|t| t.id == self.active_tab_id) {
            Some(t) => t.url.clone(),
            None => return,
        };
        if !url.starts_with("onyx://") {
            return;
        }
        let dto = self.build_state_dto(true);
        let state_json = serde_json::to_string(&dto).unwrap_or_else(|_| "{}".to_string());
        let html = ui::build_internal_page_html(&url, &self.config, &state_json);
        if let Some(wv) = self.tab_webviews.get(&self.active_tab_id) {
            let _ = wv.load_html(&html);
        }
        self.resize_all(window);
        self.sync_all_views();
    }

    fn handle_ipc(&mut self, window: &Window, raw: &str) {
        let payload: IpcPayload = match serde_json::from_str(raw) {
            Ok(p) => p,
            Err(_) => return,
        };

        match payload.cmd.as_str() {
            "shell_ready" => {
                self.sync_all_views();
            }
            "drag_window" => {
                start_window_drag(window);
            }
            "window_control" => {
                if let Some(act) = payload.action {
                    match act.as_str() {
                        "close" => std::process::exit(0),
                        "minimize" => window.set_minimized(true),
                        "toggle_maximize" => window.set_maximized(!window.is_maximized()),
                        _ => {}
                    }
                }
            }
            "shell_dropdown" => {
                let count = payload.count.unwrap_or(0).min(6);
                let items = payload
                    .items
                    .clone()
                    .unwrap_or_else(|| serde_json::Value::Array(Vec::new()));
                self.show_dropdown(window, count, items);
            }
            "dropdown_ready" => {
                if let Some(items) = self.pending_dropdown.clone() {
                    if let Some(wv) = &self.dropdown_webview {
                        let script = format!(
                            "if(window.__onyxSetItems) window.__onyxSetItems({});",
                            items
                        );
                        let _ = wv.evaluate_script(&script);
                    }
                }
            }
            "omni_pick" => {
                self.hide_dropdown();
                let kind = payload.kind.clone().unwrap_or_else(|| "url".to_string());
                match kind.as_str() {
                    "tab" => {
                        if let Some(id) = payload.tab_id {
                            self.switch_to_tab(window, id);
                        }
                    }
                    "new_tab" => {
                        self.create_new_tab(window, "onyx://home");
                    }
                    _ => {
                        if let Some(target) = payload.target.clone() {
                            if !target.trim().is_empty() {
                                self.navigate_active(window, &target);
                            }
                        }
                    }
                }
            }
            "new_tab" => {
                let target = payload.url.as_deref().unwrap_or("onyx://home");
                self.create_new_tab(window, target);
            }
            "switch_tab" => {
                if let Some(id) = payload.tab_id {
                    self.switch_to_tab(window, id);
                }
            }
            "close_tab" => {
                let id = payload.tab_id.unwrap_or(self.active_tab_id);
                self.close_tab(window, id);
            }
            "freeze_tab" => {
                if let Some(id) = payload.tab_id {
                    self.freeze_tab(id);
                    self.show_toast(window, "Вкладка выгружена из памяти (0 МБ)");
                }
            }
            "cryo_all_bg" => {
                let c = self.freeze_all_background_tabs();
                self.show_toast(window, &format!("Фоновые вкладки ({}) выгружены", c));
            }
            "purge_ram" => {
                self.purge_and_trim_ram(window);
            }
            "open_downloads" => {
                self.open_downloads_folder(window);
            }
            "clear_browsing_data" => {
                self.clear_browsing_data(window);
            }
            "request_wallpaper" => {
                if !self.wallpaper_url.is_empty() {
                    if let Some(wv) = self.tab_webviews.get(&self.active_tab_id) {
                        let json = serde_json::to_string(&self.wallpaper_url)
                            .unwrap_or_else(|_| "\"\"".to_string());
                        let script = format!(
                            "if(window.__onyxSetWallpaper) window.__onyxSetWallpaper({});",
                            json
                        );
                        let _ = wv.evaluate_script(&script);
                    }
                }
            }
            "pick_wallpaper" => {
                if let Some(path) = pick_wallpaper_dialog() {
                    self.config.home_wallpaper = path;
                    self.config.save();
                    self.wallpaper_url =
                        load_wallpaper_data_url(&self.config.home_wallpaper);
                    self.reload_internal_page(window);
                    self.show_toast(window, "Фон новой вкладки обновлен");
                }
            }
            "clear_wallpaper" => {
                self.config.home_wallpaper.clear();
                self.config.save();
                self.wallpaper_url.clear();
                self.reload_internal_page(window);
                self.show_toast(window, "Фон новой вкладки убран");
            }
            "clear_history" => {
                self.config.history.clear();
                self.config.save();
                self.reload_internal_page(window);
                self.show_toast(window, "Журнал очищен");
            }
            "menu_toggle" => {
                self.toggle_menu(window);
            }
            "menu_close" => {
                self.close_menu();
            }
            "menu_action" => {
                self.close_menu();
                match payload.action.as_deref().unwrap_or("") {
                    "new_tab" => self.create_new_tab(window, "onyx://home"),
                    "history" => self.navigate_active(window, "onyx://history"),
                    "bookmarks" => self.navigate_active(window, "onyx://home"),
                    "downloads" => self.open_downloads_folder(window),
                    "extensions" => self.navigate_active(window, "onyx://extensions"),
                    "settings" => self.navigate_active(window, "onyx://settings"),
                    "zoom_in" | "zoom_out" => {
                        let step: i32 = if payload.action.as_deref() == Some("zoom_in") {
                            10
                        } else {
                            -10
                        };
                        let next = (self.config.default_zoom_percent as i32 + step).clamp(50, 200);
                        self.config.default_zoom_percent = next as u32;
                        self.config.save();
                        self.apply_zoom();
                        self.open_menu(window);
                    }
                    "maximize" => window.set_maximized(!window.is_maximized()),
                    "quit" => std::process::exit(0),
                    _ => {}
                }
            }
            "load_unpacked_extension" => {
                if let Some(p) = payload.path {
                    self.load_unpacked_extension(window, &p);
                }
            }
            "update_filter_lists" => {
                if let Some(new_cfg) = payload.config {
                    self.config = new_cfg;
                    self.config.save();
                }
                self.spawn_remote_filter_update();
            }
            "navigate" => {
                if let Some(u) = payload.url {
                    self.hide_dropdown();
                    self.navigate_active(window, &u);
                }
            }
            "nav_back" => {
                if let Some(wv) = self.tab_webviews.get(&self.active_tab_id) {
                    let _ = wv.evaluate_script("window.history.back();");
                }
            }
            "nav_forward" => {
                if let Some(wv) = self.tab_webviews.get(&self.active_tab_id) {
                    let _ = wv.evaluate_script("window.history.forward();");
                }
            }
            "nav_reload" => {
                let current_url = self
                    .tabs
                    .iter()
                    .find(|t| t.id == self.active_tab_id)
                    .map(|t| t.url.clone())
                    .unwrap_or_else(|| "onyx://home".to_string());
                self.navigate_active(window, &current_url);
            }
            "reload_current" => {
                let current_url = self
                    .tabs
                    .iter()
                    .find(|t| t.id == self.active_tab_id)
                    .map(|t| t.url.clone())
                    .unwrap_or_else(|| "onyx://home".to_string());
                self.navigate_active(window, &current_url);
            }
            "set_search_engine" => {
                if let Some(eng) = payload.engine {
                    self.config.search_engine = eng;
                    self.config.save();
                    self.sync_all_views();
                }
            }
            "update_config" => {
                if let Some(new_cfg) = payload.config {
                    let bar_changed = self.config.compact_tabs != new_cfg.compact_tabs
                        || self.config.zen_mode != new_cfg.zen_mode;
                    self.config = new_cfg;
                    self.config.save();
                    flags::apply_environment_flags(&self.config);
                    if bar_changed {
                        self.resize_all(window);
                    }
                    self.enforce_warm_pool_limit();
                    self.sync_all_views();
                }
            }
            "reset_config" => {
                self.config = AppConfig::default();
                self.config.save();
                flags::apply_environment_flags(&self.config);
                self.resize_all(window);
                let current_url = self
                    .tabs
                    .iter()
                    .find(|t| t.id == self.active_tab_id)
                    .map(|t| t.url.clone())
                    .unwrap_or_else(|| "onyx://settings".to_string());
                self.navigate_active(window, &current_url);
                self.show_toast(window, "Настройки сброшены по умолчанию");
            }
            "page_meta" => {
                if let Some(id) = payload.tab_id {
                    let mut recorded: Option<(String, String)> = None;
                    if let Some(t) = self.tabs.iter_mut().find(|t| t.id == id) {
                        if let Some(url) = payload.url {
                            if !url.starts_with("data:") && !url.starts_with("about:") {
                                t.url = url;
                            }
                        }
                        if let Some(title) = payload.title {
                            if !title.trim().is_empty() {
                                t.title = title;
                            }
                        }
                        t.loading_since = None;
                        if t.url.starts_with("http://") || t.url.starts_with("https://") {
                            recorded = Some((t.title.clone(), t.url.clone()));
                        }
                    }
                    if let Some((title, url)) = recorded {
                        let before = self.config.history.len();
                        let head = self
                            .config
                            .history
                            .first()
                            .map(|h| h.url.clone())
                            .unwrap_or_default();
                        self.config.record_history(&title, &url);
                        let changed = self.config.history.len() != before
                            || self.config.history.first().map(|h| h.url.clone()) != Some(head);
                        if changed {
                            self.config.save();
                        }
                    }
                    self.sync_all_views();
                }
            }
            "scroll_pos" => {
                if let (Some(id), Some(sy)) = (payload.tab_id, payload.scroll_y) {
                    if let Some(t) = self.tabs.iter_mut().find(|t| t.id == id) {
                        t.scroll_y = sy;
                    }
                }
            }
            "shield_blocked" => {
                let add = payload.count.unwrap_or(1);
                self.blocked_counter.fetch_add(add, Ordering::Relaxed);
                self.sync_all_views();
            }
            "hotkey" => {
                if let Some(act) = payload.action {
                    self.run_hotkey(window, &act, payload.count);
                }
            }
            "reload_hard" => {
                let url = self
                    .tabs
                    .iter()
                    .find(|t| t.id == self.active_tab_id)
                    .map(|t| t.url.clone())
                    .unwrap_or_else(|| "onyx://home".to_string());
                if let Some(wv) = self.tab_webviews.get(&self.active_tab_id) {
                    if !url.starts_with("onyx://") {
                        let mut headers = wry::http::HeaderMap::new();
                        headers.insert(
                            wry::http::header::CACHE_CONTROL,
                            wry::http::HeaderValue::from_static("no-cache, no-store, must-revalidate"),
                        );
                        headers.insert(
                            wry::http::header::PRAGMA,
                            wry::http::HeaderValue::from_static("no-cache"),
                        );
                        let _ = wv.load_url_with_headers(&url, headers);
                    } else {
                        let _ = wv.evaluate_script("location.reload();");
                    }
                }
            }
            "mouse_y" => {
                if let Some(y) = payload.scroll_y {
                    if self.config.zen_mode {
                        if y <= 6.0 && !self.zen_peek {
                            self.zen_peek = true;
                            self.resize_all(window);
                        } else if y > 110.0 && self.zen_peek {
                            self.zen_peek = false;
                            self.resize_all(window);
                        }
                    }
                }
            }
            "spotlight_pick" => {
                self.close_spotlight();
                match payload.kind.as_deref().unwrap_or("") {
                    "tab" => {
                        if let Some(id) = payload.tab_id {
                            self.switch_to_tab(window, id);
                        }
                    }
                    "new_tab" => {
                        self.create_new_tab(window, "onyx://home");
                        self.focus_url_field();
                    }
                    _ => {
                        if let Some(target) = payload.target.clone() {
                            if !target.trim().is_empty() {
                                self.navigate_active(window, &target);
                            }
                        }
                    }
                }
            }
            "spotlight_close" => {
                self.close_spotlight();
            }
            "intro_done" => {
                self.intro_webview = None;
            }
            "drag_open" => {
                let value = payload.url.clone().unwrap_or_default();
                let kind = payload.kind.clone().unwrap_or_else(|| "url".to_string());
                if !value.trim().is_empty() {
                    if kind == "text" {
                        let (clean, _) = shield::sanitize_url(&value, &self.config);
                        self.create_new_tab(window, &clean);
                    } else {
                        self.create_new_tab(window, &value);
                    }
                }
            }
            "paste_go" => {
                if let Some(text) = read_clipboard() {
                    let (clean, stripped) = shield::sanitize_url(&text, &self.config);
                    if stripped > 0 {
                        self.blocked_counter.fetch_add(stripped, Ordering::Relaxed);
                    }
                    self.navigate_active(window, &clean);
                } else {
                    self.show_toast(window, "Буфер обмена пуст");
                }
            }
            "import_scan" => {
                let sources = import::scan();
                let json = serde_json::to_string(&sources).unwrap_or_else(|_| "[]".to_string());
                if let Some(wv) = self.tab_webviews.get(&self.active_tab_id) {
                    let script = format!(
                        "if(window.__onyxImportSources) window.__onyxImportSources({});",
                        json
                    );
                    let _ = wv.evaluate_script(&script);
                }
            }
            "import_run" => {
                let source_id = payload.kind.clone().unwrap_or_default();
                let kinds = payload.kinds.clone().unwrap_or_default();
                let want_bookmarks = kinds.contains("bookmarks");
                let want_history = kinds.contains("history");
                let result = import::import_source(&mut self.config, &source_id, want_bookmarks, want_history);
                self.sync_all_views();
                self.show_toast(window, &result.message);
            }
            "import_bookmarks_html" => {
                if let Some(path) = pick_file_dialog("HTML (*.html;*.htm)", "*.html;*.htm", "Импорт закладок") {
                    let result = import::import_bookmarks_html(&mut self.config, std::path::Path::new(&path));
                    self.sync_all_views();
                    self.show_toast(window, &result.message);
                }
            }
            "import_passwords_csv" => {
                if let Some(path) = pick_file_dialog("CSV (*.csv)", "*.csv", "Импорт паролей") {
                    let result = import::import_passwords_csv(&mut self.config, std::path::Path::new(&path));
                    self.sync_all_views();
                    self.show_toast(window, &result.message);
                }
            }
            "set_default_browser" => {
                register_default_browser();
                self.show_toast(window, "Onyx зарегистрирован в Windows. Выберите его в открывшемся окне.");
            }
            "translate_status" => {
                match payload.action.as_deref().unwrap_or("") {
                    "started" => self.show_toast(window, "Перевод страницы..."),
                    "done" => self.show_toast(window, "Перевод готов"),
                    "restored" => self.show_toast(window, "Исходный текст восстановлен"),
                    "empty" => self.show_toast(window, "На странице нет текста для перевода"),
                    _ => self.show_toast(window, "Не удалось перевести страницу"),
                }
            }
            "page_alive" => {
                if let Some(id) = payload.tab_id {
                    if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
                        tab.loading_since = None;
                    }
                }
            }
            "media_state" => {
                if let Some(id) = payload.tab_id {
                    if !self.tabs.iter().any(|t| t.id == id) {
                        return;
                    }
                    match payload.action.as_deref().unwrap_or("") {
                        "playing" => {
                            self.media_tab = Some(id);
                            self.media_title = payload.title.clone().unwrap_or_default();
                            self.media_playing = true;
                        }
                        _ => {
                            if self.media_tab == Some(id) {
                                self.media_playing = false;
                                self.media_title.clear();
                                self.media_tab = None;
                            }
                        }
                    }
                    self.sync_all_views();
                }
            }
            "pane_focus" => {
                if let Some(id) = payload.tab_id {
                    if self.split.is_some() && self.tabs.iter().any(|t| t.id == id) {
                        self.active_tab_id = id;
                        self.sync_all_views();
                    }
                }
            }
            "peek" => {
                if let Some(url) = payload.url {
                    self.open_peek(window, &url);
                }
            }
            "peek_close" => {
                self.close_peek();
            }
            "peek_expand" => {
                let url = self.peek_url.clone();
                self.close_peek();
                if !url.is_empty() {
                    self.create_new_tab(window, &url);
                }
            }
            "peek_copy" => {
                let url = self.peek_url.clone();
                if !url.is_empty() {
                    let script = format!("Set-Clipboard -Value '{}'", url.replace('\'', "''"));
                    let _ = Command::new("powershell")
                        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
                        .spawn();
                    self.show_toast(window, "Ссылка скопирована");
                }
            }
            "split_ratio" => {
                if let Some(screen_x) = payload.scroll_y {
                    if let Some((left, width)) = window_screen_bounds(window) {
                        let ratio = ((screen_x - left as f64) / width as f64).clamp(0.2, 0.8);
                        self.split_ratio = ratio;
                        self.apply_layout(window);
                    }
                }
            }
            "island_media" => {
                if let Some(id) = self.media_tab {
                    if let Some(wv) = self.tab_webviews.get(&id) {
                        let action = payload.action.clone().unwrap_or_default();
                        let script = format!(
                            "if(window.__onyxMediaAction) window.__onyxMediaAction('{}');",
                            action
                        );
                        let _ = wv.evaluate_script(&script);
                    }
                }
            }
            "island_goto" => {
                if let Some(id) = self.media_tab {
                    self.switch_to_tab(window, id);
                }
            }
            "island_open_download" => {
                self.open_downloads_folder(window);
            }
            "workspace_switch" => {
                let idx = payload.count.unwrap_or(0);
                self.switch_workspace(idx);
            }
            "check_update" => {
                self.update_status = String::from("Проверка обновлений...");
                self.sync_all_views();
                let proxy = self.proxy.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(300));
                    if let Some(info) = updater::check() {
                        let target = updater::pending_path();
                        if updater::download(&info, &target) {
                            let _ = proxy.send_event(UserEvent::UpdateReady {
                                version: info.version,
                                force: info.force,
                            });
                        } else {
                            let _ = proxy.send_event(UserEvent::UpdateStatus {
                                status: String::from("Ошибка загрузки обновления"),
                            });
                        }
                    } else {
                        let _ = proxy.send_event(UserEvent::UpdateStatus {
                            status: String::from("Установлена последняя версия"),
                        });
                    }
                });
            }
            "apply_update" => {
                self.apply_update(window);
            }
            _ => {}
        }
    }

    fn apply_update(&mut self, window: &Window) {
        let target = updater::pending_path();
        if !target.exists() {
            self.show_toast(window, "Обновление не загружено");
            return;
        }
        self.config.pending_session = self.tabs.iter().map(|t| t.url.clone()).collect();
        self.config.save();
        if updater::swap_in(&target) {
            let exe = std::env::current_exe().unwrap_or_default();
            let _ = Command::new(exe).spawn();
            let _ = self.proxy.send_event(UserEvent::Quit);
            return;
        }
        self.show_toast(window, "Не удалось применить обмен");
    }

    fn clear_media_if_tab(&mut self, tab_id: u64) {
        if self.media_tab == Some(tab_id) {
            self.media_tab = None;
            self.media_playing = false;
            self.media_title.clear();
        }
    }

    fn show_intro(&mut self, window: &Window) {
        self.intro_webview = None;
        let scale = window.scale_factor();
        let size = window.inner_size().to_logical::<f64>(scale);
        let p = self.proxy.clone();
        self.intro_webview = WebViewBuilder::with_web_context(&mut self.web_context)
            .with_bounds(Rect {
                position: WryLogicalPosition::new(0.0, 0.0).into(),
                size: WryLogicalSize::new(size.width, size.height).into(),
            })
            .with_background_color((0, 0, 0, 255))
            .with_html(ui::build_intro_html())
            .with_ipc_handler(move |req| {
                let _ = p.send_event(UserEvent::IpcMessage(req.body().to_string()));
            })
            .build_as_child(window)
            .ok();
    }

    fn focus_url_field(&self) {
        let _ = self.shell_webview.evaluate_script(
            "if(window.__onyxFocusUrl) window.__onyxFocusUrl();",
        );
    }

    fn set_zoom(&mut self, percent: u32) {
        let value = percent.clamp(50, 200);
        self.config.default_zoom_percent = value;
        self.config.save();
        self.apply_zoom();
        self.show_toast_quiet();
    }

    fn show_toast_quiet(&self) {}

    fn zoom_step(&mut self, delta: i32) {
        let current = self.config.default_zoom_percent as i32;
        let next = (current + delta).clamp(50, 200) as u32;
        self.set_zoom(next);
    }

    fn open_spotlight(&mut self, window: &Window) {
        self.spotlight_webview = None;
        self.hide_dropdown();
        self.close_menu();
        self.close_spotlight();
        let dto = self.build_state_dto(true);
        let data = serde_json::to_string(&dto).unwrap_or_else(|_| "{}".to_string());
        let html = ui::build_spotlight_html(&self.config, &data);
        let scale = window.scale_factor();
        let size = window.inner_size().to_logical::<f64>(scale);
        let p = self.proxy.clone();
        self.spotlight_webview = WebViewBuilder::with_web_context(&mut self.web_context)
            .with_bounds(Rect {
                position: WryLogicalPosition::new(0.0, 0.0).into(),
                size: WryLogicalSize::new(size.width, size.height).into(),
            })
            .with_transparent(true)
            .with_html(html)
            .with_ipc_handler(move |req| {
                let _ = p.send_event(UserEvent::IpcMessage(req.body().to_string()));
            })
            .build_as_child(window)
            .ok();
    }

    fn close_spotlight(&mut self) {
        self.spotlight_webview = None;
    }

    fn toggle_spotlight(&mut self, window: &Window) {
        if self.spotlight_webview.is_some() {
            self.close_spotlight();
        } else {
            self.open_spotlight(window);
        }
    }

    fn run_hotkey(&mut self, window: &Window, act: &str, count: Option<usize>) {
        match act {
            "new_tab" => {
                self.create_new_tab(window, "onyx://home");
                self.focus_url_field();
            }
            "close_tab" => {
                self.close_tab(window, self.active_tab_id);
            }
            "reopen_tab" => {
                if let Some(url) = self.closed_tabs.pop() {
                    self.create_new_tab(window, &url);
                }
            }
            "next_tab" | "prev_tab" => {
                if self.tabs.len() > 1 {
                    if let Some(pos) = self.tabs.iter().position(|t| t.id == self.active_tab_id) {
                        let len = self.tabs.len();
                        let next_pos = if act == "prev_tab" {
                            (pos + len - 1) % len
                        } else {
                            (pos + 1) % len
                        };
                        let next_id = self.tabs[next_pos].id;
                        self.switch_to_tab(window, next_id);
                    }
                }
            }
            "tab_index" => {
                let index = count.unwrap_or(1);
                if index >= 9 {
                    if let Some(last) = self.tabs.last() {
                        let id = last.id;
                        self.switch_to_tab(window, id);
                    }
                } else if index >= 1 && index <= self.tabs.len() {
                    let id = self.tabs[index - 1].id;
                    self.switch_to_tab(window, id);
                }
            }
            "focus_url" => {
                if self.config.zen_mode && !self.zen_peek {
                    self.zen_peek = true;
                    self.resize_all(window);
                }
                self.focus_url_field();
            }
            "spotlight" => {
                self.toggle_spotlight(window);
            }
            "escape" => {
                self.close_spotlight();
                self.hide_dropdown();
                self.close_menu();
                self.close_peek();
                let _ = self.shell_webview.evaluate_script(
                    "if(window.__onyxBlurUrl) window.__onyxBlurUrl();",
                );
            }
            "reload" => {
                let url = self
                    .tabs
                    .iter()
                    .find(|t| t.id == self.active_tab_id)
                    .map(|t| t.url.clone())
                    .unwrap_or_else(|| "onyx://home".to_string());
                self.navigate_active(window, &url);
            }
            "reload_hard" => {
                let url = self
                    .tabs
                    .iter()
                    .find(|t| t.id == self.active_tab_id)
                    .map(|t| t.url.clone())
                    .unwrap_or_else(|| "onyx://home".to_string());
                if let Some(wv) = self.tab_webviews.get(&self.active_tab_id) {
                    if !url.starts_with("onyx://") {
                        let mut headers = wry::http::HeaderMap::new();
                        headers.insert(
                            wry::http::header::CACHE_CONTROL,
                            wry::http::HeaderValue::from_static("no-cache, no-store, must-revalidate"),
                        );
                        headers.insert(
                            wry::http::header::PRAGMA,
                            wry::http::HeaderValue::from_static("no-cache"),
                        );
                        let _ = wv.load_url_with_headers(&url, headers);
                    } else {
                        let _ = wv.evaluate_script("location.reload();");
                    }
                }
            }
            "back" => {
                if let Some(wv) = self.tab_webviews.get(&self.active_tab_id) {
                    let _ = wv.evaluate_script("window.history.back();");
                }
            }
            "forward" => {
                if let Some(wv) = self.tab_webviews.get(&self.active_tab_id) {
                    let _ = wv.evaluate_script("window.history.forward();");
                }
            }
            "open_settings" | "open_customize" => {
                self.navigate_active(window, "onyx://settings");
            }
            "open_history" => {
                self.navigate_active(window, "onyx://history");
            }
            "open_extensions" => {
                self.navigate_active(window, "onyx://extensions");
            }
            "open_downloads" => {
                self.open_downloads_folder(window);
            }
            "toggle_zen" => {
                self.config.zen_mode = !self.config.zen_mode;
                self.zen_peek = false;
                self.config.save();
                self.resize_all(window);
                self.sync_all_views();
            }
            "translate" => {
                let target = if self.config.language == "ru" { "ru" } else { "en" };
                if let Some(wv) = self.tab_webviews.get(&self.active_tab_id) {
                    let script = format!(
                        "if(window.__onyxTranslatePage) window.__onyxTranslatePage('{}');",
                        target
                    );
                    let _ = wv.evaluate_script(&script);
                }
            }
            "split_toggle" => {
                self.toggle_split(window);
            }
            "reader_toggle" => {
                self.toggle_reader();
            }
            "panic" => {
                self.toggle_panic(window);
            }
            "workspace" => {
                if let Some(value) = count {
                    self.switch_workspace(value.saturating_sub(1));
                }
            }
            "zoom_in" => self.zoom_step(10),
            "zoom_out" => self.zoom_step(-10),
            "zoom_reset" => self.set_zoom(100),
            "zoom_set" => {
                if let Some(value) = count {
                    self.set_zoom(value as u32);
                }
            }
            "cryo_all" => {
                let c = self.freeze_all_background_tabs();
                self.show_toast(window, &format!("Выгружено фоновых вкладок: {}", c));
            }
            "trim_ram" => {
                self.purge_and_trim_ram(window);
            }
            _ => {}
        }
    }
    fn pane_rects(&self, window: &Window) -> (Rect, Rect, Rect) {
        let scale = window.scale_factor();
        let size = window.inner_size().to_logical::<f64>(scale);
        let bar_h = self.bar_h();
        let total_w = size.width.max(400.0);
        let total_h = (size.height - bar_h).max(120.0);
        let divider = 6.0;
        let ratio = self.split_ratio.clamp(0.2, 0.8);
        let left_w = ((total_w - divider) * ratio).max(120.0);
        let right_w = (total_w - divider - left_w).max(120.0);
        let left = Rect {
            position: WryLogicalPosition::new(0.0, bar_h).into(),
            size: WryLogicalSize::new(left_w, total_h).into(),
        };
        let divider_rect = Rect {
            position: WryLogicalPosition::new(left_w, bar_h).into(),
            size: WryLogicalSize::new(divider, total_h).into(),
        };
        let right = Rect {
            position: WryLogicalPosition::new(left_w + divider, bar_h).into(),
            size: WryLogicalSize::new(right_w, total_h).into(),
        };
        (left, divider_rect, right)
    }

    fn apply_layout(&mut self, window: &Window) {
        let off = self.offscreen_rect(window);
        if let Some((left_id, right_id)) = self.split {
            let (left_rect, divider_rect, right_rect) = self.pane_rects(window);
            if let Some(wv) = self.tab_webviews.get(&left_id) {
                let _ = wv.set_bounds(left_rect);
                let _ = wv.set_visible(true);
            }
            if let Some(wv) = self.tab_webviews.get(&right_id) {
                let _ = wv.set_bounds(right_rect);
                let _ = wv.set_visible(true);
            }
            for (&id, wv) in &self.tab_webviews {
                if id != left_id && id != right_id {
                    let _ = wv.set_bounds(off);
                    let _ = wv.set_visible(true);
                }
            }
            self.ensure_split_handle(window, divider_rect);
        } else {
            if let Some(handle) = &self.split_handle {
                let _ = handle.set_visible(false);
            }
            let content = self.content_rect(window);
            for (&id, wv) in &self.tab_webviews {
                if id == self.active_tab_id {
                    let _ = wv.set_bounds(content);
                } else {
                    let _ = wv.set_bounds(off);
                }
                let _ = wv.set_visible(true);
            }
        }
    }

    fn ensure_split_handle(&mut self, window: &Window, rect: Rect) {
        if self.split_handle.is_none() {
            let html = ui::build_split_handle_html();
            let p = self.proxy.clone();
            self.split_handle = WebViewBuilder::with_web_context(&mut self.web_context)
                .with_bounds(rect)
                .with_transparent(true)
                .with_html(html)
                .with_ipc_handler(move |req| {
                    let _ = p.send_event(UserEvent::IpcMessage(req.body().to_string()));
                })
                .build_as_child(window)
                .ok();
        }
        if let Some(handle) = &self.split_handle {
            let _ = handle.set_bounds(rect);
            let _ = handle.set_visible(true);
        }
    }

    fn toggle_split(&mut self, window: &Window) {
        if self.split.is_some() {
            self.split = None;
            if let Some(handle) = &self.split_handle {
                let _ = handle.set_visible(false);
            }
            self.apply_layout(window);
            self.sync_all_views();
            return;
        }
        let left = self.active_tab_id;
        let right = self
            .tabs
            .iter()
            .find(|t| t.id != left)
            .map(|t| t.id);
        let right = match right {
            Some(id) => id,
            None => {
                self.create_new_tab(window, "onyx://home");
                self.active_tab_id
            }
        };
        if right == left {
            return;
        }
        self.split = Some((left, right));
        self.split_ratio = 0.5;
        self.active_tab_id = left;
        self.apply_layout(window);
        self.sync_all_views();
    }

    fn close_peek(&mut self) {
        self.peek_content = None;
        self.peek_bar = None;
        self.peek_backdrop = None;
        self.peek_url.clear();
    }

    fn open_peek(&mut self, window: &Window, url: &str) {
        self.close_peek();
        let scale = window.scale_factor();
        let size = window.inner_size().to_logical::<f64>(scale);
        let width = size.width * 0.82;
        let height = size.height * 0.8;
        let x = (size.width - width) / 2.0;
        let y = (size.height - height) / 2.0;
        let bar_h = 46.0;
        let bar_rect = Rect {
            position: WryLogicalPosition::new(x, y).into(),
            size: WryLogicalSize::new(width, bar_h).into(),
        };
        let content_rect = Rect {
            position: WryLogicalPosition::new(x, y + bar_h).into(),
            size: WryLogicalSize::new(width, height - bar_h).into(),
        };
        let p_backdrop = self.proxy.clone();
        let backdrop_html = ui::build_peek_backdrop_html();
        self.peek_backdrop = WebViewBuilder::with_web_context(&mut self.web_context)
            .with_bounds(Rect {
                position: WryLogicalPosition::new(0.0, 0.0).into(),
                size: WryLogicalSize::new(size.width, size.height).into(),
            })
            .with_transparent(true)
            .with_html(backdrop_html)
            .with_ipc_handler(move |req| {
                let _ = p_backdrop.send_event(UserEvent::IpcMessage(req.body().to_string()));
            })
            .build_as_child(window)
            .ok();
        let p_bar = self.proxy.clone();
        let html = ui::build_peek_bar_html(url, &self.config.language);
        self.peek_bar = WebViewBuilder::with_web_context(&mut self.web_context)
            .with_bounds(bar_rect)
            .with_transparent(true)
            .with_html(html)
            .with_ipc_handler(move |req| {
                let _ = p_bar.send_event(UserEvent::IpcMessage(req.body().to_string()));
            })
            .build_as_child(window)
            .ok();
        let p_content = self.proxy.clone();
        self.peek_content = WebViewBuilder::with_web_context(&mut self.web_context)
            .with_bounds(content_rect)
            .with_background_color((0, 0, 0, 255))
            .with_ipc_handler(move |req| {
                let _ = p_content.send_event(UserEvent::IpcMessage(req.body().to_string()));
            })
            .with_url(url)
            .build_as_child(window)
            .ok();
        self.peek_url = url.to_string();
    }

    fn toggle_panic(&mut self, window: &Window) {
        if let Some(panic_id) = self.panic_tab.take() {
            for wv in self.tab_webviews.values() {
                let _ = wv.evaluate_script("if(window.__onyxMuteAll) window.__onyxMuteAll(false);");
            }
            let prev = self.panic_prev;
            self.tabs.retain(|t| t.id != panic_id);
            if let Some(wv) = self.tab_webviews.remove(&panic_id) {
                drop(wv);
            }
            if self.tabs.iter().any(|t| t.id == prev) {
                self.active_tab_id = prev;
            } else if let Some(first) = self.tabs.first() {
                self.active_tab_id = first.id;
            }
            self.apply_layout(window);
            self.sync_all_views();
            return;
        }
        self.panic_prev = self.active_tab_id;
        self.create_new_tab(window, "onyx://home");
        let panic_id = self.active_tab_id;
        self.panic_tab = Some(panic_id);
        for (id, wv) in self.tab_webviews.iter() {
            if *id == panic_id {
                continue;
            }
            let _ = wv.evaluate_script("if(window.__onyxPauseAll) window.__onyxPauseAll(); if(window.__onyxMuteAll) window.__onyxMuteAll(true);");
        }
        self.media_playing = false;
        self.media_title.clear();
        self.apply_layout(window);
        self.sync_all_views();
    }

    fn switch_workspace(&mut self, workspace: usize) {
        if workspace > 2 || workspace == self.workspace {
            return;
        }
        let current: Vec<String> = self.tabs.iter().map(|t| t.url.clone()).collect();
        self.config.space_sessions[self.workspace] = current;
        self.config.workspace = workspace;
        self.config.save();
        let exe = std::env::current_exe().unwrap_or_default();
        let _ = Command::new(exe).spawn();
        let _ = self.proxy.send_event(UserEvent::Quit);
    }

    fn toggle_reader(&mut self) {
        let id = self.active_tab_id;
        let enable = self.reader_tab != Some(id);
        if let Some(wv) = self.tab_webviews.get(&id) {
            let script = format!(
                "if(window.__onyxReaderToggle) window.__onyxReaderToggle({});",
                if enable { "true" } else { "false" }
            );
            let _ = wv.evaluate_script(&script);
        }
        self.reader_tab = if enable { Some(id) } else { None };
    }
    fn on_periodic_tick(&mut self) {
        let now = Instant::now();
        if now.duration_since(self.last_tick) < Duration::from_secs(2) {
            return;
        }
        self.last_tick = now;

        let timed_out: Vec<(u64, String)> = self
            .tabs
            .iter()
            .filter(|t| {
                t.loading_since
                    .map(|s| now.duration_since(s) >= Duration::from_secs(40))
                    .unwrap_or(false)
            })
            .map(|t| (t.id, t.url.clone()))
            .collect();

        for (id, url) in timed_out {
            if let Some(t) = self.tabs.iter_mut().find(|t| t.id == id) {
                t.loading_since = None;
                t.title = "Не удалось загрузить страницу".to_string();
            }
            if let Some(wv) = self.tab_webviews.get(&id) {
                let html = ui::build_error_page(&url, &self.config.language);
                let _ = wv.load_html(&html);
            }
        }

        if self.config.auto_cryo_seconds > 0 {
            let threshold = Duration::from_secs(self.config.auto_cryo_seconds);
            let to_freeze: Vec<u64> = self
                .tabs
                .iter()
                .filter(|t| {
                    t.tier == TabTier::Warm
                        && !t.is_pinned
                        && now.duration_since(t.last_active) >= threshold
                })
                .map(|t| t.id)
                .collect();

            for id in to_freeze {
                self.freeze_tab(id);
            }
        }

        if self.config.auto_trim_minutes > 0 {
            let trim_interval = Duration::from_secs(self.config.auto_trim_minutes * 60);
            if now.duration_since(self.last_auto_trim) >= trim_interval {
                self.last_auto_trim = now;
                let _ = self.mem_ctrl.trim_working_set();
            }
        }

        self.sync_all_views();
    }
}

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    let mut start_urls: Vec<String> = Vec::new();
    for argument in arguments.iter().skip(1) {
        if argument.starts_with("http://") || argument.starts_with("https://") {
            start_urls.push(argument.clone());
        }
    }

    if arguments.iter().any(|arg| arg == "--scan-import") {
        let sources = import::scan();
        let report = serde_json::to_string_pretty(&sources).unwrap_or_default();
        let mut path = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
        path.push("data");
        let _ = std::fs::create_dir_all(&path);
        path.push("import-scan.json");
        let _ = std::fs::write(path, report);
        std::process::exit(0);
    }

    if !single::acquire() {
        let _ = single::forward(&start_urls.join("\n"));
        std::process::exit(0);
    }

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let pipe_proxy = proxy.clone();
    single::spawn_server(move |text| {
        let _ = pipe_proxy.send_event(UserEvent::ExternalUrl(text));
    });

    let window = WindowBuilder::new()
        .with_title("Onyx")
        .with_decorations(false)
        .with_inner_size(LogicalSize::new(1340.0, 860.0))
        .with_min_inner_size(LogicalSize::new(680.0, 460.0))
        .with_position(LogicalPosition::new(80.0, 50.0))
        .build(&event_loop)
        .expect("Failed to create window");

    apply_app_id();
    apply_window_icon(&window);
    paint_window_black(&window);
    install_frame_proc(&window);
    let mut app = BrowserApp::new(&window, proxy);
    for url in start_urls {
        app.create_new_tab(&window, &url);
    }
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::WaitUntil(Instant::now() + Duration::from_secs(2));

        match event {
            Event::NewEvents(StartCause::ResumeTimeReached { .. }) => {
                app.on_periodic_tick();
            }
            Event::UserEvent(user_ev) => match user_ev {
                UserEvent::IpcMessage(raw) => {
                    app.handle_ipc(&window, &raw);
                }
                UserEvent::UpdateReady { version, force } => {
                    app.update_version = version.clone();
                    app.update_ready = true;
                    app.update_status = format!("Готово к установке: v{}", version);
                    if force {
                        app.apply_update(&window);
                    } else {
                        app.show_toast(&window, &format!("Onyx v{} загружен. Перезапустите для обновления", version));
                        app.sync_all_views();
                    }
                }
                UserEvent::UpdateStatus { status } => {
                    app.update_status = status;
                    app.sync_all_views();
                }
                UserEvent::Quit => {
                    *control_flow = ControlFlow::Exit;
                }
                UserEvent::ExternalUrl(text) => {
                    for line in text.lines() {
                        let url = line.trim();
                        if url.starts_with("http://") || url.starts_with("https://") {
                            app.create_new_tab(&window, url);
                        }
                    }
                }
                UserEvent::ToastExpired(seq) => {
                    if seq == app.toast_seq {
                        app.toast_webview = None;
                    }
                }
                UserEvent::DownloadStarted { name } => {
                    app.download_active = true;
                    app.download_done = false;
                    app.download_name = name.clone();
                    app.sync_all_views();
                    app.show_toast(&window, &format!("Загрузка: {}", name));
                }
                UserEvent::DownloadDone { name, size } => {
                    app.download_active = false;
                    app.download_done = true;
                    app.download_name = name.clone();
                    app.sync_all_views();
                    app.show_download_popup(&window, &name, size);
                }
                UserEvent::DownloadExpired(seq) => {
                    if seq == app.download_seq {
                        app.download_webview = None;
                        app.download_done = false;
                        app.sync_all_views();
                    }
                }
                UserEvent::FiltersUpdated {
                    subscriptions,
                    domains,
                    total_rules,
                } => {
                    app.config.filter_subscriptions = subscriptions;
                    app.config.save();
                    app.remote_domains = Arc::new(domains);
                    app.sync_all_views();
                    app.show_toast(&window, &format!(
                        "Базы фильтрации обновлены ({} доменов)",
                        total_rules
                    ));
                }
            },
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => {
                    app.save_session_state();
                    if app.update_ready && app.config.auto_update {
                        let target = updater::pending_path();
                        if target.exists() {
                            let _ = updater::swap_in(&target);
                        }
                    }
                    *control_flow = ControlFlow::Exit;
                }
                WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                    app.resize_all(&window);
                }
                _ => {}
            },
            _ => {}
        }
    });
}
