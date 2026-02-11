use final_cad_lib::dxf_analysis::{analyze_dxf_with_subprocess, DxfAnalysisData, CircleEntity};
use std::fs;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 获取dxfs目录中的所有DXF文件
    let dxf_dir = Path::new("dxfs");
    let entries = fs::read_dir(dxf_dir)?;

    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("dxf") {
            println!("分析文件: {}", path.display());
            
            match analyze_dxf_with_subprocess(&path) {
                Ok(analysis_data) => {
                    println!("  - 元数据: 版本={}, 单位={}", analysis_data.metadata.dxf_version, analysis_data.metadata.units);
                    println!("  - 统计: 线条={}, 圆形={}, 文本={}, 多段线={}, 圆弧={}", 
                        analysis_data.statistics.total_lines,
                        analysis_data.statistics.total_circles,
                        analysis_data.statistics.total_texts,
                        analysis_data.statistics.total_polylines,
                        analysis_data.statistics.total_arcs
                    );
                    
                    // 显示所有图层名称
                    let mut layers = std::collections::HashSet::new();
                    for line in &analysis_data.lines {
                        layers.insert(line.layer.clone());
                    }
                    for circle in &analysis_data.circles {
                        layers.insert(circle.layer.clone());
                    }
                    for text in &analysis_data.texts {
                        layers.insert(text.layer.clone());
                    }
                    for polyline in &analysis_data.polylines {
                        layers.insert(polyline.layer.clone());
                    }
                    for arc in &analysis_data.arcs {
                        layers.insert(arc.layer.clone());
                    }
                    
                    println!("  - 图层: {:?}", layers.iter().collect::<Vec<_>>());
                    
                    // 检查是否有符合座位条件的圆形
                    let mut seat_candidates = Vec::new();
                    for circle in &analysis_data.circles {
                        let lower_layer = circle.layer.to_lowercase();
                        if lower_layer.contains("furn") || 
                           lower_layer.contains("seat") || 
                           lower_layer.contains("chair") || 
                           lower_layer.contains("desk") {
                            seat_candidates.push((circle.layer.clone(), circle.center, circle.radius));
                        }
                    }
                    
                    if !seat_candidates.is_empty() {
                        println!("  - 发现潜在座位实体:");
                        for (layer, center, radius) in seat_candidates {
                            println!("    * 图层: {}, 位置: ({:.2}, {:.2}), 半径: {:.2}", 
                                layer, center[0], center[1], radius);
                        }
                    } else {
                        println!("  - 未发现符合座位条件的实体");
                    }
                }
                Err(e) => {
                    eprintln!("  - 分析失败: {}", e);
                }
            }
            println!();
        }
    }
    
    Ok(())
}