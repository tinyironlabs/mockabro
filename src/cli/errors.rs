use std::fmt;
use std::path::PathBuf;

#[derive(Debug)]
pub enum CliError {
    MissingCommand,
    UnknownCommand(String),
    UnknownFlag(String),
    MissingValue { flag: String },
    MissingRequiredFlag(String),
    InvalidNumber { flag: String, value: String },
    InvalidDelimiter(String),
    UnexpectedArgument(String),
    HelpTakesNoArguments,
    SchemaPathNotFound(PathBuf),
    SchemaPathNotFile(PathBuf),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingCommand => write!(f, "missing command"),
            Self::UnknownCommand(cmd) => write!(f, "unknown command: {cmd}"),
            Self::UnknownFlag(flag) => write!(f, "unknown flag: {flag}"),
            Self::MissingValue { flag } => write!(f, "missing value for flag: {flag}"),
            Self::MissingRequiredFlag(flag) => write!(f, "missing required flag: {flag}"),
            Self::InvalidNumber { flag, value } => {
                write!(f, "invalid numeric value for {flag}: {value}")
            }
            Self::InvalidDelimiter(value) => {
                write!(
                    f,
                    "invalid delimiter {value:?}; expected exactly one ASCII character"
                )
            }
            Self::UnexpectedArgument(arg) => write!(f, "unexpected argument: {arg}"),
            Self::HelpTakesNoArguments => write!(f, "help does not take additional arguments"),
            Self::SchemaPathNotFound(path) => {
                write!(f, "schema file does not exist: {}", path.display())
            }
            Self::SchemaPathNotFile(path) => {
                write!(f, "schema path is not a file: {}", path.display())
            }
        }
    }
}
