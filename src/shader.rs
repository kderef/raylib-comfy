#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct Shader {
    pub id: u32,
    locs: *mut i32,
}

impl Shader {
    pub unsafe fn locs(&self) -> *mut i32 {
        self.locs
    }
}
