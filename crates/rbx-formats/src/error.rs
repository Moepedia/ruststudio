use std::fmt;

/// Structured error returned by all format loaders/savers.
#[derive(Clone, Debug, PartialEq)]
pub enum FormatError {
    Io(String),
    Xml(String),
    Invalid(String),
    Binary(String),
    /// A binary chunk type we do not implement (four-byte tag, e.g. `SIGS`).
    UnsupportedChunk { name: String },
    /// A binary property type id we do not implement.
    UnsupportedProperty { class_name: String, property: String, type_id: u8 },
    /// Binary compression other than LZ4 (e.g. zstd) is not supported.
    UnsupportedCompression { name: String },
}

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FormatError::Io(m) => write!(f, "I/O error: {m}"),
            FormatError::Xml(m) => write!(f, "XML error: {m}"),
            FormatError::Invalid(m) => write!(f, "invalid file: {m}"),
            FormatError::Binary(m) => write!(f, "binary format error: {m}"),
            FormatError::UnsupportedChunk { name } => {
                write!(f, "unsupported binary chunk: {name}")
            }
            FormatError::UnsupportedProperty {
                class_name,
                property,
                type_id,
            } => write!(
                f,
                "unsupported binary property type 0x{type_id:02X} for {class_name}.{property}"
            ),
            FormatError::UnsupportedCompression { name } => {
                write!(f, "unsupported binary compression: {name}")
            }
        }
    }
}

impl std::error::Error for FormatError {}

impl From<std::io::Error> for FormatError {
    fn from(e: std::io::Error) -> Self {
        FormatError::Io(e.to_string())
    }
}
