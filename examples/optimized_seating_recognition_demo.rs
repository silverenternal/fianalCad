//! 优化版座位阵列识别演示程序
//! 展示如何使用优化的座位识别算法

use final_cad_lib::dxf_analysis::analyze_dxf_with_subprocess;
use final_cad_lib::seating::{OptimizedSeatingRecognizer, ArrayType};
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== 优化版座位阵列识别演示程序 ===\n");

    // 检查是否存在DXF文件
    let dxf_dir = Path::new("dxfs");
    if !dxf_dir.exists() {
        println!("警告: 未找到dxfs目录，创建示例目录...");
        std::fs::create_dir_all(dxf_dir)?;
    }

    // 获取DXF文件列表
    let dxf_files: Vec<_> = std::fs::read_dir(dxf_dir)?
        .filter_map(|entry| entry.ok())
        .filter(|entry| {
            let path = entry.path();
            path.extension().map_or(false, |ext| ext.eq_ignore_ascii_case("dxf"))
        })
        .map(|entry| entry.path())
        .collect();

    if dxf_files.is_empty() {
        println!("未找到DXF文件，请将DXF文件放入dxfs目录中");
        return Ok(());
    }

    println!("找到 {} 个DXF文件\n", dxf_files.len());

    // 创建优化的座位识别器
    let recognizer = OptimizedSeatingRecognizer::new(
        0.1,  // min_radius: 0.1m
        0.8,  // max_radius: 0.8m
        3,    // min_seats_per_array: 至少3个座位构成一个阵列
        0.2,  // spacing_tolerance: 0.2m间距容差
        0.5,  // clustering_epsilon: 0.5m聚类半径
    );

    // 遍历所有DXF文件
    for (i, dxf_file) in dxf_files.iter().enumerate() {
        println!("处理文件 {}: {}\n", i + 1, dxf_file.display());

        // 解析DXF文件
        match analyze_dxf_with_subprocess(dxf_file.to_str().unwrap()) {
            Ok(analysis_data) => {
                println!("  ✓ 成功加载文档，包含 {} 个图层", get_unique_layers(&analysis_data).len());

                // 使用优化的算法识别座位阵列
                match recognizer.recognize_seating_arrays_from_analysis(&analysis_data, "building_components_mapping.json") {
                    Ok(arrays) => {
                        println!("  ✓ 识别到 {} 个座位阵列", arrays.len());

                        // 输出阵列统计信息
                        let stats = recognizer.get_statistics(&arrays);
                        println!("  └─ 总座位数: {}", stats.total_seats);
                        println!("  └─ 平均每阵列座位数: {:.1}", stats.average_seats_per_array);

                        // 按阵列类型统计
                        for (array_type, count) in &stats.array_types {
                            let type_name = match array_type {
                                ArrayType::Linear => "线性",
                                ArrayType::Rectangular => "矩形",
                                ArrayType::Circular => "圆形",
                                ArrayType::Cluster => "集群",
                                ArrayType::Custom => "自定义",
                            };
                            println!("  └─ {}: {} 个", type_name, count);
                        }

                        // 显示前几个阵列的详细信息
                        for (j, array) in arrays.iter().take(3).enumerate() {
                            let type_name = match &array.array_type {
                                ArrayType::Linear => "线性",
                                ArrayType::Rectangular => "矩形",
                                ArrayType::Circular => "圆形",
                                ArrayType::Cluster => "集群",
                                ArrayType::Custom => "自定义",
                            };

                            println!("    阵列 {}: {} - {} 个座位", j + 1, type_name, array.seats.len());
                            
                            if let Some(spacing) = array.spacing {
                                println!("      平均间距: {:.2}m", spacing);
                            }
                            
                            if let Some(alignment) = &array.alignment {
                                println!("      主要方向: ({:.2}, {:.2})", alignment.x, alignment.y);
                            }
                            
                            println!("      中心位置: ({:.2}, {:.2})", array.center.x, array.center.y);
                        }

                        if arrays.len() > 3 {
                            println!("    ... 还有 {} 个阵列未显示", arrays.len() - 3);
                        }
                    }
                    Err(e) => {
                        eprintln!("  ✗ 座位识别失败: {}", e);
                    }
                }
            }
            Err(e) => {
                eprintln!("  ✗ DXF解析失败: {}", e);
            }
        }

        println!(); // 空行分隔
    }

    println!("优化版座位阵列识别演示完成！");
    Ok(())
}

// 获取所有唯一图层名
fn get_unique_layers(data: &final_cad_lib::dxf_analysis::DxfAnalysisData) -> Vec<String> {
    let mut layers = std::collections::HashSet::new();

    for line in &data.lines {
        layers.insert(line.layer.clone());
    }
    for circle in &data.circles {
        layers.insert(circle.layer.clone());
    }
    for text in &data.texts {
        layers.insert(text.layer.clone());
    }
    for polyline in &data.polylines {
        layers.insert(polyline.layer.clone());
    }
    for arc in &data.arcs {
        layers.insert(arc.layer.clone());
    }

    layers.into_iter().collect()
}