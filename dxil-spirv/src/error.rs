use dxil_spirv_sys as sys;
use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Error)]
pub enum Error {
    #[error("input blob is empty")]
    EmptyInput,

    #[error("dxil-spirv error: {0}")]
    DxilSpirv(i32),

    #[error("converter produced no SPIR-V output")]
    NoOutput,

    #[error("string contains an interior NUL byte")]
    InvalidString,

    #[error("unsupported dxil-spirv option: {0}")]
    UnsupportedFeature(u32),
}

pub(crate) fn check(result: sys::dxil_spv_result) -> Result<()> {
    if result == sys::dxil_spv_result_DXIL_SPV_SUCCESS {
        Ok(())
    } else {
        Err(Error::DxilSpirv(result))
    }
}
