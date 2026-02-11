use glam::DVec2;

/// Apply translation transformation to a point
pub fn translate_point(point: &mut DVec2, dx: f64, dy: f64) {
    point.x += dx;
    point.y += dy;
}

/// Apply rotation transformation to a point around a center
pub fn rotate_point(point: &mut DVec2, angle_degrees: f64, center: &DVec2) {
    let rad = crate::utils::deg_to_rad(angle_degrees);
    let dx = point.x - center.x;
    let dy = point.y - center.y;
    
    point.x = dx * rad.cos() - dy * rad.sin() + center.x;
    point.y = dx * rad.sin() + dy * rad.cos() + center.y;
}

/// Apply scaling transformation to a point from a center
pub fn scale_point(point: &mut DVec2, factor: f64, center: &DVec2) {
    point.x = center.x + (point.x - center.x) * factor;
    point.y = center.y + (point.y - center.y) * factor;
}

/// Transform a point using a transformation matrix
/// Matrix is represented as [a, b, c, d, tx, ty] for transformation:
/// x' = ax + by + tx
/// y' = cx + dy + ty
pub fn transform_point(point: &mut DVec2, matrix: &[f64; 6]) {
    let x = point.x;
    let y = point.y;
    
    point.x = matrix[0] * x + matrix[1] * y + matrix[4];
    point.y = matrix[2] * x + matrix[3] * y + matrix[5];
}