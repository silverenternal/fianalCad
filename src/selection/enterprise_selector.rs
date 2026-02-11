//! 企业级实体选择器深度实现

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;
use nalgebra::{Vector2, Point2};
use crate::core::entities::{Entity, Point, Line, Circle};
use crate::core::document::Document;
use crate::utils::error::{CadResult, CadError};

/// 企业级实体选择器
pub struct EnterpriseEntitySelector {
    /// 选中的实体集合
    selected_entities: HashSet<String>,
    /// 选择历史记录
    selection_history: VecDeque<HashSet<String>>,
    /// 选择模式
    selection_mode: SelectionMode,
    /// 选择过滤器
    filter: SelectionFilter,
    /// 选择约束
    constraints: SelectionConstraints,
    /// 选择统计信息
    stats: SelectionStats,
    /// 参数映射
    entity_parameters: HashMap<String, HashMap<String, ParameterValue>>,
    /// 选择组管理
    selection_groups: HashMap<String, HashSet<String>>,
    /// 当前激活的选择组
    active_group: Option<String>,
    /// 选择区域
    selection_area: Option<SelectionArea>,
    /// 智能选择模式
    smart_selection: SmartSelectionMode,
}

/// 选择模式枚举
#[derive(Debug, Clone, PartialEq)]
pub enum SelectionMode {
    /// 单选模式
    Single,
    /// 多选模式
    Multiple,
    /// 窗口选择模式
    Window,
    /// 交叉窗口选择模式
    CrossingWindow,
    /// 围栏选择模式
    Fence,
    /// 快速选择模式
    QuickSelect,
    /// 上次选择模式
    Previous,
}

use std::fmt;

/// 选择过滤器
#[derive(Clone)]
#[derive(Default)]
pub struct SelectionFilter {
    /// 包含的图层
    pub include_layers: Option<Vec<String>>,
    /// 排除的图层
    pub exclude_layers: Option<Vec<String>>,
    /// 包含的实体类型
    pub include_types: Option<Vec<EntityType>>,
    /// 排除的实体类型
    pub exclude_types: Option<Vec<EntityType>>,
    /// 最小面积阈值
    pub min_area: Option<f64>,
    /// 最大面积阈值
    pub max_area: Option<f64>,
    /// 最小长度阈值
    pub min_length: Option<f64>,
    /// 最大长度阈值
    pub max_length: Option<f64>,
    /// 颜色过滤
    pub color_filter: Option<u32>,
    /// 线宽过滤
    pub lineweight_filter: Option<i32>,
    /// 自定义过滤函数
    pub custom_filter: Option<Arc<dyn Fn(&dyn Entity) -> bool + Send + Sync>>,
}

impl fmt::Debug for SelectionFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SelectionFilter")
            .field("include_layers", &self.include_layers)
            .field("exclude_layers", &self.exclude_layers)
            .field("include_types", &self.include_types)
            .field("exclude_types", &self.exclude_types)
            .field("min_area", &self.min_area)
            .field("max_area", &self.max_area)
            .field("min_length", &self.min_length)
            .field("max_length", &self.max_length)
            .field("color_filter", &self.color_filter)
            .field("lineweight_filter", &self.lineweight_filter)
            .field("has_custom_filter", &self.custom_filter.is_some())
            .finish()
    }
}


impl SelectionFilter {
    /// 创建仅包含家具的过滤器
    pub fn furniture_only() -> Self {
        Self {
            include_types: Some(vec![EntityType::Furniture]),
            ..Default::default()
        }
    }

    /// 创建仅包含墙体的过滤器
    pub fn walls_only() -> Self {
        Self {
            include_types: Some(vec![EntityType::Wall]),
            ..Default::default()
        }
    }

    /// 创建仅包含边界的过滤器
    pub fn boundaries_only() -> Self {
        Self {
            include_types: Some(vec![EntityType::Boundary]),
            ..Default::default()
        }
    }

    /// 创建仅包含结构元素的过滤器
    pub fn structural_only() -> Self {
        Self {
            include_types: Some(vec![EntityType::Structural]),
            ..Default::default()
        }
    }
}

/// 选择约束
#[derive(Clone)]
pub struct SelectionConstraints {
    /// 最大选择数量
    pub max_selection_count: Option<usize>,
    /// 是否允许重复选择
    pub allow_duplicates: bool,
    /// 是否需要连续性检查
    pub require_continuity: bool,
    /// 是否需要闭合性检查
    pub require_closed: bool,
    /// 是否需要方向性检查
    pub require_direction: bool,
    /// 是否需要比例约束
    pub require_proportional: bool,
    /// 自定义约束函数
    pub custom_constraint: Option<Arc<dyn Fn(&HashSet<String>, &Document) -> bool + Send + Sync>>,
}

impl fmt::Debug for SelectionConstraints {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SelectionConstraints")
            .field("max_selection_count", &self.max_selection_count)
            .field("allow_duplicates", &self.allow_duplicates)
            .field("require_continuity", &self.require_continuity)
            .field("require_closed", &self.require_closed)
            .field("require_direction", &self.require_direction)
            .field("require_proportional", &self.require_proportional)
            .field("has_custom_constraint", &self.custom_constraint.is_some())
            .finish()
    }
}

impl Default for SelectionConstraints {
    fn default() -> Self {
        Self {
            max_selection_count: None,
            allow_duplicates: true,
            require_continuity: false,
            require_closed: false,
            require_direction: false,
            require_proportional: false,
            custom_constraint: None,
        }
    }
}

/// 选择统计信息
#[derive(Debug, Clone)]
pub struct SelectionStats {
    /// 总选择数量
    pub total_selected: usize,
    /// 按类型分类的统计
    pub type_counts: HashMap<EntityType, usize>,
    /// 按图层分类的统计
    pub layer_counts: HashMap<String, usize>,
    /// 总面积
    pub total_area: f64,
    /// 总长度
    pub total_length: f64,
    /// 平均面积
    pub average_area: f64,
    /// 平均长度
    pub average_length: f64,
    /// 选择时间
    pub selection_time: std::time::Duration,
    /// 选择复杂度评分
    pub complexity_score: f64,
}

impl Default for SelectionStats {
    fn default() -> Self {
        Self {
            total_selected: 0,
            type_counts: HashMap::new(),
            layer_counts: HashMap::new(),
            total_area: 0.0,
            total_length: 0.0,
            average_area: 0.0,
            average_length: 0.0,
            selection_time: std::time::Duration::from_millis(0),
            complexity_score: 0.0,
        }
    }
}

/// 参数值枚举
#[derive(Debug, Clone)]
pub enum ParameterValue {
    Integer(i32),
    Float(f64),
    String(String),
    Boolean(bool),
    Point(Point2<f64>),
    Vector(Vector2<f64>),
    Color(u32),
    Array(Vec<ParameterValue>),
}

/// 实体类型枚举
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EntityType {
    Point,
    Line,
    Circle,
    Arc,
    Polygon,
    Polyline,
    Rectangle,
    Ellipse,
    Spline,
    Text,
    Dimension,
    Hatch,
    Furniture,
    Wall,
    Door,
    Window,
    Boundary,
    Structural,
    Annotation,
    Other,
}

/// 选择区域
#[derive(Debug, Clone)]
pub struct SelectionArea {
    /// 区域类型
    pub area_type: SelectionAreaType,
    /// 区域边界
    pub bounds: SelectionBounds,
    /// 是否包含内部点
    pub include_interior: bool,
    /// 是否包含边界点
    pub include_boundary: bool,
}

/// 选择区域类型
#[derive(Debug, Clone)]
pub enum SelectionAreaType {
    Rectangle,
    Circle,
    Polygon,
    Lasso,
}

/// 选择边界
#[derive(Debug, Clone)]
pub struct SelectionBounds {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

/// 智能选择模式
#[derive(Debug, Clone)]
pub enum SmartSelectionMode {
    /// 智能连接选择
    Connected,
    /// 智能相似选择
    Similar,
    /// 智能关联选择
    Associated,
    /// 智能模式匹配
    PatternMatch,
    /// 智能分组选择
    Group,
    /// 关闭智能选择
    Off,
}

impl EnterpriseEntitySelector {
    /// 创建新的企业级实体选择器
    pub fn new() -> Self {
        Self {
            selected_entities: HashSet::new(),
            selection_history: VecDeque::with_capacity(10),
            selection_mode: SelectionMode::Single,
            filter: SelectionFilter::default(),
            constraints: SelectionConstraints::default(),
            stats: SelectionStats::default(),
            entity_parameters: HashMap::new(),
            selection_groups: HashMap::new(),
            active_group: None,
            selection_area: None,
            smart_selection: SmartSelectionMode::Off,
        }
    }

    /// 设置选择模式
    pub fn set_selection_mode(&mut self, mode: SelectionMode) {
        self.selection_mode = mode;
    }

    /// 设置选择过滤器
    pub fn set_filter(&mut self, filter: SelectionFilter) {
        self.filter = filter;
    }

    /// 设置选择约束
    pub fn set_constraints(&mut self, constraints: SelectionConstraints) {
        self.constraints = constraints;
    }

    /// 设置智能选择模式
    pub fn set_smart_selection(&mut self, mode: SmartSelectionMode) {
        self.smart_selection = mode;
    }

    /// 选择实体（按ID）
    pub fn select_entity_by_id(&mut self, entity_id: &str, doc: &Document) -> CadResult<()> {
        if !self.check_constraints(entity_id, doc)? {
            return Err(CadError::ConstraintViolation(format!(
                "Entity {} violates selection constraints", entity_id
            )));
        }

        if self.selected_entities.contains(entity_id)
            && !self.constraints.allow_duplicates {
                return Ok(());
            }

        if let Some(max_count) = self.constraints.max_selection_count {
            if self.selected_entities.len() >= max_count {
                return Err(CadError::MaxSelectionCountReached(max_count));
            }
        }

        self.selected_entities.insert(entity_id.to_string());
        self.update_stats(doc);
        self.record_selection_history();

        Ok(())
    }

    /// 选择实体（按类型）
    pub fn select_entities_by_type(&mut self, doc: &Document, entity_type: EntityType) -> CadResult<()> {
        let mut new_selection = HashSet::new();

        for (layer_name, layer) in doc.layers() {
            if self.should_include_layer(layer_name) {
                for (entity_id, entity) in layer.entities() {
                    if self.matches_type_filter(entity, &entity_type) &&
                       self.matches_custom_filter(entity)
                        && self.check_constraints(entity_id, doc)? {
                            new_selection.insert(entity_id.clone());
                        }
                }
            }
        }

        self.apply_new_selection(new_selection);
        self.update_stats(doc);
        self.record_selection_history();

        Ok(())
    }

    /// 选择实体（按图层）
    pub fn select_entities_by_layer(&mut self, doc: &Document, layer_name: &str) -> CadResult<()> {
        if !doc.layers().contains_key(layer_name) {
            return Err(CadError::LayerNotFound(layer_name.to_string()));
        }

        let mut new_selection = HashSet::new();
        let layer = doc.layers().get(layer_name).unwrap();

        for (entity_id, entity) in layer.entities() {
            if self.matches_type_filter_by_config(entity) &&
               self.matches_custom_filter(entity)
                && self.check_constraints(entity_id, doc)? {
                    new_selection.insert(entity_id.clone());
                }
        }

        self.apply_new_selection(new_selection);
        self.update_stats(doc);
        self.record_selection_history();

        Ok(())
    }

    /// 选择实体（按区域）
    pub fn select_entities_in_area(&mut self, doc: &Document, area: SelectionArea) -> CadResult<()> {
        let mut new_selection = HashSet::new();
        self.selection_area = Some(area);

        for (layer_name, layer) in doc.layers() {
            if self.should_include_layer(layer_name) {
                for (entity_id, entity) in layer.entities() {
                    if self.entity_in_selection_area(entity) &&
                       self.matches_type_filter_by_config(entity) &&
                       self.matches_custom_filter(entity)
                        && self.check_constraints(entity_id, doc)? {
                            new_selection.insert(entity_id.clone());
                        }
                }
            }
        }

        self.apply_new_selection(new_selection);
        self.update_stats(doc);
        self.record_selection_history();

        Ok(())
    }

    /// 智能选择实体
    pub fn smart_select_entities(&mut self, doc: &Document) -> CadResult<()> {
        match &self.smart_selection {
            SmartSelectionMode::Connected => self.select_connected_entities(doc)?,
            SmartSelectionMode::Similar => self.select_similar_entities(doc)?,
            SmartSelectionMode::Associated => self.select_associated_entities(doc)?,
            SmartSelectionMode::PatternMatch => self.select_pattern_matched_entities(doc)?,
            SmartSelectionMode::Group => self.select_group_entities(doc)?,
            SmartSelectionMode::Off => return Ok(()),
        }

        self.update_stats(doc);
        self.record_selection_history();

        Ok(())
    }

    /// 选择连接的实体
    fn select_connected_entities(&mut self, doc: &Document) -> CadResult<()> {
        let mut connected_entities = HashSet::new();
        
        // 从当前选中的实体开始，查找所有连接的实体
        for selected_id in &self.selected_entities {
            let connections = self.find_connected_entities(selected_id, doc)?;
            connected_entities.extend(connections);
        }

        self.selected_entities.extend(connected_entities);
        Ok(())
    }

    /// 选择相似的实体
    fn select_similar_entities(&mut self, doc: &Document) -> CadResult<()> {
        let mut similar_entities = HashSet::new();
        
        // 基于当前选中的实体特征，查找相似的实体
        for selected_id in &self.selected_entities {
            let similarities = self.find_similar_entities(selected_id, doc)?;
            similar_entities.extend(similarities);
        }

        self.selected_entities.extend(similar_entities);
        Ok(())
    }

    /// 选择关联的实体
    fn select_associated_entities(&mut self, doc: &Document) -> CadResult<()> {
        let mut associated_entities = HashSet::new();
        
        // 查找与当前选中实体关联的其他实体
        for selected_id in &self.selected_entities {
            let associations = self.find_associated_entities(selected_id, doc)?;
            associated_entities.extend(associations);
        }

        self.selected_entities.extend(associated_entities);
        Ok(())
    }

    /// 选择模式匹配的实体
    fn select_pattern_matched_entities(&mut self, doc: &Document) -> CadResult<()> {
        let mut pattern_matched_entities = HashSet::new();
        
        // 基于当前选中实体的模式，查找匹配的实体
        for selected_id in &self.selected_entities {
            let matches = self.find_pattern_matches(selected_id, doc)?;
            pattern_matched_entities.extend(matches);
        }

        self.selected_entities.extend(pattern_matched_entities);
        Ok(())
    }

    /// 选择组实体
    fn select_group_entities(&mut self, _doc: &Document) -> CadResult<()> {
        if let Some(ref group_name) = self.active_group {
            if let Some(group_entities) = self.selection_groups.get(group_name) {
                self.selected_entities.extend(group_entities.clone());
            }
        }
        Ok(())
    }

    /// 添加参数到实体
    pub fn add_parameter_to_entity(&mut self, entity_id: &str, param_name: String, value: ParameterValue) -> CadResult<()> {
        if !self.selected_entities.contains(entity_id) {
            return Err(CadError::EntityNotSelected(entity_id.to_string()));
        }

        let params = self.entity_parameters.entry(entity_id.to_string()).or_default();
        params.insert(param_name, value);

        Ok(())
    }

    /// 获取实体参数
    pub fn get_entity_parameters(&self, entity_id: &str) -> Option<&HashMap<String, ParameterValue>> {
        self.entity_parameters.get(entity_id)
    }

    /// 创建选择组
    pub fn create_selection_group(&mut self, group_name: String) -> CadResult<()> {
        if self.selection_groups.contains_key(&group_name) {
            return Err(CadError::GroupAlreadyExists(group_name));
        }

        self.selection_groups.insert(group_name, self.selected_entities.clone());
        Ok(())
    }

    /// 激活选择组
    pub fn activate_group(&mut self, group_name: &str) -> CadResult<()> {
        if !self.selection_groups.contains_key(group_name) {
            return Err(CadError::GroupNotFound(group_name.to_string()));
        }

        self.active_group = Some(group_name.to_string());
        self.selected_entities = self.selection_groups.get(group_name).unwrap().clone();
        Ok(())
    }

    /// 应用选择组
    pub fn apply_group(&mut self, group_name: &str) -> CadResult<()> {
        if let Some(group_entities) = self.selection_groups.get(group_name) {
            self.selected_entities = group_entities.clone();
            Ok(())
        } else {
            Err(CadError::GroupNotFound(group_name.to_string()))
        }
    }

    /// 撤销上一次选择
    pub fn undo_selection(&mut self) -> CadResult<()> {
        if let Some(previous_selection) = self.selection_history.pop_back() {
            self.selected_entities = previous_selection;
            Ok(())
        } else {
            Err(CadError::NoUndoAvailable)
        }
    }

    /// 重做选择
    pub fn redo_selection(&mut self) -> CadResult<()> {
        // 实现重做功能需要额外的数据结构
        Err(CadError::OperationNotSupported("Redo operation not supported".to_string()))
    }

    /// 清空选择
    pub fn clear_selection(&mut self) {
        self.record_selection_history();
        self.selected_entities.clear();
        self.stats = SelectionStats::default();
    }

    /// 获取选中的实体ID列表
    pub fn get_selected_entities(&self) -> Vec<String> {
        self.selected_entities.iter().cloned().collect()
    }

    /// 检查实体是否被选中
    pub fn is_entity_selected(&self, entity_id: &str) -> bool {
        self.selected_entities.contains(entity_id)
    }

    /// 获取选择统计信息
    pub fn get_selection_stats(&self) -> &SelectionStats {
        &self.stats
    }

    /// 获取选择模式
    pub fn get_selection_mode(&self) -> &SelectionMode {
        &self.selection_mode
    }

    /// 获取选择过滤器
    pub fn get_filter(&self) -> &SelectionFilter {
        &self.filter
    }

    /// 获取选择约束
    pub fn get_constraints(&self) -> &SelectionConstraints {
        &self.constraints
    }

    /// 检查约束条件
    fn check_constraints(&self, _entity_id: &str, doc: &Document) -> CadResult<bool> {
        // 检查自定义约束
        if let Some(ref constraint) = self.constraints.custom_constraint {
            if !constraint(&self.selected_entities, doc) {
                return Ok(false);
            }
        }

        Ok(true)
    }

    /// 检查是否包含图层
    fn should_include_layer(&self, layer_name: &str) -> bool {
        if let Some(ref include_layers) = self.filter.include_layers {
            if !include_layers.iter().any(|l| l == layer_name) {
                return false;
            }
        }

        if let Some(ref exclude_layers) = self.filter.exclude_layers {
            if exclude_layers.iter().any(|l| l == layer_name) {
                return false;
            }
        }

        true
    }

    /// 检查实体类型过滤器
    fn matches_type_filter(&self, entity: &Box<dyn Entity>, target_type: &EntityType) -> bool {
        let entity_type = self.get_entity_type(entity);
        &entity_type == target_type
    }

    /// 按配置检查实体类型过滤器
    fn matches_type_filter_by_config(&self, entity: &Box<dyn Entity>) -> bool {
        let entity_type = self.get_entity_type(entity);

        if let Some(ref include_types) = self.filter.include_types {
            if !include_types.contains(&entity_type) {
                return false;
            }
        }

        if let Some(ref exclude_types) = self.filter.exclude_types {
            if exclude_types.contains(&entity_type) {
                return false;
            }
        }

        true
    }

    /// 检查自定义过滤器
    fn matches_custom_filter(&self, entity: &Box<dyn Entity>) -> bool {
        if let Some(ref filter) = self.filter.custom_filter {
            return filter(entity.as_ref());
        }
        true
    }

    /// 获取实体类型
    fn get_entity_type(&self, entity: &Box<dyn Entity>) -> EntityType {
        if entity.as_any().is::<Point>() {
            EntityType::Point
        } else if entity.as_any().is::<Line>() {
            EntityType::Line
        } else if entity.as_any().is::<Circle>() {
            EntityType::Circle
        } else {
            // 更详细的类型判断
            self.infer_entity_type_from_properties(entity)
        }
    }

    /// 从属性推断实体类型
    fn infer_entity_type_from_properties(&self, entity: &Box<dyn Entity>) -> EntityType {
        // 这里可以根据实体的具体属性来推断类型
        // 例如，根据图层名称、颜色、线型等属性
        let layer_name = entity.layer();
        
        // 基于图层名称的关键字来推断类型
        let layer_lower = layer_name.to_lowercase();
        if layer_lower.contains("furn") || layer_lower.contains("seat") || 
           layer_lower.contains("chair") || layer_lower.contains("家具") {
            EntityType::Furniture
        } else if layer_lower.contains("wall") || layer_lower.contains("walls") || 
                  layer_lower.contains("墙") {
            EntityType::Wall
        } else if layer_lower.contains("boundary") || layer_lower.contains("bound") || 
                  layer_lower.contains("边界") {
            EntityType::Boundary
        } else if layer_lower.contains("struct") || layer_lower.contains("beam") || 
                  layer_lower.contains("柱") || layer_lower.contains("梁") {
            EntityType::Structural
        } else {
            EntityType::Other
        }
    }

    /// 检查实体是否在选择区域内
    fn entity_in_selection_area(&self, entity: &Box<dyn Entity>) -> bool {
        if let Some(ref area) = self.selection_area {
            match area.area_type {
                SelectionAreaType::Rectangle => self.entity_in_rect(entity, &area.bounds),
                SelectionAreaType::Circle => self.entity_in_circle(entity, &area.bounds),
                SelectionAreaType::Polygon => self.entity_in_polygon(entity, &area.bounds),
                SelectionAreaType::Lasso => self.entity_in_lasso(entity, &area.bounds),
            }
        } else {
            true // 如果没有定义选择区域，则认为所有实体都在区域内
        }
    }

    /// 检查实体是否在矩形区域内
    fn entity_in_rect(&self, _entity: &Box<dyn Entity>, bounds: &SelectionBounds) -> bool {
        // 临时实现：假设所有实体都位于其起始点附近
        // 在实际实现中，需要ExtendedEntity trait来获取bounding_box
        let dummy_bbox = crate::core::extended_entity::BoundingBox {
            min: glam::DVec2::new(0.0, 0.0),
            max: glam::DVec2::new(1.0, 1.0),
        };
        // 检查边界框是否与选择区域相交
        !(dummy_bbox.max.x < bounds.min_x || dummy_bbox.min.x > bounds.max_x ||
          dummy_bbox.max.y < bounds.min_y || dummy_bbox.min.y > bounds.max_y)
    }

    /// 检查实体是否在圆形区域内
    fn entity_in_circle(&self, _entity: &Box<dyn Entity>, _bounds: &SelectionBounds) -> bool {
        // 实现圆形区域检查逻辑
        true
    }

    /// 检查实体是否在多边形区域内
    fn entity_in_polygon(&self, _entity: &Box<dyn Entity>, _bounds: &SelectionBounds) -> bool {
        // 实现多边形区域检查逻辑
        true
    }

    /// 检查实体是否在套索区域内
    fn entity_in_lasso(&self, _entity: &Box<dyn Entity>, _bounds: &SelectionBounds) -> bool {
        // 实现套索区域检查逻辑
        true
    }

    /// 查找连接的实体
    fn find_connected_entities(&self, entity_id: &str, doc: &Document) -> CadResult<HashSet<String>> {
        let mut connected = HashSet::new();
        
        // 实现连接实体查找算法
        // 这里可以根据几何关系、拓扑关系等来查找连接的实体
        for layer in doc.layers().values() {
            for id in layer.entities().keys() {
                if id != entity_id {
                    // 检查实体是否与目标实体连接
                    if self.entities_are_connected(entity_id, id, doc)? {
                        connected.insert(id.clone());
                    }
                }
            }
        }
        
        Ok(connected)
    }

    /// 检查两个实体是否连接
    fn entities_are_connected(&self, _id1: &str, _id2: &str, _doc: &Document) -> CadResult<bool> {
        // 实现连接性检查算法
        // 这里可以根据几何距离、端点重合等方式来判断
        Ok(false) // 占位符实现
    }

    /// 查找相似的实体
    fn find_similar_entities(&self, entity_id: &str, doc: &Document) -> CadResult<HashSet<String>> {
        let mut similar = HashSet::new();
        
        // 获取参考实体
        let reference_entity = self.get_entity_by_id(entity_id, doc)?;
        
        // 遍历所有实体，查找相似的实体
        for layer in doc.layers().values() {
            for (id, entity) in layer.entities() {
                if id != entity_id {
                    // 检查实体是否与参考实体相似
                    if self.entities_are_similar(&*reference_entity, entity.as_ref())? {
                        similar.insert(id.clone());
                    }
                }
            }
        }
        
        Ok(similar)
    }

    /// 检查两个实体是否相似
    fn entities_are_similar(&self, _entity1: &dyn Entity, _entity2: &dyn Entity) -> CadResult<bool> {
        // 实现相似性检查算法
        // 可以比较几何属性、样式属性等
        Ok(false) // 占位符实现
    }

    /// 查找关联的实体
    fn find_associated_entities(&self, _entity_id: &str, _doc: &Document) -> CadResult<HashSet<String>> {
        let associated = HashSet::new();
        
        // 实现关联实体查找算法
        // 这里可以根据语义关系、空间关系等来查找关联实体
        
        Ok(associated)
    }

    /// 查找模式匹配的实体
    fn find_pattern_matches(&self, _entity_id: &str, _doc: &Document) -> CadResult<HashSet<String>> {
        let matches = HashSet::new();
        
        // 实现模式匹配算法
        // 这里可以根据重复模式、对称模式等来查找匹配实体
        
        Ok(matches)
    }

    /// 通过ID获取实体
    fn get_entity_by_id(&self, entity_id: &str, doc: &Document) -> CadResult<Box<dyn Entity>> {
        for layer in doc.layers().values() {
            if let Some(entity) = layer.entities().get(entity_id) {
                return Ok(entity.clone_box());
            }
        }
        Err(CadError::EntityNotFound(entity_id.to_string()))
    }

    /// 应用新的选择集
    fn apply_new_selection(&mut self, new_selection: HashSet<String>) {
        match self.selection_mode {
            SelectionMode::Single => {
                // 单选模式：只保留一个实体
                if let Some(first) = new_selection.iter().next() {
                    self.selected_entities.clear();
                    self.selected_entities.insert(first.clone());
                }
            },
            SelectionMode::Multiple => {
                // 多选模式：添加到现有选择
                self.selected_entities.extend(new_selection);
            },
            SelectionMode::Window | SelectionMode::CrossingWindow => {
                // 窗口选择模式：替换现有选择
                self.selected_entities = new_selection;
            },
            _ => {
                // 其他模式：替换现有选择
                self.selected_entities = new_selection;
            }
        }
    }

    /// 更新统计信息
    fn update_stats(&mut self, doc: &Document) {
        self.stats.total_selected = self.selected_entities.len();
        
        // 重置统计
        self.stats.type_counts.clear();
        self.stats.layer_counts.clear();
        self.stats.total_area = 0.0;
        self.stats.total_length = 0.0;
        
        // 计算新的统计
        for entity_id in &self.selected_entities {
            if let Some(entity) = self.get_entity_from_doc(entity_id, doc) {
                let entity_type = self.get_entity_type(&entity);
                *self.stats.type_counts.entry(entity_type).or_insert(0) += 1;

                let layer_name = entity.layer();
                *self.stats.layer_counts.entry(layer_name.to_string()).or_insert(0) += 1;

                // 累加面积和长度
                // 注意：这里需要ExtendedEntity trait才能访问area()和length()方法
                // 如果没有实现ExtendedEntity trait，我们需要跳过这些计算
                // self.stats.total_area += entity.area().unwrap_or(0.0);
                // self.stats.total_length += entity.length().unwrap_or(0.0);
            }
        }
        
        if self.stats.total_selected > 0 {
            self.stats.average_area = self.stats.total_area / self.stats.total_selected as f64;
            self.stats.average_length = self.stats.total_length / self.stats.total_selected as f64;
        }
        
        // 计算复杂度评分（基于选择数量、类型多样性等）
        self.stats.complexity_score = self.calculate_complexity_score();
    }

    /// 从文档中获取实体
    fn get_entity_from_doc(&self, entity_id: &str, doc: &Document) -> Option<Box<dyn Entity>> {
        for layer in doc.layers().values() {
            if let Some(entity) = layer.entities().get(entity_id) {
                return Some(entity.clone_box());
            }
        }
        None
    }

    /// 计算复杂度评分
    fn calculate_complexity_score(&self) -> f64 {
        let type_diversity = self.stats.type_counts.len() as f64;
        let layer_diversity = self.stats.layer_counts.len() as f64;
        let entity_count = self.stats.total_selected as f64;
        
        // 复杂度评分 = 类型多样性 × 层多样性 × 实体数量权重
        type_diversity * layer_diversity * (1.0 + entity_count.ln())
    }

    /// 记录选择历史
    fn record_selection_history(&mut self) {
        // 保持最多10个历史记录
        if self.selection_history.len() >= 10 {
            self.selection_history.pop_front();
        }
        self.selection_history.push_back(self.selected_entities.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::document::Document;

    #[test]
    fn test_enterprise_entity_selector_creation() {
        let selector = EnterpriseEntitySelector::new();
        assert_eq!(selector.get_selected_entities().len(), 0);
        assert_eq!(selector.get_selection_mode(), &SelectionMode::Single);
    }

    #[test]
    fn test_selection_modes() {
        let mut selector = EnterpriseEntitySelector::new();
        
        selector.set_selection_mode(SelectionMode::Multiple);
        assert_eq!(selector.get_selection_mode(), &SelectionMode::Multiple);
        
        selector.set_selection_mode(SelectionMode::Window);
        assert_eq!(selector.get_selection_mode(), &SelectionMode::Window);
    }

    #[test]
    fn test_selection_filters() {
        let mut filter = SelectionFilter::default();
        filter.include_layers = Some(vec!["WALL".to_string()]);
        
        assert!(filter.include_layers.is_some());
        assert_eq!(filter.include_layers.as_ref().unwrap()[0], "WALL");
    }

    #[test]
    fn test_entity_types() {
        let mut selector = EnterpriseEntitySelector::new();
        let doc = Document::new();
        
        // 测试类型推断
        assert_eq!(selector.infer_entity_type_from_properties(&create_mock_entity("FURN-CHAIRS")), EntityType::Furniture);
        assert_eq!(selector.infer_entity_type_from_properties(&create_mock_entity("WALL-EXTERIOR")), EntityType::Wall);
        assert_eq!(selector.infer_entity_type_from_properties(&create_mock_entity("BOUNDARY-LAND")), EntityType::Boundary);
    }

    // 辅助函数：创建模拟实体
    fn create_mock_entity(layer_name: &str) -> Box<dyn Entity> {
        use crate::Point;
        Box::new(Point::new(0.0, 0.0, layer_name))
    }
}