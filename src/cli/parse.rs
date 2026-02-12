use std::fs;
use std::path::PathBuf;

use crate::cli::errors::CliError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenerateArgs {
    pub schema: PathBuf,
    pub rows: u64,
    pub out: Option<PathBuf>,
    pub seed: u64,
    pub delimiter: u8,
    pub no_header: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Generate(GenerateArgs),
    Help,
}

pub fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Command, CliError> {
    let mut args = args.into_iter();
    let _program_name = args.next();

    let Some(first) = args.next() else {
        return Err(CliError::MissingCommand);
    };

    if is_help_token(&first) {
        if args.next().is_some() {
            return Err(CliError::HelpTakesNoArguments);
        }
        return Ok(Command::Help);
    }

    if first != "generate" {
        return Err(CliError::UnknownCommand(first));
    }

    let mut schema: Option<PathBuf> = None;
    let mut rows: u64 = 10;
    let mut out: Option<PathBuf> = None;
    let mut seed: u64 = 1;
    let mut delimiter: u8 = b',';
    let mut no_header = false;

    let remaining: Vec<String> = args.collect();
    let mut i = 0usize;
    while i < remaining.len() {
        let token = &remaining[i];
        match token.as_str() {
            "--help" | "-h" => return Ok(Command::Help),
            "--schema" => {
                i += 1;
                let value = remaining.get(i).ok_or_else(|| CliError::MissingValue {
                    flag: token.clone(),
                })?;
                schema = Some(PathBuf::from(value));
            }
            "--rows" => {
                i += 1;
                let value = remaining.get(i).ok_or_else(|| CliError::MissingValue {
                    flag: token.clone(),
                })?;
                rows = parse_u64(token, value)?;
            }
            "--out" => {
                i += 1;
                let value = remaining.get(i).ok_or_else(|| CliError::MissingValue {
                    flag: token.clone(),
                })?;
                out = Some(PathBuf::from(value));
            }
            "--seed" => {
                i += 1;
                let value = remaining.get(i).ok_or_else(|| CliError::MissingValue {
                    flag: token.clone(),
                })?;
                seed = parse_u64(token, value)?;
            }
            "--delimiter" => {
                i += 1;
                let value = remaining.get(i).ok_or_else(|| CliError::MissingValue {
                    flag: token.clone(),
                })?;
                delimiter = parse_delimiter(value)?;
            }
            "--no-header" => no_header = true,
            _ if token.starts_with('-') => return Err(CliError::UnknownFlag(token.clone())),
            _ => return Err(CliError::UnexpectedArgument(token.clone())),
        }
        i += 1;
    }

    let schema = schema.ok_or_else(|| CliError::MissingRequiredFlag("--schema".to_string()))?;
    validate_schema_path(&schema)?;

    Ok(Command::Generate(GenerateArgs {
        schema,
        rows,
        out,
        seed,
        delimiter,
        no_header,
    }))
}

fn parse_u64(flag: &str, value: &str) -> Result<u64, CliError> {
    value.parse::<u64>().map_err(|_| CliError::InvalidNumber {
        flag: flag.to_string(),
        value: value.to_string(),
    })
}

fn parse_delimiter(value: &str) -> Result<u8, CliError> {
    if value.chars().count() != 1 {
        return Err(CliError::InvalidDelimiter(value.to_string()));
    }
    let ch = value
        .chars()
        .next()
        .ok_or_else(|| CliError::InvalidDelimiter(value.to_string()))?;
    if !ch.is_ascii() {
        return Err(CliError::InvalidDelimiter(value.to_string()));
    }
    Ok(ch as u8)
}

fn validate_schema_path(path: &PathBuf) -> Result<(), CliError> {
    let metadata = fs::metadata(path).map_err(|_| CliError::SchemaPathNotFound(path.clone()))?;
    if !metadata.is_file() {
        return Err(CliError::SchemaPathNotFile(path.clone()));
    }
    Ok(())
}

fn is_help_token(token: &str) -> bool {
    token == "--help" || token == "-h" || token == "help"
}
