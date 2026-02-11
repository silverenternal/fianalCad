use final_cad_lib::algorithms::convex_hull::convex_hull_from_dxf_convex_hull_entities_v4;
use final_cad_lib::dxf_analysis::{analyze_dxf_with_subprocess, DxfAnalysisData};

fn main() {
    println!("Detailed analysis of convex hull point distribution...");
    
    let problematic_file = r"C:\Users\31472\IdeaProjects\finalCAD\dxfs\会议室1.dxf";
    
    println!("\nAnalyzing file: {}", problematic_file);
    
    // 使用V4解析器获取点
    match convex_hull_from_dxf_convex_hull_entities_v4(problematic_file) {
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
                    
                    // 详细分析Y轴极值点
                    let bottom_threshold = hull_min_y + 1.0; // 使用一个小的容差
                    let top_threshold = hull_max_y - 1.0;
                    
                    let bottom_points: Vec<_> = hull.iter()
                        .filter(|p| p.y <= bottom_threshold)
                        .collect();
                    let top_points: Vec<_> = hull.iter()
                        .filter(|p| p.y >= top_threshold)
                        .collect();
                    
                    println!("  Bottom Y region points (Y <= {:.2}): {} points", bottom_threshold, bottom_points.len());
                    for (i, p) in bottom_points.iter().enumerate() {
                        println!("    Bottom[{}] ({:.2}, {:.2})", i, p.x, p.y);
                    }
                    
                    println!("  Top Y region points (Y >= {:.2}): {} points", top_threshold, top_points.len());
                    for (i, p) in top_points.iter().enumerate() {
                        println!("    Top[{}] ({:.2}, {:.2})", i, p.x, p.y);
                    }
                    
                    // 分析左侧和右侧的点
                    let left_threshold = hull_min_x + (hull_max_x - hull_min_x) * 0.1; // 左侧10%的区域
                    let right_threshold = hull_max_x - (hull_max_x - hull_min_x) * 0.1; // 右侧10%的区域
                    
                    let left_points: Vec<_> = hull.iter()
                        .filter(|p| p.x <= left_threshold)
                        .collect();
                    let right_points: Vec<_> = hull.iter()
                        .filter(|p| p.x >= right_threshold)
                        .collect();
                    
                    println!("  Left X region points (X <= {:.2}): {} points", left_threshold, left_points.len());
                    for (i, p) in left_points.iter().enumerate() {
                        println!("    Left[{}] ({:.2}, {:.2})", i, p.x, p.y);
                    }
                    
                    println!("  Right X region points (X >= {:.2}): {} points", right_threshold, right_points.len());
                    for (i, p) in right_points.iter().enumerate() {
                        println!("    Right[{}] ({:.2}, {:.2})", i, p.x, p.y);
                    }
                }
            }
        },
        Err(e) => {
            eprintln!("  Error extracting points: {}", e);
        }
    }
    
    // 同时使用完整的DXF分析来对比
    println!("\nAnalyzing with full DXF analysis for comparison:");
    match analyze_dxf_with_subprocess(problematic_file) {
        Ok(analysis_data) => {
            println!("  Lines: {}", analysis_data.lines.len());
            println!("  Circles: {}", analysis_data.circles.len());
            println!("  Arcs: {}", analysis_data.arcs.len());
            println!("  Texts: {}", analysis_data.texts.len());
            println!("  Polylines: {}", analysis_data.polylines.len());
            
            // 分析最高和最低Y坐标的实体
            let mut all_entity_points = Vec::new();
            
            // 添加线条端点
            for line in &analysis_data.lines {
                all_entity_points.push((line.start[0], line.start[1], "LINE"));
                all_entity_points.push((line.end[0], line.end[1], "LINE"));
            }
            
            // 添加圆形中心点
            for circle in &analysis_data.circles {
                all_entity_points.push((circle.center[0], circle.center[1], "CIRCLE"));
            }
            
            // 添加弧形中心点
            for arc in &analysis_data.arcs {
                all_entity_points.push((arc.center[0], arc.center[1], "ARC"));
            }
            
            // 添加文本插入点
            for text in &analysis_data.texts {
                all_entity_points.push((text.insert[0], text.insert[1], "TEXT"));
            }
            
            // 添加多段线点
            for polyline in &analysis_data.polylines {
                for point in &polyline.points {
                    all_entity_points.push((point[0], point[1], "POLYLINE"));
                }
            }
            
            if !all_entity_points.is_empty() {
                let min_y = all_entity_points.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
                let max_y = all_entity_points.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
                
                println!("  Overall Y range: {:.2} to {:.2}", min_y, max_y);
                
                // 找出最底部的点
                let bottom_points: Vec<_> = all_entity_points.iter()
                    .filter(|(_, y, _)| (*y - min_y).abs() < 1.0)
                    .collect();
                println!("  Bottom Y points (Y ~ {:.2}): {} points", min_y, bottom_points.len());
                for (i, (x, y, entity_type)) in bottom_points.iter().enumerate() {
                    println!("    Bottom[{}] ({:.2}, {:.2}) - {}", i, x, y, entity_type);
                }
                
                // 找出最顶部的点
                let top_points: Vec<_> = all_entity_points.iter()
                    .filter(|(_, y, _)| (*y - max_y).abs() < 1.0)
                    .collect();
                println!("  Top Y points (Y ~ {:.2}): {} points", max_y, top_points.len());
                for (i, (x, y, entity_type)) in top_points.iter().enumerate() {
                    println!("    Top[{}] ({:.2}, {:.2}) - {}", i, x, y, entity_type);
                }
            }
        },
        Err(e) => {
            eprintln!("  Error analyzing DXF: {}", e);
        }
    }
}