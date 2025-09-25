//! Input-related functions: mouse

pub use raylib_ffi::enums::MouseButton;
pub use raylib_ffi::enums::MouseCursor;

use crate::math::Vector2;
use std::mem::transmute;

// Check if a mouse button has been pressed once
pub fn is_mouse_button_pressed(button: MouseButton) -> bool {
    unsafe { raylib_ffi::IsMouseButtonPressed(button as i32) }
}
/// Check if a mouse button is being pressed
pub fn is_mouse_button_down(button: MouseButton) -> bool {
    unsafe { raylib_ffi::IsMouseButtonDown(button as i32) }
}
/// Check if a mouse button has been released once
pub fn is_mouse_button_released(button: MouseButton) -> bool {
    unsafe { raylib_ffi::IsMouseButtonReleased(button as i32) }
}
/// Check if a mouse button is NOT being pressed
pub fn is_mouse_button_up(button: MouseButton) -> bool {
    unsafe { raylib_ffi::IsMouseButtonUp(button as i32) }
}
/// Get mouse position X
pub fn get_mouse_x() -> i32 {
    unsafe { raylib_ffi::GetMouseX() }
}
/// Get mouse position Y
pub fn get_mouse_y() -> i32 {
    unsafe { raylib_ffi::GetMouseY() }
}
/// Get mouse position XY
pub fn get_mouse_position() -> Vector2 {
    unsafe { transmute(raylib_ffi::GetMousePosition()) }
}
/// Get mouse delta between frames
pub fn get_mouse_delta() -> Vector2 {
    unsafe { transmute(raylib_ffi::GetMouseDelta()) }
}
/// Set mouse position XY
pub fn set_mouse_position(x: i32, y: i32) {
    unsafe { raylib_ffi::SetMousePosition(x, y) }
}
/// Set mouse offset
pub fn set_mouse_offset(offset_x: i32, offset_y: i32) {
    unsafe { raylib_ffi::SetMouseOffset(offset_x, offset_y) }
}
/// Set mouse scaling
pub fn set_mouse_scale(scale_x: f32, scale_y: f32) {
    unsafe { raylib_ffi::SetMouseScale(scale_x, scale_y) }
}
/// Get mouse wheel movement for X or Y, whichever is larger
pub fn get_mouse_wheel_move() -> f32 {
    unsafe { raylib_ffi::GetMouseWheelMove() }
}
/// Get mouse wheel movement for both X and Y
pub fn get_mouse_wheel_move_v() -> Vector2 {
    unsafe { transmute(raylib_ffi::GetMouseWheelMoveV()) }
}
/// Set mouse cursor
pub fn set_mouse_cursor(cursor: MouseCursor) {
    unsafe {
        raylib_ffi::SetMouseCursor(cursor as i32);
    }
}
