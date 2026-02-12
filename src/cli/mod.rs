pub mod errors;
pub mod parse;

pub fn usage() -> &'static str {
    "Usage:
  mockabro generate --schema <path> [--rows <n>] [--out <path>] [--seed <u64>] [--delimiter <char>] [--no-header]
  mockabro --help
  mockabro help"
}
