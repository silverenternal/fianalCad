use std::process::Command;
use std::path::Path;
use serde_json;
use serde::{Deserialize, Serialize};
use glam::DVec2;

#[derive(Serialize, Deserialize, Debug)]
struct PythonResult {
    success: bool,
    error: Option<String>,
    points: Option<Vec<[f64; 2]>>,
    entity_counts: Option<std::collections::HashMap<String, u32>>,
    total_points: Option<usize>,
    processed_entities: Option<usize>,
    exterior_entities: Option<usize>,
    wall_entities: Option<usize>,
    column_entities: Option<usize>,
    noise_entities_filtered: Option<usize>,
    total_entities: Option<usize>,
    document_bbox: Option<[[f64; 2]; 2]>,
}

/// 从DXF文件中提取用于凸包计算的点（使用增强版V4 Python解析器）
pub fn convex_hull_from_dxf_convex_hull_entities_v4_enhanced(file_path: &str) -> Result<Vec<DVec2>, String> {
    let path = Path::new(file_path);
    if !path.exists() {
        return Err(format!("File does not exist: {}", file_path));
    }

    // 调用Python脚本
    let python_exe = crate::utils::get_python_exe_path()
        .ok_or_else(|| "Failed to determine Python executable path".to_string())?;
    let script_path = crate::utils::get_python_script_path("convex_hull_dxf_extractor_v4_enhanced.py")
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

    let result: PythonResult = serde_json::from_str(&stdout)
        .map_err(|e| format!("Failed to parse Python script output as JSON: {}", e))?;

    if !result.success {
        return Err(result.error.unwrap_or_else(|| "Unknown error from Python script".to_string()));
    }

    let points = result.points.ok_or_else(|| "No points in Python script output".to_string())?;
    
    // 转换为DVec2
    let dvec2_points: Vec<DVec2> = points.into_iter()
        .map(|arr| DVec2::new(arr[0], arr[1]))
        .collect();

    if let (Some(counts), Some(_total_pts), Some(processed), Some(exterior), Some(walls), Some(columns), Some(noise)) = 
        (result.entity_counts, result.total_points, result.processed_entities, result.exterior_entities, result.wall_entities, result.column_entities, result.noise_entities_filtered) {
        println!("Successfully extracted {} convex hull points from DXF file", dvec2_points.len());
        println!("Processed {} out of {} total entities", processed, counts.values().sum::<u32>());
        println!("Identified {} exterior entities, {} wall entities and {} column entities", exterior, walls, columns);
        println!("Filtered out {} noise entities", noise);
        if let Some(bbox) = result.document_bbox {
            println!("Document bounding box: ({:.2}, {:.2}) to ({:.2}, {:.2})", bbox[0][0], bbox[0][1], bbox[1][0], bbox[1][1]);
        }
        println!("Entity counts: {:?}", counts);
    }

    Ok(dvec2_points)
}