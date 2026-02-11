use final_cad_lib::dxf_analysis::{analyze_dxf_with_subprocess};
use std::path::Path;
use std::collections::HashMap;

fn main() {
    println!("=== 分析DXF文件中的图层信息 ===\n");
    
    let dxf_path = Path::new("dxfs/会议室1.dxf");
    
    match analyze_dxf_with_subprocess(dxf_path) {
        Ok(dxf_data) => {
            println!("成功加载DXF文件:");
            println!("  - 总线条数: {}", dxf_data.lines.len());
            println!("  - 总图层数: {}", dxf_data.lines.iter().map(|l| &l.layer).collect::<std::collections::HashSet<_>>().len());
            
            // 统计各图层的线条数量
            let mut layer_counts = HashMap::new();
            for line in &dxf_data.lines {
                *layer_counts.entry(line.layer.clone()).or_insert(0) += 1;
            }
            
            println!("\n图层统计:");
            for (layer, count) in &layer_counts {
                println!("  图层 '{}': {} 条线", layer, count);
            }
            
            println!("\n图层名称分析:");
            for layer in layer_counts.keys() {
                println!("  - 图层名: '{}'", layer);
                
                let lower_layer = layer.to_lowercase();
                let mut keywords = Vec::new();
                
                if lower_layer.contains("wall") { keywords.push("墙体"); }
                if lower_layer.contains("door") { keywords.push("门"); }
                if lower_layer.contains("window") { keywords.push("窗户"); }
                if lower_layer.contains("col") || lower_layer.contains("pillar") { keywords.push("柱子"); }
                if lower_layer.contains("furn") || lower_layer.contains("家具") { keywords.push("家具"); }
                if lower_layer.contains("text") || lower_layer.contains("标注") { keywords.push("文字/标注"); }
                
                if !keywords.is_empty() {
                    println!("    → 可能的含义: {}", keywords.join(", "));
                } else {
                    println!("    → 未知类型");
                }
            }
            
            // 按图层显示一些线条信息
            println!("\n各图层的线条详情:");
            for (layer, count) in &layer_counts {
                println!("\n图层 '{}' ({} 条线):", layer, count);
                
                let lines_in_layer: Vec<_> = dxf_data.lines.iter()
                    .filter(|line| line.layer == *layer)
                    .take(3)  // 只显示前3条
                    .collect();
                
                for (i, line) in lines_in_layer.iter().enumerate() {
                    let length = ((line.end[0] - line.start[0]).powi(2) + (line.end[1] - line.start[1]).powi(2)).sqrt();
                    println!("  {}: 长度 {:.2}, ({:.2},{:.2}) -> ({:.2},{:.2})", 
                             i, length,
                             line.start[0], line.start[1],
                             line.end[0], line.end[1]);
                }
                
                if *count > 3 {
                    println!("  ... 还有 {} 条线", count - 3);
                }
            }
        },
        Err(e) => {
            eprintln!("加载DXF文件失败: {}", e);
        }
    }
}