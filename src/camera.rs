use crate::math::{Vector2, Vector3};
use std::mem::transmute;

pub use raylib_ffi::enums::CameraMode;
pub use raylib_ffi::enums::CameraProjection;

pub type Camera = Camera3D;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Camera2D {
    pub offset: Vector2,
    pub target: Vector2,
    pub rotation: f32,
    pub zoom: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera3D {
    pub position: Vector3,
    pub target: Vector3,
    pub up: Vector3,
    pub fovy: f32,
    pub projection: CameraProjection,
}

impl AsMut<raylib_ffi::Camera> for Camera2D {
    fn as_mut(&mut self) -> &mut raylib_ffi::Camera {
        unsafe { transmute(self) }
    }
}

impl AsMut<raylib_ffi::Camera> for Camera3D {
    fn as_mut(&mut self) -> &mut raylib_ffi::Camera {
        unsafe { transmute(self) }
    }
}

/// Update camera position for selected mode
pub fn update_camera<C: AsMut<raylib_ffi::Camera>>(camera: &mut C, mode: CameraMode) {
    unsafe {
        let camera = camera.as_mut() as *mut raylib_ffi::Camera;
        raylib_ffi::UpdateCamera(camera, mode as i32);
    }
}

/// Update camera movement/rotation
pub fn update_camera_pro<C>(camera: &mut C, movement: Vector3, rotation: Vector3, zoom: f32)
where
    C: AsMut<raylib_ffi::Camera>,
{
    unsafe {
        raylib_ffi::UpdateCameraPro(
            camera.as_mut(),
            transmute(movement),
            transmute(rotation),
            zoom,
        );
    }
}
