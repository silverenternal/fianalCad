use glam::DVec2;
use uuid::Uuid;
use std::any::Any;
use crate::core::entities::Entity;
use crate::core::geometry::transform;
use crate::utils::float_eq;

/// CAD point entity
#[derive(Debug, Clone, PartialEq)]
pub struct Point {
    id: String,
    position: DVec2,
    layer: String,
}

impl Point {
    /// Create a new point
    pub fn new(x: f64, y: f64, layer: &str) -> Self {
        Point {
            id: Uuid::new_v4().to_string(),
            position: DVec2::new(x, y),
            layer: layer.to_string(),
        }
    }

    /// Get the point's coordinates
    pub fn position(&self) -> &DVec2 {
        &self.position
    }

    /// Set the point's coordinates
    pub fn set_position(&mut self, x: f64, y: f64) {
        self.position = DVec2::new(x, y);
    }

    /// Get the point's ID
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Get the point's layer
    pub fn layer(&self) -> &str {
        &self.layer
    }

    /// Set the point's layer
    pub fn set_layer(&mut self, layer: &str) {
        self.layer = layer.to_string();
    }
}

impl Entity for Point {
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
        self.position.x += dx;
        self.position.y += dy;
    }

    fn rotate(&mut self, angle: f64, center: &DVec2) {
        transform::rotate_point(&mut self.position, angle, center);
    }

    fn scale(&mut self, factor: f64, center: &DVec2) {
        transform::scale_point(&mut self.position, factor, center);
    }

    fn is_equal(&self, other: &dyn Entity) -> bool {
        if let Some(other_point) = other.as_any().downcast_ref::<Point>() {
            float_eq(self.position.x, other_point.position.x)
            && float_eq(self.position.y, other_point.position.y)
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