//! 使用子进程调用Python脚本进行DXF分析的模块

use std::process::Command;
use std::path::Path;
use serde::{Deserialize, Serialize};

/// DXF元数据结构
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DxfMetadata {
    pub dxf_version: String,
    pub units: String,
    pub filename: String,
}

impl Default for DxfMetadata {
    fn default() -> Self {
        Self {
            dxf_version: "Unknown".to_string(),
            units: "Unitless".to_string(),
            filename: "".to_string(),
        }
    }
}

/// 线条实体结构
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LineEntity {
    pub start: [f64; 2],
    pub end: [f64; 2],
    pub layer: String,
}

/// 圆形实体结构
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CircleEntity {
    pub center: [f64; 2],
    pub radius: f64,
    pub layer: String,
}

/// 文本实体结构
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TextEntity {
    pub content: String,
    pub insert: [f64; 2],
    pub layer: String,
}

/// 多段线实体结构
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PolylineEntity {
    pub points: Vec<[f64; 2]>,
    pub layer: String,
}

/// 圆弧实体结构
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ArcEntity {
    pub center: [f64; 2],
    pub radius: f64,
    pub start_angle: f64,
    pub end_angle: f64,
    pub layer: String,
}

/// 点实体结构
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PointEntity {
    pub position: [f64; 2],
    pub layer: String,
}

/// 样条曲线实体结构
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SplineEntity {
    pub points: Vec<[f64; 2]>,
    pub layer: String,
}

/// 椭圆实体结构
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EllipseEntity {
    pub center: [f64; 2],
    pub major_axis: [f64; 2],
    pub ratio: f64,
    pub start_param: f64,
    pub end_param: f64,
    pub layer: String,
}

/// 填充实体结构
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HatchEntity {
    pub boundary_paths: Vec<Vec<[f64; 2]>>,
    pub layer: String,
}

/// DXF统计信息结构
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct DxfStatistics {
    pub total_lines: usize,
    pub total_circles: usize,
    pub total_texts: usize,
    pub total_polylines: usize,
    pub total_arcs: usize,
    pub total_points: usize,  // 添加点实体计数
    pub total_splines: usize,  // 添加样条曲线计数
    pub total_ellipses: usize, // 添加椭圆计数
    pub total_hatches: usize,  // 添加填充计数
    pub total_entities: usize,
}

/// 图层信息结构
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LayerInfo {
    pub name: String,
    pub visible: bool,
    pub color: Option<[u8; 3]>,  // RGB颜色
    pub frozen: bool,
}

/// 完整的DXF数据结构
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct DxfAnalysisData {
    pub metadata: DxfMetadata,
    pub lines: Vec<LineEntity>,
    pub circles: Vec<CircleEntity>,
    pub texts: Vec<TextEntity>,
    pub polylines: Vec<PolylineEntity>,
    pub arcs: Vec<ArcEntity>,
    pub points: Vec<PointEntity>,  // 添加点实体
    pub splines: Vec<SplineEntity>,  // 添加样条曲线
    pub ellipses: Vec<EllipseEntity>, // 添加椭圆
    pub hatches: Vec<HatchEntity>,    // 添加填充
    pub layers: Vec<LayerInfo>,       // 添加图层信息
    pub statistics: DxfStatistics,
}

/// DXF分析结果枚举
#[derive(Serialize, Deserialize, Debug)]
pub enum DxfAnalysisResult {
    Success { data: DxfAnalysisData },
    Error { error: String },
}

/// 图纸分析配置
#[derive(Debug, Clone)]
pub struct AnalysisConfig {
    pub tolerance: f64,           // 曲线离散化容差
    pub filter_layers: Vec<String>, // 要过滤的图层
}

impl Default for AnalysisConfig {
    fn default() -> Self {
        Self {
            tolerance: 0.1,           // 默认容差为0.1
            filter_layers: vec![],    // 默认不过滤任何图层
        }
    }
}

/// 使用子进程调用Python脚本分析图纸文件（DXF/PDF/DWG）
pub fn analyze_dxf_with_subprocess<P: AsRef<Path>>(dxf_path: P) -> Result<DxfAnalysisData, String> {
    analyze_dxf_with_config(dxf_path, AnalysisConfig::default())
}

/// 使用配置参数分析图纸文件
pub fn analyze_dxf_with_config<P: AsRef<Path>>(dxf_path: P, config: AnalysisConfig) -> Result<DxfAnalysisData, String> {
    let dxf_path_str = dxf_path.as_ref().to_str().ok_or("Invalid path")?;

    // 构建Python命令
    let python_exe = crate::utils::get_python_exe_path()
        .ok_or_else(|| "Failed to determine Python executable path".to_string())?;
    let script_path = crate::utils::get_python_script_path("dxf_process_script.py")
        .ok_or_else(|| "Failed to determine Python script path".to_string())?;

    let mut cmd = Command::new(python_exe);
    cmd.arg(script_path)
       .arg(dxf_path_str)
       .arg("--operation")
       .arg("analyze")
       .arg("--tolerance")
       .arg(config.tolerance.to_string());

    // 如果有图层过滤器，则添加参数
    if !config.filter_layers.is_empty() {
        cmd.arg("--filter-layers");
        for layer in &config.filter_layers {
            cmd.arg(layer);
        }
    }

    let output = cmd.output()
        .map_err(|e| format!("Failed to execute Python script: {}. This could be due to Python not being installed, the script not existing, or missing dependencies.", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Python script exited with status: {}\nStderr: {}", output.status, stderr));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stdout = stdout.as_ref();

    // 检查是否有空输出
    if stdout.trim().is_empty() {
        return Err("Python script returned empty output. This could indicate an issue with the Python script execution.".to_string());
    }

    // 解析JSON响应
    let result: serde_json::Value = serde_json::from_str(stdout)
        .map_err(|e| format!("Failed to parse JSON response: {}\nRaw output: {}", e, stdout))?;

    // 检查是否成功
    let success = result["success"].as_bool().unwrap_or(false);
    if !success {
        let error_msg = result["error"].as_str().unwrap_or("Unknown error");
        return Err(format!("Python script reported error: {}", error_msg));
    }

    // 提取数据
    let data = &result["data"];
    if data.is_null() {
        return Err("Python script did not return data field. Raw output: ".to_string() + stdout);
    }

    // 根据文件类型处理元数据
    let metadata_val = &data["metadata"];
    let metadata = if metadata_val["dxf_version"].is_string() {
        // DXF文件
        DxfMetadata {
            dxf_version: metadata_val["dxf_version"].as_str().unwrap_or("").to_string(),
            units: metadata_val["units"].as_str().unwrap_or("").to_string(),
            filename: metadata_val["filename"].as_str().unwrap_or("").to_string(),
        }
    } else {
        // PDF或其他格式
        DxfMetadata {
            dxf_version: metadata_val["format"].as_str().unwrap_or("Unknown").to_string(),
            units: metadata_val["units"].as_str().unwrap_or("Unitless").to_string(),
            filename: metadata_val["filename"].as_str().unwrap_or("").to_string(),
        }
    };

    // 解析线条
    let mut lines = Vec::new();
    if let Some(lines_array) = data["lines"].as_array() {
        for line_val in lines_array {
            if let (Some(start_val), Some(end_val), Some(layer_val)) = (line_val.get("start"), line_val.get("end"), line_val.get("layer")) {
                if let (Some(start_arr), Some(end_arr), Some(layer_str)) = (start_val.as_array(), end_val.as_array(), layer_val.as_str()) {
                    if start_arr.len() >= 2 && end_arr.len() >= 2 {
                        if let (Some(start_x), Some(start_y), Some(end_x), Some(end_y)) = (
                            start_arr[0].as_f64(), start_arr[1].as_f64(),
                            end_arr[0].as_f64(), end_arr[1].as_f64()
                        ) {
                            lines.push(LineEntity {
                                start: [start_x, start_y],
                                end: [end_x, end_y],
                                layer: layer_str.to_string(),
                            });
                        }
                    }
                }
            }
        }
    }

    // 解析圆形
    let mut circles = Vec::new();
    if let Some(circles_array) = data["circles"].as_array() {
        for circle_val in circles_array {
            if let (Some(center_val), Some(radius_val), Some(layer_val)) = (circle_val.get("center"), circle_val.get("radius"), circle_val.get("layer")) {
                if let (Some(center_arr), Some(radius), Some(layer_str)) = (center_val.as_array(), radius_val.as_f64(), layer_val.as_str()) {
                    if center_arr.len() >= 2 {
                        if let (Some(center_x), Some(center_y)) = (center_arr[0].as_f64(), center_arr[1].as_f64()) {
                            circles.push(CircleEntity {
                                center: [center_x, center_y],
                                radius,
                                layer: layer_str.to_string(),
                            });
                        }
                    }
                }
            }
        }
    }

    // 解析文本
    let mut texts = Vec::new();
    if let Some(texts_array) = data["texts"].as_array() {
        for text_val in texts_array {
            if let (Some(content_val), Some(insert_val), Some(layer_val)) = (text_val.get("content"), text_val.get("insert"), text_val.get("layer")) {
                if let (Some(content), Some(insert_arr), Some(layer_str)) = (content_val.as_str(), insert_val.as_array(), layer_val.as_str()) {
                    if insert_arr.len() >= 2 {
                        if let (Some(insert_x), Some(insert_y)) = (insert_arr[0].as_f64(), insert_arr[1].as_f64()) {
                            texts.push(TextEntity {
                                content: content.to_string(),
                                insert: [insert_x, insert_y],
                                layer: layer_str.to_string(),
                            });
                        }
                    }
                }
            }
        }
    }

    // 解析多段线
    let mut polylines = Vec::new();
    if let Some(polylines_array) = data["polylines"].as_array() {
        for polyline_val in polylines_array {
            if let (Some(points_val), Some(layer_val)) = (polyline_val.get("points"), polyline_val.get("layer")) {
                if let (Some(points_arr), Some(layer_str)) = (points_val.as_array(), layer_val.as_str()) {
                    let mut points = Vec::new();
                    for point_val in points_arr {
                        if let Some(point_arr) = point_val.as_array() {
                            if point_arr.len() >= 2 {
                                if let (Some(x), Some(y)) = (point_arr[0].as_f64(), point_arr[1].as_f64()) {
                                    points.push([x, y]);
                                }
                            }
                        }
                    }
                    polylines.push(PolylineEntity {
                        points,
                        layer: layer_str.to_string(),
                    });
                }
            }
        }
    }

    // 解析圆弧
    let mut arcs = Vec::new();
    if let Some(arcs_array) = data["arcs"].as_array() {
        for arc_val in arcs_array {
            if let (Some(center_val), Some(radius_val), Some(start_angle_val), Some(end_angle_val), Some(layer_val)) = (
                arc_val.get("center"),
                arc_val.get("radius"),
                arc_val.get("start_angle"),
                arc_val.get("end_angle"),
                arc_val.get("layer")
            ) {
                if let (Some(center_arr), Some(radius), Some(start_angle), Some(end_angle), Some(layer_str)) = (
                    center_val.as_array(),
                    radius_val.as_f64(),
                    start_angle_val.as_f64(),
                    end_angle_val.as_f64(),
                    layer_val.as_str()
                ) {
                    if center_arr.len() >= 2 {
                        if let (Some(center_x), Some(center_y)) = (center_arr[0].as_f64(), center_arr[1].as_f64()) {
                            arcs.push(ArcEntity {
                                center: [center_x, center_y],
                                radius,
                                start_angle,
                                end_angle,
                                layer: layer_str.to_string(),
                            });
                        }
                    }
                }
            }
        }
    }

    // 解析点
    let mut points = Vec::new();
    if let Some(points_array) = data["points"].as_array() {
        for point_val in points_array {
            if let (Some(position_val), Some(layer_val)) = (point_val.get("position"), point_val.get("layer")) {
                if let (Some(position_arr), Some(layer_str)) = (position_val.as_array(), layer_val.as_str()) {
                    if position_arr.len() >= 2 {
                        if let (Some(x), Some(y)) = (position_arr[0].as_f64(), position_arr[1].as_f64()) {
                            points.push(PointEntity {
                                position: [x, y],
                                layer: layer_str.to_string(),
                            });
                        }
                    }
                }
            }
        }
    }

    // 解析样条曲线
    let mut splines = Vec::new();
    if let Some(splines_array) = data["splines"].as_array() {
        for spline_val in splines_array {
            if let (Some(points_val), Some(layer_val)) = (spline_val.get("points"), spline_val.get("layer")) {
                if let (Some(points_arr), Some(layer_str)) = (points_val.as_array(), layer_val.as_str()) {
                    let mut points = Vec::new();
                    for point_val in points_arr {
                        if let Some(point_arr) = point_val.as_array() {
                            if point_arr.len() >= 2 {
                                if let (Some(x), Some(y)) = (point_arr[0].as_f64(), point_arr[1].as_f64()) {
                                    points.push([x, y]);
                                }
                            }
                        }
                    }
                    splines.push(SplineEntity {
                        points,
                        layer: layer_str.to_string(),
                    });
                }
            }
        }
    }

    // 解析椭圆
    let mut ellipses = Vec::new();
    if let Some(ellipses_array) = data["ellipses"].as_array() {
        for ellipse_val in ellipses_array {
            if let (Some(center_val), Some(major_axis_val), Some(ratio_val), Some(start_param_val), Some(end_param_val), Some(layer_val)) = (
                ellipse_val.get("center"),
                ellipse_val.get("major_axis"),
                ellipse_val.get("ratio"),
                ellipse_val.get("start_param"),
                ellipse_val.get("end_param"),
                ellipse_val.get("layer")
            ) {
                if let (Some(center_arr), Some(major_axis_arr), Some(ratio), Some(start_param), Some(end_param), Some(layer_str)) = (
                    center_val.as_array(),
                    major_axis_val.as_array(),
                    ratio_val.as_f64(),
                    start_param_val.as_f64(),
                    end_param_val.as_f64(),
                    layer_val.as_str()
                ) {
                    if center_arr.len() >= 2 && major_axis_arr.len() >= 2 {
                        if let (Some(center_x), Some(center_y), Some(maj_x), Some(maj_y)) = (
                            center_arr[0].as_f64(), center_arr[1].as_f64(),
                            major_axis_arr[0].as_f64(), major_axis_arr[1].as_f64()
                        ) {
                            ellipses.push(EllipseEntity {
                                center: [center_x, center_y],
                                major_axis: [maj_x, maj_y],
                                ratio,
                                start_param,
                                end_param,
                                layer: layer_str.to_string(),
                            });
                        }
                    }
                }
            }
        }
    }

    // 解析填充
    let mut hatches = Vec::new();
    if let Some(hatches_array) = data["hatches"].as_array() {
        for hatch_val in hatches_array {
            if let (Some(boundary_paths_val), Some(layer_val)) = (hatch_val.get("boundary_paths"), hatch_val.get("layer")) {
                if let (Some(boundary_paths_arr), Some(layer_str)) = (boundary_paths_val.as_array(), layer_val.as_str()) {
                    let mut paths = Vec::new();
                    for path_val in boundary_paths_arr {
                        if let Some(path_arr) = path_val.as_array() {
                            let mut path_points = Vec::new();
                            for point_val in path_arr {
                                if let Some(point_arr) = point_val.as_array() {
                                    if point_arr.len() >= 2 {
                                        if let (Some(x), Some(y)) = (point_arr[0].as_f64(), point_arr[1].as_f64()) {
                                            path_points.push([x, y]);
                                        }
                                    }
                                }
                            }
                            paths.push(path_points);
                        }
                    }
                    hatches.push(HatchEntity {
                        boundary_paths: paths,
                        layer: layer_str.to_string(),
                    });
                }
            }
        }
    }

    // 解析图层信息
    let mut layers = Vec::new();
    if let Some(layers_array) = data["layers"].as_array() {
        for layer_val in layers_array {
            if let Some(name_val) = layer_val.get("name") {
                if let Some(name_str) = name_val.as_str() {
                    let visible = layer_val.get("visible").and_then(|v| v.as_bool()).unwrap_or(true);
                    let frozen = layer_val.get("frozen").and_then(|v| v.as_bool()).unwrap_or(false);

                    let color = if let Some(color_val) = layer_val.get("color") {
                        if let Some(color_arr) = color_val.as_array() {
                            if color_arr.len() >= 3 {
                                if let (Some(r), Some(g), Some(b)) = (color_arr[0].as_u64(), color_arr[1].as_u64(), color_arr[2].as_u64()) {
                                    Some([r as u8, g as u8, b as u8])
                                } else {
                                    None
                                }
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    } else {
                        None
                    };

                    layers.push(LayerInfo {
                        name: name_str.to_string(),
                        visible,
                        color,
                        frozen,
                    });
                }
            }
        }
    } else {
        // 如果Python脚本没有提供图层信息，从现有的实体中推断图层
        let mut unique_layers = std::collections::HashSet::new();

        for line in &lines {
            unique_layers.insert(line.layer.clone());
        }
        for circle in &circles {
            unique_layers.insert(circle.layer.clone());
        }
        for text in &texts {
            unique_layers.insert(text.layer.clone());
        }
        for polyline in &polylines {
            unique_layers.insert(polyline.layer.clone());
        }
        for arc in &arcs {
            unique_layers.insert(arc.layer.clone());
        }
        for point in &points {
            unique_layers.insert(point.layer.clone());
        }
        for spline in &splines {
            unique_layers.insert(spline.layer.clone());
        }
        for ellipse in &ellipses {
            unique_layers.insert(ellipse.layer.clone());
        }
        for hatch in &hatches {
            unique_layers.insert(hatch.layer.clone());
        }

        for layer_name in unique_layers {
            layers.push(LayerInfo {
                name: layer_name,
                visible: true,
                color: None,  // 没有颜色信息
                frozen: false,
            });
        }
    }

    // 解析统计数据
    let stats_val = &data["statistics"];
    let total_points = points.len();
    let total_splines = splines.len();
    let total_ellipses = ellipses.len();
    let total_hatches = hatches.len();
    let statistics = DxfStatistics {
        total_lines: stats_val["total_lines"].as_u64().unwrap_or(0) as usize,
        total_circles: stats_val["total_circles"].as_u64().unwrap_or(0) as usize,
        total_texts: stats_val["total_texts"].as_u64().unwrap_or(0) as usize,
        total_polylines: stats_val["total_polylines"].as_u64().unwrap_or(0) as usize,
        total_arcs: stats_val["total_arcs"].as_u64().unwrap_or(0) as usize,
        total_points,  // 设置点实体数量
        total_splines, // 设置样条曲线数量
        total_ellipses, // 设置椭圆数量
        total_hatches,  // 设置填充数量
        total_entities: stats_val["total_entities"].as_u64().unwrap_or(0) as usize,
    };

    Ok(DxfAnalysisData {
        metadata,
        lines,
        circles,
        texts,
        polylines,
        arcs,
        points,
        splines,
        ellipses,
        hatches,
        layers,  // 添加图层信息
        statistics,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_analyze_dxf_with_subprocess() {
        // 这是一个示例测试，实际测试需要一个有效的DXF文件
        // let result = analyze_dxf_with_subprocess("dxfs/test.dxf");
        // assert!(result.is_ok());
    }

    #[test]
    fn test_analyze_dxf_with_config() {
        // 这是一个示例测试，实际测试需要一个有效的DXF文件
        let config = AnalysisConfig {
            tolerance: 0.05,
            filter_layers: vec!["WALL".to_string(), "DOOR".to_string()],
        };

        // let result = analyze_dxf_with_config("dxfs/test.dxf", config);
        // assert!(result.is_ok());
    }
}