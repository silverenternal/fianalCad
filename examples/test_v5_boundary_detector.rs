use final_cad_lib::core::boundary_detection::BoundaryDetector;

fn main() {
    println!("Testing V5 boundary detector with problematic DXF files...");
    
    let problematic_files = vec![
        r"C:\Users\31472\IdeaProjects\finalCAD\dxfs\会议室1.dxf",
        r"C:\Users\31472\IdeaProjects\finalCAD\dxfs\报告厅2.dxf",
    ];
    
    for file_path in problematic_files {
        println!("\nAnalyzing file: {}", file_path);
        
        // 使用边界检测器的detect_from_dxf_file方法（现在使用V5）
        let mut detector = BoundaryDetector::new();
        match detector.detect_from_dxf_file(file_path) {
            Ok(()) => {
                println!("  Convex hull points from V5 detector: {}", detector.convex_boundary.len());
                
                if !detector.convex_boundary.is_empty() {
                    let min_x = detector.convex_boundary.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
                    let max_x = detector.convex_boundary.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
                    let min_y = detector.convex_boundary.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
                    let max_y = detector.convex_boundary.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
                    println!("  V5 detector range: X({:.2}, {:.2}), Y({:.2}, {:.2})", min_x, max_x, min_y, max_y);
                    
                    // 检查Y轴极值点的数量
                    let bottom_points: Vec<_> = detector.convex_boundary.iter().filter(|p| (p.y - min_y).abs() < 0.01).collect();
                    let top_points: Vec<_> = detector.convex_boundary.iter().filter(|p| (p.y - max_y).abs() < 0.01).collect();
                    println!("  V5 detector - Bottom Y points: {}, Top Y points: {}", bottom_points.len(), top_points.len());
                    
                    // 检查X轴极值点的数量
                    let left_points: Vec<_> = detector.convex_boundary.iter().filter(|p| (p.x - min_x).abs() < 0.01).collect();
                    let right_points: Vec<_> = detector.convex_boundary.iter().filter(|p| (p.x - max_x).abs() < 0.01).collect();
                    println!("  V5 detector - Left X points: {}, Right X points: {}", left_points.len(), right_points.len());
                }
            },
            Err(e) => {
                eprintln!("  Error with V5 detector: {}", e);
            }
        }
    }
}