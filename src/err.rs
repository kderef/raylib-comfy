use std::ffi;

#[derive(Clone, Debug)]
pub enum Error {
    NulError(std::ffi::NulError),
}

impl From<ffi::NulError> for Error {
    fn from(value: ffi::NulError) -> Self {
        Self::NulError(value)
    }
}

pub type Result<T> = std::result::Result<T, crate::Error>;
