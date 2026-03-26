use thiserror::Error;

#[derive(Error, Debug)]
pub enum ConverterError {
    #[error("System error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(String),

    #[error("Silicate error: {0}")]
    Slc(#[from] slc_oxide::ReplayError),

    #[error("Unsupported format: {0}")]
    UnsupportedFormat(String),

    #[error("Corrupt file: {0}")]
    CorruptFile(String),

    #[error("Invalid path: {0}")]
    InvalidPath(String),
}
