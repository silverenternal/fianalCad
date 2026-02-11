use final_cad_lib::core::boundary_detection::BoundaryDetector;

fn main() {
    println!("Testing the updated BoundaryDetector with V4 convex hull extractor...");
    
    let file_path = r"C:\Users\31472\IdeaProjects\finalCAD\dxfs\会议室1.dxf";
    
    let mut detector = BoundaryDetector::new();
    
    match detector.detect_from_dxf_file(file_path) {
        Ok(()) => {
            println!("SUCCESS: Boundary detection completed");
            println!("Convex hull has {} points", detector.convex_boundary.len());
            
            if !detector.convex_boundary.is_empty() {
                println!("First few points of the convex hull:");
                for (i, point) in detector.convex_boundary.iter().take(5).enumerate() {
                    println!("  {}: ({:.2}, {:.2})", i, point.x, point.y);
                }
                if detector.convex_boundary.len() > 5 {
                    println!("  ... and {} more points", detector.convex_boundary.len() - 5);
                }
                
                // 计算边界范围
                let min_x = detector.convex_boundary.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
                let max_x = detector.convex_boundary.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
                let min_y = detector.convex_boundary.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
                let max_y = detector.convex_boundary.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
                println!("Boundary range: X({:.2}, {:.2}), Y({:.2}, {:.2})", min_x, max_x, min_y, max_y);
            }
        },
        Err(e) => {
            eprintln!("ERROR: Failed to detect boundaries - {}", e);
        }
    }
}