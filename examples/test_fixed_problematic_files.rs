use final_cad_lib::algorithms::convex_hull::convex_hull_from_dxf_convex_hull_entities_v4;
use final_cad_lib::core::boundary_detection::BoundaryDetector;

fn main() {
    println!("Testing fixed DXF files...");
    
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
                        
                        // 检查是否包含了极值点
                        let contains_min_x = hull.iter().any(|p| (p.x - min_x).abs() < 0.01);
                        let contains_max_x = hull.iter().any(|p| (p.x - max_x).abs() < 0.01);
                        let contains_min_y = hull.iter().any(|p| (p.y - min_y).abs() < 0.01);
                        let contains_max_y = hull.iter().any(|p| (p.y - max_y).abs() < 0.01);
                        
                        println!("  Hull contains extreme points: minX={}, maxX={}, minY={}, maxY={}", 
                                contains_min_x, contains_max_x, contains_min_y, contains_max_y);
                    }
                }
            },
            Err(e) => {
                eprintln!("  Error extracting points: {}", e);
            }
        }
        
        // 同时使用边界检测器（现在已修复）
        let mut detector = BoundaryDetector::new();
        match detector.detect_from_dxf_file(file_path) {
            Ok(()) => {
                println!("  Fixed boundary detector convex hull: {} points", detector.convex_boundary.len());
                
                if !detector.convex_boundary.is_empty() {
                    let min_x = detector.convex_boundary.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
                    let max_x = detector.convex_boundary.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
                    let min_y = detector.convex_boundary.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
                    let max_y = detector.convex_boundary.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
                    println!("  Fixed boundary detector range: X({:.2}, {:.2}), Y({:.2}, {:.2})", min_x, max_x, min_y, max_y);
                    
                    // 检查修复后的边界检测器是否包含了极值点
                    let extracted_points = match convex_hull_from_dxf_convex_hull_entities_v4(file_path) {
                        Ok(pts) => pts,
                        Err(_) => Vec::new(),
                    };
                    
                    if !extracted_points.is_empty() {
                        let orig_min_x = extracted_points.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
                        let orig_max_x = extracted_points.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
                        let orig_min_y = extracted_points.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
                        let orig_max_y = extracted_points.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
                        
                        let contains_min_x = detector.convex_boundary.iter().any(|p| (p.x - orig_min_x).abs() < 0.01);
                        let contains_max_x = detector.convex_boundary.iter().any(|p| (p.x - orig_max_x).abs() < 0.01);
                        let contains_min_y = detector.convex_boundary.iter().any(|p| (p.y - orig_min_y).abs() < 0.01);
                        let contains_max_y = detector.convex_boundary.iter().any(|p| (p.y - orig_max_y).abs() < 0.01);
                        
                        println!("  Fixed detector contains extreme points: minX={}, maxX={}, minY={}, maxY={}", 
                                contains_min_x, contains_max_x, contains_min_y, contains_max_y);
                    }
                }
            },
            Err(e) => {
                eprintln!("  Error with boundary detector: {}", e);
            }
        }
    }
}