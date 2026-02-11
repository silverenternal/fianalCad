use final_cad_lib::dxf_analysis::{analyze_dxf_with_subprocess, DxfAnalysisData, LineEntity, CircleEntity, TextEntity, PolylineEntity, ArcEntity};
use final_cad_lib::seating::recognition_strategy::{RecognitionStrategy, SeatingRecognition, SeatInfo};
use final_cad_lib::seating::{SimpleSeatingRecognizer, SimpleSeatInfo};
use final_cad_lib::features::component_mapper::ComponentMapping;
use image::{ImageBuffer, Rgb};
use std::env;
use std::fs;
use std::path::Path;
use std::collections::HashMap;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== 座位识别和点阵可视化工具 ===\n");

    // 获取命令行参数
    let args: Vec<String> = env::args().collect();
    let use_multi_strategy = if args.len() > 1 && args[1] == "--multi" { true } else { false };

    println!("模式: {}", if use_multi_strategy { "多策略" } else { "单一策略" });

    // 创建输出目录
    let output_dir = Path::new("output_images");
    if !output_dir.exists() {
        fs::create_dir(output_dir).unwrap();
    }

    // 查找DXF文件
    let dxf_dir = Path::new("dxfs");
    let dxf_files: Vec<_> = fs::read_dir(dxf_dir)
        .unwrap()
        .filter_map(|entry| entry.ok())
        .filter(|entry| {
            let path = entry.path();
            path.extension().map_or(false, |ext| ext.eq_ignore_ascii_case("dxf"))
        })
        .map(|entry| entry.path())
        .collect();

    println!("找到 {} 个DXF文件:\n", dxf_files.len());

    if use_multi_strategy {
        // 定义多种识别策略
        let strategies = vec![
            RecognitionStrategy::LayerBased {
                layer_keywords: vec!["furn".to_string(), "seat".to_string(), "chair".to_string()],
            },
            RecognitionStrategy::Algorithmic {
                min_radius: 0.1,
                max_radius: 0.8,
            },
            RecognitionStrategy::Hybrid {
                layer_keywords: vec!["furn".to_string(), "seat".to_string()],
                min_radius: 0.1,
                max_radius: 0.8,
            },
        ];

        for (file_idx, dxf_file) in dxf_files.iter().enumerate() {
            println!("处理文件 {}: {}", file_idx + 1, dxf_file.display());

            match analyze_dxf_with_subprocess(dxf_file.to_str().unwrap()) {
                Ok(analysis_data) => {
                    println!("  ✓ 成功加载文档，包含 {} 个图层", get_unique_layers(&analysis_data).len());

                    for (strategy_idx, strategy) in strategies.iter().enumerate() {
                        println!("    使用策略 {}: {:?}", strategy_idx + 1, strategy.get_name());

                        // 使用策略识别座位
                        let seats = strategy.recognize_seating_from_analysis(&analysis_data);

                        if !seats.is_empty() {
                            println!("      识别到 {} 个可能的座位", seats.len());

                            // 将SeatInfo转换为SimpleSeatInfo
                            let simple_seats: Vec<final_cad_lib::seating::SimpleSeatInfo> = seats.iter()
                                .map(|seat| final_cad_lib::seating::SimpleSeatInfo {
                                    id: seat.id.clone(),
                                    position: seat.position,
                                    radius: seat.radius,
                                })
                                .collect();

                            // 生成座位点阵
                            let grid_points = final_cad_lib::seating::SimpleSeatingRecognizer::generate_seating_grid(&simple_seats, 0.2); // 0.2米间距
                            println!("      生成了 {} 个点阵点", grid_points.len());

                            // 保存可视化图像
                            let strategy_name = match strategy {
                                RecognitionStrategy::LayerBased { .. } => "layer_based",
                                RecognitionStrategy::Algorithmic { .. } => "algorithmic",
                                RecognitionStrategy::Hybrid { .. } => "hybrid",
                            };

                            let file_stem = dxf_file.file_stem().unwrap().to_str().unwrap();
                            let output_path = output_dir.join(format!("{}_{}_seating_grid.png", file_stem, strategy_name));

                            create_visualization(&analysis_data, &seats, &grid_points, &output_path).unwrap();

                            println!("        ✓ 座位点阵图像已保存至: {}", output_path.display());
                        } else {
                            println!("      未找到符合条件的座位");
                        }
                    }
                }
                Err(e) => {
                    eprintln!("  ✗ 分析DXF文件失败: {}", e);
                }
            }
            println!(); // 空行分隔
        }
    } else {
        // 使用简化版单一策略
        for (i, dxf_file) in dxf_files.iter().enumerate() {
            println!("\n处理文件 {}: {}", i + 1, dxf_file.display());

            // 使用Python解析器分析DXF文件
            match analyze_dxf_with_subprocess(dxf_file.to_str().unwrap()) {
                Ok(analysis_data) => {
                    println!("  ✓ 成功加载文档，包含 {} 个图层", get_unique_layers(&analysis_data).len());

                    // 加载组件映射文件
                    let mapping_path = "building_components_mapping.json";
                    let mapping_result = ComponentMapping::load_from_file(mapping_path);

                    let mut seating_candidates = Vec::new();

                    match mapping_result {
                        Ok(mapping) => {
                            println!("  ✓ 成功加载组件映射文件");

                            // 使用映射文件识别座位
                            for circle in &analysis_data.circles {
                                if mapping.is_seat_layer(&circle.layer) {
                                    // 检查圆是否符合座位尺寸
                                    if circle.radius >= 0.1 && circle.radius <= 0.8 { // 0.1m 到 0.8m 半径
                                        seating_candidates.push(SimpleSeatInfo {
                                            id: format!("circle_{}", seating_candidates.len()),
                                            position: glam::DVec2::new(circle.center[0], circle.center[1]),
                                            radius: circle.radius,
                                        });
                                    }
                                }
                            }

                            // 检查文本实体
                            for text in &analysis_data.texts {
                                if mapping.is_seat_layer(&text.layer) {
                                    seating_candidates.push(SimpleSeatInfo {
                                        id: format!("text_{}", seating_candidates.len()),
                                        position: glam::DVec2::new(text.insert[0], text.insert[1]),
                                        radius: 0.3, // 默认半径
                                    });
                                }
                            }

                            // 检查线段实体
                            for line in &analysis_data.lines {
                                if mapping.is_seat_layer(&line.layer) {
                                    // 使用线段中点作为座位位置
                                    let mid_x = (line.start[0] + line.end[0]) / 2.0;
                                    let mid_y = (line.start[1] + line.end[1]) / 2.0;
                                    let length = ((line.start[0] - line.end[0]).powi(2) + (line.start[1] - line.end[1]).powi(2)).sqrt();

                                    if length >= 0.2 && length <= 1.6 { // 0.2m 到 1.6m 长度
                                        seating_candidates.push(SimpleSeatInfo {
                                            id: format!("line_{}", seating_candidates.len()),
                                            position: glam::DVec2::new(mid_x, mid_y),
                                            radius: length / 2.0,
                                        });
                                    }
                                }
                            }

                            // 检查多段线实体
                            for polyline in &analysis_data.polylines {
                                if mapping.is_seat_layer(&polyline.layer) {
                                    if !polyline.points.is_empty() {
                                        let first_point = &polyline.points[0];
                                        seating_candidates.push(SimpleSeatInfo {
                                            id: format!("polyline_{}", seating_candidates.len()),
                                            position: glam::DVec2::new(first_point[0], first_point[1]),
                                            radius: 0.4, // 默认半径
                                        });
                                    }
                                }
                            }

                            // 检查弧形实体
                            for arc in &analysis_data.arcs {
                                if mapping.is_seat_layer(&arc.layer) {
                                    if arc.radius >= 0.1 && arc.radius <= 0.8 { // 0.1m 到 0.8m 半径
                                        seating_candidates.push(SimpleSeatInfo {
                                            id: format!("arc_{}", seating_candidates.len()),
                                            position: glam::DVec2::new(arc.center[0], arc.center[1]),
                                            radius: arc.radius,
                                        });
                                    }
                                }
                            }
                        }
                        Err(e) => {
                            eprintln!("  ✗ 加载组件映射文件失败: {}", e);
                            println!("  使用传统关键词匹配方法...");

                            // 手动搜索可能代表座位的实体（基于图层名称和实体类型）
                            for circle in &analysis_data.circles {
                                if is_furniture_layer(&circle.layer) {
                                    // 检查圆是否符合座位尺寸
                                    if circle.radius >= 0.1 && circle.radius <= 0.8 { // 0.1m 到 0.8m 半径
                                        seating_candidates.push(SimpleSeatInfo {
                                            id: format!("circle_{}", seating_candidates.len()),
                                            position: glam::DVec2::new(circle.center[0], circle.center[1]),
                                            radius: circle.radius,
                                        });
                                    }
                                }
                            }

                            // 检查点实体（如果有的话，通常在文本实体中）
                            for text in &analysis_data.texts {
                                if is_furniture_layer(&text.layer) {
                                    seating_candidates.push(SimpleSeatInfo {
                                        id: format!("text_{}", seating_candidates.len()),
                                        position: glam::DVec2::new(text.insert[0], text.insert[1]),
                                        radius: 0.3, // 默认半径
                                    });
                                }
                            }
                        }
                    }

                    if !seating_candidates.is_empty() {
                        println!("  识别到 {} 个可能的座位", seating_candidates.len());

                        // 生成座位点阵
                        let grid_points = SimpleSeatingRecognizer::generate_seating_grid(&seating_candidates, 0.2); // 0.2米间距

                        println!("  生成了 {} 个点阵点", grid_points.len());

                        // 创建可视化图像
                        let output_path = format!(
                            "output_images/{}_simple_seating_grid.png",
                            dxf_file.file_stem().unwrap().to_string_lossy()
                        );

                        create_simple_visualization(&analysis_data, &seating_candidates, &grid_points, &output_path)?;

                        println!("    ✓ 座位点阵图像已保存至: {}", output_path);
                    } else {
                        println!("  未找到符合条件的座位，跳过点阵生成");
                    }
                }
                Err(e) => {
                    eprintln!("  ✗ 分析DXF文件失败: {}", e);
                }
            }
        }
    }

    println!("\n座位点阵可视化完成！所有图像已保存到 output_images 目录。");
    Ok(())
}

// 获取所有唯一图层名
fn get_unique_layers(data: &DxfAnalysisData) -> Vec<String> {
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

// 检查图层是否为家具图层
fn is_furniture_layer(layer_name: &str) -> bool {
    let lower_layer = layer_name.to_lowercase();
    lower_layer.contains("furn") ||
    lower_layer.contains("seat") ||
    lower_layer.contains("chair")
}

// 创建可视化图像（多策略版本）
fn create_visualization(
    analysis_data: &DxfAnalysisData,
    seats: &[SeatInfo],
    grid_points: &[glam::DVec2],
    output_path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let width = 1200;
    let height = 800;
    let mut img = ImageBuffer::new(width, height);

    // 设置白色背景
    for pixel in img.pixels_mut() {
        *pixel = Rgb([255, 255, 255]);
    }

    // 计算边界框以进行缩放和平移
    let mut all_points = Vec::new();

    // 添加所有实体的点
    for line in &analysis_data.lines {
        all_points.push(glam::DVec2::new(line.start[0], line.start[1]));
        all_points.push(glam::DVec2::new(line.end[0], line.end[1]));
    }
    for circle in &analysis_data.circles {
        all_points.push(glam::DVec2::new(circle.center[0], circle.center[1]));
    }
    for text in &analysis_data.texts {
        all_points.push(glam::DVec2::new(text.insert[0], text.insert[1]));
    }
    for polyline in &analysis_data.polylines {
        for point in &polyline.points {
            all_points.push(glam::DVec2::new(point[0], point[1]));
        }
    }
    for arc in &analysis_data.arcs {
        all_points.push(glam::DVec2::new(arc.center[0], arc.center[1]));
    }

    // 添加座位位置
    for seat in seats {
        all_points.push(seat.position);
    }

    // 添加点阵点
    for point in grid_points {
        all_points.push(*point);
    }

    if all_points.is_empty() {
        return Ok(()); // 没有点可以绘制
    }

    // 计算边界
    let min_x = all_points.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
    let max_x = all_points.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
    let min_y = all_points.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
    let max_y = all_points.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);

    // 计算缩放因子和偏移量
    let range_x = max_x - min_x;
    let range_y = max_y - min_y;

    if range_x == 0.0 || range_y == 0.0 {
        return Ok(()); // 避免除零错误
    }

    let scale_x = (width as f64 * 0.8) / range_x;
    let scale_y = (height as f64 * 0.8) / range_y;
    let scale = scale_x.min(scale_y); // 使用较小的缩放以保持宽高比

    let offset_x = (width as f64 - (range_x * scale)) / 2.0 - min_x * scale;
    let offset_y = (height as f64 - (range_y * scale)) / 2.0 - min_y * scale;

    // 绘制线条实体（灰色）
    for line in &analysis_data.lines {
        let x1 = (line.start[0] * scale + offset_x) as i32;
        let y1 = (height as f64 - (line.start[1] * scale + offset_y)) as i32;
        let x2 = (line.end[0] * scale + offset_x) as i32;
        let y2 = (height as f64 - (line.end[1] * scale + offset_y)) as i32;

        draw_line(&mut img, (x1, y1), (x2, y2), Rgb([128, 128, 128])); // 灰色
    }

    // 绘制圆形实体（灰色）
    for circle in &analysis_data.circles {
        let center_x = (circle.center[0] * scale + offset_x) as i32;
        let center_y = (height as f64 - (circle.center[1] * scale + offset_y)) as i32;
        let radius = (circle.radius * scale) as i32;

        draw_circle(&mut img, (center_x, center_y), radius, Rgb([128, 128, 128])); // 灰色
    }

    // 绘制文本实体（绿色）
    for text in &analysis_data.texts {
        let x = (text.insert[0] * scale + offset_x) as i32;
        let y = (height as f64 - (text.insert[1] * scale + offset_y)) as i32; // Y轴翻转

        if x >= 0 && x < width as i32 && y >= 0 && y < height as i32 {
            draw_point_cross(&mut img, x, y, Rgb([0, 128, 0])); // 绿色表示文本
        }
    }

    // 绘制多段线实体（灰色）
    for polyline in &analysis_data.polylines {
        for i in 0..polyline.points.len() - 1 {
            let x1 = (polyline.points[i][0] * scale + offset_x) as i32;
            let y1 = (height as f64 - (polyline.points[i][1] * scale + offset_y)) as i32;
            let x2 = (polyline.points[i + 1][0] * scale + offset_x) as i32;
            let y2 = (height as f64 - (polyline.points[i + 1][1] * scale + offset_y)) as i32;

            draw_line(&mut img, (x1, y1), (x2, y2), Rgb([128, 128, 128])); // 灰色
        }
    }

    // 绘制弧形实体（灰色）
    for arc in &analysis_data.arcs {
        let center_x = (arc.center[0] * scale + offset_x) as i32;
        let center_y = (height as f64 - (arc.center[1] * scale + offset_y)) as i32;
        let radius = (arc.radius * scale) as i32;

        draw_arc(&mut img, (center_x, center_y), radius, arc.start_angle, arc.end_angle, Rgb([128, 128, 128])); // 灰色
    }

    // 绘制座位位置（蓝色 "+" 符号）
    for seat in seats {
        let x = (seat.position.x * scale + offset_x) as i32;
        let y = (height as f64 - (seat.position.y * scale + offset_y)) as i32; // Y轴翻转

        if x >= 0 && x < width as i32 && y >= 0 && y < height as i32 {
            draw_plus_sign(&mut img, x, y, 5, Rgb([0, 0, 255])); // 蓝色 "+" 符号
        }
    }

    // 绘制点阵点（红色）
    for point in grid_points {
        let x = (point.x * scale + offset_x) as i32;
        let y = (height as f64 - (point.y * scale + offset_y)) as i32; // Y轴翻转

        if x >= 0 && x < width as i32 && y >= 0 && y < height as i32 {
            draw_point_small(&mut img, x, y, Rgb([255, 0, 0])); // 红色
        }
    }

    img.save(output_path)?;
    Ok(())
}

// 创建可视化图像（简单版本）
fn create_simple_visualization(
    analysis_data: &DxfAnalysisData,
    seats: &[SimpleSeatInfo],
    grid_points: &[glam::DVec2],
    output_path: &str
) -> Result<(), Box<dyn std::error::Error>> {
    use image::{ImageBuffer, Rgb, RgbImage};
    use glam::DVec2;

    let width = 1200;
    let height = 800;
    let mut img = ImageBuffer::new(width, height);

    // 设置白色背景
    for pixel in img.pixels_mut() {
        *pixel = Rgb([255, 255, 255]);
    }

    // 计算边界框以进行缩放和平移
    let mut all_points = Vec::new();

    // 添加所有实体的点
    for line in &analysis_data.lines {
        all_points.push(DVec2::new(line.start[0], line.start[1]));
        all_points.push(DVec2::new(line.end[0], line.end[1]));
    }
    for circle in &analysis_data.circles {
        all_points.push(DVec2::new(circle.center[0], circle.center[1]));
    }
    for text in &analysis_data.texts {
        all_points.push(DVec2::new(text.insert[0], text.insert[1]));
    }
    for polyline in &analysis_data.polylines {
        for point in &polyline.points {
            all_points.push(DVec2::new(point[0], point[1]));
        }
    }
    for arc in &analysis_data.arcs {
        all_points.push(DVec2::new(arc.center[0], arc.center[1]));
    }

    // 添加座位位置
    for seat in seats {
        all_points.push(seat.position);
    }

    // 添加点阵点
    for point in grid_points {
        all_points.push(*point);
    }

    if all_points.is_empty() {
        return Ok(()); // 没有点可以绘制
    }

    // 计算边界
    let min_x = all_points.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
    let max_x = all_points.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
    let min_y = all_points.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
    let max_y = all_points.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);

    // 计算缩放因子和偏移量
    let range_x = max_x - min_x;
    let range_y = max_y - min_y;

    if range_x == 0.0 || range_y == 0.0 {
        return Ok(()); // 避免除零错误
    }

    let scale_x = (width as f64 * 0.8) / range_x;
    let scale_y = (height as f64 * 0.8) / range_y;
    let scale = scale_x.min(scale_y); // 使用较小的缩放以保持宽高比

    let offset_x = (width as f64 - (range_x * scale)) / 2.0 - min_x * scale;
    let offset_y = (height as f64 - (range_y * scale)) / 2.0 - min_y * scale;

    // 绘制线条实体（灰色）
    for line in &analysis_data.lines {
        let x1 = (line.start[0] * scale + offset_x) as i32;
        let y1 = (height as f64 - (line.start[1] * scale + offset_y)) as i32;
        let x2 = (line.end[0] * scale + offset_x) as i32;
        let y2 = (height as f64 - (line.end[1] * scale + offset_y)) as i32;

        draw_line(&mut img, (x1, y1), (x2, y2), Rgb([128, 128, 128])); // 灰色
    }

    // 绘制圆形实体（灰色）
    for circle in &analysis_data.circles {
        let center_x = (circle.center[0] * scale + offset_x) as i32;
        let center_y = (height as f64 - (circle.center[1] * scale + offset_y)) as i32;
        let radius = (circle.radius * scale) as i32;

        draw_circle(&mut img, (center_x, center_y), radius, Rgb([128, 128, 128])); // 灰色
    }

    // 绘制文本实体（绿色）
    for text in &analysis_data.texts {
        let x = (text.insert[0] * scale + offset_x) as i32;
        let y = (height as f64 - (text.insert[1] * scale + offset_y)) as i32; // Y轴翻转

        if x >= 0 && x < width as i32 && y >= 0 && y < height as i32 {
            draw_point_cross(&mut img, x, y, Rgb([0, 128, 0])); // 绿色表示文本
        }
    }

    // 绘制多段线实体（灰色）
    for polyline in &analysis_data.polylines {
        for i in 0..polyline.points.len() - 1 {
            let x1 = (polyline.points[i][0] * scale + offset_x) as i32;
            let y1 = (height as f64 - (polyline.points[i][1] * scale + offset_y)) as i32;
            let x2 = (polyline.points[i + 1][0] * scale + offset_x) as i32;
            let y2 = (height as f64 - (polyline.points[i + 1][1] * scale + offset_y)) as i32;

            draw_line(&mut img, (x1, y1), (x2, y2), Rgb([128, 128, 128])); // 灰色
        }
    }

    // 绘制弧形实体（灰色）
    for arc in &analysis_data.arcs {
        let center_x = (arc.center[0] * scale + offset_x) as i32;
        let center_y = (height as f64 - (arc.center[1] * scale + offset_y)) as i32;
        let radius = (arc.radius * scale) as i32;

        draw_arc(&mut img, (center_x, center_y), radius, arc.start_angle, arc.end_angle, Rgb([128, 128, 128])); // 灰色
    }

    // 绘制座位位置（蓝色 "+" 符号）
    for seat in seats {
        let x = (seat.position.x * scale + offset_x) as i32;
        let y = (height as f64 - (seat.position.y * scale + offset_y)) as i32; // Y轴翻转

        if x >= 0 && x < width as i32 && y >= 0 && y < height as i32 {
            draw_plus_sign(&mut img, x, y, 5, Rgb([0, 0, 255])); // 蓝色 "+" 符号
        }
    }

    // 绘制点阵点（红色）
    for point in grid_points {
        let x = (point.x * scale + offset_x) as i32;
        let y = (height as f64 - (point.y * scale + offset_y)) as i32; // Y轴翻转

        if x >= 0 && x < width as i32 && y >= 0 && y < height as i32 {
            draw_point_small(&mut img, x, y, Rgb([255, 0, 0])); // 红色
        }
    }

    img.save(output_path)?;
    Ok(())
}

// 绘制小点
fn draw_point_small(img: &mut image::RgbImage, x: i32, y: i32, color: image::Rgb<u8>) {
    let width = img.width() as i32;
    let height = img.height() as i32;

    if x >= 0 && x < width && y >= 0 && y < height {
        img.put_pixel(x as u32, y as u32, color);
    }
}

// 绘制点（十字形）
fn draw_point_cross(img: &mut image::RgbImage, x: i32, y: i32, color: image::Rgb<u8>) {
    let width = img.width() as i32;
    let height = img.height() as i32;

    // 绘制水平线
    for dx in -2..=2 {
        let px = x + dx;
        if px >= 0 && px < width {
            img.put_pixel(px as u32, y as u32, color);
        }
    }

    // 绘制垂直线
    for dy in -2..=2 {
        let py = y + dy;
        if py >= 0 && py < height {
            img.put_pixel(x as u32, py as u32, color);
        }
    }
}

// 绘制直线
fn draw_line(img: &mut image::RgbImage, start: (i32, i32), end: (i32, i32), color: image::Rgb<u8>) {
    let (x0, y0) = start;
    let (x1, y1) = end;

    let dx = (x1 - x0).abs();
    let dy = (y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx - dy;

    let mut x = x0;
    let mut y = y0;

    loop {
        if x >= 0 && x < img.width() as i32 && y >= 0 && y < img.height() as i32 {
            img.put_pixel(x as u32, y as u32, color);
        }

        if x == x1 && y == y1 {
            break;
        }

        let e2 = 2 * err;
        if e2 > -dy {
            err -= dy;
            x += sx;
        }
        if e2 < dx {
            err += dx;
            y += sy;
        }
    }
}

// 绘制圆形
fn draw_circle(img: &mut image::RgbImage, center: (i32, i32), radius: i32, color: image::Rgb<u8>) {
    let (cx, cy) = center;
    let radius_sq = (radius * radius) as f64;

    for y in (cy - radius)..=(cy + radius) {
        for x in (cx - radius)..=(cx + radius) {
            let dx = x - cx;
            let dy = y - cy;
            let dist_sq = (dx * dx + dy * dy) as f64;

            if dist_sq <= radius_sq && dist_sq >= (radius - 1) as f64 * (radius - 1) as f64 {
                if x >= 0 && x < img.width() as i32 && y >= 0 && y < img.height() as i32 {
                    img.put_pixel(x as u32, y as u32, color);
                }
            }
        }
    }
}

// 绘制弧形
fn draw_arc(img: &mut image::RgbImage, center: (i32, i32), radius: i32, start_angle: f64, end_angle: f64, color: image::Rgb<u8>) {
    let (cx, cy) = center;
    let start_rad = start_angle.to_radians();
    let end_rad = end_angle.to_radians();

    // 简单绘制弧形，通过绘制一系列点
    let num_segments = (radius.max(1) * 4) as usize;
    for i in 0..=num_segments {
        let fraction = i as f64 / num_segments as f64;
        let angle = start_rad + fraction * (end_rad - start_rad);
        let x = (cx as f64 + radius as f64 * angle.cos()) as i32;
        let y = (cy as f64 - radius as f64 * angle.sin()) as i32; // Y轴翻转

        if x >= 0 && x < img.width() as i32 && y >= 0 && y < img.height() as i32 {
            img.put_pixel(x as u32, y as u32, color);
        }
    }
}

// 绘制加号
fn draw_plus_sign(img: &mut image::RgbImage, x: i32, y: i32, size: i32, color: image::Rgb<u8>) {
    let width = img.width() as i32;
    let height = img.height() as i32;

    // 绘制水平线
    for px in (x - size)..=(x + size) {
        if px >= 0 && px < width && y >= 0 && y < height {
            img.put_pixel(px as u32, y as u32, color);
        }
    }

    // 绘制垂直线
    for py in (y - size)..=(y + size) {
        if x >= 0 && x < width && py >= 0 && py < height {
            img.put_pixel(x as u32, py as u32, color);
        }
    }
}