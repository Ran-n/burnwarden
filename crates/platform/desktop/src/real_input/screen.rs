/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 07:42:17.367078
+ Revised: 	2026/12/22 18:25:10.356748
*/

//! What is where on the screen: windows' places and owners, a popup menu, the taskbar's hidden
//! icons, and a decoy window that takes the focus.
#![expect(unsafe_code, reason = "test-only Win32 queries; each call has its SAFETY note")]

use std::io;

use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    BM_CLICK, CreateWindowExW, DestroyWindow, DispatchMessageW, FindWindowExW, GA_ROOT, GetAncestor, GetClassNameW,
    GetForegroundWindow, GetWindowRect, GetWindowThreadProcessId, IsWindowVisible, MSG, PM_REMOVE, PeekMessageW,
    PostMessageW, SetForegroundWindow, TranslateMessage, WS_OVERLAPPEDWINDOW, WS_VISIBLE, WindowFromPoint,
};

/// A window's outer rectangle on the screen, in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Area {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Area {
    pub fn width(&self) -> i32 {
        self.right - self.left
    }

    pub fn height(&self) -> i32 {
        self.bottom - self.top
    }
}

/// Makes this process see physical pixels, as the app does; without it a scaled display gives
/// every position here in another unit than the app's captures. Call once, before anything else.
pub fn see_physical_pixels() -> io::Result<()> {
    // SAFETY: a constant context; the call only changes this process's DPI mode.
    if unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// Client point (x, y) of window `hwnd` on the screen.
pub fn client_to_screen(hwnd: isize, (x, y): (i32, i32)) -> io::Result<(i32, i32)> {
    let mut point = POINT { x, y };
    // SAFETY: a window handle and a local point the call fills in.
    if unsafe { ClientToScreen(hwnd as HWND, &mut point) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok((point.x, point.y))
}

pub fn window_area(hwnd: isize) -> io::Result<Area> {
    let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    // SAFETY: a window handle and a local out-parameter.
    if unsafe { GetWindowRect(hwnd as HWND, &mut rect) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(Area { left: rect.left, top: rect.top, right: rect.right, bottom: rect.bottom })
}

/// The process owning the top-level window at screen point (x, y), and that window's class.
pub fn owner_at(x: i32, y: i32) -> Option<(u32, String)> {
    // SAFETY: plain values in; the handles come straight from the system.
    let root = unsafe { GetAncestor(WindowFromPoint(POINT { x, y }), GA_ROOT) };
    if root.is_null() {
        return None;
    }
    let mut pid = 0u32;
    let mut class = [0u16; 128];
    // SAFETY: a live handle and local buffers of the stated length.
    let length = unsafe {
        GetWindowThreadProcessId(root, &mut pid);
        GetClassNameW(root, class.as_mut_ptr(), class.len() as i32)
    };
    Some((pid, String::from_utf16_lossy(&class[..usize::try_from(length).unwrap_or(0)])))
}

/// The process whose window has the keyboard focus.
pub fn foreground_pid() -> u32 {
    let mut pid = 0u32;
    // SAFETY: the foreground handle may be null, which the call accepts; `pid` is local.
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut pid) };
    pid
}

/// A visible popup menu (`#32768`) of process `pid`.
pub fn has_menu(pid: u32) -> bool {
    let class: Vec<u16> = "#32768\0".encode_utf16().collect();
    let mut menu: HWND = std::ptr::null_mut();
    // Every menu on the desktop: another program can have one too.
    loop {
        // SAFETY: a null-terminated class name, and a handle the last round found (or null).
        menu = unsafe { FindWindowExW(std::ptr::null_mut(), menu, class.as_ptr(), std::ptr::null()) };
        if menu.is_null() {
            return false;
        }
        let mut owner = 0u32;
        // SAFETY: the handle is only queried; `owner` is local.
        let is_visible = unsafe {
            GetWindowThreadProcessId(menu, &mut owner);
            IsWindowVisible(menu) != 0
        };
        if is_visible && owner == pid {
            return true;
        }
    }
}

/// The class of the taskbar's window.
pub const TASKBAR: &str = "Shell_TrayWnd";
/// The class of the flyout that holds the taskbar's hidden icons.
pub const HIDDEN_ICONS: &str = "NotifyIconOverflowWindow";

/// The first child of `parent` (null: top-level window) of `class`; null when there is none.
fn child_of_class(parent: HWND, class: &str) -> HWND {
    let class: Vec<u16> = class.encode_utf16().chain([0]).collect();
    // SAFETY: a null-terminated class name; the handles are only compared or looked up.
    unsafe { FindWindowExW(parent, std::ptr::null_mut(), class.as_ptr(), std::ptr::null()) }
}

/// The taskbar's *Show hidden icons* button; `None` where it has none to show.
fn hidden_icons_button() -> Option<HWND> {
    let button =
        ["TrayNotifyWnd", "Button"].iter().try_fold(child_of_class(std::ptr::null_mut(), TASKBAR), |at, class| {
            // A null parent would search the whole desktop.
            (!at.is_null()).then(|| child_of_class(at, class))
        })?;
    // SAFETY: only queries the handle, which may be null.
    (unsafe { IsWindowVisible(button) } != 0).then_some(button)
}

/// Where the taskbar's *Show hidden icons* button is, if it shows one.
pub fn hidden_icons_button_area() -> Option<io::Result<Area>> {
    hidden_icons_button().map(|button| window_area(button as isize))
}

/// Whether the flyout with the taskbar's hidden icons is open.
pub fn shows_hidden_icons() -> bool {
    let flyout = child_of_class(std::ptr::null_mut(), HIDDEN_ICONS);
    // SAFETY: only queries the handle, which may be null.
    unsafe { IsWindowVisible(flyout) != 0 }
}

/// Closes the flyout when dropped, if it is open then: left open, it would stay in the person's
/// way, and the next press on its button would close it instead of opening it. One that was open
/// already when this was made is the person's, and is left as it is.
pub struct HiddenIconsClosed {
    was_open: bool,
}

impl HiddenIconsClosed {
    pub fn after_use() -> HiddenIconsClosed {
        HiddenIconsClosed { was_open: shows_hidden_icons() }
    }
}

impl Drop for HiddenIconsClosed {
    fn drop(&mut self) {
        if let Some(button) = hidden_icons_button().filter(|_| !self.was_open && shows_hidden_icons()) {
            // SAFETY: a posted click on a live button; it carries no pointers.
            if unsafe { PostMessageW(button, BM_CLICK, 0, 0) } == 0 {
                // Only the real-input tests use this, with no log set up: their own output says it.
                eprintln!("the hidden icons couldn't be closed again: {}", std::io::Error::last_os_error());
            }
        }
    }
}

/// A plain window of the test's own, brought to the front so another window loses the focus.
/// Closed when dropped.
pub struct Decoy(HWND);

impl Decoy {
    pub fn in_front(at: (i32, i32)) -> io::Result<Decoy> {
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        let title: Vec<u16> = "burnwarden test decoy\0".encode_utf16().collect();
        // SAFETY: null-terminated strings and the module's own handle; the window is destroyed on drop.
        let window = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                at.0,
                at.1,
                300,
                200,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                GetModuleHandleW(std::ptr::null()),
                std::ptr::null(),
            )
        };
        if window.is_null() {
            return Err(io::Error::last_os_error());
        }
        let decoy = Decoy(window);
        decoy.pump();
        // SAFETY: our own live window.
        unsafe { SetForegroundWindow(window) };
        decoy.pump();
        Ok(decoy)
    }

    /// Handles the decoy's pending messages, so it never looks hung.
    pub fn pump(&self) {
        // SAFETY: a local message filled by the system, for this thread's windows only.
        unsafe {
            let mut message: MSG = std::mem::zeroed();
            while PeekMessageW(&mut message, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }

    pub fn has_focus(&self) -> bool {
        // SAFETY: only compares handles.
        unsafe { GetForegroundWindow() == self.0 }
    }
}

impl Drop for Decoy {
    fn drop(&mut self) {
        // SAFETY: our own window, made on this thread.
        unsafe { DestroyWindow(self.0) };
    }
}
