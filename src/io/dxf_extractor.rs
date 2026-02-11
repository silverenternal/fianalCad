//! DXF parser to extract geometric data for algorithms
//!
//! Provides functionality to parse DXF files and extract points for computational geometry algorithms
//! NOTE: This module now relies exclusively on the Python-based geometry extractor for reliability

use glam::DVec2;

/// Compute the convex hull of points extracted from a DXF file
/// This function now uses the latest Python-based convex hull entity extractor (V4) exclusively
/// It combines layer information, spatial positioning, and noise filtering to identify exterior entities
/// for more accurate convex hull calculation
pub fn compute_convex_hull_from_dxf(file_path: &str) -> std::io::Result<Vec<DVec2>> {
    // Use the latest Python-based convex hull entity extractor exclusively for more reliable and targeted point extraction
    use crate::algorithms::convex_hull;

    match convex_hull::convex_hull_from_dxf_convex_hull_entities_v4(file_path) {
        Ok(hull) => Ok(hull),
        Err(e) => {
            eprintln!("Error: Python convex hull entity extractor (v4) failed: {}", e);
            Err(std::io::Error::new(std::io::ErrorKind::Other, e))
        }
    }
}