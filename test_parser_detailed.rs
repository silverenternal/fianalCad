use std::fs::File;
use std::io::{BufRead, BufReader};
use glam::DVec2;

// Copy the updated DXF extractor code here to test it directly
mod dxf_test {
    use glam::DVec2;
    use std::fs::File;
    use std::io::{BufRead, BufReader};

    pub struct DxfPointExtractor {
        lines: Vec<String>,
        pos: usize,
    }

    impl DxfPointExtractor {
        pub fn new(file_path: &str) -> std::io::Result<Self> {
            let file = File::open(file_path)?;
            let reader = BufReader::new(file);
            let lines: Vec<String> = reader.lines().collect::<Result<Vec<_>, _>>()?;
            Ok(Self { lines, pos: 0 })
        }

        fn read_next_pair(&mut self) -> Option<(i32, String)> {
            if self.pos + 1 < self.lines.len() {
                let code_str = self.lines[self.pos].trim();
                let value_str = self.lines[self.pos + 1].trim();

                if let Ok(code) = code_str.parse::<i32>() {
                    self.pos += 2;
                    return Some((code, value_str.to_string()));
                }
            }
            None
        }

        /// Extract all points from the DXF file
        pub fn extract_points(&mut self) -> std::io::Result<Vec<DVec2>> {
            let mut points = Vec::new();
            let mut in_entities_section = false;
            let mut entity_count = 0;
            let mut entity_types = std::collections::HashMap::new();

            while let Some((code, value)) = self.read_next_pair() {
                match code {
                    0 => {
                        if value == "SECTION" {
                            // Look for the next line to determine section type
                            if let Some((next_code, next_value)) = self.read_next_pair() {
                                if next_code == 2 && next_value == "ENTITIES" {
                                    in_entities_section = true;
                                } else {
                                    // Put it back if it wasn't what we expected
                                    self.pos -= 2;
                                }
                            }
                        } else if value == "ENDSEC" {
                            in_entities_section = false;
                        } else if in_entities_section {
                            // We're in entities section and found a new entity
                            entity_count += 1;
                            *entity_types.entry(value.clone()).or_insert(0) += 1;
                            
                            match value.as_str() {
                                "POINT" => {
                                    // Parse point entity
                                    if let Some(p) = self.parse_point()? {
                                        points.push(p);
                                    }
                                }
                                "LINE" => {
                                    // Extract start and end points of the line
                                    let line_points = self.parse_line()?;
                                    points.extend(line_points);
                                }
                                "CIRCLE" => {
                                    // Extract points on the circle
                                    let circle_points = self.parse_circle()?;
                                    points.extend(circle_points);
                                }
                                "LWPOLYLINE" | "POLYLINE" => {
                                    // Extract points from polyline
                                    let poly_points = self.parse_polyline()?;
                                    points.extend(poly_points);
                                }
                                "INSERT" => {
                                    // Extract points from block reference (INSERT entity)
                                    let insert_points = self.parse_insert()?;
                                    points.extend(insert_points);
                                }
                                "HATCH" => {
                                    // Extract points from hatch boundary
                                    let hatch_points = self.parse_hatch()?;
                                    points.extend(hatch_points);
                                }
                                "ARC" => {
                                    // Extract points along the arc
                                    let arc_points = self.parse_arc()?;
                                    points.extend(arc_points);
                                }
                                "SPLINE" => {
                                    // Extract points along the spline
                                    let spline_points = self.parse_spline()?;
                                    points.extend(spline_points);
                                }
                                "ELLIPSE" => {
                                    // Extract points along the ellipse
                                    let ellipse_points = self.parse_ellipse()?;
                                    points.extend(ellipse_points);
                                }
                                _ => {
                                    // Skip other entity types for now
                                    self.skip_entity();
                                }
                            }
                        }
                    }
                    _ => {
                        // Continue reading
                    }
                }
            }

            println!("Parsed entities: {:?}", entity_types);
            println!("Total entities processed: {}", entity_count);
            println!("Extracted {} points from the DXF file", points.len());
            Ok(points)
        }

        /// Parse a POINT entity
        fn parse_point(&mut self) -> std::io::Result<Option<DVec2>> {
            let mut x: Option<f64> = None;
            let mut y: Option<f64> = None;

            loop {
                if let Some((code, value)) = self.read_next_pair() {
                    match code {
                        0 => {
                            // New entity, return what we have
                            self.pos -= 2; // Step back to re-read this 0 code
                            break;
                        }
                        10 => x = Some(value.parse().unwrap_or(0.0)), // X coordinate
                        20 => y = Some(value.parse().unwrap_or(0.0)), // Y coordinate
                        30 => {} // Z coordinate, ignore for 2D
                        _ => {} // Other codes, ignore
                    }
                } else {
                    break;
                }
            }

            if let (Some(x_val), Some(y_val)) = (x, y) {
                Ok(Some(DVec2::new(x_val, y_val)))
            } else {
                Ok(None)
            }
        }

        /// Parse a LINE entity and return start and end points
        fn parse_line(&mut self) -> std::io::Result<Vec<DVec2>> {
            let mut start_x: Option<f64> = None;
            let mut start_y: Option<f64> = None;
            let mut end_x: Option<f64> = None;
            let mut end_y: Option<f64> = None;

            loop {
                if let Some((code, value)) = self.read_next_pair() {
                    match code {
                        0 => {
                            // New entity, return what we have
                            self.pos -= 2; // Step back to re-read this 0 code
                            break;
                        }
                        10 => start_x = Some(value.parse().unwrap_or(0.0)), // Start X
                        20 => start_y = Some(value.parse().unwrap_or(0.0)), // Start Y
                        11 => end_x = Some(value.parse().unwrap_or(0.0)),   // End X
                        21 => end_y = Some(value.parse().unwrap_or(0.0)),   // End Y
                        30 | 31 => {} // Z coordinates, ignore for 2D
                        _ => {} // Other codes, ignore
                    }
                } else {
                    break;
                }
            }

            let mut points = Vec::new();
            if let (Some(sx), Some(sy)) = (start_x, start_y) {
                points.push(DVec2::new(sx, sy));
            }
            if let (Some(ex), Some(ey)) = (end_x, end_y) {
                points.push(DVec2::new(ex, ey));
            }

            Ok(points)
        }

        /// Parse a CIRCLE entity and return points on the circle
        fn parse_circle(&mut self) -> std::io::Result<Vec<DVec2>> {
            let mut center_x: Option<f64> = None;
            let mut center_y: Option<f64> = None;
            let mut radius: Option<f64> = None;

            loop {
                if let Some((code, value)) = self.read_next_pair() {
                    match code {
                        0 => {
                            // New entity, return what we have
                            self.pos -= 2; // Step back to re-read this 0 code
                            break;
                        }
                        10 => center_x = Some(value.parse().unwrap_or(0.0)), // Center X
                        20 => center_y = Some(value.parse().unwrap_or(0.0)), // Center Y
                        40 => radius = Some(value.parse().unwrap_or(0.0)),   // Radius
                        30 => {} // Z coordinate, ignore for 2D
                        _ => {} // Other codes, ignore
                    }
                } else {
                    break;
                }
            }

            let mut points = Vec::new();
            if let (Some(cx), Some(cy), Some(r)) = (center_x, center_y, radius) {
                // Generate points around the circle
                let num_points = 16; // Use 16 points to approximate the circle
                for i in 0..num_points {
                    let angle = 2.0 * std::f64::consts::PI * (i as f64) / (num_points as f64);
                    let x = cx + r * angle.cos();
                    let y = cy + r * angle.sin();
                    points.push(DVec2::new(x, y));
                }
            }

            Ok(points)
        }

        /// Parse a POLYLINE/LWPOLYLINE entity and return its vertices
        fn parse_polyline(&mut self) -> std::io::Result<Vec<DVec2>> {
            let mut points = Vec::new();
            let mut vertex_count = 0;
            let mut current_vertex = 0;
            let mut x: Option<f64> = None;
            let mut y: Option<f64> = None;

            loop {
                if let Some((code, value)) = self.read_next_pair() {
                    match code {
                        0 => {
                            // New entity, check if it's a VERTEX
                            if value == "VERTEX" {
                                // Reset for new vertex
                                x = None;
                                y = None;

                                // Read vertex coordinates
                                loop {
                                    if let Some((vcode, vvalue)) = self.read_next_pair() {
                                        match vcode {
                                            0 => {
                                                // End of vertex or new entity
                                                if vvalue != "VERTEX" {
                                                    self.pos -= 2; // Step back
                                                    break;
                                                } else {
                                                    // Another vertex, continue reading
                                                    continue;
                                                }
                                            }
                                            10 => x = Some(vvalue.parse().unwrap_or(0.0)), // X coordinate
                                            20 => y = Some(vvalue.parse().unwrap_or(0.0)), // Y coordinate
                                            _ => {} // Other codes
                                        }
                                    } else {
                                        break;
                                    }
                                }

                                // Add vertex if we have both coordinates
                                if let (Some(x_val), Some(y_val)) = (x, y) {
                                    points.push(DVec2::new(x_val, y_val));
                                }
                            } else {
                                // End of polyline entity
                                self.pos -= 2; // Step back to re-read this 0 code
                                break;
                            }
                        }
                        70 => {
                            // Polyline flags - bit-coded value
                            // Bit 0: Closed (1 = closed, 0 = open)
                        }
                        71 => {
                            // Vertex count
                            vertex_count = value.parse().unwrap_or(0);
                        }
                        10 | 20 | 30 => {
                            // These codes in the main polyline entity are for elevation, thickness, etc.
                        }
                        _ => {}
                    }
                } else {
                    break;
                }
            }

            Ok(points)
        }

        /// Parse an INSERT entity (block reference) and return its insertion point and bounding box points
        fn parse_insert(&mut self) -> std::io::Result<Vec<DVec2>> {
            let mut points = Vec::new();
            let mut x: Option<f64> = None;
            let mut y: Option<f64> = None;
            let mut xscale: Option<f64> = Some(1.0);
            let mut yscale: Option<f64> = Some(1.0);
            let mut rotation: Option<f64> = Some(0.0);

            loop {
                if let Some((code, value)) = self.read_next_pair() {
                    match code {
                        0 => {
                            // New entity, return what we have
                            self.pos -= 2; // Step back to re-read this 0 code
                            break;
                        }
                        10 => x = Some(value.parse().unwrap_or(0.0)), // Insertion X
                        20 => y = Some(value.parse().unwrap_or(0.0)), // Insertion Y
                        41 => xscale = Some(value.parse().unwrap_or(1.0)), // X scale factor
                        42 => yscale = Some(value.parse().unwrap_or(1.0)), // Y scale factor
                        50 => rotation = Some(value.parse().unwrap_or(0.0)), // Rotation angle
                        _ => {} // Other codes, ignore
                    }
                } else {
                    break;
                }
            }

            if let (Some(x_val), Some(y_val)) = (x, y) {
                // Add the insertion point
                points.push(DVec2::new(x_val, y_val));

                // If we have scale factors, we could potentially expand the block reference
                // For now, just add the insertion point
            }

            Ok(points)
        }

        /// Parse a HATCH entity and return points representing the hatch boundary
        fn parse_hatch(&mut self) -> std::io::Result<Vec<DVec2>> {
            let mut points = Vec::new();
            let mut current_x: Option<f64> = None;
            let mut current_y: Option<f64> = None;

            loop {
                if let Some((code, value)) = self.read_next_pair() {
                    match code {
                        0 => {
                            // New entity, return what we have
                            self.pos -= 2; // Step back to re-read this 0 code
                            break;
                        }
                        10 => {
                            // X coordinate of a boundary point
                            if current_x.is_some() {
                                // We already have an X, so this is a new point
                                if let Some(y_val) = current_y.take() {
                                    if let Some(x_val) = current_x.take() {
                                        points.push(DVec2::new(x_val, y_val));
                                    }
                                }
                            }
                            current_x = Some(value.parse().unwrap_or(0.0));
                        }
                        20 => {
                            // Y coordinate of a boundary point
                            current_y = Some(value.parse().unwrap_or(0.0));
                        }
                        93 => {
                            // Number of boundary points in a loop, we can use this to know how many points to expect
                        }
                        _ => {} // Other codes, ignore
                    }
                } else {
                    break;
                }
            }

            // Add the last point if we have both coordinates
            if let (Some(x_val), Some(y_val)) = (current_x, current_y) {
                points.push(DVec2::new(x_val, y_val));
            }

            Ok(points)
        }

        /// Parse an ARC entity and return points along the arc
        fn parse_arc(&mut self) -> std::io::Result<Vec<DVec2>> {
            let mut points = Vec::new();
            let mut center_x: Option<f64> = None;
            let mut center_y: Option<f64> = None;
            let mut radius: Option<f64> = None;
            let mut start_angle: Option<f64> = None;
            let mut end_angle: Option<f64> = None;

            loop {
                if let Some((code, value)) = self.read_next_pair() {
                    match code {
                        0 => {
                            // New entity, return what we have
                            self.pos -= 2; // Step back to re-read this 0 code
                            break;
                        }
                        10 => center_x = Some(value.parse().unwrap_or(0.0)), // Center X
                        20 => center_y = Some(value.parse().unwrap_or(0.0)), // Center Y
                        40 => radius = Some(value.parse().unwrap_or(0.0)),   // Radius
                        50 => start_angle = Some(value.parse().unwrap_or(0.0)), // Start angle
                        51 => end_angle = Some(value.parse().unwrap_or(0.0)),   // End angle
                        30 => {} // Z coordinate, ignore for 2D
                        _ => {} // Other codes, ignore
                    }
                } else {
                    break;
                }
            }

            if let (Some(cx), Some(cy), Some(r), Some(start_ang), Some(end_ang)) = (center_x, center_y, radius, start_angle, end_angle) {
                // Generate points along the arc
                let start_rad = start_ang.to_radians();
                let end_rad = end_ang.to_radians();

                // Normalize angles to handle cases where end < start
                let (start_rad, end_rad) = if end_rad < start_rad {
                    (start_rad, end_rad + 2.0 * std::f64::consts::PI)
                } else {
                    (start_rad, end_rad)
                };

                let num_points = 16; // Use 16 points to approximate the arc
                for i in 0..=num_points {
                    let t = i as f64 / num_points as f64;
                    let angle = start_rad + t * (end_rad - start_rad);
                    let x = cx + r * angle.cos();
                    let y = cy + r * angle.sin();
                    points.push(DVec2::new(x, y));
                }
            }

            Ok(points)
        }

        /// Parse a SPLINE entity and return points along the spline curve
        fn parse_spline(&mut self) -> std::io::Result<Vec<DVec2>> {
            let mut points = Vec::new();
            let mut control_points = Vec::new();
            let mut degree = 3; // Default cubic spline

            loop {
                if let Some((code, value)) = self.read_next_pair() {
                    match code {
                        0 => {
                            // New entity, return what we have
                            self.pos -= 2; // Step back to re-read this 0 code
                            break;
                        }
                        10 => {
                            // X coordinate of a control point
                            if let Ok(x) = value.parse::<f64>() {
                                if let Some((last_x, last_y)) = control_points.last() {
                                    // Add the previous control point to our points list
                                    points.push(DVec2::new(*last_x, *last_y));
                                }
                                // We'll temporarily store the x coordinate and pair it with the next y
                                // This is a simplified approach - in a full implementation we'd properly handle control points
                            }
                        }
                        20 => {
                            // Y coordinate of a control point
                            if let Ok(y) = value.parse::<f64>() {
                                // For now, we'll just add this as a point
                                if let Some(last_x) = points.last().map(|p: &DVec2| p.x) {
                                    points.push(DVec2::new(last_x, y)); // This is a placeholder
                                } else {
                                    // If no previous x, we can't form a point yet
                                }
                            }
                        }
                        71 => {
                            // Degree of the spline
                            degree = value.parse().unwrap_or(3);
                        }
                        73 => {
                            // Rational (indicates if control points have weights)
                        }
                        74 => {
                            // Periodic (indicates if spline is closed)
                        }
                        _ => {} // Other codes, ignore
                    }
                } else {
                    break;
                }
            }

            // For now, we'll just return the control points as they are
            // In a more sophisticated implementation, we would evaluate the spline
            Ok(points)
        }

        /// Parse an ELLIPSE entity and return points along the ellipse
        fn parse_ellipse(&mut self) -> std::io::Result<Vec<DVec2>> {
            let mut points = Vec::new();
            let mut center_x: Option<f64> = None;
            let mut center_y: Option<f64> = None;
            let mut major_x: Option<f64> = None;
            let mut major_y: Option<f64> = None;
            let mut ratio: Option<f64> = Some(1.0);
            let mut start_param: Option<f64> = Some(0.0);
            let mut end_param: Option<f64> = Some(2.0 * std::f64::consts::PI);

            loop {
                if let Some((code, value)) = self.read_next_pair() {
                    match code {
                        0 => {
                            // New entity, return what we have
                            self.pos -= 2; // Step back to re-read this 0 code
                            break;
                        }
                        10 => center_x = Some(value.parse().unwrap_or(0.0)), // Center X
                        20 => center_y = Some(value.parse().unwrap_or(0.0)), // Center Y
                        11 => major_x = Some(value.parse().unwrap_or(1.0)),  // Major axis X
                        21 => major_y = Some(value.parse().unwrap_or(0.0)),  // Major axis Y
                        40 => ratio = Some(value.parse().unwrap_or(1.0)),    // Axis ratio
                        41 => start_param = Some(value.parse().unwrap_or(0.0)), // Start parameter
                        42 => end_param = Some(value.parse().unwrap_or(2.0 * std::f64::consts::PI)), // End parameter
                        30 => {} // Z coordinate, ignore for 2D
                        _ => {} // Other codes, ignore
                    }
                } else {
                    break;
                }
            }

            if let (Some(cx), Some(cy), Some(maj_x), Some(maj_y), Some(ratio_val)) = (center_x, center_y, major_x, major_y, ratio) {
                // Calculate the angle of the major axis
                let angle = maj_x.atan2(maj_y);
                let major_len = (maj_x * maj_x + maj_y * maj_y).sqrt();
                let minor_len = major_len * ratio_val;

                // Determine start and end angles
                let start_angle = start_param.unwrap_or(0.0);
                let end_angle = end_param.unwrap_or(2.0 * std::f64::consts::PI);

                // Generate points along the ellipse
                let num_points = 32; // Use 32 points to approximate the ellipse
                for i in 0..=num_points {
                    let t = i as f64 / num_points as f64;
                    let param = start_angle + t * (end_angle - start_angle);
                    
                    let x_ellipse = major_len * param.cos();
                    let y_ellipse = minor_len * param.sin();
                    
                    // Rotate and translate the point
                    let x_rotated = x_ellipse * angle.cos() - y_ellipse * angle.sin();
                    let y_rotated = x_ellipse * angle.sin() + y_ellipse * angle.cos();
                    
                    let x_final = cx + x_rotated;
                    let y_final = cy + y_rotated;
                    
                    points.push(DVec2::new(x_final, y_final));
                }
            }

            Ok(points)
        }

        /// Skip an entity we don't need to parse
        fn skip_entity(&mut self) {
            loop {
                if let Some((code, _value)) = self.read_next_pair() {
                    if code == 0 {
                        // New entity, we're done skipping
                        self.pos -= 2; // Step back to re-read this 0 code
                        break;
                    }
                } else {
                    break;
                }
            }
        }
    }
}

fn main() -> std::io::Result<()> {
    println!("Testing enhanced DXF parser on 会议室1.dxf");
    
    let file_path = r"C:\Users\31472\IdeaProjects\finalCAD\dxfs\会议室1.dxf";
    
    let mut extractor = dxf_test::DxfPointExtractor::new(file_path)?;
    let points = extractor.extract_points()?;
    
    println!("Extracted {} points from the DXF file", points.len());
    
    // Print first few points to verify
    println!("First 10 points:");
    for (i, point) in points.iter().take(10).enumerate() {
        println!("  {}: ({:.2}, {:.2})", i, point.x, point.y);
    }
    
    if points.len() > 10 {
        println!("  ... and {} more points", points.len() - 10);
    }
    
    Ok(())
}