//! Python辅助的DXF几何点提取模块
//! 用于从DXF文件中快速提取几何点，供凸包算法使用

use std::process::Command;
use std::path::Path;
use serde::{Deserialize, Serialize};
use glam::DVec2;

/// 从DXF文件中提取几何点的Python脚本返回结果
#[derive(Serialize, Deserialize, Debug)]
struct GeometryExtractionResult {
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
    total_entities: usize,
}

/// 使用Python脚本从DXF文件中提取几何点
pub fn extract_geometry_points_from_dxf_python<P: AsRef<Path>>(dxf_path: P) -> Result<Vec<DVec2>, String> {
    let dxf_path_str = dxf_path.as_ref().to_str().ok_or("Invalid path")?;

    // 构建Python命令
    let python_exe = crate::utils::get_python_exe_path()
        .ok_or_else(|| "Failed to determine Python executable path".to_string())?;
    let script_path = crate::utils::get_python_script_path("dxf_geometry_extractor.py")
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
    let result: GeometryExtractionResult = serde_json::from_str(stdout)
        .map_err(|e| format!("Failed to parse JSON response: {}\nRaw output: {}", e, stdout))?;

    if !result.success {
        return Err(format!("Python script reported error: {}", result.error));
    }

    // 转换点坐标为DVec2
    let points: Vec<DVec2> = result.points
        .into_iter()
        .map(|pt| DVec2::new(pt[0], pt[1]))
        .collect();

    println!("Successfully extracted {} geometry points from DXF file", points.len());
    println!("Entity counts: {:?}", result.entity_counts);

    Ok(points)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_geometry_points_from_dxf_python() {
        // 这是一个示例测试，实际测试需要一个有效的DXF文件
        // let result = extract_geometry_points_from_dxf_python("dxfs/test.dxf");
        // assert!(result.is_ok());
    }
}