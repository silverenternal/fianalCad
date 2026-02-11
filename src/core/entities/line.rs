use glam::DVec2;
use uuid::Uuid;
use std::any::Any;
use crate::core::entities::Entity;
use crate::core::geometry::transform;
use crate::utils::{float_eq, CadResult};

/// CAD line entity
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    id: String,
    start: DVec2,
    end: DVec2,
    layer: String,
    line_width: f64, // Line width
}

impl Line {
    /// Create a new line
    pub fn new(x1: f64, y1: f64, x2: f64, y2: f64, layer: &str) -> Self {
        Line {
            id: Uuid::new_v4().to_string(),
            start: DVec2::new(x1, y1),
            end: DVec2::new(x2, y2),
            layer: layer.to_string(),
            line_width: 0.1, // Default line width
        }
    }

    /// Get start point
    pub fn start(&self) -> &DVec2 {
        &self.start
    }

    /// Get end point
    pub fn end(&self) -> &DVec2 {
        &self.end
    }

    /// Set line width
    pub fn set_line_width(&mut self, width: f64) -> CadResult<()> {
        if width < 0.0 {
            return Err(crate::utils::CadError::GeometryError("Line width cannot be negative".to_string()));
        }
        self.line_width = width;
        Ok(())
    }

    /// Calculate the length of the line
    pub fn length(&self) -> f64 {
        self.start.distance(self.end)
    }

    /// Get the line's ID
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Get the line's layer
    pub fn layer(&self) -> &str {
        &self.layer
    }

    /// Set the line's layer
    pub fn set_layer(&mut self, layer: &str) {
        self.layer = layer.to_string();
    }

    /// Get line width
    pub fn line_width(&self) -> f64 {
        self.line_width
    }
}

impl Entity for Line {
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
        transform::translate_points(&mut [self.start, self.end], dx, dy);
    }

    fn rotate(&mut self, angle: f64, center: &DVec2) {
        transform::rotate_points(&mut [self.start, self.end], angle, center);
    }

    fn scale(&mut self, factor: f64, center: &DVec2) {
        transform::scale_points(&mut [self.start, self.end], factor, center);
    }

    fn is_equal(&self, other: &dyn Entity) -> bool {
        if let Some(other_line) = other.as_any().downcast_ref::<Line>() {
            float_eq(self.start.x, other_line.start.x)
            && float_eq(self.start.y, other_line.start.y)
            && float_eq(self.end.x, other_line.end.x)
            && float_eq(self.end.y, other_line.end.y)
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