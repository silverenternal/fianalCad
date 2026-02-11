//! Python辅助的DXF凸包点提取模块 - V4
//! 专门用于从DXF文件中提取用于凸包计算的几何点
//! 只考虑最外圈的墙壁和圆柱等实体，结合图层信息和尺寸过滤进行更精确的识别

use std::process::Command;
use std::path::Path;
use serde::{Deserialize, Serialize};
use glam::DVec2;

/// 从DXF文件中提取用于凸包计算的几何点的Python脚本返回结果
#[derive(Serialize, Deserialize, Debug)]
struct ConvexHullExtractionResultV4 {
    success: bool,
    #[serde(default)]
    error: String,
    #[serde(default)]
    points: Vec<[f64; 2]>,
    #[serde(default)]
    entity_counts: std::collections::HashMap<String, u32>,
    #[serde(default)]
    total_points: usize,
    #[serde(default)]
    processed_entities: usize,
    #[serde(default)]
    exterior_entities: usize,
    #[serde(default)]
    wall_entities: usize,
    #[serde(default)]
    column_entities: usize,
    #[serde(default)]
    noise_entities_filtered: usize,
    #[serde(default)]
    total_entities: usize,
    #[serde(default)]
    document_bbox: Vec<Vec<f64>>, // [[min_x, min_y], [max_x, max_y]]
}

/// 使用Python脚本从DXF文件中提取用于凸包计算的几何点 - V4版
/// 结合图层信息、位置信息和尺寸过滤，更精确地识别外圈实体
pub fn extract_convex_hull_points_from_dxf_python_v4<P: AsRef<Path>>(dxf_path: P) -> Result<Vec<DVec2>, String> {
    let dxf_path_str = dxf_path.as_ref().to_str().ok_or("Invalid path")?;

    // 构建Python命令
    let python_exe = crate::utils::get_python_exe_path()
        .ok_or_else(|| "Failed to determine Python executable path".to_string())?;
    let script_path = crate::utils::get_python_script_path("convex_hull_dxf_extractor_v4.py")
        .ok_or_else(|| "Failed to determine Python script path".to_string())?;

    let output = Command::new(python_exe)
        .arg(script_path)
        .arg(dxf_path_str)
        .output()
        .map_err(|e| format!("Failed to execute Python script: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Python script exited with status: {}\nStderr: {}", output.status, stderr));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stdout = stdout.as_ref();

    // 检查是否有空输出
    if stdout.trim().is_empty() {
        return Err("Python script returned empty output".to_string());
    }

    // 解析JSON响应
    let result: ConvexHullExtractionResultV4 = serde_json::from_str(stdout)
        .map_err(|e| format!("Failed to parse JSON response: {}\nRaw output: {}", e, stdout))?;

    if !result.success {
        return Err(format!("Python script reported error: {}", result.error));
    }

    // 转换点坐标为DVec2
    let points: Vec<DVec2> = result.points
        .into_iter()
        .map(|pt| DVec2::new(pt[0], pt[1]))
        .collect();

    println!("Successfully extracted {} convex hull points from DXF file", points.len());
    println!("Processed {} out of {} total entities", result.processed_entities, result.total_entities);
    println!("Identified {} exterior entities, {} wall entities and {} column entities", 
             result.exterior_entities, result.wall_entities, result.column_entities);
    println!("Filtered out {} noise entities", result.noise_entities_filtered);
    if !result.document_bbox.is_empty() && result.document_bbox.len() >= 2 {
        let min_pt = &result.document_bbox[0];
        let max_pt = &result.document_bbox[1];
        if min_pt.len() >= 2 && max_pt.len() >= 2 {
            println!("Document bounding box: ({:.2}, {:.2}) to ({:.2}, {:.2})", 
                     min_pt[0], min_pt[1], max_pt[0], max_pt[1]);
        }
    }
    println!("Entity counts: {:?}", result.entity_counts);

    Ok(points)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_convex_hull_points_from_dxf_python_v4() {
        // 这是一个示例测试，实际测试需要一个有效的DXF文件
        // let result = extract_convex_hull_points_from_dxf_python_v4("dxfs/test.dxf");
        // assert!(result.is_ok());
    }
}