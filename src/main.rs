use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "quality-gate", about = "Filter AI output")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Filter stdin, write cleaned output to stdout
    Filter {
        /// Path to project rules TOML file
        #[arg(short, long)]
        rules: Option<PathBuf>,
    },
    /// Check input file for violations (exit 0=clean, 1=violations)
    Check {
        /// Input file to check
        #[arg(short, long)]
        input: PathBuf,
        /// Path to project rules TOML file
        #[arg(short, long)]
        rules: Option<PathBuf>,
    },
    /// Start MCP stdio server
    Serve,
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Filter { rules: _ } => {
            eprintln!("Filter mode — not yet implemented");
        }
        Commands::Check {
            input: _,
            rules: _,
        } => {
            eprintln!("Check mode — not yet implemented");
        }
        Commands::Serve => {
            eprintln!("Serve mode — not yet implemented");
        }
    }
}
