//! Entry point for the `cia` binary.
//!
//! Dispatches to the command implementations in the library crate.

use cia_cli::cli::{Cli, Commands, OracleCommand};
use clap::Parser;

fn main() {
    let args = Cli::parse();
    let result = match args.command {
        Commands::Check { path, infer } => cia_cli::commands::check(&path, infer),
        Commands::Test { path, mutate } => cia_cli::commands::test(&path, mutate),
        Commands::Fuzz { path, seconds } => cia_cli::commands::fuzz(path, seconds),
        Commands::Patch { path, patch } => cia_cli::commands::patch(&path, &patch),
        Commands::Fmt { path, compact } => cia_cli::commands::fmt(&path, compact),
        Commands::Fix { path } => cia_cli::commands::fix(&path),
        Commands::Oracle { command } => match command {
            OracleCommand::Run { path } => cia_cli::commands::oracle_run(&path),
        },
    };
    if let Err(e) = result {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}
