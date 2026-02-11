//! Core CAD entities
//!
//! Defines basic geometric entities like points, lines, circles

use glam::DVec2;
use std::any::Any;

pub mod point;
pub mod line;
pub mod circle;

pub use point::Point;
pub use line::Line;
pub use circle::Circle;

/// All CAD entities must implement this trait
pub trait Entity: std::fmt::Debug + Send + 'static {
    /// Get the entity ID
    fn id(&self) -> &str;

    /// Get the entity's layer
    fn layer(&self) -> &str;

    /// Set the entity's layer
    fn set_layer(&mut self, layer: &str);

    /// Translate the entity
    fn translate(&mut self, dx: f64, dy: f64);

    /// Rotate the entity around a center point (angle in degrees)
    fn rotate(&mut self, angle: f64, center: &DVec2);

    /// Scale the entity
    fn scale(&mut self, factor: f64, center: &DVec2);

    /// Check if two entities are equal (considering precision)
    fn is_equal(&self, other: &dyn Entity) -> bool;

    /// Convert to Any type (for type casting)
    fn as_any(&self) -> &dyn Any;

    /// Convert to mutable Any type
    fn as_any_mut(&mut self) -> &mut dyn Any;

    /// Clone the entity (custom implementation to avoid Clone trait requirement)
    fn clone_box(&self) -> Box<dyn Entity>;
}

/// Implement Clone manually for Box<dyn Entity>
impl Clone for Box<dyn Entity> {
    fn clone(&self) -> Self {
        self.clone_box()
    }
}