//! 功能配置文件

use crate::features::{FeatureConfig, FeatureFlag};

/// 获取默认功能配置
pub fn default_feature_config() -> FeatureConfig {
    let mut config = FeatureConfig::new();
    
    // 启用核心功能
    config.enable_feature(FeatureFlag::EntitySelection);
    config.enable_feature(FeatureFlag::SeatingRecognition);
    config.enable_feature(FeatureFlag::ConvexHull);
    config.enable_feature(FeatureFlag::FileIO);
    
    // 设置一些默认参数
    config.set_param("max_entities".to_string(), 10000);
    config.set_param("selection_precision".to_string(), 0.01);
    config.set_param("render_quality".to_string(), "high");
    
    config
}

/// 从配置文件路径加载功能配置
pub fn load_feature_config_from_file(path: &str) -> Result<FeatureConfig, Box<dyn std::error::Error>> {
    // 如果文件不存在，创建默认配置
    if !std::path::Path::new(path).exists() {
        let config = default_feature_config();
        config.save_to_file(path)?;
        return Ok(config);
    }
    
    FeatureConfig::load_from_file(path)
}

/// 初始化全局功能管理器
pub fn init_feature_manager() -> Result<(), Box<dyn std::error::Error>> {
    let config = load_feature_config_from_file("config/features.json")?;
    crate::features::FeatureManager::init_global(config);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = default_feature_config();
        assert!(config.is_enabled(&FeatureFlag::EntitySelection));
        assert!(config.is_enabled(&FeatureFlag::SeatingRecognition));
    }

    #[test]
    fn test_load_config_from_file() {
        // 创建临时配置文件进行测试
        let temp_path = "test_features.json";
        let config = default_feature_config();
        config.save_to_file(temp_path).unwrap();
        
        let loaded_config = load_feature_config_from_file(temp_path).unwrap();
        assert!(loaded_config.is_enabled(&FeatureFlag::EntitySelection));
        
        // 清理临时文件
        std::fs::remove_file(temp_path).unwrap();
    }
}