use final_cad_lib::algorithms::convex_hull::{convex_hull_from_dxf_convex_hull_entities_v4, convex_hull_from_dxf_convex_hull_entities_v5};

fn main() {
    println!("Comparing V4 and V5 convex hull extractors...");
    
    let problematic_files = vec![
        r"C:\Users\31472\IdeaProjects\finalCAD\dxfs\会议室1.dxf",
        r"C:\Users\31472\IdeaProjects\finalCAD\dxfs\报告厅2.dxf",
    ];
    
    for file_path in problematic_files {
        println!("\nAnalyzing file: {}", file_path);
        
        // 测试V4解析器
        match convex_hull_from_dxf_convex_hull_entities_v4(file_path) {
            Ok(v4_points) => {
                let v4_hull = final_cad_lib::algorithms::convex_hull::convex_hull(&v4_points);
                println!("  V4 - Extracted points: {}, Convex hull points: {}", v4_points.len(), v4_hull.len());
                
                if !v4_hull.is_empty() {
                    let min_x = v4_hull.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
                    let max_x = v4_hull.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
                    let min_y = v4_hull.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
                    let max_y = v4_hull.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
                    println!("  V4 - Hull range: X({:.2}, {:.2}), Y({:.2}, {:.2})", min_x, max_x, min_y, max_y);
                    
                    // 检查Y轴极值点的数量
                    let bottom_points: Vec<_> = v4_hull.iter().filter(|p| (p.y - min_y).abs() < 0.01).collect();
                    let top_points: Vec<_> = v4_hull.iter().filter(|p| (p.y - max_y).abs() < 0.01).collect();
                    println!("  V4 - Bottom Y points: {}, Top Y points: {}", bottom_points.len(), top_points.len());
                }
            },
            Err(e) => {
                eprintln!("  V4 - Error: {}", e);
            }
        }
        
        // 测试V5解析器
        match convex_hull_from_dxf_convex_hull_entities_v5(file_path) {
            Ok(v5_points) => {
                let v5_hull = final_cad_lib::algorithms::convex_hull::convex_hull(&v5_points);
                println!("  V5 - Extracted points: {}, Convex hull points: {}", v5_points.len(), v5_hull.len());
                
                if !v5_hull.is_empty() {
                    let min_x = v5_hull.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
                    let max_x = v5_hull.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
                    let min_y = v5_hull.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
                    let max_y = v5_hull.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
                    println!("  V5 - Hull range: X({:.2}, {:.2}), Y({:.2}, {:.2})", min_x, max_x, min_y, max_y);
                    
                    // 检查Y轴极值点的数量
                    let bottom_points: Vec<_> = v5_hull.iter().filter(|p| (p.y - min_y).abs() < 0.01).collect();
                    let top_points: Vec<_> = v5_hull.iter().filter(|p| (p.y - max_y).abs() < 0.01).collect();
                    println!("  V5 - Bottom Y points: {}, Top Y points: {}", bottom_points.len(), top_points.len());
                }
            },
            Err(e) => {
                eprintln!("  V5 - Error: {}", e);
            }
        }
    }
}