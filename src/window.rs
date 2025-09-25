//! window related functions

use std::ffi::{CStr, CString, c_void};
use std::mem::{transmute, transmute_copy};

use crate::math::Vector2;
use crate::types::Image;

use crate::Result;
use raylib_ffi as rf;

/// Check if application should close (KEY_ESCAPE pressed or windows close icon clicked)
pub fn window_should_close() -> bool {
    unsafe { rf::WindowShouldClose() }
}

/// Check if window has been initialized successfully
pub fn is_window_ready() -> bool {
    unsafe { rf::IsWindowReady() }
}

/// Check if window is currently fullscreen
pub fn is_window_fullscreen() -> bool {
    unsafe { rf::IsWindowFullscreen() }
}

/// Check if window is currently hidden
pub fn is_window_hidden() -> bool {
    unsafe { rf::IsWindowHidden() }
}

/// Check if window is currently maximized
pub fn is_window_maximized() -> bool {
    unsafe { rf::IsWindowMaximized() }
}

/// Check if window is currently minimized
pub fn is_window_minimized() -> bool {
    unsafe { rf::IsWindowMinimized() }
}

/// Check if the window is currently focused
pub fn is_window_focused() -> bool {
    unsafe { rf::IsWindowFocused() }
}

// Check if window has been resized last frame
pub fn is_window_resized() -> bool {
    unsafe { rf::IsWindowResized() }
}
// Check if one specific window flag is enabled
pub fn is_window_state(flag: u32) -> bool {
    unsafe { rf::IsWindowState(flag) }
}

// Set window configuration state using flags
pub fn set_window_state(flags: u32) {
    unsafe { rf::SetWindowState(flags) }
}

// Clear window configuration state flags
pub fn clear_window_state(flags: u32) {
    unsafe { rf::ClearWindowState(flags) }
}
// Toggle window state: fullscreen/windowed, resizes monitor to match window resolution
pub fn toggle_fullscreen() {
    unsafe { rf::ToggleFullscreen() }
}
// Toggle window state: borderless windowed, resizes window to match monitor resolution
pub fn toggle_borderless_windowed() {
    unsafe { rf::ToggleBorderlessWindowed() }
}
// Set window state: maximized, if resizable
pub fn maximize_window() {
    unsafe { rf::MaximizeWindow() }
}
// Set window state: minimized, if resizable
pub fn minimize_window() {
    unsafe { rf::MinimizeWindow() }
}
// Set window state: not minimized/maximized
pub fn restore_window() {
    unsafe { rf::RestoreWindow() }
}

// Set icon for window (single image, RGBA 32bit)
pub fn set_window_icon(image: Image) {
    unsafe { rf::SetWindowIcon(transmute(image)) }
}

// Set icon for window (multiple images, RGBA 32bit)
pub fn set_window_icons(images: &[Image]) {
    let ptr = images.as_ptr();
    let count = images.len() as i32;

    // SAFETY: it is assumed SetWindowIcons does not modify the data.
    unsafe { rf::SetWindowIcons(ptr as *mut rf::Image, count) }
}

// Set title for window
pub fn set_window_title(title: impl AsRef<str>) -> crate::Result<()> {
    let cstr = CString::new(title.as_ref())?;
    let ptr = cstr.as_ptr();

    unsafe {
        rf::SetWindowTitle(ptr);
    }

    Ok(())
}

// Set window position on screen
pub fn set_window_position(x: i32, y: i32) {
    unsafe { rf::SetWindowPosition(x, y) }
}

// Set monitor for the current window
pub fn set_window_monitor(monitor: i32) {
    unsafe { rf::SetWindowMonitor(monitor) }
}
// Set window minimum dimensions (for FLAG_WINDOW_RESIZABLE)
pub fn set_window_min_size(width: i32, height: i32) {
    unsafe { rf::SetWindowMinSize(width, height) }
}
// Set window maximum dimensions (for FLAG_WINDOW_RESIZABLE)
pub fn set_window_max_size(width: i32, height: i32) {
    unsafe { rf::SetWindowMaxSize(width, height) }
}
// Set window dimensions
pub fn set_window_size(width: i32, height: i32) {
    unsafe { rf::SetWindowSize(width, height) }
}
// Set window opacity [0.0f..1.0f]
pub fn set_window_opacity(opacity: f32) {
    unsafe { rf::SetWindowOpacity(opacity) }
}
// Set window focused
pub fn set_window_focused() {
    unsafe { rf::SetWindowFocused() }
}
// Get native window handle
pub fn get_window_handle() -> *mut c_void {
    unsafe { rf::GetWindowHandle() }
}
// Get current screen width
pub fn get_screen_width() -> i32 {
    unsafe { rf::GetScreenWidth() }
}
// Get current screen height
pub fn get_screen_height() -> i32 {
    unsafe { rf::GetScreenHeight() }
}
// Get current render width (it considers HiDPI)
pub fn get_render_width() -> i32 {
    unsafe { rf::GetRenderWidth() }
}
// Get current render height (it considers HiDPI)
pub fn get_render_height() -> i32 {
    unsafe { rf::GetRenderHeight() }
}
// Get number of connected monitors
pub fn get_monitor_count() -> i32 {
    unsafe { rf::GetMonitorCount() }
}
// Get current monitor where window is placed
pub fn get_current_monitor() -> i32 {
    unsafe { rf::GetCurrentMonitor() }
}
// Get specified monitor position
pub fn get_monitor_position(monitor: i32) -> Vector2 {
    unsafe { transmute(rf::GetMonitorPosition(monitor)) }
}
// Get specified monitor width (current video mode used by monitor)
pub fn get_monitor_width(monitor: i32) -> i32 {
    unsafe { rf::GetMonitorWidth(monitor) }
}
// Get specified monitor height (current video mode used by monitor)
pub fn get_monitor_height(monitor: i32) -> i32 {
    unsafe { rf::GetMonitorHeight(monitor) }
}
// Get specified monitor physical width in millimetres
pub fn get_monitor_physical_width(monitor: i32) -> i32 {
    unsafe { rf::GetMonitorPhysicalWidth(monitor) }
}
// Get specified monitor physical height in millimetres
pub fn get_monitor_physical_height(monitor: i32) -> i32 {
    unsafe { rf::GetMonitorPhysicalHeight(monitor) }
}
// Get specified monitor refresh rate
pub fn get_monitor_refresh_rate(monitor: i32) -> i32 {
    unsafe { rf::GetMonitorRefreshRate(monitor) }
}
// Get window position XY on monitor
pub fn get_window_position() -> Vector2 {
    unsafe { transmute(rf::GetWindowPosition()) }
}
// Get window scale DPI factor
pub fn get_window_scale_dpi() -> Vector2 {
    unsafe { transmute(rf::GetWindowScaleDPI()) }
}

// Get the human-readable, UTF-8 encoded name of the specified monitor
pub fn get_monitor_name(monitor: i32) -> String {
    let raw_name = unsafe {
        let raw_name = rf::GetMonitorName(monitor);
        CStr::from_ptr(raw_name)
    };
    raw_name.to_string_lossy().into_owned()
}

// Set clipboard text content
pub fn set_clipboard_text(text: impl AsRef<str>) -> crate::Result<()> {
    let cstr = CString::new(text.as_ref())?;

    unsafe {
        rf::SetClipboardText(cstr.as_ptr());
    }

    Ok(())
}

// Get clipboard text content
pub fn get_clipboard_text() -> String {
    let raw_text = unsafe {
        let raw_text = rf::GetClipboardText();
        CStr::from_ptr(raw_text)
    };
    raw_text.to_string_lossy().into_owned()
}

// Get clipboard image
pub fn get_clipboard_image() -> Image {
    unsafe {
        let img = rf::GetClipboardImage();
        transmute(img)
    }
}

// Enable waiting for events on EndDrawing(), no automatic event polling
pub fn enable_event_waiting() {
    unsafe { rf::EnableEventWaiting() }
}
// Disable waiting for events on EndDrawing(), automatic events polling
pub fn disable_event_waiting() {
    unsafe { rf::DisableEventWaiting() }
}

/// Initialize window and OpenGL context
/// May fail when title cannot be converted to a CString, or perhaps by raylibs i32ernals.
pub fn init_window(width: i32, height: i32, title: impl AsRef<str>) -> crate::Result<()> {
    let title = CString::new(title.as_ref())?;

    unsafe {
        rf::InitWindow(width, height, title.as_ptr());
    }
    Ok(())
}

/// Close window and unload OpenGL context
pub fn close_window() {
    unsafe {
        rf::CloseWindow();
    }
}
