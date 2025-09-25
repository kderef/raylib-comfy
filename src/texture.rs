use std::ffi::c_void;
use std::mem::transmute;

pub use raylib_ffi::enums::PixelFormat;

pub type RenderTexture2D = RenderTexture;
pub type Texture2D = Texture;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Texture {
    pub id: i32,
    pub width: i32,
    pub height: i32,
    pub mipmaps: i32,
    pub format: PixelFormat,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RenderTexture {
    pub id: u32,
    pub texture: Texture,
    pub depth: Texture,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Image {
    pub data: *mut c_void,
    pub width: i32,
    pub height: i32,
    pub mipmaps: i32,
    pub format: PixelFormat,
}
