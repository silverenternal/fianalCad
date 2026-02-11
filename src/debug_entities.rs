use final_cad_lib::dxf_analysis::{analyze_dxf_with_subprocess, DxfAnalysisData};
use final_cad_lib::features::component_mapper::ComponentMapping;

fn main() {
    println!("=== 调试报告厅3.dxf中的实体 ===\n");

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
                Err(e) => {
                    eprintln!("✗ 加载组件映射文件失败: {}", e);
                }
            }
        }
        Err(e) => {
            eprintln!("✗ 分析DXF文件失败: {}", e);
        }
    }

    println!("\n调试完成！");
}