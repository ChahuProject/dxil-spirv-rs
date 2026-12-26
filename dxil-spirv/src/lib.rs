#![forbid(unsafe_op_in_unsafe_fn)]
#![allow(clippy::unnecessary_cast)]

pub mod binding;
mod converter;
mod error;
pub mod options;
mod parsed_blob;
mod remapper;
mod stage;

#[cfg(feature = "non-upstream-hlsl-compat")]
pub mod non_upstream;

pub use converter::Converter;
pub use error::{Error, Result};
pub use parsed_blob::ParsedBlob;
pub use stage::ShaderStage;

pub fn version() -> (u32, u32, u32) {
    let (mut major, mut minor, mut patch) = (0u32, 0u32, 0u32);
    unsafe {
        dxil_spirv_sys::dxil_spv_get_version(&mut major, &mut minor, &mut patch);
    }
    (major, minor, patch)
}

pub fn convert_to_spirv(blob: &[u8]) -> Result<Vec<u32>> {
    let parsed = ParsedBlob::parse(blob)?;
    let converter = Converter::new(&parsed)?;
    converter.run()?;
    converter.compiled_spirv()
}

pub fn parse_dxil(data: &[u8]) -> Result<ParsedBlob> {
    if data.is_empty() {
        return Err(Error::EmptyInput);
    }
    let mut handle: dxil_spirv_sys::dxil_spv_parsed_blob = std::ptr::null_mut();
    let result = unsafe {
        dxil_spirv_sys::dxil_spv_parse_dxil(data.as_ptr().cast(), data.len(), &mut handle)
    };
    error::check(result)?;
    if handle.is_null() {
        return Err(Error::NoOutput);
    }
    Ok(ParsedBlob { handle })
}

mod log_callback {
    use crate::binding::LogLevel;
    use dxil_spirv_sys as sys;
    use std::ffi::c_void;
    use std::sync::Mutex;

    type LogCallback = Box<dyn FnMut(LogLevel, &str) + Send>;

    struct LogState {
        callback: Option<LogCallback>,
    }

    static LOG_STATE: Mutex<Option<LogState>> = Mutex::new(None);

    extern "C" fn trampoline(
        userdata: *mut c_void,
        level: sys::dxil_spv_log_level,
        message: *const std::os::raw::c_char,
    ) {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let state_ptr = userdata as *mut LogState;
            if state_ptr.is_null() {
                return;
            }
            let state = unsafe { &mut *state_ptr };
            if let Some(ref mut cb) = state.callback {
                let level = LogLevel::from(level);
                let msg = if message.is_null() {
                    ""
                } else {
                    unsafe { std::ffi::CStr::from_ptr(message) }
                        .to_str()
                        .unwrap_or("")
                };
                cb(level, msg);
            }
        }));
    }

    pub fn set_thread_log_callback<F>(callback: Option<F>)
    where
        F: FnMut(LogLevel, &str) + Send + 'static,
    {
        let mut guard = LOG_STATE.lock().unwrap();
        match callback {
            Some(cb) => {
                let state = LogState {
                    callback: Some(Box::new(cb)),
                };
                let state_ptr = Box::into_raw(Box::new(state));
                *guard = Some(LogState { callback: None });
                unsafe {
                    sys::dxil_spv_set_thread_log_callback(
                        Some(trampoline),
                        state_ptr as *mut c_void,
                    )
                };

                *guard = Some(LogState {
                    callback: Some(Box::new(move |_, _| {})),
                });
            }
            None => {
                unsafe { sys::dxil_spv_set_thread_log_callback(None, std::ptr::null_mut()) };
                *guard = None;
            }
        }
    }
}

pub use log_callback::set_thread_log_callback;

#[derive(Debug)]
pub struct ThreadAllocatorContext {
    _private: (),
}

impl ThreadAllocatorContext {
    pub fn begin() -> Self {
        unsafe { dxil_spirv_sys::dxil_spv_begin_thread_allocator_context() };
        Self { _private: () }
    }

    pub fn reset(&self) {
        unsafe { dxil_spirv_sys::dxil_spv_reset_thread_allocator_context() };
    }
}

impl Drop for ThreadAllocatorContext {
    fn drop(&mut self) {
        unsafe { dxil_spirv_sys::dxil_spv_end_thread_allocator_context() };
    }
}
