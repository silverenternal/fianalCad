use final_cad_lib::algorithms::convex_hull::convex_hull_from_dxf_convex_hull_entities_v4;
use final_cad_lib::core::boundary_detection::BoundaryDetector;

fn main() {
    println!("Testing problematic DXF files...");
    
    let problematic_files = vec![
        r"C:\Users\31472\IdeaProjects\finalCAD\dxfs\会议室1.dxf",
        r"C:\Users\31472\IdeaProjects\finalCAD\dxfs\报告厅2.dxf",
    ];
    
    for file_path in problematic_files {
        println!("\nAnalyzing file: {}", file_path);
        
        // 使用V4解析器获取点
        match convex_hull_from_dxf_convex_hull_entities_v4(file_path) {
            Ok(points) => {
                println!("  Total points extracted by V4: {}", points.len());
                
                if !points.is_empty() {
                    // 计算这些点的凸包
                    let hull = final_cad_lib::algorithms::convex_hull::convex_hull(&points);
                    println!("  Convex hull from extracted points: {} points", hull.len());
                    
                    // 输出边界范围
                    let min_x = points.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
                    let max_x = points.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
                    let min_y = points.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
                    let max_y = points.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
                    println!("  Point range: X({:.2}, {:.2}), Y({:.2}, {:.2})", min_x, max_x, min_y, max_y);
                    
                    // 输出凸包边界范围
                    if !hull.is_empty() {
                        let hull_min_x = hull.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
                        let hull_max_x = hull.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
                        let hull_min_y = hull.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
                        let hull_max_y = hull.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
                        println!("  Hull range: X({:.2}, {:.2}), Y({:.2}, {:.2})", hull_min_x, hull_max_x, hull_min_y, hull_max_y);
                    }
                }
            },
            Err(e) => {
                eprintln!("  Error extracting points: {}", e);
            }
        }
        
        // 同时使用边界检测器
        let mut detector = BoundaryDetector::new();
        match detector.detect_from_dxf_file(file_path) {
            Ok(()) => {
                println!("  Boundary detector convex hull: {} points", detector.convex_boundary.len());
                
                if !detector.convex_boundary.is_empty() {
                    let min_x = detector.convex_boundary.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
                    let max_x = detector.convex_boundary.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
                    let min_y = detector.convex_boundary.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
                    let max_y = detector.convex_boundary.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
                    println!("  Boundary detector range: X({:.2}, {:.2}), Y({:.2}, {:.2})", min_x, max_x, min_y, max_y);
                }
            },
            Err(e) => {
                eprintln!("  Error with boundary detector: {}", e);
            }
        }
    }
}