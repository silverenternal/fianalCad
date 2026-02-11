use final_cad_lib::dxf_analysis::{analyze_dxf_with_subprocess, DxfAnalysisData, CircleEntity};
use std::env;
use std::fs;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 获取命令行参数
    let args: Vec<String> = env::args().collect();
    
    // 默认详细级别
    let detailed = if args.len() > 1 && args[1] == "--detailed" { true } else { false };

    println!("{}分析所有DXF文件...\n", if detailed { "详细" } else { "" });

    // 获取dxfs目录中的所有DXF文件
    let dxf_dir = Path::new("dxfs");
    let entries = fs::read_dir(dxf_dir)?;

    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("dxf") {
            let filename = path.file_name().unwrap().to_str().unwrap();
            println!("=== 分析文件: {} ===", filename);

            match analyze_dxf_with_subprocess(&path) {
                Ok(analysis_data) => {
                    if detailed {
                        detailed_analysis(&analysis_data)?;
                    } else {
                        basic_analysis(&analysis_data)?;
                    }
                }
                Err(e) => {
                    eprintln!("  分析失败: {}", e);
                }
            }
            println!();
        }
    }

    Ok(())
}

// 基本分析
fn basic_analysis(analysis_data: &DxfAnalysisData) -> Result<(), Box<dyn std::error::Error>> {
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

        // 检查所有圆形实体及其图层名称
        if !analysis_data.circles.is_empty() {
            println!("  - 所有圆形实体:");
            for circle in &analysis_data.circles {
                println!("    * 图层: '{}', 位置: ({:.2}, {:.2}), 半径: {:.2}",
                    circle.layer, circle.center[0], circle.center[1], circle.radius);
            }
        }
    }

    Ok(())
}

// 详细分析
fn detailed_analysis(analysis_data: &DxfAnalysisData) -> Result<(), Box<dyn std::error::Error>> {
    println!("  版本: {}, 单位: {}", analysis_data.metadata.dxf_version, analysis_data.metadata.units);
    println!("  统计: 线条={}, 圆形={}, 文本={}, 多段线={}, 圆弧={}",
        analysis_data.statistics.total_lines,
        analysis_data.statistics.total_circles,
        analysis_data.statistics.total_texts,
        analysis_data.statistics.total_polylines,
        analysis_data.statistics.total_arcs
    );

    // 收集所有图层名称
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

    println!("  图层: {:?}", layers.iter().collect::<Vec<_>>());

    // 检查圆形实体详情
    if !analysis_data.circles.is_empty() {
        println!("  圆形实体详情:");
        for (i, circle) in analysis_data.circles.iter().enumerate() {
            let is_seat_layer = is_seat_layer_keyword(&circle.layer);
            let is_potential_seat = is_within_seat_radius_range(circle.radius);

            println!("    [{}] 图层: '{}', 位置: ({:.2}, {:.2}), 半径: {:.2}, 座位层: {}, 潜在座位: {}",
                i + 1,
                circle.layer,
                circle.center[0],
                circle.center[1],
                circle.radius,
                is_seat_layer,
                is_potential_seat
            );
        }
    }

    // 检查文本实体详情
    if !analysis_data.texts.is_empty() {
        println!("  文本实体详情:");
        for (i, text) in analysis_data.texts.iter().enumerate() {
            println!("    [{}] 图层: '{}', 内容: '{}', 位置: ({:.2}, {:.2})",
                i + 1,
                text.layer,
                text.content,
                text.insert[0],
                text.insert[1]
            );
        }
    }

    Ok(())
}

// 检查图层名称是否包含座位关键词
fn is_seat_layer_keyword(layer_name: &str) -> bool {
    let lower_layer = layer_name.to_lowercase();
    lower_layer.contains("furn") ||
    lower_layer.contains("seat") ||
    lower_layer.contains("chair") ||
    lower_layer.contains("desk")
}

// 检查半径是否在座位范围内（10mm到100mm）
fn is_within_seat_radius_range(radius: f64) -> bool {
    radius >= 10.0 && radius <= 100.0
}