//! 企业级实体选择系统
//!
//! 提供高级实体选择功能，包括：
//! - 多种选择模式（单选、多选、窗口选择等）
//! - 智能过滤和约束
//! - 参数化选择
//! - 选择历史和撤销功能
//! - 选择组管理
//! - 统计分析

pub mod enterprise_selector;
pub mod bondary_selector;
pub mod semantic_annotation;
pub mod interactive_boundary_annotator;
pub mod comprehensive_tests;

pub use enterprise_selector::{EnterpriseEntitySelector as EntitySelector, SelectionMode, SelectionFilter, ParameterValue, EntityType, SelectionConstraints, SelectionStats};
pub use bondary_selector::{BoundarySelector, BoundarySelectionMode};
pub use semantic_annotation::{SemanticAnnotationSystem, BoundaryMaterial, SemanticLabel, BoundaryAnnotation, BoundaryId};
pub use interactive_boundary_annotator::{InteractiveBoundaryAnnotator, AnnotationMode};