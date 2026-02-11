// CLI argument parser for the CAD application

use clap::Parser;
use crate::cli::commands::{Commands, handle_command};
use crate::utils::CadResult;

#[derive(Parser)]
#[command(name = "finalCAD")]
#[command(about = "A CAD file conversion tool", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

pub fn run_cli() -> CadResult<()> {
    let cli = Cli::parse();

    match &cli.command {
        Some(command) => handle_command(command.clone()),
        None => {
            println!("No command provided. Use --help for usage information.");
            Ok(())
        }
    }
}