mod cli;
mod generator;
mod schema;

use std::env;
use std::process;

use cli::parse::Command;

fn main() {
    let exit_code = match run(env::args()) {
        Ok(()) => 0,
        Err(AppError::Cli(err)) => {
            eprintln!("{err}");
            eprintln!();
            eprintln!("{}", cli::usage());
            1
        }
        Err(AppError::Generator(err)) => {
            eprintln!("{err}");
            1
        }
    };

    process::exit(exit_code);
}

fn run(args: impl IntoIterator<Item = String>) -> Result<(), AppError> {
    match cli::parse::parse_args(args).map_err(AppError::Cli)? {
        Command::Help => {
            println!("{}", cli::usage());
            Ok(())
        }
        Command::Generate(config) => {
            generator::core::run_generate(&config).map_err(AppError::Generator)
        }
    }
}

#[derive(Debug)]
enum AppError {
    Cli(cli::errors::CliError),
    Generator(generator::errors::GenError),
}
