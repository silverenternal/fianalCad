use final_cad_lib::visualization::universal_visualizer::UniversalVisualizer;
use final_cad_lib::dxf_analysis::{analyze_dxf_with_subprocess, DxfAnalysisData};
use final_cad_lib::features::component_mapper::ComponentMapping;
use std::fs;
use std::path::Path;
use clap::Parser;

#[derive(Parser)]
#[clap(name = "finalCAD", version = "1.0", about = "通用CAD实体识别和可视化工具")]
struct Args {
    /// 指定要处理的DXF文件路径
    #[clap(value_parser)]
    dxf_file: String,

    /// 输出图像文件路径 (可选)
    #[clap(short, long)]
    output: Option<String>,

    /// 是否生成可视化图像
    #[clap(long, default_value_t = false)]
    no_visualize: bool,
}

fn main() {
    println!("=== 通用CAD实体识别和可视化工具（Python解析器版本）===\n");

    let args = Args::parse();

    // 检查DXF文件是否存在
    let dxf_path = Path::new(&args.dxf_file);
    if !dxf_path.exists() {
        eprintln!("错误: 文件 '{}' 不存在", args.dxf_file);
        return;
    }

    println!("处理文件: {}", args.dxf_file);

    // 使用Python解析器分析DXF文件
    match analyze_dxf_with_subprocess(&args.dxf_file) {
        Ok(analysis_data) => {
            println!("✓ 成功加载文档\n");

            // 加载组件映射文件
            let mapping_path = "building_components_mapping.json";
            match ComponentMapping::load_from_file(mapping_path) {
                Ok(mapping) => {
                    println!("✓ 成功加载组件映射文件\n");

                    // 按组件类型分组实体
                    let grouped_entities = group_entities_by_component(&analysis_data, &mapping);

                    // 输出实体信息
                    println!("实体分析结果:");
                    for (component_name, entities) in grouped_entities {
                        if !entities.is_empty() {
                            print!("{}: {}: (", component_name, entities.len());
                            for (i, entity_info) in entities.iter().enumerate() {
                                print!("{:?}", entity_info.position);
                                if i < entities.len() - 1 {
                                    print!(", ");
                                }
                            }
                            println!(")");
                        }
                    }
                    println!();

                    // 如果需要生成可视化图像
                    if !args.no_visualize {
                        let output_path = if let Some(output) = args.output {
                            output
                        } else {
                            format!("output_images/{}_universal_visualization.png",
                                   dxf_path.file_stem().unwrap().to_str().unwrap())
                        };

                        // 创建输出目录
                        let output_dir = Path::new(&output_path).parent().unwrap();
                        if !output_dir.exists() {
                            fs::create_dir_all(output_dir).unwrap();
                        }

                        // 创建通用可视化器并生成图像
                        let visualizer = UniversalVisualizer::new(800, 600);
                        match visualizer.visualize_dxf_file(&args.dxf_file, &output_path, Some("building_components_mapping.json")) {
                            Ok(_) => {
                                println!("✓ 可视化图像已保存至: {}", output_path);
                            }
                            Err(e) => {
                                println!("✗ 生成可视化图像失败: {}", e);
                            }
                        }
                    }
                }
                Err(e) => {
                    eprintln!("✗ 加载组件映射文件失败: {}", e);
                }
            }
        }
        Err(e) => {
            eprintln!("✗ 分析DXF文件失败: {}", e);
        }
    }

    println!("\nCAD实体识别完成！");
}

// 按组件类型分组实体
fn group_entities_by_component(analysis_data: &DxfAnalysisData, mapping: &ComponentMapping) -> std::collections::HashMap<String, Vec<EntityInfo>> {
    let mut grouped: std::collections::HashMap<String, Vec<EntityInfo>> = std::collections::HashMap::new();

    // 处理圆形实体
    for circle in &analysis_data.circles {
        if let Some(component) = mapping.match_layer_to_component(&circle.layer) {
            let mut component_name = component.chinese_name.clone();

            // 根据组件名称进一步细分实体类型
            if is_furniture_component(&component_name) {
                component_name = "椅子".to_string();
            } else if component_name.contains("墙") || component_name.contains("墙体") {
                component_name = "墙体".to_string();
            } else if component_name.contains("门") {
                component_name = "门".to_string();
            } else if component_name.contains("窗") {
                component_name = "窗".to_string();
            }

            let entity_info = EntityInfo {
                position: (circle.center[0], circle.center[1]),
                radius: circle.radius,
            };
            grouped.entry(component_name).or_insert_with(Vec::new).push(entity_info);
        }
    }

    // 处理线段实体
    for line in &analysis_data.lines {
        if let Some(component) = mapping.match_layer_to_component(&line.layer) {
            let mut component_name = component.chinese_name.clone();

            // 根据组件名称进一步细分实体类型
            if is_furniture_component(&component_name) {
                component_name = "椅子".to_string();
            } else if component_name.contains("墙") || component_name.contains("墙体") {
                component_name = "墙体".to_string();
            } else if component_name.contains("门") {
                component_name = "门".to_string();
            } else if component_name.contains("窗") {
                component_name = "窗".to_string();
            }

            // 使用线段中点作为位置
            let mid_x = (line.start[0] + line.end[0]) / 2.0;
            let mid_y = (line.start[1] + line.end[1]) / 2.0;
            let entity_info = EntityInfo {
                position: (mid_x, mid_y),
                radius: ((line.start[0] - line.end[0]).powi(2) + (line.start[1] - line.end[1]).powi(2)).sqrt() / 2.0,
            };
            grouped.entry(component_name).or_insert_with(Vec::new).push(entity_info);
        }
    }

    // 处理文本实体
    for text in &analysis_data.texts {
        if let Some(component) = mapping.match_layer_to_component(&text.layer) {
            let mut component_name = component.chinese_name.clone();

            // 根据组件名称进一步细分实体类型
            if is_furniture_component(&component_name) {
                component_name = "椅子".to_string();
            } else if component_name.contains("墙") || component_name.contains("墙体") {
                component_name = "墙体".to_string();
            } else if component_name.contains("门") {
                component_name = "门".to_string();
            } else if component_name.contains("窗") {
                component_name = "窗".to_string();
            }

            let entity_info = EntityInfo {
                position: (text.insert[0], text.insert[1]),
                radius: 0.3, // 默认半径
            };
            grouped.entry(component_name).or_insert_with(Vec::new).push(entity_info);
        }
    }

    // 处理多段线实体
    for polyline in &analysis_data.polylines {
        if let Some(component) = mapping.match_layer_to_component(&polyline.layer) {
            let mut component_name = component.chinese_name.clone();

            // 根据组件名称进一步细分实体类型
            if is_furniture_component(&component_name) {
                component_name = "椅子".to_string();
            } else if component_name.contains("墙") || component_name.contains("墙体") {
                component_name = "墙体".to_string();
            } else if component_name.contains("门") {
                component_name = "门".to_string();
            } else if component_name.contains("窗") {
                component_name = "窗".to_string();
            }

            if !polyline.points.is_empty() {
                let first_point = &polyline.points[0];
                let entity_info = EntityInfo {
                    position: (first_point[0], first_point[1]),
                    radius: 0.5, // 默认半径
                };
                grouped.entry(component_name).or_insert_with(Vec::new).push(entity_info);
            }
        }
    }

    // 处理弧形实体
    for arc in &analysis_data.arcs {
        if let Some(component) = mapping.match_layer_to_component(&arc.layer) {
            let mut component_name = component.chinese_name.clone();

            // 根据组件名称进一步细分实体类型
            if is_furniture_component(&component_name) {
                component_name = "椅子".to_string();
            } else if component_name.contains("墙") || component_name.contains("墙体") {
                component_name = "墙体".to_string();
            } else if component_name.contains("门") {
                component_name = "门".to_string();
            } else if component_name.contains("窗") {
                component_name = "窗".to_string();
            }

            let entity_info = EntityInfo {
                position: (arc.center[0], arc.center[1]),
                radius: arc.radius,
            };
            grouped.entry(component_name).or_insert_with(Vec::new).push(entity_info);
        }
    }

    grouped
}

// 判断组件是否为家具类型
fn is_furniture_component(component_name: &str) -> bool {
    component_name.contains("家具") ||
    component_name.contains("椅") ||
    component_name.contains("桌子") ||
    component_name.contains("凳子") ||
    component_name.contains("沙发") ||
    component_name.contains("会议桌") ||
    component_name.contains("讲台") ||
    component_name.contains("活动家具") ||
    component_name.contains("通用家具") ||
    component_name.contains("办公椅") ||
    component_name.contains("座椅") ||
    component_name.contains("椅子") ||
    component_name.contains("FURN") ||
    (component_name.contains("家具") && (component_name.contains("固定") || component_name.contains("移动")))
}

// 实体信息结构
#[derive(Debug)]
struct EntityInfo {
    position: (f64, f64),
    radius: f64,
}