//! Render styling for CAD entities
//!
//! Defines how entities should be rendered (color, line width, etc.)

use image::Rgb;

#[derive(Debug, Clone)]
pub struct RenderStyle {
    pub color: Rgb<u8>,           // RGB color
    pub line_width: f32,          // Line width in pixels
    pub fill_color: Option<Rgb<u8>>, // Optional fill color for filled shapes
    pub line_style: LineStyle,    // Solid, dashed, dotted, etc.
}

impl Default for RenderStyle {
    fn default() -> Self {
        Self {
            color: Rgb([0, 0, 0]),         // Black
            line_width: 1.0,          // 1 pixel wide
            fill_color: None,         // No fill
            line_style: LineStyle::Solid,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum LineStyle {
    Solid,
    Dashed,
    Dotted,
    DashDot,
}