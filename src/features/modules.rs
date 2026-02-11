//! 功能模块管理器 - 用于解耦不同功能组件

use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// 功能模块接口
pub trait FeatureModule: Send + Sync {
    /// 模块名称
    fn name(&self) -> &str;
    
    /// 检查模块是否可用
    fn is_available(&self) -> bool;
    
    /// 初始化模块
    fn initialize(&mut self) -> Result<(), Box<dyn std::error::Error>>;
    
    /// 销毁模块
    fn destroy(&mut self) -> Result<(), Box<dyn std::error::Error>>;
    
    /// 获取模块状态
    fn status(&self) -> ModuleStatus;
}

/// 模块状态枚举
#[derive(Debug, Clone, PartialEq)]
pub enum ModuleStatus {
    /// 未初始化
    Uninitialized,
    /// 已初始化
    Initialized,
    /// 运行中
    Running,
    /// 已停止
    Stopped,
    /// 错误状态
    Error(String),
}

/// 功能模块管理器
pub struct ModuleManager {
    modules: HashMap<String, Arc<RwLock<dyn FeatureModule>>>,
    dependencies: HashMap<String, Vec<String>>,
}

impl ModuleManager {
    /// 创建新的模块管理器
    pub fn new() -> Self {
        Self {
            modules: HashMap::new(),
            dependencies: HashMap::new(),
        }
    }

    /// 注册模块
    pub fn register_module(
        &mut self,
        module: Arc<RwLock<dyn FeatureModule>>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let name = module.read().unwrap().name().to_string();
        self.modules.insert(name, module);
        Ok(())
    }

    /// 设置模块依赖关系
    pub fn set_dependencies(&mut self, module_name: &str, dependencies: Vec<String>) {
        self.dependencies.insert(module_name.to_string(), dependencies);
    }

    /// 获取模块
    pub fn get_module(&self, name: &str) -> Option<Arc<RwLock<dyn FeatureModule>>> {
        self.modules.get(name).cloned()
    }

    /// 初始化所有模块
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

    /// 计算初始化顺序（拓扑排序）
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

    /// 访问模块进行拓扑排序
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

    /// 销毁所有模块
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

    /// 获取所有模块的状态
    pub fn get_all_statuses(&self) -> HashMap<String, ModuleStatus> {
        let mut statuses = HashMap::new();
        
        for (name, module) in &self.modules {
            let status = module.read().unwrap().status();
            statuses.insert(name.clone(), status);
        }
        
        statuses
    }
}

// 实现一些具体的模块示例

/// 实体选择模块
pub struct EntitySelectionModule {
    available: bool,
    status: ModuleStatus,
}

impl Default for EntitySelectionModule {
    fn default() -> Self {
        Self::new()
    }
}

impl EntitySelectionModule {
    pub fn new() -> Self {
        Self {
            available: true,
            status: ModuleStatus::Uninitialized,
        }
    }
}

impl FeatureModule for EntitySelectionModule {
    fn name(&self) -> &str {
        "entity_selection"
    }
    
    fn is_available(&self) -> bool {
        self.available
    }
    
    fn initialize(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.status = ModuleStatus::Initialized;
        println!("Entity selection module initialized");
        Ok(())
    }
    
    fn destroy(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.status = ModuleStatus::Stopped;
        println!("Entity selection module destroyed");
        Ok(())
    }
    
    fn status(&self) -> ModuleStatus {
        self.status.clone()
    }
}

/// 座位识别模块
pub struct SeatingRecognitionModule {
    available: bool,
    status: ModuleStatus,
}

impl Default for SeatingRecognitionModule {
    fn default() -> Self {
        Self::new()
    }
}

impl SeatingRecognitionModule {
    pub fn new() -> Self {
        Self {
            available: true,
            status: ModuleStatus::Uninitialized,
        }
    }
}

impl FeatureModule for SeatingRecognitionModule {
    fn name(&self) -> &str {
        "seating_recognition"
    }
    
    fn is_available(&self) -> bool {
        self.available
    }
    
    fn initialize(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.status = ModuleStatus::Initialized;
        println!("Seating recognition module initialized");
        Ok(())
    }
    
    fn destroy(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.status = ModuleStatus::Stopped;
        println!("Seating recognition module destroyed");
        Ok(())
    }
    
    fn status(&self) -> ModuleStatus {
        self.status.clone()
    }
}

/// 渲染模块
pub struct RenderingModule {
    available: bool,
    status: ModuleStatus,
}

impl Default for RenderingModule {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderingModule {
    pub fn new() -> Self {
        Self {
            available: true,
            status: ModuleStatus::Uninitialized,
        }
    }
}

impl FeatureModule for RenderingModule {
    fn name(&self) -> &str {
        "rendering"
    }
    
    fn is_available(&self) -> bool {
        self.available
    }
    
    fn initialize(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.status = ModuleStatus::Initialized;
        println!("Rendering module initialized");
        Ok(())
    }
    
    fn destroy(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.status = ModuleStatus::Stopped;
        println!("Rendering module destroyed");
        Ok(())
    }
    
    fn status(&self) -> ModuleStatus {
        self.status.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, RwLock};

    #[test]
    fn test_module_registration() {
        let mut manager = ModuleManager::new();
        
        let selection_module = Arc::new(RwLock::new(EntitySelectionModule::new()));
        let seating_module = Arc::new(RwLock::new(SeatingRecognitionModule::new()));
        
        manager.register_module(selection_module).unwrap();
        manager.register_module(seating_module).unwrap();
        
        assert!(manager.get_module("entity_selection").is_some());
        assert!(manager.get_module("seating_recognition").is_some());
    }

    #[test]
    fn test_module_initialization() {
        let mut manager = ModuleManager::new();
        
        let selection_module = Arc::new(RwLock::new(EntitySelectionModule::new()));
        manager.register_module(selection_module).unwrap();
        
        manager.initialize_all().unwrap();
        
        let statuses = manager.get_all_statuses();
        assert_eq!(statuses.get("entity_selection"), Some(&ModuleStatus::Initialized));
    }

    #[test]
    fn test_module_dependencies() {
        let mut manager = ModuleManager::new();
        
        let rendering_module = Arc::new(RwLock::new(RenderingModule::new()));
        let selection_module = Arc::new(RwLock::new(EntitySelectionModule::new()));
        
        manager.register_module(rendering_module).unwrap();
        manager.register_module(selection_module).unwrap();
        
        // 设置依赖关系：实体选择模块依赖渲染模块
        manager.set_dependencies("entity_selection", vec!["rendering".to_string()]);
        
        manager.initialize_all().unwrap();
        
        let statuses = manager.get_all_statuses();
        assert_eq!(statuses.get("rendering"), Some(&ModuleStatus::Initialized));
        assert_eq!(statuses.get("entity_selection"), Some(&ModuleStatus::Initialized));
    }
}