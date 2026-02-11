use final_cad_lib::algorithms::convex_hull::convex_hull_from_dxf_convex_hull_entities_v4;

fn main() {
    println!("Checking raw points extracted by V4 parser...");
    
    let problematic_file = r"C:\Users\31472\IdeaProjects\finalCAD\dxfs\会议室1.dxf";
    
    println!("\nAnalyzing file: {}", problematic_file);
    
    // 使用V4解析器获取原始提取的点
    match convex_hull_from_dxf_convex_hull_entities_v4(problematic_file) {
        Ok(points) => {
            println!("  Raw points extracted by V4: {}", points.len());
            
            // 输出所有点的坐标
            println!("  All extracted points:");
            for (i, p) in points.iter().enumerate() {
                println!("    [{}] ({:.2}, {:.2})", i, p.x, p.y);
            }
            
            // 计算这些点的凸包
            let hull = final_cad_lib::algorithms::convex_hull::convex_hull(&points);
            println!("\n  Convex hull from extracted points: {} points", hull.len());
            
            // 输出凸包点的坐标
            println!("  Convex hull points:");
            for (i, p) in hull.iter().enumerate() {
                println!("    [{}] ({:.2}, {:.2})", i, p.x, p.y);
            }
            
            // 分析边界范围
            if !points.is_empty() {
                let min_x = points.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
                let max_x = points.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
                let min_y = points.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
                let max_y = points.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
                println!("\n  Raw points range: X({:.2}, {:.2}), Y({:.2}, {:.2})", min_x, max_x, min_y, max_y);
            }
            
            if !hull.is_empty() {
                let hull_min_x = hull.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
                let hull_max_x = hull.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
                let hull_min_y = hull.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
                let hull_max_y = hull.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
                println!("  Hull range: X({:.2}, {:.2}), Y({:.2}, {:.2})", hull_min_x, hull_max_x, hull_min_y, hull_max_y);
                
                // 分析Y轴极值点
                let bottom_points: Vec<_> = hull.iter()
                    .filter(|p| (p.y - hull_min_y).abs() < 1.0)
                    .collect();
                let top_points: Vec<_> = hull.iter()
                    .filter(|p| (p.y - hull_max_y).abs() < 1.0)
                    .collect();
                
                println!("  Bottom Y hull points: {} points", bottom_points.len());
                for (i, p) in bottom_points.iter().enumerate() {
                    println!("    Bottom[{}] ({:.2}, {:.2})", i, p.x, p.y);
                }
                
                println!("  Top Y hull points: {} points", top_points.len());
                for (i, p) in top_points.iter().enumerate() {
                    println!("    Top[{}] ({:.2}, {:.2})", i, p.x, p.y);
                }
            }
        },
        Err(e) => {
            eprintln!("  Error extracting points: {}", e);
        }
    }
}