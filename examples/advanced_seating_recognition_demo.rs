//! 高级座位识别示例
//! 演示如何使用基于多特征权重投票+阵列特征过滤的完全自动化识别方案

use final_cad_lib::dxf_analysis::{analyze_dxf_with_subprocess, DxfAnalysisData};
use final_cad_lib::seating::recognition_strategy::{RecognitionStrategy, SeatingRecognition};
#[cfg(feature = "python-integration")]
use final_cad_lib::seating::{recognize_seating_with_python, RecognitionResult};
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 设置环境变量以启用Python集成（如果可用）
    #[cfg(feature = "python-integration")]
    {
        println!("高级座位识别示例 - 使用Python引擎");
        
        // 检查是否存在DXF文件
        let dxf_path = "./dxfs/example.dxf"; // 替换为实际的DXF文件路径
        if Path::new(dxf_path).exists() {
            // 使用Python实现的高级识别
            match recognize_seating_with_python(dxf_path) {
                Ok(result) => {
                    println!("成功识别到 {} 个有效椅子", result.total_valid_chairs);
                    println!("初始候选数量: {}", result.initial_candidates);
                    println!("过滤掉的离散误判数量: {}", result.filtered_discrete_count);
                    println!("过滤说明: {}", result.filter_note);
                    
                    for (i, chair) in result.chairs.iter().enumerate() {
                        println!("椅子 {}: 位置=({:.2}, {:.2}), 图层={}, 实体类型={}, 得分={:.2}", 
                                i+1, chair.position.0, chair.position.1, 
                                chair.layer, chair.entity_type, chair.score);
                    }
                }
                Err(e) => {
                    eprintln!("识别失败: {}", e);
                    // 如果Python识别失败，回退到Rust实现
                    fallback_to_rust_recognition(dxf_path)?;
                }
            }
        } else {
            println!("未找到DXF文件: {}, 尝试使用Rust内置识别", dxf_path);
            fallback_to_rust_recognition("./dxfs/example.dxf")?;
        }
    }
    
    #[cfg(not(feature = "python-integration"))]
    {
        println!("Python集成未启用，使用Rust内置识别策略");
        fallback_to_rust_recognition("./dxfs/example.dxf")?;
    }
    
    Ok(())
}

fn fallback_to_rust_recognition(dxf_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    // 使用Rust内置的识别策略
    let strategies = [
        RecognitionStrategy::LayerBased { 
            layer_keywords: vec!["FURN".to_string(), "CHAIR".to_string(), "SEAT".to_string()] 
        },
        RecognitionStrategy::Algorithmic { 
            min_radius: 8.0, 
            max_radius: 15.0 
        },
        RecognitionStrategy::Hybrid { 
            layer_keywords: vec!["FURN".to_string(), "CHAIR".to_string()], 
            min_radius: 8.0, 
            max_radius: 15.0 
        },
    ];

    for strategy in &strategies {
        println!("\n使用策略: {}", strategy.description());
        
        // 这里我们模拟从DXF分析数据中识别座位
        // 在实际应用中，您需要先分析DXF文件
        match analyze_dxf_with_subprocess(dxf_path) {
            Ok(analysis_data) => {
                let seats = strategy.recognize_seating_from_analysis(&analysis_data);
                println!("识别到 {} 个座位", seats.len());

                for (i, seat) in seats.iter().enumerate() {
                    println!("  座位 {}: 位置=({:.2}, {:.2}), 半径={:.2}, 来源={:?}",
                            i+1, seat.position.x, seat.position.y, seat.radius, seat.source_type);
                }
            }
            Err(e) => {
                eprintln!("分析DXF文件失败: {}", e);
            }
        }
    }
    
    Ok(())
}