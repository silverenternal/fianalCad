//! 高级座位识别模块
//! 提供基于Python的高级座位识别功能

use pyo3::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChairInfo {
    pub position: (f64, f64),
    pub layer: String,
    pub entity_type: String,
    pub score: f64,
    pub details: Option<HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecognitionResult {
    pub total_valid_chairs: usize,
    pub initial_candidates: usize,
    pub filtered_discrete_count: usize,
    pub chairs: Vec<ChairInfo>,
    pub filter_note: String,
    pub config: HashMap<String, serde_json::Value>,
}

/// 使用Python实现的高级座位识别
pub fn recognize_seating_with_python(dxf_path: &str) -> Result<RecognitionResult, Box<dyn std::error::Error>> {
    Python::with_gil(|py| -> PyResult<RecognitionResult> {
        // 导入Python模块
        let advanced_recognition = PyModule::from_code_bound(
            py,
            r#"
import sys
import os
import importlib.util

# 获取当前文件的目录（src/seating）
current_dir = os.path.dirname(os.path.abspath('.'))
# 构建到dxf_analyze目录的路径
dxf_analyze_path = os.path.join(os.getcwd(), "dxf_analyze")

# 添加dxf_analyze目录到Python路径
sys.path.insert(0, dxf_analyze_path)

# 使用importlib直接从文件加载模块
module_path = os.path.join(dxf_analyze_path, "advanced_seating_recognition.py")
spec = importlib.util.spec_from_file_location("advanced_seating_recognition", module_path)
advanced_seating_recognition = importlib.util.module_from_spec(spec)
spec.loader.exec_module(advanced_seating_recognition)

# 获取AdvancedSeatingRecognizer类
AdvancedSeatingRecognizer = advanced_seating_recognition.AdvancedSeatingRecognizer

def recognize_chairs(dxf_path):
    recognizer = AdvancedSeatingRecognizer()
    result = recognizer.auto_identify_chairs(dxf_path)
    return result
            "#,
            "advanced_seating_recognition_wrapper",
            "advanced_seating_recognition_wrapper",
        )?;

        let recognize_func = advanced_recognition.getattr("recognize_chairs")?;
        let result_py = recognize_func.call1((dxf_path,))?;

        // 将Python结果转换为Rust结构
        let result_str: String = result_py.str()?.to_string_lossy().to_string();

        // 解析JSON字符串
        let result: RecognitionResult = match serde_json::from_str(&result_str) {
            Ok(parsed_result) => parsed_result,
            Err(e) => {
                return Err(PyErr::new::<pyo3::exceptions::PyValueError, _>(
                    format!("Failed to parse Python result: {}", e)
                ));
            }
        };

        Ok(result)
    })
    .map_err(|e| format!("Python execution error: {}", e).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_recognize_seating_with_python() {
        // 注意：此测试需要有效的DXF文件路径
        // let result = recognize_seating_with_python("test.dxf");
        // assert!(result.is_ok());
    }
}