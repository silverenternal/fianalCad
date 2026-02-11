use final_cad_lib::core::boundary_detection::BoundaryDetector;
use final_cad_lib::dxf_analysis::{analyze_dxf_with_subprocess, DxfAnalysisData};

fn main() {
    println!("Testing the fixed BoundaryDetector with problematic DXF files...");
    
    let problematic_files = vec![
        r"C:\Users\31472\IdeaProjects\finalCAD\dxfs\会议室1.dxf",
        r"C:\Users\31472\IdeaProjects\finalCAD\dxfs\报告厅2.dxf",
    ];
    
    for file_path in problematic_files {
        println!("\nAnalyzing file: {}", file_path);
        
        // 使用Python解析器分析DXF文件
        match analyze_dxf_with_subprocess(file_path) {
            Ok(analysis_data) => {
                println!("  Successfully analyzed DXF file");
                
                // 使用BoundaryDetector的detect_from_dxf方法（GUI使用的方法）
                let mut detector = BoundaryDetector::new();
                detector.detect_from_dxf(&analysis_data);
                
                println!("  Convex hull points from detect_from_dxf (GUI method): {}", detector.convex_boundary.len());
                
                if !detector.convex_boundary.is_empty() {
                    let min_x = detector.convex_boundary.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
                    let max_x = detector.convex_boundary.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
                    let min_y = detector.convex_boundary.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
                    let max_y = detector.convex_boundary.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
                    println!("  Convex hull range: X({:.2}, {:.2}), Y({:.2}, {:.2})", min_x, max_x, min_y, max_y);
                }
                
                // 同时也测试一下使用V4解析器的方法
                match final_cad_lib::algorithms::convex_hull::convex_hull_from_dxf_convex_hull_entities_v4(file_path) {
                    Ok(v4_points) => {
                        let v4_hull = final_cad_lib::algorithms::convex_hull::convex_hull(&v4_points);
                        println!("  Convex hull points from V4 method: {}", v4_hull.len());
                        
                        if !v4_hull.is_empty() {
                            let min_x = v4_hull.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
                            let max_x = v4_hull.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
                            let min_y = v4_hull.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
                            let max_y = v4_hull.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
                            println!("  V4 convex hull range: X({:.2}, {:.2}), Y({:.2}, {:.2})", min_x, max_x, min_y, max_y);
                        }
                    },
                    Err(e) => {
                        eprintln!("  Error with V4 method: {}", e);
                    }
                }
            },
            Err(e) => {
                eprintln!("  Error analyzing DXF file: {}", e);
            }
        }
    }
}