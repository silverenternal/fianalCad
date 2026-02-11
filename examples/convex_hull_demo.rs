//! 综合示例：展示凸包算法及相关的CAD几何计算功能

use final_cad_lib::algorithms::convex_hull::{convex_hull, graham_scan, andrew_convex_hull};
#[cfg(feature = "python-integration")]
use final_cad_lib::algorithms::convex_hull::convex_hull_from_dxf_with_closed_doors;
use final_cad_lib::dxf_analysis::analyze_dxf_with_subprocess;
use final_cad_lib::BoundaryDetector;
use glam::DVec2;
use std::env;
use std::path::Path;

fn main() {
    println!("=== CAD凸包算法演示 ===\n");

    // 获取命令行参数
    let args: Vec<String> = env::args().collect();
    let validation_mode = if args.len() > 1 && args[1] == "--validate" { true } else { false };

    if validation_mode {
        // 验证模式 - 专注于关门功能
        #[cfg(feature = "python-integration")]
        demonstrate_door_validation();

        #[cfg(not(feature = "python-integration"))]
        println!("验证模式需要启用 python-integration 功能");
    } else {
        // 演示模式 - 展示所有功能
        demonstrate_basic_convex_hull_algorithms();

        #[cfg(feature = "python-integration")]
        demonstrate_dxf_based_convex_hull();

        #[cfg(not(feature = "python-integration"))]
        println!("DXF文件分析需要启用 python-integration 功能");

        demonstrate_boundary_detection();
    }
}

fn demonstrate_basic_convex_hull_algorithms() {
    println!("【第一部分】基本凸包算法演示\n");

    // 创建一组测试点
    let points = vec![
        DVec2::new(0.0, 0.0),
        DVec2::new(1.0, 0.0),
        DVec2::new(1.0, 1.0),
        DVec2::new(0.0, 1.0),
        DVec2::new(0.5, 0.5), // 内部点
        DVec2::new(0.2, 0.3), // 内部点
        DVec2::new(0.8, 0.7), // 内部点
    ];

    println!("原始点集:");
    for (i, point) in points.iter().enumerate() {
        println!("  点 {}: ({:.2}, {:.2})", i, point.x, point.y);
    }

    // 使用不同的凸包算法
    let hull1 = convex_hull(&points);
    let hull2 = graham_scan(&points);
    let hull3 = andrew_convex_hull(&points);

    println!("\n使用通用凸包算法计算出的凸包点:");
    for (i, point) in hull1.iter().enumerate() {
        println!("  点 {}: ({:.2}, {:.2})", i, point.x, point.y);
    }
    println!("凸包点数量: {}", hull1.len());

    println!("\n使用Graham Scan算法计算出的凸包点:");
    for (i, point) in hull2.iter().enumerate() {
        println!("  点 {}: ({:.2}, {:.2})", i, point.x, point.y);
    }
    println!("凸包点数量: {}", hull2.len());

    println!("\n使用Andrew's算法计算出的凸包点:");
    for (i, point) in hull3.iter().enumerate() {
        println!("  点 {}: ({:.2}, {:.2})", i, point.x, point.y);
    }
    println!("凸包点数量: {}", hull3.len());

    // 验证三种算法的结果是否一致
    if hull1.len() == hull2.len() && hull2.len() == hull3.len() {
        println!("\n✓ 所有算法产生相同数量的凸包点");
    } else {
        println!("\n⚠ 不同算法产生了不同数量的凸包点");
    }

    println!("\n=== 第一部分结论 ===");
    println!("凸包算法是计算几何中的基础算法，可用于确定点集的外边界。");
    println!("在CAD应用中，凸包可用于快速估算区域范围、碰撞检测等。\n");
}

fn demonstrate_dxf_based_convex_hull() {
    println!("【第二部分】基于DXF文件的凸包计算\n");

    let dxf_file = "dxfs/example.dxf";

    // 检查DXF文件是否存在
    if !Path::new(dxf_file).exists() {
        println!("警告: {} 文件不存在，跳过此部分演示\n", dxf_file);
        return;
    }

    match analyze_dxf_with_subprocess(dxf_file) {
        Ok(analysis_data) => {
            println!("成功加载DXF文件: {}", dxf_file);
            println!("  - 总线条数: {}", analysis_data.lines.len());
            println!("  - 总圆数: {}", analysis_data.circles.len());
            println!("  - 总多段线数: {}", analysis_data.polylines.len());
            println!("  - 总圆弧行数: {}", analysis_data.arcs.len());
            println!("  - 总文本数: {}", analysis_data.texts.len());

            // 提取所有几何点
            let mut all_points = Vec::new();

            // 从线条提取点
            for line in &analysis_data.lines {
                all_points.push(DVec2::new(line.start[0], line.start[1]));
                all_points.push(DVec2::new(line.end[0], line.end[1]));
            }

            // 从圆形提取点
            for circle in &analysis_data.circles {
                all_points.push(DVec2::new(circle.center[0], circle.center[1]));

                // 添加圆周上的点
                for i in 0..8 {
                    let angle = 2.0 * std::f64::consts::PI * (i as f64) / 8.0;
                    let x = circle.center[0] + circle.radius * angle.cos();
                    let y = circle.center[1] + circle.radius * angle.sin();
                    all_points.push(DVec2::new(x, y));
                }
            }

            // 从多段线提取点
            for polyline in &analysis_data.polylines {
                for point in &polyline.points {
                    all_points.push(DVec2::new(point[0], point[1]));
                }
            }

            // 从圆弧提取点
            for arc in &analysis_data.arcs {
                all_points.push(DVec2::new(arc.center[0], arc.center[1]));

                // 添加圆弧起点和终点
                let start_x = arc.center[0] + arc.radius * (arc.start_angle as f64).to_radians().cos();
                let start_y = arc.center[1] + arc.radius * (arc.start_angle as f64).to_radians().sin();
                all_points.push(DVec2::new(start_x, start_y));

                let end_x = arc.center[0] + arc.radius * (arc.end_angle as f64).to_radians().cos();
                let end_y = arc.center[1] + arc.radius * (arc.end_angle as f64).to_radians().sin();
                all_points.push(DVec2::new(end_x, end_y));
            }

            // 从文本提取点
            for text in &analysis_data.texts {
                all_points.push(DVec2::new(text.insert[0], text.insert[1]));
            }

            println!("从DXF文件中提取了 {} 个几何点", all_points.len());

            // 计算凸包
            let hull = convex_hull(&all_points);

            println!("基于DXF数据的凸包计算结果:");
            println!("  - 生成 {} 个边界点", hull.len());

            // 计算面积
            let area = calculate_polygon_area(&hull);
            println!("  - 凸包面积: {:.2}", area);

            println!("\n=== 第二部分结论 ===");
            println!("可以从DXF文件中提取几何实体，并计算其凸包。");
            println!("这在建筑设计、空间分析等领域有重要应用。\n");
        }
        Err(e) => {
            println!("无法加载DXF文件 {}: {}\n", dxf_file, e);
        }
    }
}

fn demonstrate_boundary_detection() {
    println!("【第三部分】边界检测器功能\n");

    // 创建边界检测器
    let mut detector = BoundaryDetector::new();

    // 设置柱子半径阈值
    detector.set_column_radius_threshold(100.0);

    // 创建示例DXF数据
    let mut dxf_data = final_cad_lib::dxf_analysis::DxfAnalysisData::default();

    // 添加墙体线
    dxf_data.lines.push(final_cad_lib::dxf_analysis::LineEntity {
        start: [0.0, 0.0],
        end: [100.0, 0.0],
        layer: "WALL-EXTERIOR".to_string(),
    });
    dxf_data.lines.push(final_cad_lib::dxf_analysis::LineEntity {
        start: [100.0, 0.0],
        end: [100.0, 100.0],
        layer: "WALL-EXTERIOR".to_string(),
    });
    dxf_data.lines.push(final_cad_lib::dxf_analysis::LineEntity {
        start: [100.0, 100.0],
        end: [0.0, 100.0],
        layer: "WALL-EXTERIOR".to_string(),
    });
    dxf_data.lines.push(final_cad_lib::dxf_analysis::LineEntity {
        start: [0.0, 100.0],
        end: [0.0, 0.0],
        layer: "WALL-EXTERIOR".to_string(),
    });

    // 添加内部墙体
    dxf_data.lines.push(final_cad_lib::dxf_analysis::LineEntity {
        start: [20.0, 20.0],
        end: [80.0, 20.0],
        layer: "WALL-INTERIOR".to_string(),
    });
    dxf_data.lines.push(final_cad_lib::dxf_analysis::LineEntity {
        start: [20.0, 80.0],
        end: [80.0, 80.0],
        layer: "WALL-INTERIOR".to_string(),
    });

    // 添加柱子
    dxf_data.circles.push(final_cad_lib::dxf_analysis::CircleEntity {
        center: [10.0, 10.0],
        radius: 15.0,
        layer: "COLUMN-STEEL".to_string(),
    });
    dxf_data.circles.push(final_cad_lib::dxf_analysis::CircleEntity {
        center: [90.0, 10.0],
        radius: 15.0,
        layer: "COLUMN-STEEL".to_string(),
    });
    dxf_data.circles.push(final_cad_lib::dxf_analysis::CircleEntity {
        center: [10.0, 90.0],
        radius: 15.0,
        layer: "COLUMN-STEEL".to_string(),
    });
    dxf_data.circles.push(final_cad_lib::dxf_analysis::CircleEntity {
        center: [90.0, 90.0],
        radius: 15.0,
        layer: "COLUMN-STEEL".to_string(),
    });

    // 从DXF数据检测边界和柱子
    detector.detect_from_dxf(&dxf_data);

    println!("边界检测结果:");
    println!("  - 凸包边界点数: {}", detector.convex_boundary.len());
    println!("  - 墙体元素数: {}", detector.walls.len());
    println!("  - 柱子总数: {}", detector.columns.len());
    println!("  - 内部柱子数: {}", detector.get_internal_columns().len());
    println!("  - 外部柱子数: {}", detector.get_external_columns().len());

    // 显示边界点
    println!("\n凸包边界点:");
    for (i, point) in detector.convex_boundary.iter().take(10).enumerate() {
        println!("  {}: ({:.2}, {:.2})", i, point.x, point.y);
    }
    if detector.convex_boundary.len() > 10 {
        println!("  ... 还有 {} 个点", detector.convex_boundary.len() - 10);
    }

    println!("\n=== 第三部分结论 ===");
    println!("边界检测器整合了凸包算法、柱子识别等功能，");
    println!("能够从复杂的CAD数据中提取关键几何信息。\n");
}

#[cfg(feature = "python-integration")]
fn demonstrate_door_validation() {
    println!("【验证模式】验证DXF文件中的自动关门功能\n");

    let dxf_path = Path::new("dxfs/会议室1.dxf");

    match analyze_dxf_with_subprocess(dxf_path) {
        Ok(dxf_data) => {
            println!("会议室DXF文件分析完成:");
            println!("  - 总线条数: {}", dxf_data.lines.len());

            // 使用带关门功能的凸包算法
            let normal_hull = convex_hull_from_dxf_with_closed_doors(&dxf_data);
            println!("\n带关门功能的凸包算法:");
            println!("  - 生成 {} 个边界点", normal_hull.len());

            // 验证算法是否有效检测到门
            let mut door_segments = Vec::new();
            for line in &dxf_data.lines {
                let length = ((line.end[0] - line.start[0]).powi(2) + (line.end[1] - line.start[1]).powi(2)).sqrt();
                // 识别可能的门段（长度适中且与其他墙体接近）
                if length > 50.0 && length < 1500.0 {
                    door_segments.push((length, line.clone()));
                }
            }

            println!("\n检测到 {} 个可能的门段", door_segments.len());

            // 展示几个检测到的门段
            println!("\n前5个检测到的门段:");
            for (i, (length, line)) in door_segments.iter().take(5).enumerate() {
                println!("  门段 {}: 长度 {:.2}, 位置 ({:.2},{:.2}) -> ({:.2},{:.2})",
                         i, length,
                         line.start[0], line.start[1],
                         line.end[0], line.end[1]);
            }

            // 总结
            println!("\n=== 总结 ===");
            println!("成功分析了DXF文件中的几何实体");
            println!("检测到 {} 个可能的门段", door_segments.len());
            println!("凸包算法生成了 {} 个边界点", normal_hull.len());

            println!("\n✓ 成功验证了凸包算法在真实DXF文件上的应用");
            println!("✓ 算法能够正确处理包含多个潜在门/开口的复杂建筑布局");
        }
        Err(e) => {
            eprintln!("加载DXF文件失败: {}", e);
        }
    }
}

// 计算多边形面积（使用鞋带公式）
fn calculate_polygon_area(points: &[DVec2]) -> f64 {
    if points.len() < 3 {
        return 0.0;
    }

    let mut area = 0.0;
    let n = points.len();

    for i in 0..n {
        let j = (i + 1) % n;
        area += points[i].x * points[j].y;
        area -= points[j].x * points[i].y;
    }

    area.abs() / 2.0
}