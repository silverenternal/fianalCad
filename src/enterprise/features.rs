//! 企业级功能开关和模块解耦系统 - 演示实现

use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use serde::{Deserialize, Serialize};

/// 功能标志枚举
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FeatureFlag {
    EntitySelection,
    SeatingRecognition,
    ConvexHull,
    Rendering,
    Parametric,
    EnterpriseFeatures,
    FileIO,
    UI,
    Database,
    Network,
}

/// 功能配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureConfig {
    pub enabled_features: HashMap<FeatureFlag, bool>,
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
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_enabled(&self, flag: &FeatureFlag) -> bool {
        *self.enabled_features.get(flag).unwrap_or(&false)
    }

    pub fn enable_feature(&mut self, flag: FeatureFlag) {
        self.enabled_features.insert(flag, true);
    }

    pub fn disable_feature(&mut self, flag: FeatureFlag) {
        self.enabled_features.insert(flag, false);
    }

    pub fn set_param<T: Into<serde_json::Value>>(&mut self, key: String, value: T) {
        self.feature_params.insert(key, value.into());
    }

    pub fn get_param(&self, key: &str) -> Option<&serde_json::Value> {
        self.feature_params.get(key)
    }
}

/// 功能管理器
pub struct FeatureManager {
    config: FeatureConfig,
}

impl FeatureManager {
    pub fn new(config: FeatureConfig) -> Self {
        Self { config }
    }

    pub fn default() -> Self {
        Self::new(FeatureConfig::default())
    }

    pub fn is_enabled(&self, flag: &FeatureFlag) -> bool {
        self.config.is_enabled(flag)
    }

    pub fn enable(&mut self, flag: FeatureFlag) {
        self.config.enable_feature(flag);
    }

    pub fn disable(&mut self, flag: FeatureFlag) {
        self.config.disable_feature(flag);
    }

    pub fn config(&self) -> &FeatureConfig {
        &self.config
    }

    pub fn config_mut(&mut self) -> &mut FeatureConfig {
        &mut self.config
    }
}

// 全局功能管理器实例
static mut FEATURE_MANAGER: Option<FeatureManager> = None;
static INIT: std::sync::Once = std::sync::Once::new();

impl FeatureManager {
    pub fn init_global(config: FeatureConfig) {
        unsafe {
            INIT.call_once(|| {
                FEATURE_MANAGER = Some(FeatureManager::new(config));
            });
        }
    }

    pub fn global() -> &'static FeatureManager {
        unsafe {
            FEATURE_MANAGER.as_ref().expect("FeatureManager not initialized")
        }
    }

    pub fn global_mut() -> &'static mut FeatureManager {
        unsafe {
            FEATURE_MANAGER.as_mut().expect("FeatureManager not initialized")
        }
    }
}

/// 功能模块接口
pub trait FeatureModule: Send + Sync {
    fn name(&self) -> &str;
    fn is_available(&self) -> bool;
    fn initialize(&mut self) -> Result<(), Box<dyn std::error::Error>>;
    fn destroy(&mut self) -> Result<(), Box<dyn std::error::Error>>;
    fn status(&self) -> ModuleStatus;
}

/// 模块状态
#[derive(Debug, Clone, PartialEq)]
pub enum ModuleStatus {
    Uninitialized,
    Initialized,
    Running,
    Stopped,
    Error(String),
}

/// 模块管理器
pub struct ModuleManager {
    modules: HashMap<String, Arc<RwLock<dyn FeatureModule>>>,
    dependencies: HashMap<String, Vec<String>>,
}

impl ModuleManager {
    pub fn new() -> Self {
        Self {
            modules: HashMap::new(),
            dependencies: HashMap::new(),
        }
    }

    pub fn register_module(
        &mut self,
        module: Arc<RwLock<dyn FeatureModule>>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let name = module.read().unwrap().name().to_string();
        self.modules.insert(name, module);
        Ok(())
    }

    pub fn get_module(&self, name: &str) -> Option<Arc<RwLock<dyn FeatureModule>>> {
        self.modules.get(name).cloned()
    }

    pub fn initialize_all(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        // 按依赖顺序初始化模块
        let init_order = self.calculate_init_order()?;
        
        for module_name in init_order {
            if let Some(module) = self.modules.get(&module_name) {
                let mut module_guard = module.write().unwrap();
                if module_guard.is_available() {
                    module_guard.initialize()?;
                }
            }
        }
        
        Ok(())
    }

    pub fn destroy_all(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        // 按相反顺序销毁模块
        let mut destroy_order = self.calculate_init_order()?;
        destroy_order.reverse();
        
        for module_name in destroy_order {
            if let Some(module) = self.modules.get(&module_name) {
                let mut module_guard = module.write().unwrap();
                module_guard.destroy()?;
            }
        }
        
        Ok(())
    }

    fn calculate_init_order(&self) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let mut visited = HashMap::new();
        let mut order = Vec::new();
        let mut temp = HashMap::new();
        
        for module_name in self.modules.keys() {
            if !visited.contains_key(module_name) {
                self.visit_module(module_name, &mut visited, &mut temp, &mut order)?;
            }
        }
        
        Ok(order)
    }

    fn visit_module(
        &self,
        module_name: &String,
        visited: &mut HashMap<String, bool>,
        temp: &mut HashMap<String, bool>,
        order: &mut Vec<String>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if *visited.get(module_name).unwrap_or(&false) {
            return Ok(());
        }
        
        if *temp.get(module_name).unwrap_or(&false) {
            return Err("Circular dependency detected".into());
        }
        
        temp.insert(module_name.clone(), true);
        
        if let Some(deps) = self.dependencies.get(module_name) {
            for dep in deps {
                if self.modules.contains_key(dep) {
                    self.visit_module(dep, visited, temp, order)?;
                }
            }
        }
        
        temp.remove(module_name);
        visited.insert(module_name.clone(), true);
        order.push(module_name.clone());
        
        Ok(())
    }

    pub fn get_all_statuses(&self) -> HashMap<String, ModuleStatus> {
        let mut statuses = HashMap::new();
        
        for (name, module) in &self.modules {
            let status = module.read().unwrap().status();
            statuses.insert(name.clone(), status);
        }
        
        statuses
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockModule {
        name: String,
        available: bool,
        status: ModuleStatus,
    }

    impl MockModule {
        fn new(name: &str) -> Self {
            Self {
                name: name.to_string(),
                available: true,
                status: ModuleStatus::Uninitialized,
            }
        }
    }

    impl FeatureModule for MockModule {
        fn name(&self) -> &str {
            &self.name
        }

        fn is_available(&self) -> bool {
            self.available
        }

        fn initialize(&mut self) -> Result<(), Box<dyn std::error::Error>> {
            self.status = ModuleStatus::Initialized;
            Ok(())
        }

        fn destroy(&mut self) -> Result<(), Box<dyn std::error::Error>> {
            self.status = ModuleStatus::Stopped;
            Ok(())
        }

        fn status(&self) -> ModuleStatus {
            self.status.clone()
        }
    }

    #[test]
    fn test_feature_config() {
        let config = FeatureConfig::default();
        assert!(config.is_enabled(&FeatureFlag::EntitySelection));
        assert!(!config.is_enabled(&FeatureFlag::EnterpriseFeatures));
    }

    #[test]
    fn test_feature_manager() {
        let mut manager = FeatureManager::default();
        assert!(manager.is_enabled(&FeatureFlag::EntitySelection));
        
        manager.disable(FeatureFlag::EntitySelection);
        assert!(!manager.is_enabled(&FeatureFlag::EntitySelection));
    }

    #[test]
    fn test_module_manager() {
        let mut manager = ModuleManager::new();
        
        let mock_module = Arc::new(RwLock::new(MockModule::new("test_module")));
        manager.register_module(mock_module).unwrap();
        
        assert!(manager.get_module("test_module").is_some());
        
        manager.initialize_all().unwrap();
        
        let statuses = manager.get_all_statuses();
        assert_eq!(statuses.get("test_module"), Some(&ModuleStatus::Initialized));
    }
}