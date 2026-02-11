// CLI commands for the CAD application

use clap::Subcommand;
use crate::dxf_analysis::analyze_dxf_with_subprocess;
use crate::utils::CadResult;

#[derive(Subcommand, Debug, Clone)]
pub enum Commands {
    /// Analyze DXF file using Python parser and display information
    Analyze {
        /// Input DXF file path
        #[arg(short, long)]
        input: String,
    },
}

pub fn handle_command(command: Commands) -> CadResult<()> {
    match command {
        Commands::Analyze { input } => {
            println!("Analyzing DXF file using Python parser: {}", input);
            match analyze_dxf_with_subprocess(&input) {
                Ok(analysis_data) => {
                    println!("Successfully analyzed DXF file:");
                    println!("  - Version: {}", analysis_data.metadata.dxf_version);
                    println!("  - Units: {}", analysis_data.metadata.units);
                    println!("  - Total entities: {}", analysis_data.statistics.total_entities);
                    println!("  - Lines: {}", analysis_data.statistics.total_lines);
                    println!("  - Circles: {}", analysis_data.statistics.total_circles);
                    println!("  - Texts: {}", analysis_data.statistics.total_texts);
                    Ok(())
                }
                Err(e) => {
                    eprintln!("Failed to analyze DXF file: {}", e);
                    Err(crate::utils::CadError::ParseError(e))
                }
            }
        }
    }
}