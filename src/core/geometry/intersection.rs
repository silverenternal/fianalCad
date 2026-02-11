use glam::DVec2;
use crate::utils::{CadResult};

/// Calculate intersection point of two lines
pub fn line_line_intersection(
    line1_start: &DVec2,
    line1_end: &DVec2,
    line2_start: &DVec2,
    line2_end: &DVec2,
) -> CadResult<Option<DVec2>> {
    // Line equation: a1x + b1y = c1
    let a1 = line1_end.y - line1_start.y;
    let b1 = line1_start.x - line1_end.x;
    let c1 = a1 * line1_start.x + b1 * line1_start.y;

    // Line equation: a2x + b2y = c2
    let a2 = line2_end.y - line2_start.y;
    let b2 = line2_start.x - line2_end.x;
    let c2 = a2 * line2_start.x + b2 * line2_start.y;

    // Determinant
    let det = a1 * b2 - a2 * b1;

    // Determinant is 0, lines are parallel or coincident
    if (det).abs() < crate::utils::EPSILON {
        return Ok(None);
    }

    // Calculate intersection point
    let x = (b2 * c1 - b1 * c2) / det;
    let y = (a1 * c2 - a2 * c1) / det;

    // Check if intersection point is on both line segments
    let on_line1 = is_point_on_segment(&DVec2::new(x, y), line1_start, line1_end);
    let on_line2 = is_point_on_segment(&DVec2::new(x, y), line2_start, line2_end);

    if on_line1 && on_line2 {
        Ok(Some(DVec2::new(x, y)))
    } else {
        Ok(None)
    }
}

/// Check if a point is on a line segment
fn is_point_on_segment(point: &DVec2, seg_start: &DVec2, seg_end: &DVec2) -> bool {
    // Check if point is within the bounding box of the segment
    let min_x = seg_start.x.min(seg_end.x);
    let max_x = seg_start.x.max(seg_end.x);
    let min_y = seg_start.y.min(seg_end.y);
    let max_y = seg_start.y.max(seg_end.y);

    if point.x < min_x - crate::utils::EPSILON
        || point.x > max_x + crate::utils::EPSILON
        || point.y < min_y - crate::utils::EPSILON
        || point.y > max_y + crate::utils::EPSILON {
        return false;
    }

    // Check if point is on the line (cross product is 0)
    let cross = (seg_end.x - seg_start.x) * (point.y - seg_start.y)
        - (seg_end.y - seg_start.y) * (point.x - seg_start.x);

    (cross).abs() < crate::utils::EPSILON
}