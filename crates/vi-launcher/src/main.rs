use clap::Parser;
use std::process::ExitCode;

fn main() -> ExitCode {
    let cli = vi_launcher::Cli::parse();
    match vi_launcher::run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
