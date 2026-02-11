use std::process::Command;
use std::path::Path;
use serde_json;
use serde::{Deserialize, Serialize};
use glam::DVec2;

#[derive(Serialize, Deserialize, Debug)]
struct PythonResultV5 {
    success: bool,
    error: Option<String>,
    points: Option<Vec<[f64; 2]>>,
    entity_counts: Option<std::collections::HashMap<String, u32>>,
    total_points: Option<usize>,
    processed_entities: Option<usize>,
    total_entities: Option<usize>,
}

/// 从DXF文件中提取用于凸包计算的点（使用V5 Python解析器 - 最宽松版本）
pub fn convex_hull_from_dxf_convex_hull_entities_v5(file_path: &str) -> Result<Vec<DVec2>, String> {
    let path = Path::new(file_path);
    if !path.exists() {
        return Err(format!("File does not exist: {}", file_path));
    }

    // 调用Python脚本
    let python_exe = crate::utils::get_python_exe_path()
        .ok_or_else(|| "Failed to determine Python executable path".to_string())?;
    let script_path = crate::utils::get_python_script_path("convex_hull_dxf_extractor_v5.py")
        .ok_or_else(|| "Failed to determine Python script path".to_string())?;
    let output = Command::new(python_exe)
        .arg(script_path)
        .arg(file_path)
        .output()
        .map_err(|e| format!("Failed to execute Python script: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Python script failed: {}", stderr));
    }

    let stdout = String::from_utf8(output.stdout)
        .map_err(|e| format!("Invalid UTF-8 output from Python script: {}", e))?;

    let result: PythonResultV5 = serde_json::from_str(&stdout)
        .map_err(|e| format!("Failed to parse Python script output as JSON: {}", e))?;

    if !result.success {
        return Err(result.error.unwrap_or_else(|| "Unknown error from Python script".to_string()));
    }

    let points = result.points.ok_or_else(|| "No points in Python script output".to_string())?;
    
    // 转换为DVec2
    let dvec2_points: Vec<DVec2> = points.into_iter()
        .map(|arr| DVec2::new(arr[0], arr[1]))
        .collect();

    if let (Some(counts), Some(total_pts), Some(processed)) = 
        (result.entity_counts, result.total_points, result.processed_entities) {
        println!("Successfully extracted {} convex hull points from DXF file using V5 extractor", dvec2_points.len());
        println!("Processed {} out of {} total entities", processed, counts.values().sum::<u32>());
        println!("Total extracted points: {}", total_pts);
        println!("Entity counts: {:?}", counts);
    }

    Ok(dvec2_points)
}