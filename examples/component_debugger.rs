use final_cad_lib::dxf_analysis::{analyze_dxf_with_subprocess, DxfAnalysisData};
use final_cad_lib::features::component_mapper::ComponentMapping;
use std::env;

fn main() {
    println!("=== 组件调试工具 ===\n");

    // 获取命令行参数
    let args: Vec<String> = env::args().collect();
    let show_only_furniture = if args.len() > 1 && args[1] == "--furniture" { true } else { false };

    let dxf_file = "dxfs/报告厅3.dxf";

    // 使用Python解析器分析DXF文件
    match analyze_dxf_with_subprocess(dxf_file) {
        Ok(analysis_data) => {
            println!("✓ 成功加载文档\n");

            // 加载组件映射文件
            let mapping_path = "building_components_mapping.json";
            match ComponentMapping::load_from_file(mapping_path) {
                Ok(mapping) => {
                    println!("✓ 成功加载组件映射文件\n");

                    if show_only_furniture {
                        // 仅显示家具统计
                        furniture_statistics(&analysis_data, &mapping);
                    } else {
                        // 显示所有实体及其映射
                        all_entities_with_mapping(&analysis_data, &mapping);
                    }
                }
                Err(e) => {
                    eprintln!("✗ 加载组件映射文件失败: {}", e);
                    
                    if show_only_furniture {
                        // 使用传统关键词匹配方法统计家具
                        traditional_furniture_search(&analysis_data);
                    } else {
                        // 显示所有实体但不使用映射
                        all_entities_without_mapping(&analysis_data);
                    }
                }
            }
        }
        Err(e) => {
            eprintln!("✗ 分析DXF文件失败: {}", e);
        }
    }

    println!("\n调试完成！");
}

// 显示所有实体及其映射
fn all_entities_with_mapping(analysis_data: &DxfAnalysisData, mapping: &ComponentMapping) {
    // 检查所有圆形实体及其映射
    println!("圆形实体及其映射:");
    for circle in &analysis_data.circles {
        if let Some(component) = mapping.match_layer_to_component(&circle.layer) {
            let component_name = component.chinese_name.clone();
            let is_seat = component_name.contains("家具") || component_name.contains("椅");

            println!("  图层: {}, 组件名称: \"{}\", 是座位: {}, 位置: ({:.2}, {:.2}), 半径: {:.2}",
                circle.layer, component_name, is_seat, circle.center[0], circle.center[1], circle.radius);
        } else {
            println!("  图层: {}, 未映射, 位置: ({:.2}, {:.2}), 半径: {:.2}",
                circle.layer, circle.center[0], circle.center[1], circle.radius);
        }
    }

    // 检查所有线段实体及其映射
    println!("\n线段实体及其映射:");
    for line in &analysis_data.lines {
        if let Some(component) = mapping.match_layer_to_component(&line.layer) {
            let component_name = component.chinese_name.clone();
            let is_seat = component_name.contains("家具") || component_name.contains("椅");

            println!("  图层: {}, 组件名称: \"{}\", 是座位: {}, 起点: ({:.2}, {:.2}), 终点: ({:.2}, {:.2})",
                line.layer, component_name, is_seat, line.start[0], line.start[1], line.end[0], line.end[1]);
        } else {
            println!("  图层: {}, 未映射, 起点: ({:.2}, {:.2}), 终点: ({:.2}, {:.2})",
                line.layer, line.start[0], line.start[1], line.end[0], line.end[1]);
        }
    }

    // 检查所有文本实体及其映射
    println!("\n文本实体及其映射:");
    for text in &analysis_data.texts {
        if let Some(component) = mapping.match_layer_to_component(&text.layer) {
            let component_name = component.chinese_name.clone();
            let is_seat = component_name.contains("家具") || component_name.contains("椅");

            println!("  图层: {}, 组件名称: \"{}\", 是座位: {}, 内容: \"{}\", 位置: ({:.2}, {:.2})",
                text.layer, component_name, is_seat, text.content, text.insert[0], text.insert[1]);
        } else {
            println!("  图层: {}, 未映射, 内容: \"{}\", 位置: ({:.2}, {:.2})",
                text.layer, text.content, text.insert[0], text.insert[1]);
        }
    }

    // 检查所有多段线实体及其映射
    println!("\n多段线实体及其映射:");
    for polyline in &analysis_data.polylines {
        if let Some(component) = mapping.match_layer_to_component(&polyline.layer) {
            let component_name = component.chinese_name.clone();
            let is_seat = component_name.contains("家具") || component_name.contains("椅");

            println!("  图层: {}, 组件名称: \"{}\", 是座位: {}, 点数: {}, 第一点: ({:.2}, {:.2})",
                polyline.layer, component_name, is_seat, polyline.points.len(),
                if !polyline.points.is_empty() { polyline.points[0][0] } else { 0.0 },
                if !polyline.points.is_empty() { polyline.points[0][1] } else { 0.0 });
        } else {
            println!("  图层: {}, 未映射, 点数: {}, 第一点: ({:.2}, {:.2})",
                polyline.layer, polyline.points.len(),
                if !polyline.points.is_empty() { polyline.points[0][0] } else { 0.0 },
                if !polyline.points.is_empty() { polyline.points[0][1] } else { 0.0 });
        }
    }

    // 检查所有弧形实体及其映射
    println!("\n弧形实体及其映射:");
    for arc in &analysis_data.arcs {
        if let Some(component) = mapping.match_layer_to_component(&arc.layer) {
            let component_name = component.chinese_name.clone();
            let is_seat = component_name.contains("家具") || component_name.contains("椅");

            println!("  图层: {}, 组件名称: \"{}\", 是座位: {}, 位置: ({:.2}, {:.2}), 半径: {:.2}",
                arc.layer, component_name, is_seat, arc.center[0], arc.center[1], arc.radius);
        } else {
            println!("  图层: {}, 未映射, 位置: ({:.2}, {:.2}), 半径: {:.2}",
                arc.layer, arc.center[0], arc.center[1], arc.radius);
        }
    }
}

// 显示所有实体但不使用映射
fn all_entities_without_mapping(analysis_data: &DxfAnalysisData) {
    // 检查所有圆形实体
    println!("圆形实体:");
    for circle in &analysis_data.circles {
        println!("  图层: {}, 位置: ({:.2}, {:.2}), 半径: {:.2}",
            circle.layer, circle.center[0], circle.center[1], circle.radius);
    }

    // 检查所有线段实体
    println!("\n线段实体:");
    for line in &analysis_data.lines {
        println!("  图层: {}, 起点: ({:.2}, {:.2}), 终点: ({:.2}, {:.2})",
            line.layer, line.start[0], line.start[1], line.end[0], line.end[1]);
    }

    // 检查所有文本实体
    println!("\n文本实体:");
    for text in &analysis_data.texts {
        println!("  图层: {}, 内容: \"{}\", 位置: ({:.2}, {:.2})",
            text.layer, text.content, text.insert[0], text.insert[1]);
    }

    // 检查所有多段线实体
    println!("\n多段线实体:");
    for polyline in &analysis_data.polylines {
        println!("  图层: {}, 点数: {}, 第一点: ({:.2}, {:.2})",
            polyline.layer, polyline.points.len(),
            if !polyline.points.is_empty() { polyline.points[0][0] } else { 0.0 },
            if !polyline.points.is_empty() { polyline.points[0][1] } else { 0.0 });
    }

    // 检查所有弧形实体
    println!("\n弧形实体:");
    for arc in &analysis_data.arcs {
        println!("  图层: {}, 位置: ({:.2}, {:.2}), 半径: {:.2}",
            arc.layer, arc.center[0], arc.center[1], arc.radius);
    }
}

// 统计家具
fn furniture_statistics(analysis_data: &DxfAnalysisData, mapping: &ComponentMapping) {
    // 统计所有实体类型
    let mut entity_counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();

    // 检查所有圆形实体及其映射
    for circle in &analysis_data.circles {
        if let Some(component) = mapping.match_layer_to_component(&circle.layer) {
            let component_name = component.chinese_name.clone();
            *entity_counts.entry(component_name).or_insert(0) += 1;
        } else {
            *entity_counts.entry(format!("未映射图层: {}", circle.layer)).or_insert(0) += 1;
        }
    }

    // 检查所有线段实体及其映射
    for line in &analysis_data.lines {
        if let Some(component) = mapping.match_layer_to_component(&line.layer) {
            let component_name = component.chinese_name.clone();
            *entity_counts.entry(component_name).or_insert(0) += 1;
        } else {
            *entity_counts.entry(format!("未映射图层: {}", line.layer)).or_insert(0) += 1;
        }
    }

    // 检查所有文本实体及其映射
    for text in &analysis_data.texts {
        if let Some(component) = mapping.match_layer_to_component(&text.layer) {
            let component_name = component.chinese_name.clone();
            *entity_counts.entry(component_name).or_insert(0) += 1;
        } else {
            *entity_counts.entry(format!("未映射图层: {}", text.layer)).or_insert(0) += 1;
        }
    }

    // 检查所有多段线实体及其映射
    for polyline in &analysis_data.polylines {
        if let Some(component) = mapping.match_layer_to_component(&polyline.layer) {
            let component_name = component.chinese_name.clone();
            *entity_counts.entry(component_name).or_insert(0) += 1;
        } else {
            *entity_counts.entry(format!("未映射图层: {}", polyline.layer)).or_insert(0) += 1;
        }
    }

    // 检查所有弧形实体及其映射
    for arc in &analysis_data.arcs {
        if let Some(component) = mapping.match_layer_to_component(&arc.layer) {
            let component_name = component.chinese_name.clone();
            *entity_counts.entry(component_name).or_insert(0) += 1;
        } else {
            *entity_counts.entry(format!("未映射图层: {}", arc.layer)).or_insert(0) += 1;
        }
    }

    println!("各组件类型的实体数量:");
    for (component_name, count) in &entity_counts {
        println!("  {}: {}", component_name, count);

        // 特别关注家具相关的组件
        if is_furniture_component(component_name) {
            println!("    → 这些实体将被识别为椅子");
        }
    }

    // 计算家具实体总数
    let furniture_count: usize = entity_counts.iter()
        .filter(|(name, _)| is_furniture_component(name))
        .map(|(_, count)| count)
        .sum();
    println!("\n总计家具实体数量: {}", furniture_count);
}

// 使用传统关键词匹配方法搜索家具
fn traditional_furniture_search(analysis_data: &DxfAnalysisData) {
    let mut furniture_count = 0;

    // 检查所有圆形实体
    for circle in &analysis_data.circles {
        if is_furniture_layer(&circle.layer) {
            // 检查圆是否符合座位尺寸
            if circle.radius >= 0.1 && circle.radius <= 0.8 { // 0.1m 到 0.8m 半径
                furniture_count += 1;
                println!("  圆形家具: 图层={}, 位置=({:.2}, {:.2}), 半径={:.2}",
                    circle.layer, circle.center[0], circle.center[1], circle.radius);
            }
        }
    }

    // 检查所有线段实体
    for line in &analysis_data.lines {
        if is_furniture_layer(&line.layer) {
            let length = ((line.start[0] - line.end[0]).powi(2) + (line.start[1] - line.end[1]).powi(2)).sqrt();
            if length >= 0.2 && length <= 1.6 { // 0.2m 到 1.6m 长度
                furniture_count += 1;
                println!("  线段家具: 图层={}, 长度={:.2}, 起点=({:.2}, {:.2}), 终点=({:.2}, {:.2})",
                    line.layer, length, line.start[0], line.start[1], line.end[0], line.end[1]);
            }
        }
    }

    // 检查所有文本实体
    for text in &analysis_data.texts {
        if is_furniture_layer(&text.layer) {
            furniture_count += 1;
            println!("  文本家具: 图层={}, 内容=\"{}\", 位置=({:.2}, {:.2})",
                text.layer, text.content, text.insert[0], text.insert[1]);
        }
    }

    println!("\n总计家具实体数量: {}", furniture_count);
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
    component_name.contains("FURN")
}

// 检查图层是否为家具图层
fn is_furniture_layer(layer_name: &str) -> bool {
    let lower_layer = layer_name.to_lowercase();
    lower_layer.contains("furn") ||
    lower_layer.contains("seat") ||
    lower_layer.contains("chair")
}