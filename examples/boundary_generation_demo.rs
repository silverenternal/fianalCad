//! 边界生成演示程序
//! 
//! 展示如何使用新的边界生成算法从DXF数据生成边界

use final_cad_lib::dxf_analysis::{DxfAnalysisData, LineEntity};
use final_cad_lib::algorithms::boundary_generator::{BoundaryGenerator, BoundaryValidator};

fn main() {
    println!("=== CAD/PDF图纸边界生成演示 ===\n");

    // 创建一个简单的矩形DXF数据用于演示
    let mut dxf_data = DxfAnalysisData::default();
    
    // 添加一个矩形的四条边
    dxf_data.lines.push(LineEntity {
        start: [0.0, 0.0],
        end: [100.0, 0.0],
        layer: "WALL".to_string(),
    });
    
    dxf_data.lines.push(LineEntity {
        start: [100.0, 0.0],
        end: [100.0, 80.0],
        layer: "WALL".to_string(),
    });
    
    dxf_data.lines.push(LineEntity {
        start: [100.0, 80.0],
        end: [0.0, 80.0],
        layer: "WALL".to_string(),
    });
    
    dxf_data.lines.push(LineEntity {
        start: [0.0, 80.0],
        end: [0.0, 0.0],
        layer: "WALL".to_string(),
    });

    println!("输入的几何实体:");
    println!("- 线段数量: {}", dxf_data.lines.len());
    for (i, line) in dxf_data.lines.iter().enumerate() {
        println!("  {}. 从 ({}, {}) 到 ({}, {})", 
                 i + 1, line.start[0], line.start[1], line.end[0], line.end[1]);
    }
    println!();

    // 创建边界生成器并生成边界
    let generator = BoundaryGenerator::new();
    let boundary_result = generator.generate_boundary(&dxf_data);

    println!("生成的边界结果:");
    println!("- 外边界点数: {}", boundary_result.outer_boundary.len());
    println!("- 洞的数量: {}", boundary_result.holes.len());
    println!("- 总共找到的环: {}", boundary_result.statistics.total_loops_found);
    println!("- 外边界总点数: {}", boundary_result.statistics.outer_boundary_points);
    println!("- 所有洞的总点数: {}", boundary_result.statistics.total_hole_points);
    println!();

    // 验证生成的边界
    println!("边界验证结果:");
    let is_closed = BoundaryValidator::is_closed(&boundary_result.outer_boundary, 1.0);
    println!("- 外边界是否闭合: {}", is_closed);
    
    if !boundary_result.outer_boundary.is_empty() {
        let is_oriented_correctly = BoundaryValidator::validate_orientation(&boundary_result.outer_boundary, false);
        println!("- 外边界方向是否正确(逆时针): {}", is_oriented_correctly);
    }
    
    let has_self_intersections = BoundaryValidator::has_self_intersections(&boundary_result.outer_boundary);
    println!("- 外边界是否有自相交: {}", !has_self_intersections);
    println!();

    // 打印外边界点
    println!("外边界点序列:");
    for (i, point) in boundary_result.outer_boundary.iter().enumerate() {
        println!("  {}: ({:.2}, {:.2})", i, point.x, point.y);
    }
    
    if !boundary_result.holes.is_empty() {
        println!("\n洞边界点序列:");
        for (hole_idx, hole) in boundary_result.holes.iter().enumerate() {
            println!("  洞 {}: {} 个点", hole_idx, hole.len());
            for (i, point) in hole.iter().enumerate() {
                println!("    {}: ({:.2}, {:.2})", i, point.x, point.y);
            }
        }
    }

    println!("\n=== 边界生成演示完成 ===");
}