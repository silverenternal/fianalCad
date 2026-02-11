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
    detector.detect_from_dxf(&analysis_data);
    
    println!("\n边界检测结果:");
    println!("  - 凸包边界点数: {}", detector.convex_boundary.len());
    println!("  - 墙体元素数: {}", detector.walls.len());
    println!("  - 柱子总数: {}", detector.columns.len());
    println!("  - 内部柱子数: {}", detector.get_internal_columns().len());
    println!("  - 外部柱子数: {}", detector.get_external_columns().len());
    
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
    
    Ok(())
}