use final_cad_lib::core::boundary_detection::BoundaryDetector;
use final_cad_lib::dxf_analysis::{analyze_dxf_with_subprocess, DxfAnalysisData};
use final_cad_lib::algorithms::convex_hull::convex_hull_from_dxf_convex_hull_entities_v4;

fn main() {
    println!("Analyzing convex hull shape accuracy for problematic DXF files...");
    
    let problematic_files = vec![
        r"C:\Users\31472\IdeaProjects\finalCAD\dxfs\会议室1.dxf",
    ];
    
    for file_path in problematic_files {
        println!("\nAnalyzing file: {}", file_path);
        
        // 使用Python解析器分析DXF文件
        match analyze_dxf_with_subprocess(file_path) {
            Ok(analysis_data) => {
                println!("  Successfully analyzed DXF file");
                
                // 获取所有用于凸包计算的原始点
                let all_points = extract_all_points_from_analysis(&analysis_data);
                println!("  Total points from analysis: {}", all_points.len());
                
                // 使用V4解析器获取专门用于凸包计算的点
                match convex_hull_from_dxf_convex_hull_entities_v4(file_path) {
                    Ok(v4_points) => {
                        println!("  Points from V4 convex hull extractor: {}", v4_points.len());
                        
                        // 计算V4点的凸包
                        let v4_hull = final_cad_lib::algorithms::convex_hull::convex_hull(&v4_points);
                        println!("  V4 convex hull points: {}", v4_hull.len());
                        
                        // 计算所有点的凸包
                        let all_hull = final_cad_lib::algorithms::convex_hull::convex_hull(&all_points);
                        println!("  All points convex hull: {}", all_hull.len());
                        
                        // 分析边界范围
                        if !v4_hull.is_empty() {
                            let min_x = v4_hull.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
                            let max_x = v4_hull.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
                            let min_y = v4_hull.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
                            let max_y = v4_hull.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
                            println!("  V4 hull range: X({:.2}, {:.2}), Y({:.2}, {:.2})", min_x, max_x, min_y, max_y);
                            
                            // 找出Y轴最小和最大的点
                            let min_y_points: Vec<_> = v4_hull.iter().filter(|p| (p.y - min_y).abs() < 0.01).collect();
                            let max_y_points: Vec<_> = v4_hull.iter().filter(|p| (p.y - max_y).abs() < 0.01).collect();
                            println!("  Bottom Y points count: {}, Top Y points count: {}", min_y_points.len(), max_y_points.len());
                        }
                        
                        if !all_hull.is_empty() {
                            let min_x = all_hull.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
                            let max_x = all_hull.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
                            let min_y = all_hull.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
                            let max_y = all_hull.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
                            println!("  All hull range: X({:.2}, {:.2}), Y({:.2}, {:.2})", min_x, max_x, min_y, max_y);
                            
                            // 找出Y轴最小和最大的点
                            let min_y_points: Vec<_> = all_hull.iter().filter(|p| (p.y - min_y).abs() < 0.01).collect();
                            let max_y_points: Vec<_> = all_hull.iter().filter(|p| (p.y - max_y).abs() < 0.01).collect();
                            println!("  All hull - Bottom Y points count: {}, Top Y points count: {}", min_y_points.len(), max_y_points.len());
                        }
                        
                        // 检查原始分析数据中的边界范围
                        let analysis_min_x = all_points.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
                        let analysis_max_x = all_points.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
                        let analysis_min_y = all_points.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
                        let analysis_max_y = all_points.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
                        println!("  Analysis data range: X({:.2}, {:.2}), Y({:.2}, {:.2})", analysis_min_x, analysis_max_x, analysis_min_y, analysis_max_y);
                        
                        // 检查V4提取器是否遗漏了底部的点
                        let bottom_analysis_points: Vec<_> = all_points.iter().filter(|p| (p.y - analysis_min_y).abs() < 10.0).collect();
                        let bottom_v4_points: Vec<_> = v4_points.iter().filter(|p| (p.y - analysis_min_y).abs() < 10.0).collect();
                        println!("  Bottom region points - Analysis: {}, V4 Extractor: {}", bottom_analysis_points.len(), bottom_v4_points.len());
                        
                        let top_analysis_points: Vec<_> = all_points.iter().filter(|p| (p.y - analysis_max_y).abs() < 10.0).collect();
                        let top_v4_points: Vec<_> = v4_points.iter().filter(|p| (p.y - analysis_max_y).abs() < 10.0).collect();
                        println!("  Top region points - Analysis: {}, V4 Extractor: {}", top_analysis_points.len(), top_v4_points.len());
                    },
                    Err(e) => {
                        eprintln!("  Error with V4 method: {}", e);
                    }
                }
                
                // 使用BoundaryDetector的detect_from_dxf方法
                let mut detector = BoundaryDetector::new();
                detector.detect_from_dxf(&analysis_data);
                
                println!("  Boundary detector convex hull: {}", detector.convex_boundary.len());
                
                if !detector.convex_boundary.is_empty() {
                    let min_x = detector.convex_boundary.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
                    let max_x = detector.convex_boundary.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
                    let min_y = detector.convex_boundary.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
                    let max_y = detector.convex_boundary.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
                    println!("  Detector hull range: X({:.2}, {:.2}), Y({:.2}, {:.2})", min_x, max_x, min_y, max_y);
                    
                    let min_y_points: Vec<_> = detector.convex_boundary.iter().filter(|p| (p.y - min_y).abs() < 0.01).collect();
                    let max_y_points: Vec<_> = detector.convex_boundary.iter().filter(|p| (p.y - max_y).abs() < 0.01).collect();
                    println!("  Detector - Bottom Y points count: {}, Top Y points count: {}", min_y_points.len(), max_y_points.len());
                }
            },
            Err(e) => {
                eprintln!("  Error analyzing DXF file: {}", e);
            }
        }
    }
}

// 从分析数据中提取所有点
fn extract_all_points_from_analysis(dxf_data: &DxfAnalysisData) -> Vec<glam::DVec2> {
    let mut all_points = Vec::new();

    // 添加线条端点
    for line in &dxf_data.lines {
        all_points.push(glam::DVec2::new(line.start[0], line.start[1]));
        all_points.push(glam::DVec2::new(line.end[0], line.end[1]));
    }

    // 添加圆形中心点和圆周上的点
    for circle in &dxf_data.circles {
        let center = glam::DVec2::new(circle.center[0], circle.center[1]);
        all_points.push(center);

        // 添加圆周上的点
        let num_points = 8;
        for i in 0..num_points {
            let angle = 2.0 * std::f64::consts::PI * (i as f64) / (num_points as f64);
            let x = circle.center[0] + circle.radius * angle.cos();
            let y = circle.center[1] + circle.radius * angle.sin();
            all_points.push(glam::DVec2::new(x, y));
        }
    }

    // 添加多段线点
    for polyline in &dxf_data.polylines {
        for point in &polyline.points {
            all_points.push(glam::DVec2::new(point[0], point[1]));
        }
    }

    // 添加弧形上的点
    for arc in &dxf_data.arcs {
        let center = glam::DVec2::new(arc.center[0], arc.center[1]);
        all_points.push(center);

        // 添加弧的起点和终点
        let start_x = arc.center[0] + arc.radius * arc.start_angle.to_radians().cos();
        let start_y = arc.center[1] + arc.radius * arc.start_angle.to_radians().sin();
        let end_x = arc.center[0] + arc.radius * arc.end_angle.to_radians().cos();
        let end_y = arc.center[1] + arc.radius * arc.end_angle.to_radians().sin();
        
        all_points.push(glam::DVec2::new(start_x, start_y));
        all_points.push(glam::DVec2::new(end_x, end_y));

        // 添加中间点
        let num_points = 6;
        let angle_diff = (arc.end_angle - arc.start_angle).rem_euclid(360.0);
        let angle_step = if angle_diff > 0.0 {
            angle_diff / (num_points as f64)
        } else {
            360.0 / (num_points as f64)
        };

        for i in 1..num_points {
            let angle = arc.start_angle + (i as f64) * angle_step;
            let x = arc.center[0] + arc.radius * angle.to_radians().cos();
            let y = arc.center[1] + arc.radius * angle.to_radians().sin();
            all_points.push(glam::DVec2::new(x, y));
        }
    }

    // 添加文本插入点
    for text in &dxf_data.texts {
        all_points.push(glam::DVec2::new(text.insert[0], text.insert[1]));
    }

    // 添加点实体
    for point in &dxf_data.points {
        all_points.push(glam::DVec2::new(point.position[0], point.position[1]));
    }

    // 添加样条曲线的关键点
    for spline in &dxf_data.splines {
        if !spline.points.is_empty() {
            // 添加起点和终点
            all_points.push(glam::DVec2::new(spline.points[0][0], spline.points[0][1]));
            let last_idx = spline.points.len() - 1;
            all_points.push(glam::DVec2::new(spline.points[last_idx][0], spline.points[last_idx][1]));

            // 只添加部分控制点，避免过多噪点
            let step = std::cmp::max(1, spline.points.len() / 4); // 最多添加4个额外点
            for i in (step..last_idx).step_by(step) {
                all_points.push(glam::DVec2::new(spline.points[i][0], spline.points[i][1]));
            }
        }
    }

    // 添加椭圆的关键点
    for ellipse in &dxf_data.ellipses {
        let center = glam::DVec2::new(ellipse.center[0], ellipse.center[1]);
        all_points.push(center);

        // 添加椭圆的主要轴点
        let major_x = ellipse.center[0] + ellipse.major_axis[0];
        let major_y = ellipse.center[1] + ellipse.major_axis[1];
        all_points.push(glam::DVec2::new(major_x, major_y));

        // 添加垂直方向的点
        let perp_x = ellipse.center[0] - ellipse.major_axis[1] * ellipse.ratio;
        let perp_y = ellipse.center[1] + ellipse.major_axis[0] * ellipse.ratio;
        all_points.push(glam::DVec2::new(perp_x, perp_y));
    }

    // 添加填充边界的顶点
    for hatch in &dxf_data.hatches {
        for path in &hatch.boundary_paths {
            for point in path {
                all_points.push(glam::DVec2::new(point[0], point[1]));
            }
        }
    }

    all_points
}