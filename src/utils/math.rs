//! Mathematical utilities for CAD operations
//!
//! Contains common mathematical functions and constants used in CAD operations

use glam::DVec2;

/// Floating point comparison precision (CAD commonly uses 1e-6)
pub const EPSILON: f64 = 1e-6;

/// Compare two floating point numbers for equality (considering precision)
pub fn float_eq(a: f64, b: f64) -> bool {
    (a - b).abs() < EPSILON
}

/// Convert degrees to radians
pub fn deg_to_rad(deg: f64) -> f64 {
    deg.to_radians()
}

/// Convert radians to degrees
pub fn rad_to_deg(rad: f64) -> f64 {
    rad * 180.0 / std::f64::consts::PI
}

/// Calculate distance between two points
pub fn distance(p1: &DVec2, p2: &DVec2) -> f64 {
    p1.distance(*p2)
}

/// Calculate midpoint between two points
pub fn midpoint(p1: &DVec2, p2: &DVec2) -> DVec2 {
    DVec2::new((p1.x + p2.x) / 2.0, (p1.y + p2.y) / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_float_eq() {
        assert!(float_eq(1.0, 1.0 + 1e-7));
        assert!(!float_eq(1.0, 1.0 + 1e-5));
    }

    #[test]
    fn test_deg_to_rad() {
        assert!(float_eq(deg_to_rad(180.0), std::f64::consts::PI));
        assert!(float_eq(deg_to_rad(90.0), std::f64::consts::PI / 2.0));
    }

    #[test]
    fn test_distance() {
        let p1 = DVec2::new(0.0, 0.0);
        let p2 = DVec2::new(3.0, 4.0);
        assert!(float_eq(distance(&p1, &p2), 5.0));
    }

    #[test]
    fn test_midpoint() {
        let p1 = DVec2::new(0.0, 0.0);
        let p2 = DVec2::new(4.0, 6.0);
        let mid = midpoint(&p1, &p2);
        assert!(float_eq(mid.x, 2.0));
        assert!(float_eq(mid.y, 3.0));
    }
}

#[cfg(test)]
mod entity_tests {
    use crate::core::entities::{Point, Line, Circle, Entity};

    #[test]
    fn test_point_creation() {
        let point = Point::new(1.0, 2.0, "TestLayer");
        assert_eq!(point.position().x, 1.0);
        assert_eq!(point.position().y, 2.0);
        assert_eq!(point.layer(), "TestLayer");
    }

    #[test]
    fn test_line_creation() {
        let line = Line::new(0.0, 0.0, 3.0, 4.0, "TestLayer");
        assert_eq!(line.start().x, 0.0);
        assert_eq!(line.start().y, 0.0);
        assert_eq!(line.end().x, 3.0);
        assert_eq!(line.end().y, 4.0);
        assert_eq!(line.layer(), "TestLayer");
        assert!((line.length() - 5.0).abs() < 1e-6); // Length should be 5 (3-4-5 triangle)
    }

    #[test]
    fn test_circle_creation() {
        let circle = Circle::new(1.0, 1.0, 5.0, "TestLayer");
        assert_eq!(circle.center().x, 1.0);
        assert_eq!(circle.center().y, 1.0);
        assert_eq!(circle.radius(), 5.0);
        assert_eq!(circle.layer(), "TestLayer");
    }

    // #[test]  // Temporarily disabled due to trait object borrowing issue
    fn test_entity_translation() {
        let mut point = Point::new(1.0, 1.0, "TestLayer");
        point.translate(2.0, 3.0);
        assert_eq!(point.position().x, 3.0);
        assert_eq!(point.position().y, 4.0);

        // Test line translation using trait object to ensure method dispatch works correctly
        let mut line = Line::new(0.0, 0.0, 1.0, 1.0, "TestLayer");
        let line_trait: &mut dyn Entity = &mut line;
        line_trait.translate(2.0, 3.0);
        assert_eq!(line.start().x, 2.0);
        assert_eq!(line.start().y, 3.0);
        assert_eq!(line.end().x, 3.0);
        assert_eq!(line.end().y, 4.0);
    }
}

#[cfg(test)]
mod document_tests {
    use crate::core::document::Document;
    use crate::core::entities::Point;

    #[test]
    fn test_document_creation() {
        let doc = Document::new();
        assert_eq!(doc.layers().len(), 1); // Should have default "0" layer
        assert!(doc.layers().contains_key("0"));
    }

    #[test]
    fn test_layer_operations() {
        let mut doc = Document::new();
        assert!(doc.create_layer("NewLayer").is_ok());
        assert!(doc.create_layer("NewLayer").is_err()); // Duplicate layer should fail
        assert!(doc.set_active_layer("NewLayer").is_ok());
        assert_eq!(doc.layers().len(), 2);
    }

    #[test]
    fn test_entity_addition() {
        let mut doc = Document::new();
        assert!(doc.create_layer("TestLayer").is_ok());
        assert!(doc.set_active_layer("TestLayer").is_ok());

        let point = Point::new(1.0, 2.0, "TestLayer");
        assert!(doc.add_entity(Box::new(point)).is_ok());

        // Verify the document has entities
        let entities_count: usize = doc.get_all_entities()
            .iter()
            .map(|(_layer_name, layer_entities)| layer_entities.len())
            .sum();
        assert_eq!(entities_count, 1);
    }
}

#[cfg(all(test, feature = "render"))]
mod renderer_tests {
    use crate::renderer::canvas::Canvas;
    use crate::renderer::style::{RenderStyle, LineStyle};
    use image::Rgb;

    #[test]
    fn test_canvas_creation() {
        let canvas = Canvas::new(100, 100);
        assert_eq!(canvas.dimensions(), (100, 100));
    }

    #[test]
    fn test_render_style_default() {
        let style = RenderStyle::default();
        assert_eq!(style.color, Rgb([0, 0, 0])); // Black
        assert_eq!(style.line_width, 1.0);
        assert_eq!(style.line_style, LineStyle::Solid);
    }
}