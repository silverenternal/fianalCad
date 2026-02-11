//! Distance calculations between geometric entities

use crate::core::entities::{Point, Line, Circle};

/// Calculate distance between two points
pub fn point_to_point(p1: &Point, p2: &Point) -> f64 {
    ((p1.x - p2.x).powi(2) + (p1.y - p2.y).powi(2)).sqrt()
}

/// Calculate distance from a point to a line
pub fn point_to_line(point: &Point, line: &Line) -> f64 {
    let a = line.end.y - line.start.y;
    let b = line.start.x - line.end.x;
    let c = line.end.x * line.start.y - line.start.x * line.end.y;
    
    (a * point.x + b * point.y + c).abs() / (a.powi(2) + b.powi(2)).sqrt()
}

/// Calculate distance from a point to a circle
pub fn point_to_circle(point: &Point, circle: &Circle) -> f64 {
    let distance_to_center = point_to_point(point, &circle.center);
    (distance_to_center - circle.radius).abs()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_point_to_point_distance() {
        let p1 = Point::new(0.0, 0.0);
        let p2 = Point::new(3.0, 4.0);
        assert_eq!(point_to_point(&p1, &p2), 5.0);
    }

    #[test]
    fn test_point_to_line_distance() {
        let point = Point::new(0.0, 0.0);
        let line = Line::new(Point::new(-1.0, 1.0), Point::new(1.0, 1.0));
        assert!((point_to_line(&point, &line) - 1.0).abs() < 1e-10);
    }
}