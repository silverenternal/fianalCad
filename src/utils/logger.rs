//! Logging utilities for the CAD application
//!
//! Provides standardized logging functionality

use env_logger::Builder;
use log::LevelFilter;
use std::io::Write;

/// Initialize the logging system
pub fn init_logger(level: LevelFilter) {
    Builder::new()
        .format(|buf, record| {
            writeln!(
                buf,
                "[{}] [{}] - {}",
                record.level(),
                record.module_path().unwrap_or("unknown"),
                record.args()
            )
        })
        .filter(None, level)
        .init();
}