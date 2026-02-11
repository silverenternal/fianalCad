//! 企业级座位识别系统
//!
//! 提供高级座位识别功能，包括：
//! - 多种座位类型识别
//! - 智能上下文感知
//! - 质量评估和置信度计算
//! - 座位分组和排列分析
//! - 座位方向优化
//! - 统计分析

pub mod enterprise_recognizer;
pub mod grid_generator;
pub mod recognition_strategy;
pub mod optimized_recognition;
pub mod enhanced_seat_detector;
pub mod advanced_geometric_analyzer;
pub mod seat_association_analyzer;
#[cfg(feature = "python-integration")]
pub mod advanced_recognition;


pub use grid_generator::{
    SimpleSeatingRecognizer,
    SimpleSeatInfo,
};

pub use optimized_recognition::{
    OptimizedSeatingRecognizer,
    OptimizedSeatInfo,
    ArrayInfo,
    ArrayType,
    SeatingStatistics,
};

pub use enhanced_seat_detector::{
    EnhancedSeatDetector,
    EnhancedSeatInfo,
    EnhancedSeatingConfig,
    LayoutPattern,
};

#[cfg(feature = "python-integration")]
pub use advanced_recognition::{
    recognize_seating_with_python,
    RecognitionResult,
    ChairInfo,
};

// 重新导出selection模块，因为其他地方可能依赖它
pub mod selection {
    #[cfg(feature = "enterprise")]
    pub use crate::selection::enterprise_selector::{
        EnterpriseEntitySelector as EntitySelector,
        SelectionMode,
        SelectionFilter,
        ParameterValue,
        EntityType,
        SelectionConstraints,
        SelectionStats
    };

    // 如果没有enterprise功能，提供占位符
    #[cfg(not(feature = "enterprise"))]
    pub mod placeholder {
        #[derive(Debug, Clone)]
        pub struct EntitySelector;
        #[derive(Debug, Clone)]
        pub struct SelectionMode;
        #[derive(Debug, Clone)]
        pub struct SelectionFilter;
        #[derive(Debug, Clone)]
        pub struct ParameterValue;
        #[derive(Debug, Clone)]
        pub struct EntityType;
        #[derive(Debug, Clone)]
        pub struct SelectionConstraints;
        #[derive(Debug, Clone)]
        pub struct SelectionStats;
    }

    #[cfg(not(feature = "enterprise"))]
    pub use placeholder::*;
}