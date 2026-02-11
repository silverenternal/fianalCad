//! # FinalCAD Library
//!
//! A comprehensive CAD (Computer-Aided Design) library for Rust applications.
//!
//! ## Features
//!
//! - **Geometric Entities**: Points, lines, circles and more
//! - **Document Management**: Layer-based organization of entities
//! - **Transformations**: Translation, rotation, scaling of entities
//! - **File I/O**: Support for industry-standard formats like DXF
//! - **Computational Geometry**: Algorithms like convex hull computation
//! - **Rendering**: Visual representation of CAD drawings
//! - **Extensible Architecture**: Easy to extend with custom entities and formats
//!
//! ## Quick Start
//!
//! ```rust
//! use final_cad_lib::{Document, Point, Line};
//! use final_cad_lib::utils::CadResult;
//!
//! fn example() -> CadResult<()> {
//!     let mut doc = Document::new();
//!     doc.create_layer("MyLayer")?;
//!     doc.set_active_layer("MyLayer")?;
//!
//!     let point = Point::new(0.0, 0.0, "MyLayer");
//!     doc.add_entity(Box::new(point))?;
//!
//!     let line = Line::new(0.0, 0.0, 10.0, 10.0, "MyLayer");
//!     doc.add_entity(Box::new(line))?;
//!
//!     Ok(())
//! }
//! ```
//!
//! ## Modules
//!
//! - `core`: Fundamental CAD entities and document structures
//! - `io`: Input/output functionality for various CAD formats
//! - `algorithms`: Computational geometry algorithms
//! - `visualization`: Rendering and visualization capabilities
//! - `utils`: Common utilities and error handling
//! - `cli`: Command-line interface tools
//! - `seating`: Seating recognition and grid generation
//! - `dxf_processing`: DXF processing with Python integration

pub mod config;
pub mod core;
pub mod algorithms;
pub mod visualization;
pub mod utils;
pub mod cli;
pub mod seating;
pub mod selection;
#[cfg(feature = "enterprise")]
pub mod enterprise;

#[cfg(feature = "enterprise")]
pub mod enterprise_features {
    pub use crate::enterprise::features::*;
}
pub mod features;
pub mod dxf_analysis;
pub mod validation;
pub mod io;
pub mod performance;
pub mod renderer;
pub mod testing;

// Re-export the component mapper
#[cfg(feature = "enterprise")]
pub mod component_mapper {
    pub use crate::features::component_mapper::*;
}

// Export commonly used types for convenience
pub use core::entities::{Point, Line, Circle};
pub use core::document::Document;
pub use utils::error::CadError;
pub use selection::{EntitySelector, SelectionMode, SelectionFilter, ParameterValue, EntityType, SelectionConstraints, SelectionStats};
// Export CLI modules if the cli feature is enabled
#[cfg(feature = "cli")]
pub use cli::{parser, commands};
// Export algorithm modules
pub use algorithms::convex_hull::{convex_hull, graham_scan, andrew_convex_hull, convex_hull_with_outlier_removal};
// Export clustering and denoising modules
pub use algorithms::clustering::{hdbscan_cad_points, ClusterResult, Dbscan, Hdbscan};
pub use algorithms::dxf_denoising::{denoise_cad_entities, denoise_points, DenoiseConfig, DenoiseResult};
// Export geometry cleaner module
pub use algorithms::geometry_cleaner::{GeometryCleaner, GeometryCleanConfig, GeometricEntity, LineEntity as GeomLineEntity, ArcEntity as GeomArcEntity, CircleEntity as GeomCircleEntity, PolylineEntity as GeomPolylineEntity};
// Export topology builder module
pub use algorithms::topology_builder::{TopologyGraph, Node, Edge, Face, NodeId, EdgeId, FaceId, NodeType, GeometryType, FaceType};
// Export boundary generation module
pub use algorithms::boundary_generation::{BoundaryGenerator as OldBoundaryGenerator, BuildingBoundary, WallSegment, Column as BoundaryColumn, BoundarySegment};
// Export new boundary generator module
pub use algorithms::boundary_generator::{BoundaryGenerator, BoundaryResult, BoundaryStatistics, BoundaryValidator};
// Export gap info from gap_detector module
pub use algorithms::gap_detector::GapInfo;
// Export boundary detection modules
pub use core::boundary_detection::{BoundaryDetector, Column, Wall};
// Export material assignment modules
pub use core::material_assignment::InteractiveMaterialAssigner;
// Export validation modules
pub use validation::geometric_validator::{GeometricValidator, ValidationResult, ValidationIssue, BoundaryType, ValidationStatistics, TopologyValidationResult, TopologyValidationIssue, DataQualityReport, QualityFactor, QualityRecommendation};
// Export interactive visualizer if gui feature is enabled
#[cfg(feature = "gui")]
pub use visualization::interactive_visualizer::InteractiveVisualizer;
// Export GUI app if gui feature is enabled
#[cfg(feature = "gui")]
pub use visualization::gui_app::run_gui_app;
// Export boundary generation UI if gui feature is enabled
#[cfg(feature = "gui")]
pub use visualization::boundary_generation_ui::BoundaryGenerationUI;

// Export DXF analysis modules
pub use dxf_analysis::{
    DxfAnalysisResult, DxfAnalysisData, analyze_dxf_with_subprocess, analyze_dxf_with_config, AnalysisConfig,
    DxfMetadata, LineEntity, CircleEntity, TextEntity,
    PolylineEntity, ArcEntity, DxfStatistics
};

// Export performance optimization modules
pub use performance::optimizer::{PerformanceTimer, SimpleCache, ParallelGeometryProcessor, MemoryPool, PooledObject};

// Export testing modules
pub use testing::comprehensive_tests::{ComprehensiveTestSuite as TestSuite, TestResult, ComprehensiveTestSuite};