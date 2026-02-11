//! 功能配置和开关管理模块
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub mod modules;
pub mod config;
pub mod component_mapper;

/// 功能配置枚举
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FeatureFlag {
    /// 实体选择功能
    EntitySelection,
    /// 座位识别功能
    SeatingRecognition,
    /// 凸包计算功能
    ConvexHull,
    /// 渲染功能
    Rendering,
    /// 参数化功能
    Parametric,
    /// 企业级功能
    EnterpriseFeatures,
    /// 文件导入导出功能
    FileIO,
    /// 用户界面功能
    UI,
    /// 数据库功能
    Database,
    /// 网络功能
    Network,
}

/// 功能配置结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureConfig {
    /// 启用的功能标志映射
    pub enabled_features: HashMap<FeatureFlag, bool>,
    /// 功能参数配置
    pub feature_params: HashMap<String, serde_json::Value>,
}

impl Default for FeatureConfig {
    fn default() -> Self {
        let mut enabled_features = HashMap::new();

        // 默认启用核心功能
        enabled_features.insert(FeatureFlag::EntitySelection, true);
        enabled_features.insert(FeatureFlag::SeatingRecognition, true);
        enabled_features.insert(FeatureFlag::ConvexHull, true);
        enabled_features.insert(FeatureFlag::Rendering, true);
        enabled_features.insert(FeatureFlag::Parametric, true);
        enabled_features.insert(FeatureFlag::FileIO, true);

        // 默认禁用高级功能
        enabled_features.insert(FeatureFlag::EnterpriseFeatures, false);
        enabled_features.insert(FeatureFlag::UI, false);
        enabled_features.insert(FeatureFlag::Database, false);
        enabled_features.insert(FeatureFlag::Network, false);

        Self {
            enabled_features,
            feature_params: HashMap::new(),
        }
    }
}

impl FeatureConfig {
    /// 创建一个新的功能配置
    pub fn new() -> Self {
        Self::default()
    }

    /// 检查特定功能是否已启用
    pub fn is_enabled(&self, flag: &FeatureFlag) -> bool {
        *self.enabled_features.get(flag).unwrap_or(&false)
    }

    /// 启用特定功能
    pub fn enable_feature(&mut self, flag: FeatureFlag) {
        self.enabled_features.insert(flag, true);
    }

    /// 禁用特定功能
    pub fn disable_feature(&mut self, flag: FeatureFlag) {
        self.enabled_features.insert(flag, false);
    }

    /// 设置功能参数
    pub fn set_param<T: Into<serde_json::Value>>(&mut self, key: String, value: T) {
        self.feature_params.insert(key, value.into());
    }

    /// 获取功能参数
    pub fn get_param(&self, key: &str) -> Option<&serde_json::Value> {
        self.feature_params.get(key)
    }

    /// 从JSON字符串加载配置
    pub fn from_json(json_str: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json_str)
    }

    /// 转换为JSON字符串
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    /// 从文件加载配置
    pub fn load_from_file(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let content = std::fs::read_to_string(path)?;
        let config: FeatureConfig = serde_json::from_str(&content)?;
        Ok(config)
    }

    /// 保存配置到文件
    pub fn save_to_file(&self, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(path, json)?;
        Ok(())
    }
}

/// 全局功能管理器
pub struct FeatureManager {
    config: FeatureConfig,
}

impl FeatureManager {
    /// 创建新的功能管理器
    pub fn new(config: FeatureConfig) -> Self {
        Self { config }
    }

    /// 获取默认的功能管理器
    pub fn default() -> Self {
        Self::new(FeatureConfig::default())
    }

    /// 检查功能是否启用
    pub fn is_enabled(&self, flag: &FeatureFlag) -> bool {
        self.config.is_enabled(flag)
    }

    /// 启用功能
    pub fn enable(&mut self, flag: FeatureFlag) {
        self.config.enable_feature(flag);
    }

    /// 禁用功能
    pub fn disable(&mut self, flag: FeatureFlag) {
        self.config.disable_feature(flag);
    }

    /// 获取配置引用
    pub fn config(&self) -> &FeatureConfig {
        &self.config
    }

    /// 获取配置的可变引用
    pub fn config_mut(&mut self) -> &mut FeatureConfig {
        &mut self.config
    }
}

// 全局功能管理器实例
static mut FEATURE_MANAGER: Option<FeatureManager> = None;
static INIT: std::sync::Once = std::sync::Once::new();

impl FeatureManager {
    /// 初始化全局功能管理器
    pub fn init_global(config: FeatureConfig) {
        unsafe {
            INIT.call_once(|| {
                FEATURE_MANAGER = Some(FeatureManager::new(config));
            });
        }
    }

    /// 获取全局功能管理器的不可变引用
    pub fn global() -> &'static FeatureManager {
        unsafe {
            FEATURE_MANAGER.as_ref().expect("FeatureManager not initialized")
        }
    }

    /// 获取全局功能管理器的可变引用
    pub fn global_mut() -> &'static mut FeatureManager {
        unsafe {
            FEATURE_MANAGER.as_mut().expect("FeatureManager not initialized")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_feature_config_default() {
        let config = FeatureConfig::default();

        assert!(config.is_enabled(&FeatureFlag::EntitySelection));
        assert!(config.is_enabled(&FeatureFlag::SeatingRecognition));
        assert!(!config.is_enabled(&FeatureFlag::EnterpriseFeatures));
    }

    #[test]
    fn test_feature_enable_disable() {
        let mut config = FeatureConfig::default();

        assert!(!config.is_enabled(&FeatureFlag::EnterpriseFeatures));
        config.enable_feature(FeatureFlag::EnterpriseFeatures);
        assert!(config.is_enabled(&FeatureFlag::EnterpriseFeatures));

        config.disable_feature(FeatureFlag::EntitySelection);
        assert!(!config.is_enabled(&FeatureFlag::EntitySelection));
    }

    #[test]
    fn test_feature_params() {
        let mut config = FeatureConfig::default();

        config.set_param("max_entities".to_string(), 1000);
        config.set_param("precision".to_string(), 0.01);

        assert_eq!(config.get_param("max_entities").unwrap().as_i64(), Some(1000));
        assert_eq!(config.get_param("precision").unwrap().as_f64(), Some(0.01));
    }

    #[test]
    fn test_feature_manager() {
        let config = FeatureConfig::default();
        let mut manager = FeatureManager::new(config);

        assert!(manager.is_enabled(&FeatureFlag::EntitySelection));
        manager.disable(FeatureFlag::EntitySelection);
        assert!(!manager.is_enabled(&FeatureFlag::EntitySelection));
    }

    #[test]
    fn test_global_feature_manager() {
        let config = FeatureConfig::default();
        FeatureManager::init_global(config);

        let global = FeatureManager::global();
        assert!(global.is_enabled(&FeatureFlag::EntitySelection));

        let mut global_mut = FeatureManager::global_mut();
        global_mut.disable(FeatureFlag::EntitySelection);
        assert!(!global_mut.is_enabled(&FeatureFlag::EntitySelection));
    }
}