use clap::{Parser, Subcommand};

/// cia — compiler toolchain for the CIA language.
#[derive(Parser, Debug)]
#[command(name = "cia", version = "0.1.0", about = "CIA language toolchain")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Verify a dossier (lex → parse → SSA → type → #cap)
    Check {
        /// Path to .cia file
        path: String,
        /// Accept a missing annotation on assignments (measurement mode).
        #[arg(long)]
        infer: bool,
    },
    /// Run T-block tests
    Test {
        /// Path to .cia file
        path: String,
        /// Mutation testing on bytecode IR
        #[arg(long)]
        mutate: bool,
    },
    /// Fuzz with random valid dossiers for N seconds
    Fuzz {
        /// Path to .cia file (optional; generates random if absent)
        path: Option<String>,
        /// Duration in seconds
        seconds: u64,
    },
    /// Apply a patch file
    Patch {
        /// Path to .cia file
        path: String,
        /// Path to .cia.patch file
        patch: String,
    },
    /// Reformat source; --compact renumbers registers
    Fmt {
        /// Path to .cia file
        path: String,
        /// Renumber registers sequentially (cold-cache event)
        #[arg(long)]
        compact: bool,
    },
    /// Auto-fix common errors
    Fix {
        /// Path to .cia file
        path: String,
    },
    /// Run acceptance oracles
    Oracle {
        #[command(subcommand)]
        command: OracleCommand,
    },
}

#[derive(Subcommand, Debug)]
pub enum OracleCommand {
    /// Run oracles against a dossier
    Run {
        /// Path to oracles.cia file
        path: String,
    },
}
