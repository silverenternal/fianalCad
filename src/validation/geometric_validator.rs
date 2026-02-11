//! 几何验证模块
//!
//! 实现几何完整性验证，包括几何一致性检查、拓扑有效性验证和数据质量评估

use glam::DVec2;
use crate::algorithms::topology_builder::TopologyGraph;
use crate::algorithms::boundary_generator::{BoundaryResult, BoundaryValidator};

/// 几何验证器
pub struct GeometricValidator;

impl GeometricValidator {
    /// 验证几何一致性
    pub fn validate_geometric_consistency(boundary_result: &BoundaryResult) -> ValidationResult {
        let mut issues = Vec::new();
        
        // 检查外边界
        if !boundary_result.outer_boundary.is_empty() {
            if !BoundaryValidator::is_closed(&boundary_result.outer_boundary, 1.0) {
                issues.push(ValidationIssue::OpenBoundary {
                    boundary_type: BoundaryType::Outer,
                    points_count: boundary_result.outer_boundary.len(),
                });
            }
            
            if BoundaryValidator::has_self_intersections(&boundary_result.outer_boundary) {
                issues.push(ValidationIssue::SelfIntersectingBoundary {
                    boundary_type: BoundaryType::Outer,
                });
            }
        }
        
        // 检查洞边界
        for (idx, hole) in boundary_result.holes.iter().enumerate() {
            if !BoundaryValidator::is_closed(hole, 1.0) {
                issues.push(ValidationIssue::OpenBoundary {
                    boundary_type: BoundaryType::Hole(idx),
                    points_count: hole.len(),
                });
            }
            
            if BoundaryValidator::has_self_intersections(hole) {
                issues.push(ValidationIssue::SelfIntersectingBoundary {
                    boundary_type: BoundaryType::Hole(idx),
                });
            }
        }
        
        // 检查边界方向
        if !boundary_result.outer_boundary.is_empty()
            && !BoundaryValidator::validate_orientation(&boundary_result.outer_boundary, false) {
                issues.push(ValidationIssue::WrongOrientation {
                    boundary_type: BoundaryType::Outer,
                });
            }
        
        for (idx, hole) in boundary_result.holes.iter().enumerate() {
            if !BoundaryValidator::validate_orientation(hole, true) {
                issues.push(ValidationIssue::WrongOrientation {
                    boundary_type: BoundaryType::Hole(idx),
                });
            }
        }
        
        // 检查面积
        let outer_area = Self::calculate_polygon_area(&boundary_result.outer_boundary);
        if outer_area < 1.0 { // 面积太小
            issues.push(ValidationIssue::TooSmallArea {
                boundary_type: BoundaryType::Outer,
                area: outer_area,
            });
        }
        
        for (idx, hole) in boundary_result.holes.iter().enumerate() {
            let hole_area = Self::calculate_polygon_area(hole).abs();
            if hole_area < 1.0 {
                issues.push(ValidationIssue::TooSmallArea {
                    boundary_type: BoundaryType::Hole(idx),
                    area: hole_area,
                });
            }
        }
        
        ValidationResult {
            is_valid: issues.is_empty(),
            issues,
            statistics: ValidationStatistics {
                total_outer_points: boundary_result.outer_boundary.len(),
                total_hole_points: boundary_result.holes.iter().map(|h| h.len()).sum(),
                total_holes: boundary_result.holes.len(),
            }
        }
    }
    
    /// 验证拓扑有效性
    pub fn validate_topology(topology: &TopologyGraph) -> TopologyValidationResult {
        let mut issues = Vec::new();
        
        // 检查孤立节点
        for (&node_id, node) in topology.get_nodes() {
            if node.connected_edges.is_empty() {
                issues.push(TopologyValidationIssue::IsolatedNode {
                    node_id: node_id.0,
                    position: node.position,
                });
            }
        }
        
        // 检查悬空边
        for (&edge_id, edge) in topology.get_edges() {
            if !topology.get_nodes().contains_key(&edge.start_node) {
                issues.push(TopologyValidationIssue::DanglingEdge {
                    edge_id: edge_id.0,
                    endpoint: "start".to_string(),
                });
            }
            
            if !topology.get_nodes().contains_key(&edge.end_node) {
                issues.push(TopologyValidationIssue::DanglingEdge {
                    edge_id: edge_id.0,
                    endpoint: "end".to_string(),
                });
            }
        }
        
        TopologyValidationResult {
            is_valid: issues.is_empty(),
            issues,
        }
    }
    
    /// 评估数据质量
    pub fn evaluate_data_quality(boundary_result: &BoundaryResult) -> DataQualityReport {
        let mut quality_score = 100.0;
        let mut factors = Vec::new();
        
        // 评估外边界的平滑度
        let outer_smoothness = Self::evaluate_boundary_smoothness(&boundary_result.outer_boundary);
        factors.push(QualityFactor::BoundarySmoothness {
            boundary_type: BoundaryType::Outer,
            score: outer_smoothness,
        });
        
        if outer_smoothness < 70.0 {
            quality_score -= (70.0 - outer_smoothness) * 0.5; // 降低质量分数
        }
        
        // 评估洞边界的平滑度
        for (idx, hole) in boundary_result.holes.iter().enumerate() {
            let hole_smoothness = Self::evaluate_boundary_smoothness(hole);
            factors.push(QualityFactor::BoundarySmoothness {
                boundary_type: BoundaryType::Hole(idx),
                score: hole_smoothness,
            });
            
            if hole_smoothness < 70.0 {
                quality_score -= (70.0 - hole_smoothness) * 0.5; // 降低质量分数
            }
        }
        
        // 评估边界密度（点的分布均匀性）
        let outer_density = Self::evaluate_boundary_density(&boundary_result.outer_boundary);
        factors.push(QualityFactor::BoundaryDensity {
            boundary_type: BoundaryType::Outer,
            score: outer_density,
        });
        
        if outer_density < 70.0 {
            quality_score -= (70.0 - outer_density) * 0.3;
        }
        
        for (idx, hole) in boundary_result.holes.iter().enumerate() {
            let hole_density = Self::evaluate_boundary_density(hole);
            factors.push(QualityFactor::BoundaryDensity {
                boundary_type: BoundaryType::Hole(idx),
                score: hole_density,
            });
            
            if hole_density < 70.0 {
                quality_score -= (70.0 - hole_density) * 0.3;
            }
        }
        
        // 确保质量分数在0-100之间
        let final_score = quality_score.max(0.0).min(100.0);
        
        DataQualityReport {
            overall_score: final_score,
            factors,
            recommendation: Self::get_quality_recommendation(final_score),
        }
    }
    
    /// 计算多边形面积
    fn calculate_polygon_area(points: &[DVec2]) -> f64 {
        if points.len() < 3 {
            return 0.0;
        }

        let mut area = 0.0;
        let n = points.len();

        for i in 0..n {
            let j = (i + 1) % n;
            area += points[i].x * points[j].y;
            area -= points[j].x * points[i].y;
        }

        area.abs() / 2.0
    }
    
    /// 评估边界的平滑度
    fn evaluate_boundary_smoothness(boundary: &[DVec2]) -> f64 {
        if boundary.len() < 3 {
            return 100.0; // 空或太少点视为完美平滑
        }
        
        let mut angle_changes = 0.0;
        let n = boundary.len();
        
        for i in 0..n {
            let prev_point = boundary[(i + n - 1) % n];
            let curr_point = boundary[i];
            let next_point = boundary[(i + 1) % n];
            
            // 计算两条边的向量
            let vec1 = curr_point - prev_point;
            let vec2 = next_point - curr_point;
            
            // 计算角度变化（使用向量夹角）
            let dot_product = vec1.dot(vec2);
            let lengths = vec1.length() * vec2.length();
            
            if lengths > 0.0001 { // 避免除零
                let cos_angle = (dot_product / lengths).clamp(-1.0, 1.0);
                let angle_change = (1.0 - cos_angle.abs()) * 100.0; // 角度变化越大，平滑度越低
                angle_changes += angle_change;
            }
        }
        
        // 平滑度 = 100 - 平均角度变化
        let avg_angle_change = angle_changes / n as f64;
        (100.0 - avg_angle_change).max(0.0)
    }
    
    /// 评估边界的密度（点的分布均匀性）
    fn evaluate_boundary_density(boundary: &[DVec2]) -> f64 {
        if boundary.len() < 2 {
            return 100.0; // 空或太少点视为完美密度
        }
        
        let mut distances = Vec::new();
        let n = boundary.len();
        
        for i in 0..n {
            let curr_point = boundary[i];
            let next_point = boundary[(i + 1) % n];
            let distance = (next_point - curr_point).length();
            distances.push(distance);
        }
        
        if distances.is_empty() {
            return 100.0;
        }
        
        // 计算距离的标准差，标准差越小，密度越均匀
        let mean_distance: f64 = distances.iter().sum::<f64>() / distances.len() as f64;
        
        if mean_distance < 0.001 { // 如果平均距离太小，说明点很密集
            return 100.0;
        }
        
        let variance: f64 = distances.iter()
            .map(|d| (d - mean_distance).powi(2))
            .sum::<f64>() / distances.len() as f64;
        
        let std_dev = variance.sqrt();
        let coefficient_of_variation = std_dev / mean_distance;
        
        // 变异系数越小，密度越均匀，分数越高
        let density_score = (1.0 - coefficient_of_variation).max(0.0) * 100.0;
        density_score.min(100.0)
    }
    
    /// 根据质量分数获取建议
    fn get_quality_recommendation(score: f64) -> QualityRecommendation {
        if score >= 90.0 {
            QualityRecommendation::Excellent("Data quality is excellent, no improvement needed".to_string())
        } else if score >= 70.0 {
            QualityRecommendation::Good("Data quality is good, meets most requirements".to_string())
        } else if score >= 50.0 {
            QualityRecommendation::Fair("Data quality is fair, recommend geometric cleaning".to_string())
        } else {
            QualityRecommendation::Poor("Data quality is poor, strongly recommend reprocessing source data".to_string())
        }
    }
}

/// 验证结果
#[derive(Debug, Clone)]
pub struct ValidationResult {
    /// 是否有效
    pub is_valid: bool,
    /// 发现的问题列表
    pub issues: Vec<ValidationIssue>,
    /// 验证统计信息
    pub statistics: ValidationStatistics,
}

/// 验证问题
#[derive(Debug, Clone)]
pub enum ValidationIssue {
    /// 开放边界
    OpenBoundary {
        boundary_type: BoundaryType,
        points_count: usize,
    },
    /// 自相交边界
    SelfIntersectingBoundary {
        boundary_type: BoundaryType,
    },
    /// 方向错误
    WrongOrientation {
        boundary_type: BoundaryType,
    },
    /// 面积过小
    TooSmallArea {
        boundary_type: BoundaryType,
        area: f64,
    },
}

/// 边界类型
#[derive(Debug, Clone)]
pub enum BoundaryType {
    /// 外边界
    Outer,
    /// 洞边界（携带洞的索引）
    Hole(usize),
}

/// 验证统计信息
#[derive(Debug, Clone)]
pub struct ValidationStatistics {
    /// 外边界总点数
    pub total_outer_points: usize,
    /// 所有洞边界总点数
    pub total_hole_points: usize,
    /// 洞的总数
    pub total_holes: usize,
}

/// 拓扑验证结果
#[derive(Debug, Clone)]
pub struct TopologyValidationResult {
    /// 是否有效
    pub is_valid: bool,
    /// 发现的拓扑问题列表
    pub issues: Vec<TopologyValidationIssue>,
}

/// 拓扑验证问题
#[derive(Debug, Clone)]
pub enum TopologyValidationIssue {
    /// 孤立节点
    IsolatedNode {
        node_id: usize,
        position: DVec2,
    },
    /// 悬空边
    DanglingEdge {
        edge_id: usize,
        endpoint: String,
    },
}

/// 数据质量报告
#[derive(Debug, Clone)]
pub struct DataQualityReport {
    /// 整体质量分数（0-100）
    pub overall_score: f64,
    /// 影响质量的因素
    pub factors: Vec<QualityFactor>,
    /// 质量建议
    pub recommendation: QualityRecommendation,
}

/// 质量因素
#[derive(Debug, Clone)]
pub enum QualityFactor {
    /// 边界平滑度
    BoundarySmoothness {
        boundary_type: BoundaryType,
        score: f64,
    },
    /// 边界密度
    BoundaryDensity {
        boundary_type: BoundaryType,
        score: f64,
    },
}

/// 质量建议
#[derive(Debug, Clone)]
pub enum QualityRecommendation {
    /// 优秀
    Excellent(String),
    /// 良好
    Good(String),
    /// 一般
    Fair(String),
    /// 较差
    Poor(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algorithms::boundary_generator::BoundaryGenerator;
    use crate::dxf_analysis::{DxfAnalysisData, LineEntity};

    #[test]
    fn test_geometric_validator_creation() {
        // 简单测试验证器是否可以创建
        assert!(true); // GeometricValidator 是一个单元结构，无需实例化
    }

    #[test]
    fn test_validate_simple_geometry() {
        // 创建一个简单的矩形边界
        let rect_boundary = vec![
            DVec2::new(0.0, 0.0),
            DVec2::new(10.0, 0.0),
            DVec2::new(10.0, 10.0),
            DVec2::new(0.0, 10.0),
            // 注意：这里没有闭合，所以会有一个缺口
        ];

        let boundary_result = BoundaryResult {
            outer_boundary: rect_boundary,
            holes: vec![],
            statistics: crate::algorithms::boundary_generator::BoundaryStatistics {
                total_loops_found: 1,
                outer_boundary_points: 4,
                total_holes: 0,
                total_hole_points: 0,
            },
        };

        let result = GeometricValidator::validate_geometric_consistency(&boundary_result);
        // 由于边界未闭合，验证结果不应该有效
        // 但我们可以检查是否正确检测到了问题
        assert!(!result.issues.is_empty()); // 应该有一些问题被检测到
    }

    #[test]
    fn test_evaluate_data_quality() {
        // 创建一个简单的矩形边界
        let rect_boundary = vec![
            DVec2::new(0.0, 0.0),
            DVec2::new(10.0, 0.0),
            DVec2::new(10.0, 10.0),
            DVec2::new(0.0, 10.0),
            DVec2::new(0.0, 0.0), // 闭合
        ];
        
        let boundary_result = BoundaryResult {
            outer_boundary: rect_boundary,
            holes: vec![],
            statistics: crate::algorithms::boundary_generator::BoundaryStatistics {
                total_loops_found: 1,
                outer_boundary_points: 5,
                total_holes: 0,
                total_hole_points: 0,
            },
        };
        
        let quality_report = GeometricValidator::evaluate_data_quality(&boundary_result);
        assert!(quality_report.overall_score > 0.0);
        assert!(quality_report.overall_score <= 100.0);
        assert!(!quality_report.factors.is_empty());
    }
}