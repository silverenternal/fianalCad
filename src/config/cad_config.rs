//! CAD-specific configuration
//! 
//! Manages CAD-specific settings like drawing units, layer defaults, etc.

use serde::{Deserialize, Serialize};

/// CAD-specific configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CadConfig {
    /// Drawing units (mm, cm, m, inches, feet)
    pub drawing_units: DrawingUnits,
    /// Default layer name
    pub default_layer: String,
    /// Default line weight
    pub default_line_weight: f64,
    /// Snap settings
    pub snap_settings: SnapSettings,
    /// Grid settings
    pub grid_settings: GridSettings,
}

impl Default for CadConfig {
    fn default() -> Self {
        Self {
            drawing_units: DrawingUnits::Millimeters,
            default_layer: "0".to_string(),
            default_line_weight: 0.25,
            snap_settings: SnapSettings::default(),
            grid_settings: GridSettings::default(),
        }
    }
}

/// Available drawing units
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum DrawingUnits {
    Millimeters,
    Centimeters,
    Meters,
    Inches,
    Feet,
}

impl std::fmt::Display for DrawingUnits {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DrawingUnits::Millimeters => write!(f, "mm"),
            DrawingUnits::Centimeters => write!(f, "cm"),
            DrawingUnits::Meters => write!(f, "m"),
            DrawingUnits::Inches => write!(f, "in"),
            DrawingUnits::Feet => write!(f, "ft"),
        }
    }
}

/// Snap settings configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapSettings {
    /// Enable grid snap
    pub enabled: bool,
    /// Snap spacing
    pub spacing: f64,
}

impl Default for SnapSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            spacing: 1.0,
        }
    }
}

/// Grid settings configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GridSettings {
    /// Show grid
    pub visible: bool,
    /// Grid spacing
    pub spacing: f64,
    /// Grid color (RGB values)
    pub color: (u8, u8, u8),
}

impl Default for GridSettings {
    fn default() -> Self {
        Self {
            visible: true,
            spacing: 10.0,
            color: (200, 200, 200),
        }
    }
}