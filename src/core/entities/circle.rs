use glam::DVec2;
use uuid::Uuid;
use std::any::Any;
use crate::core::entities::Entity;
use crate::core::geometry::transform;
use crate::utils::{float_eq, CadResult};

/// CAD circle entity
#[derive(Debug, Clone, PartialEq)]
pub struct Circle {
    id: String,
    center: DVec2,
    radius: f64,
    layer: String,
    line_width: f64, // Line width
}

impl Circle {
    /// Create a new circle
    pub fn new(x: f64, y: f64, radius: f64, layer: &str) -> Self {
        Circle {
            id: Uuid::new_v4().to_string(),
            center: DVec2::new(x, y),
            radius,
            layer: layer.to_string(),
            line_width: 0.1, // Default line width
        }
    }

    /// Get center point
    pub fn center(&self) -> &DVec2 {
        &self.center
    }

    /// Get radius
    pub fn radius(&self) -> f64 {
        self.radius
    }

    /// Set line width
    pub fn set_line_width(&mut self, width: f64) -> CadResult<()> {
        if width < 0.0 {
            return Err(crate::utils::CadError::GeometryError("Line width cannot be negative".to_string()));
        }
        self.line_width = width;
        Ok(())
    }

    /// Calculate the area of the circle
    pub fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }

    /// Calculate the circumference of the circle
    pub fn circumference(&self) -> f64 {
        2.0 * std::f64::consts::PI * self.radius
    }

    /// Get the circle's ID
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Get the circle's layer
    pub fn layer(&self) -> &str {
        &self.layer
    }

    /// Set the circle's layer
    pub fn set_layer(&mut self, layer: &str) {
        self.layer = layer.to_string();
    }

    /// Get line width
    pub fn line_width(&self) -> f64 {
        self.line_width
    }
}

impl Entity for Circle {
    fn id(&self) -> &str {
        &self.id
    }

    fn layer(&self) -> &str {
        &self.layer
    }

    fn set_layer(&mut self, layer: &str) {
        self.layer = layer.to_string();
    }

    fn translate(&mut self, dx: f64, dy: f64) {
        transform::translate_point(&mut self.center, dx, dy);
    }

    fn rotate(&mut self, angle: f64, center: &DVec2) {
        transform::rotate_point(&mut self.center, angle, center);
    }

    fn scale(&mut self, factor: f64, center: &DVec2) {
        // Scale the radius and adjust the position
        self.radius *= factor;
        transform::scale_point(&mut self.center, factor, center);
    }

    fn is_equal(&self, other: &dyn Entity) -> bool {
        if let Some(other_circle) = other.as_any().downcast_ref::<Circle>() {
            float_eq(self.center.x, other_circle.center.x)
            && float_eq(self.center.y, other_circle.center.y)
            && float_eq(self.radius, other_circle.radius)
        } else {
            false
        }
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn clone_box(&self) -> Box<dyn Entity> {
        Box::new(self.clone())
    }
}