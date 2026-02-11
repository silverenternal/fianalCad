use final_cad_lib::{BoundaryDetector, Column, Wall, DxfAnalysisData, LineEntity, CircleEntity};
use glam::DVec2;

fn main() {
    println!("=== CAD 边界和柱子识别演示 ===");
    
    // 创建边界检测器
    let mut detector = BoundaryDetector::new();
    
    // 设置柱子半径阈值
    detector.set_column_radius_threshold(100.0);
    
    // 创建示例DXF数据
    let mut dxf_data = DxfAnalysisData::default();
    
    // 添加墙体线
    dxf_data.lines.push(LineEntity {
        start: [0.0, 0.0],
        end: [100.0, 0.0],
        layer: "WALL-EXTERIOR".to_string(),
    });
    dxf_data.lines.push(LineEntity {
        start: [100.0, 0.0],
        end: [100.0, 100.0],
        layer: "WALL-EXTERIOR".to_string(),
    });
    dxf_data.lines.push(LineEntity {
        start: [100.0, 100.0],
        end: [0.0, 100.0],
        layer: "WALL-EXTERIOR".to_string(),
    });
    dxf_data.lines.push(LineEntity {
        start: [0.0, 100.0],
        end: [0.0, 0.0],
        layer: "WALL-EXTERIOR".to_string(),
    });
    
    // 添加内部墙体
    dxf_data.lines.push(LineEntity {
        start: [20.0, 20.0],
        end: [80.0, 20.0],
        layer: "WALL-INTERIOR".to_string(),
    });
    dxf_data.lines.push(LineEntity {
        start: [20.0, 80.0],
        end: [80.0, 80.0],
        layer: "WALL-INTERIOR".to_string(),
    });
    
    // 添加柱子
    dxf_data.circles.push(CircleEntity {
        center: [10.0, 10.0],
        radius: 15.0,
        layer: "COLUMN-STEEL".to_string(),
    });
    dxf_data.circles.push(CircleEntity {
        center: [90.0, 10.0],
        radius: 15.0,
        layer: "COLUMN-STEEL".to_string(),
    });
    dxf_data.circles.push(CircleEntity {
        center: [10.0, 90.0],
        radius: 15.0,
        layer: "COLUMN-STEEL".to_string(),
    });
    dxf_data.circles.push(CircleEntity {
        center: [90.0, 90.0],
        radius: 15.0,
        layer: "COLUMN-STEEL".to_string(),
    });
    
    // 添加一些内部柱子
    dxf_data.circles.push(CircleEntity {
        center: [30.0, 30.0],
        radius: 12.0,
        layer: "COLUMN-CONCRETE".to_string(),
    });
    dxf_data.circles.push(CircleEntity {
        center: [70.0, 70.0],
        radius: 12.0,
        layer: "COLUMN-CONCRETE".to_string(),
    });
    
    // 添加一个非柱子的圆形（例如管道）
    dxf_data.circles.push(CircleEntity {
        center: [50.0, 50.0],
        radius: 5.0,  // 小半径但不是柱子图层
        layer: "PIPE-HVAC".to_string(),
    });
    
    println!("开始检测边界和柱子...");
    detector.detect_from_dxf(&dxf_data);
    
    println!("检测完成！");
    println!("凸包边界点数: {}", detector.convex_boundary.len());
    println!("墙体元素数: {}", detector.walls.len());
    println!("柱子总数: {}", detector.columns.len());
    println!("内部柱子数: {}", detector.get_internal_columns().len());
    println!("外部柱子数: {}", detector.get_external_columns().len());
    
    // 显示墙体信息
    println!("\n墙体详情:");
    for (i, wall) in detector.walls.iter().enumerate() {
        println!("  {}. {} - ({:.1},{:.1}) 到 ({:.1},{:.1})", 
                 i, wall.layer, wall.start.x, wall.start.y, wall.end.x, wall.end.y);
    }
    
    // 显示柱子信息
    println!("\n柱子详情:");
    for (i, column) in detector.columns.iter().enumerate() {
        let position = if detector.is_point_inside_boundary(&column.center) {
            "内部"
        } else {
            "外部"
        };
        println!("  {}. {} - 位置({:.1},{:.1}), 半径:{:.1}, 区域:{}", 
                 i, column.layer, column.center.x, column.center.y, column.radius, position);
    }
    
    // 演示材质分配
    println!("\n演示材质分配:");
    if !detector.columns.is_empty() {
        detector.set_column_material(0, "Q345 Steel".to_string());
        detector.set_column_material(1, "C30 Concrete".to_string());
        println!("  已为前两根柱子分配材质");
    }
    
    if !detector.walls.is_empty() {
        detector.set_wall_material(0, "Brick Masonry".to_string());
        detector.set_wall_material(1, "Concrete Block".to_string());
        println!("  已为前两面墙体分配材质");
    }
    
    // 显示分配结果
    println!("\n材质分配结果:");
    println!("  柱子中已分配材质的数量: {}/{}", 
             detector.columns.iter().filter(|c| c.material.is_some()).count(), 
             detector.columns.len());
    println!("  墙体中已分配材质的数量: {}/{}", 
             detector.walls.iter().filter(|w| w.material.is_some()).count(), 
             detector.walls.len());
             
    if detector.columns.iter().any(|c| c.material.is_some()) {
        println!("  柱子材质详情:");
        for (i, column) in detector.columns.iter().enumerate() {
            if let Some(ref material) = column.material {
                println!("    {}. {}: {}", i, column.layer, material);
            }
        }
    }
    
    if detector.walls.iter().any(|w| w.material.is_some()) {
        println!("  墙体材质详情:");
        for (i, wall) in detector.walls.iter().enumerate() {
            if let Some(ref material) = wall.material {
                println!("    {}. {}: {}", i, wall.layer, material);
            }
        }
    }
    
    println!("\n演示完成！");
}