//! 语义标注系统
//!
//! 实现边界段的语义与材料标签分配功能
//! 支持多种边界材料类型和语义标签

use std::collections::{HashMap, HashSet};
use glam::DVec2;
use crate::algorithms::topology_builder::{EdgeId, NodeId};
use crate::selection::bondary_selector::BoundarySelector;

use ordered_float::OrderedFloat;

/// 边界材料类型枚举
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BoundaryMaterial {
    /// 硬墙 - 高反射材料
    HardWall,
    /// 吸声墙 - 高吸收材料
    SoundAbsorbingWall,
    /// 开口 - 无阻碍空间
    Opening,
    /// 门 - 可通行开口
    Door,
    /// 窗 - 透明或半透明材料
    Window,
    /// 玻璃 - 透明材料
    Glass,
    /// 帘幕 - 软隔断
    Curtain,
    /// 通风口 - 空气流通口
    Vent,
    /// 自定义材料 - 具有指定参数
    Custom { name: String, absorption_coefficient: OrderedFloat<f64>, transmission_loss: OrderedFloat<f64> },
}

/// 语义标签类型
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SemanticLabel {
    /// 房间
    Room { name: String },
    /// 走廊
    Corridor,
    /// 门厅
    Lobby,
    /// 楼梯间
    Stairwell,
    /// 电梯间
    ElevatorShaft,
    /// 卫生间
    Bathroom,
    /// 厨房
    Kitchen,
    /// 办公室
    Office,
    /// 会议室
    MeetingRoom,
    /// 教室
    Classroom,
    /// 礼堂
    Auditorium,
    /// 休息区
    Lounge,
    /// 设备间
    EquipmentRoom,
    /// 存储间
    Storage,
    /// 自定义标签
    Custom(String),
}

/// 边界标注项
#[derive(Debug, Clone)]
pub struct BoundaryAnnotation {
    /// 边界ID（边ID或节点ID）
    pub id: BoundaryId,
    /// 材料类型
    pub material: BoundaryMaterial,
    /// 语义标签
    pub semantic_label: SemanticLabel,
    /// 置信度（0.0-1.0）
    pub confidence: f64,
    /// 注释说明
    pub notes: String,
    /// 创建时间戳
    pub timestamp: u64,
}

/// 边界ID枚举
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BoundaryId {
    /// 边ID
    Edge(EdgeId),
    /// 节点ID
    Node(NodeId),
    /// 边界段（由多个边组成）
    Segment(Vec<EdgeId>),
}

/// 语义标注系统主结构
pub struct SemanticAnnotationSystem {
    /// 边界标注映射
    boundary_annotations: HashMap<BoundaryId, BoundaryAnnotation>,
    /// 语义标签到边界的映射
    label_to_boundaries: HashMap<SemanticLabel, HashSet<BoundaryId>>,
    /// 材料类型到边界的映射
    material_to_boundaries: HashMap<BoundaryMaterial, HashSet<BoundaryId>>,
    /// 自动标注规则
    auto_annotation_rules: Vec<AnnotationRule>,
    /// 当前使用的边界选择器
    boundary_selector: Option<BoundarySelector>,
}

/// 标注规则
#[derive(Debug, Clone)]
pub struct AnnotationRule {
    /// 规则名称
    pub name: String,
    /// 触发条件
    pub condition: RuleCondition,
    /// 应用的材料类型
    pub material: BoundaryMaterial,
    /// 应用的语义标签
    pub semantic_label: SemanticLabel,
    /// 规则优先级
    pub priority: u32,
}

/// 规则条件
#[derive(Debug, Clone)]
pub enum RuleCondition {
    /// 基于图层名称
    LayerName(String),
    /// 基于几何特征
    GeometricFeature(GeometricFeatureCondition),
    /// 基于位置
    Positional(PositionalCondition),
    /// 基于邻近元素
    Proximity(ProximityCondition),
    /// 组合条件
    Composite(Vec<RuleCondition>, LogicalOperator),
}

/// 几何特征条件
#[derive(Debug, Clone)]
pub struct GeometricFeatureCondition {
    /// 长度范围
    pub length_range: Option<(f64, f64)>,
    /// 方向范围（弧度）
    pub direction_range: Option<(f64, f64)>,
    /// 曲率范围
    pub curvature_range: Option<(f64, f64)>,
}

/// 位置条件
#[derive(Debug, Clone)]
pub struct PositionalCondition {
    /// 在指定区域内
    pub in_region: Option<Vec<DVec2>>,
    /// 距离原点范围
    pub distance_from_origin: Option<(f64, f64)>,
}

/// 邻近条件
#[derive(Debug, Clone)]
pub struct ProximityCondition {
    /// 邻近特定类型的元素
    pub near_element_type: Option<String>,
    /// 邻近距离阈值
    pub distance_threshold: f64,
}

/// 逻辑操作符
#[derive(Debug, Clone)]
pub enum LogicalOperator {
    And,
    Or,
    Not,
}

impl SemanticAnnotationSystem {
    /// 创建新的语义标注系统
    pub fn new() -> Self {
        Self {
            boundary_annotations: HashMap::new(),
            label_to_boundaries: HashMap::new(),
            material_to_boundaries: HashMap::new(),
            auto_annotation_rules: Vec::new(),
            boundary_selector: None,
        }
    }

    /// 设置边界选择器
    pub fn set_boundary_selector(&mut self, selector: BoundarySelector) {
        self.boundary_selector = Some(selector);
    }

    /// 添加标注规则
    pub fn add_annotation_rule(&mut self, rule: AnnotationRule) {
        self.auto_annotation_rules.push(rule);
        self.auto_annotation_rules.sort_by_key(|r| std::cmp::Reverse(r.priority));
    }

    /// 为边界添加标注
    pub fn annotate_boundary(&mut self, id: BoundaryId, material: BoundaryMaterial, semantic_label: SemanticLabel, confidence: f64, notes: String) -> Result<(), String> {
        let annotation = BoundaryAnnotation {
            id: id.clone(),
            material: material.clone(),
            semantic_label: semantic_label.clone(),
            confidence,
            notes,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|e| format!("时间戳错误: {:?}", e))?
                .as_secs(),
        };

        // 更新主要映射
        self.boundary_annotations.insert(id.clone(), annotation);

        // 更新标签到边界的映射
        self.label_to_boundaries
            .entry(semantic_label)
            .or_default()
            .insert(id.clone());

        // 更新材料到边界的映射
        self.material_to_boundaries
            .entry(material)
            .or_default()
            .insert(id);

        Ok(())
    }

    /// 批量标注边界
    pub fn batch_annotate_boundaries(&mut self, annotations: Vec<(BoundaryId, BoundaryMaterial, SemanticLabel, f64, String)>) -> Result<(), String> {
        for (id, material, semantic_label, confidence, notes) in annotations {
            self.annotate_boundary(id, material, semantic_label, confidence, notes)?;
        }
        Ok(())
    }

    /// 自动标注边界
    pub fn auto_annotate(&mut self, topology_info: &TopologyInfo) -> Result<(), String> {
        // 创建规则副本以避免借用冲突
        let rules_copy: Vec<_> = self.auto_annotation_rules.to_vec();

        for rule in &rules_copy {
            let matching_boundaries = self.find_boundaries_by_rule_condition(rule.condition.clone(), topology_info);

            for boundary_id in matching_boundaries {
                // 应用规则的标注
                let _ = self.annotate_boundary(
                    boundary_id,
                    rule.material.clone(),
                    rule.semantic_label.clone(),
                    0.8, // 自动标注默认置信度
                    format!("自动标注 - 规则: {}", rule.name),
                );
            }
        }
        Ok(())
    }

    /// 根据规则条件查找匹配的边界
    fn find_boundaries_by_rule_condition(&self, _condition: RuleCondition, _topology_info: &TopologyInfo) -> Vec<BoundaryId> {
        let mut matching_boundaries = Vec::new();

        // 这里应该根据具体的条件来筛选边界
        // 为了简化，我们返回所有边界，实际实现中需要根据条件进行筛选
        for boundary_id in self.boundary_annotations.keys() {
            // 在实际实现中，这里会根据condition来判断边界是否匹配
            matching_boundaries.push(boundary_id.clone());
        }

        matching_boundaries
    }

    /// 获取边界标注
    pub fn get_annotation(&self, id: &BoundaryId) -> Option<&BoundaryAnnotation> {
        self.boundary_annotations.get(id)
    }

    /// 获取具有特定语义标签的所有边界
    pub fn get_boundaries_by_label(&self, label: &SemanticLabel) -> Option<&HashSet<BoundaryId>> {
        self.label_to_boundaries.get(label)
    }

    /// 获取具有特定材料的所有边界
    pub fn get_boundaries_by_material(&self, material: &BoundaryMaterial) -> Option<&HashSet<BoundaryId>> {
        self.material_to_boundaries.get(material)
    }

    /// 更新标注置信度
    pub fn update_confidence(&mut self, id: &BoundaryId, new_confidence: f64) -> Result<(), String> {
        if let Some(annotation) = self.boundary_annotations.get_mut(id) {
            annotation.confidence = new_confidence;
            Ok(())
        } else {
            Err("边界ID未找到".to_string())
        }
    }

    /// 更新标注备注
    pub fn update_notes(&mut self, id: &BoundaryId, new_notes: String) -> Result<(), String> {
        if let Some(annotation) = self.boundary_annotations.get_mut(id) {
            annotation.notes = new_notes;
            Ok(())
        } else {
            Err("边界ID未找到".to_string())
        }
    }

    /// 删除标注
    pub fn remove_annotation(&mut self, id: &BoundaryId) -> Result<(), String> {
        if let Some(annotation) = self.boundary_annotations.remove(id) {
            // 从标签映射中移除
            if let Some(boundaries) = self.label_to_boundaries.get_mut(&annotation.semantic_label) {
                boundaries.remove(id);
                if boundaries.is_empty() {
                    self.label_to_boundaries.remove(&annotation.semantic_label);
                }
            }

            // 从材料映射中移除
            if let Some(boundaries) = self.material_to_boundaries.get_mut(&annotation.material) {
                boundaries.remove(id);
                if boundaries.is_empty() {
                    self.material_to_boundaries.remove(&annotation.material);
                }
            }

            Ok(())
        } else {
            Err("边界ID未找到".to_string())
        }
    }

    /// 获取所有标注
    pub fn get_all_annotations(&self) -> &HashMap<BoundaryId, BoundaryAnnotation> {
        &self.boundary_annotations
    }

    /// 获取系统统计信息
    pub fn get_statistics(&self) -> AnnotationStatistics {
        AnnotationStatistics {
            total_annotations: self.boundary_annotations.len(),
            total_labels: self.label_to_boundaries.len(),
            total_materials: self.material_to_boundaries.len(),
            average_confidence: self.boundary_annotations.values()
                .map(|a| a.confidence)
                .sum::<f64>() / self.boundary_annotations.len() as f64,
        }
    }

    /// 应用当前选择的边界进行标注
    pub fn annotate_selected_boundaries(&mut self, material: BoundaryMaterial, semantic_label: SemanticLabel, notes: String) -> Result<(), String> {
        if let Some(ref selector) = self.boundary_selector {
            let selected_edges: Vec<_> = selector.get_selected_boundary_edges().iter().cloned().collect();

            for edge_id in selected_edges {
                let boundary_id = BoundaryId::Edge(edge_id);
                let _ = self.annotate_boundary(
                    boundary_id,
                    material.clone(),
                    semantic_label.clone(),
                    1.0, // 手动选择的边界置信度为最高
                    notes.clone(),
                );
            }

            Ok(())
        } else {
            Err("未设置边界选择器".to_string())
        }
    }
}

/// 拓扑信息结构（用于自动标注）
pub struct TopologyInfo {
    /// 边界边集合
    pub edges: Vec<EdgeId>,
    /// 节点集合
    pub nodes: Vec<NodeId>,
    /// 几何信息
    pub geometry_info: GeometryInfo,
}

/// 几何信息
pub struct GeometryInfo {
    /// 边的长度映射
    pub edge_lengths: HashMap<EdgeId, f64>,
    /// 边的方向映射
    pub edge_directions: HashMap<EdgeId, f64>, // 弧度
    /// 节点位置映射
    pub node_positions: HashMap<NodeId, DVec2>,
}

/// 标注统计信息
#[derive(Debug)]
pub struct AnnotationStatistics {
    /// 总标注数量
    pub total_annotations: usize,
    /// 总标签类型数量
    pub total_labels: usize,
    /// 总材料类型数量
    pub total_materials: usize,
    /// 平均置信度
    pub average_confidence: f64,
}

impl Default for SemanticAnnotationSystem {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algorithms::topology_builder::NodeId;

    #[test]
    fn test_semantic_annotation_system_creation() {
        let system = SemanticAnnotationSystem::new();
        assert_eq!(system.get_all_annotations().len(), 0);
        assert_eq!(system.get_statistics().total_annotations, 0);
    }

    #[test]
    fn test_add_and_get_annotation() {
        let mut system = SemanticAnnotationSystem::new();
        
        let boundary_id = BoundaryId::Node(NodeId::new(1));
        let material = BoundaryMaterial::HardWall;
        let label = SemanticLabel::Office;
        
        let result = system.annotate_boundary(boundary_id.clone(), material, label, 0.9, "测试标注".to_string());
        assert!(result.is_ok());
        
        let annotation = system.get_annotation(&boundary_id);
        assert!(annotation.is_some());
        assert_eq!(annotation.unwrap().confidence, 0.9);
    }

    #[test]
    fn test_remove_annotation() {
        let mut system = SemanticAnnotationSystem::new();
        
        let boundary_id = BoundaryId::Node(NodeId::new(1));
        let material = BoundaryMaterial::HardWall;
        let label = SemanticLabel::Office;
        
        let _ = system.annotate_boundary(boundary_id.clone(), material, label, 0.9, "测试标注".to_string());
        assert!(system.get_annotation(&boundary_id).is_some());
        
        let result = system.remove_annotation(&boundary_id);
        assert!(result.is_ok());
        assert!(system.get_annotation(&boundary_id).is_none());
    }
}