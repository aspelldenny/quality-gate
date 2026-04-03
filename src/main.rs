mod cli;
mod mcp;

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
        Commands::Filter { rules } => {
            if let Err(e) = cli::run_filter(rules.as_deref()) {
                eprintln!("Error: {e}");
                std::process::exit(1);
            }
        }
        Commands::Check { input, rules } => match cli::run_check(&input, rules.as_deref()) {
            Ok(clean) => {
                if !clean {
                    std::process::exit(1);
                }
            }
            Err(e) => {
                eprintln!("Error: {e}");
                std::process::exit(1);
            }
        },
        Commands::Serve => {
            if let Err(e) = mcp::server::run_mcp_server() {
                eprintln!("MCP server error: {e}");
                std::process::exit(1);
            }
        }
    }
}
