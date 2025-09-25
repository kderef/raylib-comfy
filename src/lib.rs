pub mod camera;
pub mod color;
pub mod cursor;
pub mod drawing;
pub mod err;
pub mod math;
pub mod mouse;
pub mod shader;
pub mod shapes;
pub mod texture;
pub mod types;
pub mod window;

pub use err::{Error, Result};
pub use raylib_ffi;

#[allow(unused_imports)]
pub mod prelude {
    pub use super::*;

    pub use Error;
    pub use camera::*;
    pub use color::{self, *};
    pub use cursor::*;
    pub use drawing::*;
    pub use mouse::*;
    pub use shader::*;
    pub use shapes::*;
    pub use texture::*;
    pub use window::*;
}
