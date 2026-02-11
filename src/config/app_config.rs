//! Application configuration
//! 
//! Manages global application settings

use serde::{Deserialize, Serialize};

/// Main application configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// Application name
    pub name: String,
    /// Current version
    pub version: String,
    /// Default units (metric/imperial)
    pub default_units: Units,
    /// Precision for floating point comparisons
    pub precision: f64,
    /// Path to user configuration file
    pub config_path: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            name: "finalCAD".to_string(),
            version: "0.1.0".to_string(),
            default_units: Units::Metric,
            precision: 1e-6,
            config_path: "./config.yaml".to_string(),
        }
    }
}

/// Unit systems supported by the application
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum Units {
    Metric,
    Imperial,
}

impl std::fmt::Display for Units {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Units::Metric => write!(f, "metric"),
            Units::Imperial => write!(f, "imperial"),
        }
    }
}