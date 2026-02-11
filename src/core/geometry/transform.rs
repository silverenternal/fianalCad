//! Geometric transformation utilities
//!
//! Provides common geometric transformation functions for CAD entities

use glam::DVec2;

/// Apply translation transformation to a point
pub fn translate_point(point: &mut DVec2, dx: f64, dy: f64) {
    point.x += dx;
    point.y += dy;
}

/// Apply rotation transformation to a point around a center
pub fn rotate_point(point: &mut DVec2, angle: f64, center: &DVec2) {
    // Rotation formula: x' = (x - cx)*cosθ - (y - cy)*sinθ + cx
    // y' = (x - cx)*sinθ + (y - cy)*cosθ + cy
    let rad = angle.to_radians();
    let dx = point.x - center.x;
    let dy = point.y - center.y;

    point.x = dx * rad.cos() - dy * rad.sin() + center.x;
    point.y = dx * rad.sin() + dy * rad.cos() + center.y;
}

/// Apply scaling transformation to a point around a center
pub fn scale_point(point: &mut DVec2, factor: f64, center: &DVec2) {
    point.x = center.x + (point.x - center.x) * factor;
    point.y = center.y + (point.y - center.y) * factor;
}

/// Apply translation transformation to multiple points
pub fn translate_points(points: &mut [DVec2], dx: f64, dy: f64) {
    for point in points {
        translate_point(point, dx, dy);
    }
}

/// Apply rotation transformation to multiple points around a center
pub fn rotate_points(points: &mut [DVec2], angle: f64, center: &DVec2) {
    for point in points {
        rotate_point(point, angle, center);
    }
}

/// Apply scaling transformation to multiple points around a center
pub fn scale_points(points: &mut [DVec2], factor: f64, center: &DVec2) {
    for point in points {
        scale_point(point, factor, center);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_translate_point() {
        let mut point = DVec2::new(1.0, 1.0);
        translate_point(&mut point, 2.0, 3.0);
        assert!((point.x - 3.0).abs() < 1e-10);
        assert!((point.y - 4.0).abs() < 1e-10);
    }

    #[test]
    fn test_rotate_point() {
        let mut point = DVec2::new(1.0, 0.0);
        let center = DVec2::new(0.0, 0.0);
        // Rotate 90 degrees counterclockwise
        rotate_point(&mut point, 90.0, &center);
        // Should be approximately (0, 1)
        assert!((point.x - 0.0).abs() < 1e-10 || (point.x - 0.0).abs() < 1e-10);
        assert!((point.y - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_scale_point() {
        let mut point = DVec2::new(2.0, 3.0);
        let center = DVec2::new(0.0, 0.0);
        scale_point(&mut point, 2.0, &center);
        assert!((point.x - 4.0).abs() < 1e-10);
        assert!((point.y - 6.0).abs() < 1e-10);
    }
}