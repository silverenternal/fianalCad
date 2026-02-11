//! Boundary Generation Algorithm
//!
//! Implements algorithms for generating accurate building boundaries from CAD drawings
//! including handling of doors, windows, and other architectural elements

use glam::DVec2;
use crate::dxf_analysis::DxfAnalysisData;
use crate::visualization::door_detector::{DoorDetector, DoorInfo};
use crate::algorithms::convex_hull::convex_hull_with_outlier_removal;
use crate::algorithms::topology_builder::TopologyGraph;

/// Building boundary information
#[derive(Debug, Clone)]
pub struct BuildingBoundary {
    /// Outer boundary points (counter-clockwise order)
    pub outer_boundary: Vec<DVec2>,
    /// Inner boundaries (holes like courtyards) - clockwise order
    pub inner_boundaries: Vec<Vec<DVec2>>,
    /// Doors detected in the building
    pub doors: Vec<DoorInfo>,
    /// Walls forming the boundary
    pub walls: Vec<WallSegment>,
    /// Columns in the building
    pub columns: Vec<Column>,
    /// Boundary segments with material information
    pub boundary_segments: Vec<BoundarySegment>,
}

/// Wall segment information
#[derive(Debug, Clone)]
pub struct WallSegment {
    pub start: DVec2,
    pub end: DVec2,
    pub layer: String,
    pub thickness: Option<f64>,
    pub material: Option<String>,
}

/// Column information
#[derive(Debug, Clone)]
pub struct Column {
    pub center: DVec2,
    pub radius: f64,
    pub layer: String,
    pub material: Option<String>,
}

/// Boundary segment with material information
#[derive(Debug, Clone)]
pub struct BoundarySegment {
    pub start: DVec2,
    pub end: DVec2,
    pub material: String,
    pub thickness: f64,
}

/// Advanced boundary generator
pub struct BoundaryGenerator {
    /// Door detector for identifying door locations
    door_detector: DoorDetector,
    /// Minimum area threshold for considering a closed loop as a room
    min_room_area: f64,
    /// Maximum gap allowed between segments to consider them connected
    connection_tolerance: f64,
    /// Threshold for considering a circular element as a column
    column_radius_threshold: f64,
}

impl BoundaryGenerator {
    /// Create a new boundary generator
    pub fn new() -> Self {
        Self {
            door_detector: DoorDetector::new(),
            min_room_area: 10000.0, // 100x100 units minimum room size
            connection_tolerance: 5.0, // 5 units tolerance for connections
            column_radius_threshold: 100.0, // 100 units threshold for columns
        }
    }

    /// Generate building boundary from DXF analysis data
    pub fn generate_boundary(&self, dxf_data: &DxfAnalysisData) -> BuildingBoundary {
        // Step 1: Detect doors
        let doors = self.detect_doors(dxf_data);

        // Step 2: Extract walls and columns
        let walls = self.extract_walls(dxf_data);
        let columns = self.extract_columns(dxf_data);

        // Step 3: Build topology graph
        let mut topology = TopologyGraph::new();
        for wall in &walls {
            topology.add_edge(wall.start, wall.end, wall.layer.clone());
        }

        // Step 4: Find closed loops (potential rooms) - commented out as TopologyGraph doesn't have this method
        // let closed_loops = topology.detect_closed_loops();

        // Step 5: Determine outer boundary from convex hull
        let mut all_points = Vec::new();
        for wall in &walls {
            all_points.push(wall.start);
            all_points.push(wall.end);
        }
        
        // Add points from circles (columns)
        for column in &columns {
            all_points.push(column.center);
        }
        
        // Add points from doors
        for door in &doors {
            all_points.push(DVec2::new(door.x, door.y));
        }

        let outer_boundary = convex_hull_with_outlier_removal(&all_points);

        // Step 6: Create boundary segments with material info
        let boundary_segments = self.create_boundary_segments(&outer_boundary, &walls);

        // Step 7: Detect inner boundaries (holes like courtyards, atriums)
        let inner_boundaries = self.detect_inner_boundaries(&walls, &outer_boundary);

        BuildingBoundary {
            outer_boundary,
            inner_boundaries,
            doors,
            walls,
            columns,
            boundary_segments,
        }
    }

    /// Detect doors in the DXF data
    fn detect_doors(&self, dxf_data: &DxfAnalysisData) -> Vec<DoorInfo> {
        let mut doors = Vec::new();

        // Process lines that might be doors
        for line in &dxf_data.lines {
            let length = ((line.end[0] - line.start[0]).powi(2) + (line.end[1] - line.start[1]).powi(2)).sqrt();
            
            // Check if this line represents a door opening
            if self.door_detector.is_door_with_confidence(length, 200.0, &line.layer, "LINE") {
                let center_x = (line.start[0] + line.end[0]) / 2.0;
                let center_y = (line.start[1] + line.end[1]) / 2.0;
                
                let confidence = self.door_detector.calculate_confidence_score(
                    length,
                    200.0, // Estimated height
                    &line.layer,
                    "LINE"
                );
                
                doors.push(DoorInfo::new(
                    center_x,
                    center_y,
                    length,
                    200.0,
                    line.layer.clone(),
                    "LINE".to_string(),
                    format!("Door detected by layer and size, confidence: {:.2}", confidence)
                ));
            }
        }

        // Process polylines that might be door frames
        for polyline in &dxf_data.polylines {
            if polyline.points.len() >= 4 {
                // Calculate bounding box to estimate width and height
                let mut min_x = f64::MAX;
                let mut max_x = f64::MIN;
                let mut min_y = f64::MAX;
                let mut max_y = f64::MIN;

                for point in &polyline.points {
                    min_x = min_x.min(point[0]);
                    max_x = max_x.max(point[0]);
                    min_y = min_y.min(point[1]);
                    max_y = max_y.max(point[1]);
                }

                let width = max_x - min_x;
                let height = max_y - min_y;

                if self.door_detector.is_door_with_confidence(width, height, &polyline.layer, "LWPOLYLINE") {
                    let center_x = (min_x + max_x) / 2.0;
                    let center_y = (min_y + max_y) / 2.0;
                    
                    let confidence = self.door_detector.calculate_confidence_score(
                        width,
                        height,
                        &polyline.layer,
                        "LWPOLYLINE"
                    );
                    
                    doors.push(DoorInfo::new(
                        center_x,
                        center_y,
                        width,
                        height,
                        polyline.layer.clone(),
                        "LWPOLYLINE".to_string(),
                        format!("Door frame detected by layer and size, confidence: {:.2}", confidence)
                    ));
                }
            }
        }

        doors
    }

    /// Extract walls from DXF data
    fn extract_walls(&self, dxf_data: &DxfAnalysisData) -> Vec<WallSegment> {
        let mut walls = Vec::new();

        // Process lines as potential walls
        for line in &dxf_data.lines {
            // Check if the line is on a wall layer
            if self.is_wall_layer(&line.layer) {
                walls.push(WallSegment {
                    start: DVec2::new(line.start[0], line.start[1]),
                    end: DVec2::new(line.end[0], line.end[1]),
                    layer: line.layer.clone(),
                    thickness: None, // Thickness not available from line alone
                    material: self.infer_material_from_layer(&line.layer),
                });
            }
        }

        // Process polylines as potential walls
        for polyline in &dxf_data.polylines {
            if self.is_wall_layer(&polyline.layer) {
                // Convert polyline to individual segments
                for i in 0..polyline.points.len().saturating_sub(1) {
                    walls.push(WallSegment {
                        start: DVec2::new(polyline.points[i][0], polyline.points[i][1]),
                        end: DVec2::new(polyline.points[i+1][0], polyline.points[i+1][1]),
                        layer: polyline.layer.clone(),
                        thickness: None,
                        material: self.infer_material_from_layer(&polyline.layer),
                    });
                }
            }
        }

        // Process arcs as potential curved walls
        for arc in &dxf_data.arcs {
            if self.is_wall_layer(&arc.layer) {
                // For arcs, we'll add start and end points as a wall segment
                let start_x = arc.center[0] + arc.radius * arc.start_angle.to_radians().cos();
                let start_y = arc.center[1] + arc.radius * arc.start_angle.to_radians().sin();
                let end_x = arc.center[0] + arc.radius * arc.end_angle.to_radians().cos();
                let end_y = arc.center[1] + arc.radius * arc.end_angle.to_radians().sin();

                walls.push(WallSegment {
                    start: DVec2::new(start_x, start_y),
                    end: DVec2::new(end_x, end_y),
                    layer: arc.layer.clone(),
                    thickness: None,
                    material: self.infer_material_from_layer(&arc.layer),
                });
            }
        }

        walls
    }

    /// Extract columns from DXF data
    fn extract_columns(&self, dxf_data: &DxfAnalysisData) -> Vec<Column> {
        let mut columns = Vec::new();

        // Process circles as potential columns
        for circle in &dxf_data.circles {
            if self.is_column_layer(&circle.layer) || self.is_likely_column_by_radius(circle.radius) {
                columns.push(Column {
                    center: DVec2::new(circle.center[0], circle.center[1]),
                    radius: circle.radius,
                    layer: circle.layer.clone(),
                    material: self.infer_material_from_layer(&circle.layer),
                });
            }
        }

        columns
    }

    /// Create boundary segments with material information
    fn create_boundary_segments(&self, boundary: &[DVec2], walls: &[WallSegment]) -> Vec<BoundarySegment> {
        let mut segments = Vec::new();
        
        // For each segment in the boundary, find the closest wall and assign its material
        for i in 0..boundary.len() {
            let start = boundary[i];
            let end = boundary[(i + 1) % boundary.len()];
            
            // Find the closest wall segment to this boundary segment
            let closest_wall = self.find_closest_wall_segment(start, end, walls);
            
            segments.push(BoundarySegment {
                start,
                end,
                material: closest_wall.material.clone().unwrap_or_else(|| "concrete".to_string()),
                thickness: closest_wall.thickness.unwrap_or(200.0), // Default 200 unit thickness
            });
        }
        
        segments
    }

    /// Find the closest wall segment to a given boundary segment
    fn find_closest_wall_segment<'a>(&self, start: DVec2, end: DVec2, walls: &'a [WallSegment]) -> &'a WallSegment {
        walls.iter()
            .min_by(|a, b| {
                let dist_a = self.distance_to_segment(start, end, a.start, a.end);
                let dist_b = self.distance_to_segment(start, end, b.start, b.end);
                dist_a.partial_cmp(&dist_b).unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap_or(&walls[0])
    }

    /// Calculate distance between two line segments
    fn distance_to_segment(&self, seg1_start: DVec2, seg1_end: DVec2, seg2_start: DVec2, seg2_end: DVec2) -> f64 {
        // Simplified distance calculation - find minimum distance between endpoints
        let distances = [
            (seg1_start - seg2_start).length(),
            (seg1_start - seg2_end).length(),
            (seg1_end - seg2_start).length(),
            (seg1_end - seg2_end).length(),
        ];
        
        distances.iter().fold(f64::MAX, |acc, &x| acc.min(x))
    }

    /// Check if a layer is considered a wall layer
    fn is_wall_layer(&self, layer_name: &str) -> bool {
        let lower_name = layer_name.to_lowercase();
        lower_name.contains("wall") ||
        lower_name.contains("struct") ||
        lower_name.contains("boundary") ||
        lower_name.contains("line") ||
        lower_name.contains("墙体") ||
        lower_name.contains("墙") ||
        lower_name.contains("exterior") ||
        lower_name.contains("interior") ||
        lower_name.contains("partition")
    }

    /// Check if a layer is considered a column layer
    fn is_column_layer(&self, layer_name: &str) -> bool {
        let lower_name = layer_name.to_lowercase();
        lower_name.contains("column") ||
        lower_name.contains("colum") ||
        lower_name.contains("柱") ||
        lower_name.contains("钢柱") ||
        lower_name.contains("混凝土柱")
    }

    /// Check if a circle is likely a column based on radius
    fn is_likely_column_by_radius(&self, radius: f64) -> bool {
        radius <= self.column_radius_threshold && radius > 1.0
    }

    /// Infer material from layer name
    fn infer_material_from_layer(&self, layer_name: &str) -> Option<String> {
        let lower_name = layer_name.to_lowercase();

        if lower_name.contains("steel") || lower_name.contains("钢") {
            Some("steel".to_string())
        } else if lower_name.contains("concrete") || lower_name.contains("砼") || lower_name.contains("混凝土") {
            Some("concrete".to_string())
        } else if lower_name.contains("wood") || lower_name.contains("木") {
            Some("wood".to_string())
        } else if lower_name.contains("glass") || lower_name.contains("玻璃") {
            Some("glass".to_string())
        } else {
            None
        }
    }

    /// Detect inner boundaries (holes like courtyards, atriums)
    fn detect_inner_boundaries(&self, walls: &[WallSegment], outer_boundary: &[DVec2]) -> Vec<Vec<DVec2>> {
        let mut inner_boundaries = Vec::new();

        // Create a list of wall segments that are inside the outer boundary
        let mut inner_walls = Vec::new();
        for wall in walls {
            // Check if the wall is inside the outer boundary
            if self.point_in_polygon(wall.start, outer_boundary) ||
               self.point_in_polygon(wall.end, outer_boundary) {
                inner_walls.push(wall);
            }
        }

        // Group connected wall segments to form closed loops (potential inner boundaries)
        let mut visited = vec![false; inner_walls.len()];

        for i in 0..inner_walls.len() {
            if !visited[i] {
                let mut current_loop = Vec::new();
                self.traverse_connected_walls(i, &inner_walls, &mut visited, &mut current_loop);

                // Check if the loop is closed (first and last points are close)
                if current_loop.len() >= 3 &&
                   (current_loop[0] - *current_loop.last().unwrap()).length() < self.connection_tolerance {
                    // Close the loop by connecting the last point to the first
                    inner_boundaries.push(current_loop);
                }
            }
        }

        inner_boundaries
    }

    /// Traverse connected walls to form a loop
    fn traverse_connected_walls(
        &self,
        start_idx: usize,
        walls: &[&WallSegment],
        visited: &mut [bool],
        loop_points: &mut Vec<DVec2>
    ) {
        visited[start_idx] = true;
        let start_wall = walls[start_idx];

        // Add the start point if it's not already added
        if loop_points.is_empty() {
            loop_points.push(start_wall.start);
        }

        // Add the end point
        loop_points.push(start_wall.end);

        // Find next connected wall
        for i in 0..walls.len() {
            if !visited[i] {
                let next_wall = walls[i];

                // Check if next wall connects to the end of current wall
                if (next_wall.start - *loop_points.last().unwrap()).length() < self.connection_tolerance {
                    self.traverse_connected_walls(i, walls, visited, loop_points);
                    return; // Stop looking for more connections once we find one
                }
            }
        }
    }

    /// Check if a point is inside a polygon using ray casting algorithm
    fn point_in_polygon(&self, point: DVec2, polygon: &[DVec2]) -> bool {
        let mut inside = false;
        let mut j = polygon.len() - 1;

        for i in 0..polygon.len() {
            let xi = polygon[i].x;
            let yi = polygon[i].y;
            let xj = polygon[j].x;
            let yj = polygon[j].y;

            let intersect = ((yi > point.y) != (yj > point.y)) &&
                (point.x < (xj - xi) * (point.y - yi) / (yj - yi) + xi);
            if intersect {
                inside = !inside;
            }
            j = i;
        }

        inside
    }
}

impl Default for BoundaryGenerator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dxf_analysis::{LineEntity, CircleEntity};

    #[test]
    fn test_boundary_generator_creation() {
        let generator = BoundaryGenerator::new();
        assert_eq!(generator.min_room_area, 10000.0);
        assert_eq!(generator.connection_tolerance, 5.0);
    }

    #[test]
    fn test_is_wall_layer() {
        let generator = BoundaryGenerator::new();
        
        assert!(generator.is_wall_layer("WALL"));
        assert!(generator.is_wall_layer("EXT-WALL"));
        assert!(generator.is_wall_layer("INTERIOR-WALL"));
        assert!(generator.is_wall_layer("墙体"));
        assert!(generator.is_wall_layer("墙"));
        assert!(!generator.is_wall_layer("DOOR"));
        assert!(!generator.is_wall_layer("WINDOW"));
    }

    #[test]
    fn test_is_column_layer() {
        let generator = BoundaryGenerator::new();

        assert!(generator.is_column_layer("COLUMN"));
        assert!(generator.is_column_layer("colum"));
        assert!(generator.is_column_layer("钢柱"));
        assert!(generator.is_column_layer("CONCRETE_COLUMN"));
        assert!(!generator.is_column_layer("WALL"));
    }

    #[test]
    fn test_generate_boundary_simple() {
        // Create mock DXF data with a simple rectangular room
        let mut dxf_data = DxfAnalysisData::default();

        // Add lines forming a rectangle
        dxf_data.lines.push(LineEntity {
            start: [0.0, 0.0],
            end: [1000.0, 0.0],
            layer: "WALL".to_string(),
        });

        dxf_data.lines.push(LineEntity {
            start: [1000.0, 0.0],
            end: [1000.0, 1000.0],
            layer: "WALL".to_string(),
        });

        dxf_data.lines.push(LineEntity {
            start: [1000.0, 1000.0],
            end: [0.0, 1000.0],
            layer: "WALL".to_string(),
        });

        dxf_data.lines.push(LineEntity {
            start: [0.0, 1000.0],
            end: [0.0, 0.0],
            layer: "WALL".to_string(),
        });

        let generator = BoundaryGenerator::new();
        let boundary = generator.generate_boundary(&dxf_data);

        // The convex hull should have at least 3 points (might have more due to collinear points being handled)
        assert!(boundary.outer_boundary.len() >= 3);
        assert!(boundary.walls.len() >= 4); // Should have at least 4 wall segments
    }
}