use std::fmt;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaError {
    pub path: PathBuf,
    pub line_number: usize,
    pub line: String,
    pub kind: SchemaErrorKind,
}

impl SchemaError {
    pub fn at_line(path: &Path, line_number: usize, line: &str, kind: SchemaErrorKind) -> Self {
        Self {
            path: path.to_path_buf(),
            line_number,
            line: line.to_string(),
            kind,
        }
    }

    pub fn at_file(path: &Path, kind: SchemaErrorKind) -> Self {
        Self {
            path: path.to_path_buf(),
            line_number: 0,
            line: String::new(),
            kind,
        }
    }
}

impl fmt::Display for SchemaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.line_number > 0 {
            write!(
                f,
                "schema error in {}:{}: {} (line: {})",
                self.path.display(),
                self.line_number,
                self.kind,
                self.line.trim()
            )
        } else {
            write!(f, "schema error in {}: {}", self.path.display(), self.kind)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SchemaErrorKind {
    ReadFailed(String),
    EmptySchema,
    MissingFieldName,
    MissingFieldType,
    UnknownType(String),
    InvalidParamFormat(String),
    MissingParamValue(String),
    DuplicateParam(String),
    UnknownParam(String),
    MissingRequiredParam(String),
    InvalidNumber {
        key: String,
        value: String,
    },
    InvalidRange {
        message: String,
    },
    InvalidPercentage {
        key: String,
        value: String,
    },
    InvalidDecimals(String),
    InvalidCharset(String),
    EmptyChoiceValues,
    InvalidWeightsLength {
        values_len: usize,
        weights_len: usize,
    },
    WeightsAllZero,
}

impl fmt::Display for SchemaErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReadFailed(msg) => write!(f, "failed to read schema file: {msg}"),
            Self::EmptySchema => write!(f, "schema has no fields"),
            Self::MissingFieldName => write!(f, "missing field name"),
            Self::MissingFieldType => write!(f, "missing field type"),
            Self::UnknownType(value) => write!(f, "unknown field type: {value}"),
            Self::InvalidParamFormat(value) => {
                write!(f, "invalid parameter {value:?}; expected key=value")
            }
            Self::MissingParamValue(key) => write!(f, "missing value for parameter {key}"),
            Self::DuplicateParam(key) => write!(f, "duplicate parameter: {key}"),
            Self::UnknownParam(key) => write!(f, "unknown parameter: {key}"),
            Self::MissingRequiredParam(key) => write!(f, "missing required parameter: {key}"),
            Self::InvalidNumber { key, value } => {
                write!(f, "invalid numeric value for {key}: {value}")
            }
            Self::InvalidRange { message } => write!(f, "{message}"),
            Self::InvalidPercentage { key, value } => {
                write!(f, "invalid percentage for {key}: {value}; expected 0..100")
            }
            Self::InvalidDecimals(value) => {
                write!(f, "invalid decimals: {value}; expected integer in 0..10")
            }
            Self::InvalidCharset(value) => {
                write!(f, "invalid charset: {value}; expected alpha|alnum|hex")
            }
            Self::EmptyChoiceValues => write!(f, "choice values must contain at least one value"),
            Self::InvalidWeightsLength {
                values_len,
                weights_len,
            } => write!(
                f,
                "weights count must match values count (values={values_len}, weights={weights_len})"
            ),
            Self::WeightsAllZero => write!(f, "choice weights cannot all be zero"),
        }
    }
}
