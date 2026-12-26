use std::fmt;

#[derive(Debug)]
pub enum HlslCompatError {
    InvalidSpirv(String),

    Unsupported(String),
}

impl fmt::Display for HlslCompatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HlslCompatError::InvalidSpirv(msg) => write!(f, "invalid SPIR-V input: {msg}"),
            HlslCompatError::Unsupported(msg) => write!(f, "unsupported construct: {msg}"),
        }
    }
}

impl std::error::Error for HlslCompatError {}
