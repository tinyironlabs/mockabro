use std::fmt;
use std::io;
use std::path::PathBuf;

use crate::schema::errors::SchemaError;

#[derive(Debug)]
pub enum GenError {
    OpenOutput { path: PathBuf, source: io::Error },
    Csv(csv::Error),
    Io(io::Error),
    Schema(SchemaError),
    InvalidGeneratorConfig { field: String, message: String },
}

impl fmt::Display for GenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OpenOutput { path, source } => {
                write!(f, "failed to open output file {}: {source}", path.display())
            }
            Self::Csv(err) => write!(f, "failed to write CSV output: {err}"),
            Self::Io(err) => write!(f, "failed to write output: {err}"),
            Self::Schema(err) => write!(f, "{err}"),
            Self::InvalidGeneratorConfig { field, message } => {
                write!(f, "invalid generator config for field {field}: {message}")
            }
        }
    }
}

impl From<csv::Error> for GenError {
    fn from(value: csv::Error) -> Self {
        Self::Csv(value)
    }
}

impl From<io::Error> for GenError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<SchemaError> for GenError {
    fn from(value: SchemaError) -> Self {
        Self::Schema(value)
    }
}
