//! 综合示例：展示凸包算法、柱子识别和交互式材质分配功能

use final_cad_lib::{DxfAnalysisData, analyze_dxf_with_subprocess, BoundaryDetector, InteractiveMaterialAssigner};
use std::env;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 获取命令行参数中的DXF文件路径
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("用法: {} <dxf_file_path>", args[0]);
        std::process::exit(1);
    }

    let dxf_path = &args[1];
    println!("正在分析DXF文件: {}", dxf_path);

    // 使用Python解析器分析DXF文件
    let analysis_data = analyze_dxf_with_subprocess(dxf_path)?;
    println!("DXF文件分析完成，共检测到:");
    println!("  - {} 条线", analysis_data.lines.len());
    println!("  - {} 个圆", analysis_data.circles.len());
    println!("  - {} 个多段线", analysis_data.polylines.len());
    println!("  - {} 个圆弧", analysis_data.arcs.len());
    println!("  - {} 个文本", analysis_data.texts.len());

    // 创建边界检测器并检测边界和柱子
    let mut detector = BoundaryDetector::new();
    
    // 设置柱子识别的半径阈值（可根据需要调整）
    detector.set_column_radius_threshold(150.0);
    
    detector.detect_from_dxf(&analysis_data);

    println!("\n边界检测结果:");
    println!("  - 凸包边界点数: {}", detector.convex_boundary.len());
    println!("  - 墙体元素数: {}", detector.walls.len());
    println!("  - 柱子总数: {}", detector.columns.len());
    println!("  - 内部柱子数: {}", detector.get_internal_columns().len());
    println!("  - 外部柱子数: {}", detector.get_external_columns().len());

    // 显示内部和外部柱子的信息
    println!("\n内部柱子详情:");
    for (i, column) in detector.get_internal_columns().into_iter().enumerate() {
        println!("  {}. 图层: {}, 位置: ({:.2}, {:.2}), 半径: {:.2}", 
                 i, column.layer, column.center.x, column.center.y, column.radius);
    }

    println!("\n外部柱子详情:");
    for (i, column) in detector.get_external_columns().into_iter().enumerate() {
        println!("  {}. 图层: {}, 位置: ({:.2}, {:.2}), 半径: {:.2}", 
                 i, column.layer, column.center.x, column.center.y, column.radius);
    }

    // 创建交互式材质分配器
    let mut assigner = InteractiveMaterialAssigner::new(detector);

    // 启动交互式材质分配
    assigner.start_interactive_assignment();

    // 获取更新后的检测器
    let final_detector = assigner.get_detector();

    println!("\n材质分配完成！最终统计:");
    let assigned_walls: usize = final_detector.walls.iter()
        .filter(|w| w.material.is_some())
        .count();
    let assigned_columns: usize = final_detector.columns.iter()
        .filter(|c| c.material.is_some())
        .count();

    println!("  - 已分配材质的墙体: {}/{}", assigned_walls, final_detector.walls.len());
    println!("  - 已分配材质的柱子: {}/{}", assigned_columns, final_detector.columns.len());

    // 输出分配结果摘要
    println!("\n墙体材质分配详情:");
    for (i, wall) in final_detector.walls.iter().enumerate() {
        if let Some(material) = &wall.material {
            println!("  {}. {}: {}", i, wall.layer, material);
        }
    }

    println!("\n柱子材质分配详情:");
    for (i, column) in final_detector.columns.iter().enumerate() {
        if let Some(material) = &column.material {
            println!("  {}. {}: {}", i, column.layer, material);
        }
    }

    Ok(())
}