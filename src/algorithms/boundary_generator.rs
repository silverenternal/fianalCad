//! 边界生成算法
//!
//! 实现从拓扑结构生成外边界和内部洞的算法

use glam::DVec2;
use crate::algorithms::topology_builder::{TopologyGraph, EdgeId};
use crate::dxf_analysis::DxfAnalysisData;
use crate::algorithms::gap_detector::GapDetector;

/// 边界生成器
pub struct BoundaryGenerator {
    /// 最小房间面积阈值
    min_room_area: f64,
    /// 连接容差（允许的最大间隙）
    connection_tolerance: f64,
    /// 柱子半径阈值
    column_radius_threshold: f64,
    /// 缺口检测器
    gap_detector: GapDetector,
}

impl BoundaryGenerator {
    /// 创建新的边界生成器
    pub fn new() -> Self {
        let mut gap_detector = GapDetector::new();
        gap_detector.set_connection_tolerance(5.0);

        Self {
            min_room_area: 10000.0, // 100x100单位的最小房间尺寸
            connection_tolerance: 5.0, // 5单位的连接容差
            column_radius_threshold: 100.0, // 100单位的柱子半径阈值
            gap_detector,
        }
    }

    /// 设置最小房间面积阈值
    pub fn set_min_room_area(&mut self, area: f64) {
        self.min_room_area = area;
    }

    /// 设置连接容差
    pub fn set_connection_tolerance(&mut self, tolerance: f64) {
        self.connection_tolerance = tolerance;
    }

    /// 设置柱子半径阈值
    pub fn set_column_radius_threshold(&mut self, threshold: f64) {
        self.column_radius_threshold = threshold;
    }

    /// 获取最小房间面积阈值
    pub fn get_min_room_area(&self) -> f64 {
        self.min_room_area
    }

    /// 获取连接容差
    pub fn get_connection_tolerance(&self) -> f64 {
        self.connection_tolerance
    }

    /// 获取柱子半径阈值
    pub fn get_column_radius_threshold(&self) -> f64 {
        self.column_radius_threshold
    }

    /// 从DXF分析数据生成边界
    pub fn generate_boundary(&self, dxf_data: &DxfAnalysisData) -> BoundaryResult {
        // 构建拓扑图
        let mut topology = TopologyGraph::new();
        
        // 添加线段到拓扑图
        for line in &dxf_data.lines {
            topology.add_edge(
                DVec2::new(line.start[0], line.start[1]),
                DVec2::new(line.end[0], line.end[1]),
                line.layer.clone()
            );
        }
        
        // 添加多段线到拓扑图
        for polyline in &dxf_data.polylines {
            if !polyline.points.is_empty() {
                let points: Vec<DVec2> = polyline.points
                    .iter()
                    .map(|p| DVec2::new(p[0], p[1]))
                    .collect();
                
                topology.add_polyline(&points, polyline.layer.clone(), false);
            }
        }
        
        // 添加圆弧到拓扑图（更精确的处理，将圆弧分解为多个点）
        for arc in &dxf_data.arcs {
            let start_angle_rad = arc.start_angle.to_radians();
            let end_angle_rad = arc.end_angle.to_radians();

            // 计算需要多少个点来近似圆弧（基于半径和精度要求）
            let angle_diff = if end_angle_rad >= start_angle_rad {
                end_angle_rad - start_angle_rad
            } else {
                end_angle_rad + 2.0 * std::f64::consts::PI - start_angle_rad
            };

            // 根据弧长确定分割数量，确保足够的精度
            let num_segments = ((angle_diff * arc.radius).max(10.0) / 10.0).ceil() as usize;
            let num_segments = num_segments.max(3); // 至少3个点

            let mut points = Vec::new();
            for i in 0..=num_segments {
                let fraction = i as f64 / num_segments as f64;
                let angle = start_angle_rad + fraction * angle_diff;

                let point = DVec2::new(
                    arc.center[0] + arc.radius * angle.cos(),
                    arc.center[1] + arc.radius * angle.sin(),
                );

                points.push(point);
            }

            // 将圆弧作为多段线添加到拓扑图
            topology.add_polyline(&points, arc.layer.clone(), false);
        }

        // 添加圆到拓扑图（将圆分解为多个点）
        for circle in &dxf_data.circles {
            // 将圆分解为多个点来近似圆形
            let num_segments = (std::f64::consts::PI * circle.radius / 10.0).ceil() as usize;
            let num_segments = num_segments.max(8); // 至少8个点以确保圆形的平滑度

            let mut points = Vec::new();
            for i in 0..num_segments {
                let angle = 2.0 * std::f64::consts::PI * i as f64 / num_segments as f64;

                let point = DVec2::new(
                    circle.center[0] + circle.radius * angle.cos(),
                    circle.center[1] + circle.radius * angle.sin(),
                );

                points.push(point);
            }

            // 将圆作为闭合多段线添加到拓扑图
            topology.add_polyline(&points, circle.layer.clone(), true); // true 表示闭合
        }

        // 查找闭合环
        let loops = topology.find_closed_loops();

        // 从闭合环中识别外边界和内边界（洞）
        let (outer_boundary, holes) = self.identify_boundaries_from_loops(&loops, &topology);

        // 计算统计信息
        let stats = BoundaryStatistics {
            total_loops_found: loops.len(),
            outer_boundary_points: outer_boundary.len(),
            total_holes: holes.len(),
            total_hole_points: holes.iter().map(|hole| hole.len()).sum(),
        };

        BoundaryResult {
            outer_boundary,
            holes,
            statistics: stats,
        }
    }

    /// 从闭合环中识别外边界和洞
    fn identify_boundaries_from_loops(
        &self, 
        loops: &[Vec<EdgeId>], 
        topology: &TopologyGraph
    ) -> (Vec<DVec2>, Vec<Vec<DVec2>>) {
        let mut all_loops_with_area = Vec::new();
        
        for loop_edges in loops {
            let mut loop_points = Vec::new();

            // 从边中提取点，构建连续的点序列
            if !loop_edges.is_empty() {
                // 获取第一条边的起始点
                if let Some(first_edge_id) = loop_edges.first() {
                    if let Some(edge) = topology.get_edges().get(first_edge_id) {
                        if let Some(start_node) = topology.get_nodes().get(&edge.start_node) {
                            loop_points.push(start_node.position);
                        }

                        // 获取第一条边的结束点
                        if let Some(end_node) = topology.get_nodes().get(&edge.end_node) {
                            loop_points.push(end_node.position);
                        }
                    }
                }

                // 处理后续的边，确保点序列连续
                for i in 1..loop_edges.len() {
                    let edge_id = loop_edges[i];
                    if let Some(edge) = topology.get_edges().get(&edge_id) {
                        if let Some(start_node) = topology.get_nodes().get(&edge.start_node) {
                            let last_point = loop_points.last().unwrap();

                            // 检查哪个节点与最后一个点相连，以确保连续性
                            let start_pos = start_node.position;
                            let end_node_opt = topology.get_nodes().get(&edge.end_node);

                            if let Some(end_node) = end_node_opt {
                                let end_pos = end_node.position;

                                // 判断哪一端与当前序列的最后一个点相连
                                if (*last_point - start_pos).length_squared() <
                                   (*last_point - end_pos).length_squared() {
                                    // 当前点连接到起始点，添加结束点
                                    loop_points.push(end_pos);
                                } else {
                                    // 当前点连接到结束点，添加起始点
                                    loop_points.push(start_pos);
                                }
                            }
                        }
                    }
                }
            }

            // 计算环的面积
            let area = self.calculate_polygon_area(&loop_points);
            all_loops_with_area.push((area, loop_points));
        }
        
        // 按面积排序，最大的作为外边界
        all_loops_with_area.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        
        if all_loops_with_area.is_empty() {
            return (Vec::new(), Vec::new());
        }
        
        // 最大的环作为外边界
        let outer_boundary = all_loops_with_area[0].1.clone();
        
        // 其余的作为洞
        let holes: Vec<Vec<DVec2>> = all_loops_with_area[1..]
            .iter()
            .map(|(_, points)| points.clone())
            .collect();
        
        (outer_boundary, holes)
    }

    /// 计算多边形面积（使用鞋带公式）
    fn calculate_polygon_area(&self, points: &[DVec2]) -> f64 {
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

    /// 修复边界缺口
    pub fn repair_gaps(&self, boundary: Vec<DVec2>) -> Vec<DVec2> {
        // 使用专门的缺口检测器来修复缺口
        self.gap_detector.repair_gaps(boundary)
    }

    /// 检测边界缺口
    pub fn detect_gaps(&self, boundary: &[DVec2]) -> Vec<crate::algorithms::gap_detector::GapInfo> {
        // 使用专门的缺口检测器来检测缺口
        self.gap_detector.detect_gaps(boundary)
    }

    /// 使用分层策略修复边界缺口
    pub fn repair_gaps_hierarchical(&self, boundary: Vec<DVec2>) -> Vec<DVec2> {
        // 使用默认的门位置（空数组）和容差，以及空的修复操作
        self.gap_detector.hierarchical_repair(
            boundary,
            &[],  // 门位置（默认为空）
            100.0,  // 门容差
            &[]   // 修复操作（默认为空）
        )
    }

    /// 使用自定义参数的分层修复
    pub fn repair_gaps_hierarchical_with_params(&self,
                                               boundary: Vec<DVec2>,
                                               door_positions: &[DVec2],
                                               door_tolerance: f64,
                                               repair_operations: &[crate::algorithms::gap_detector::RepairOperation]) -> Vec<DVec2> {
        self.gap_detector.hierarchical_repair(
            boundary,
            door_positions,
            door_tolerance,
            repair_operations
        )
    }

    /// 使用高级参数的分层修复（支持用户指定保留的缺口）
    pub fn repair_gaps_advanced_hierarchical_with_params(&self,
                                                       boundary: Vec<DVec2>,
                                                       door_positions: &[DVec2],
                                                       door_tolerance: f64,
                                                       repair_operations: &[crate::algorithms::gap_detector::RepairOperation],
                                                       gaps_to_preserve: &[crate::algorithms::gap_detector::GapInfo]) -> Vec<DVec2> {
        self.gap_detector.advanced_hierarchical_repair(
            boundary,
            door_positions,
            door_tolerance,
            repair_operations,
            gaps_to_preserve
        )
    }
}

impl Default for BoundaryGenerator {
    fn default() -> Self {
        Self::new()
    }
}

/// 边界结果
#[derive(Debug, Clone)]
pub struct BoundaryResult {
    /// 外边界点序列（逆时针方向）
    pub outer_boundary: Vec<DVec2>,
    /// 洞的点序列列表（每个洞都是顺时针方向）
    pub holes: Vec<Vec<DVec2>>,
    /// 边界统计信息
    pub statistics: BoundaryStatistics,
}

/// 边界统计信息
#[derive(Debug, Clone)]
pub struct BoundaryStatistics {
    /// 发现的环总数
    pub total_loops_found: usize,
    /// 外边界的点数
    pub outer_boundary_points: usize,
    /// 洞的总数
    pub total_holes: usize,
    /// 所有洞的点总数
    pub total_hole_points: usize,
}

// 注意：GapInfo已在gap_detector.rs中定义，此处不再重复定义
// 使用gap_detector模块中的GapInfo

/// 边界验证器
pub struct BoundaryValidator;

impl BoundaryValidator {
    /// 验证边界是否闭合
    pub fn is_closed(boundary: &[DVec2], tolerance: f64) -> bool {
        if boundary.len() < 3 {
            return false;
        }
        
        let first = boundary[0];
        let last = *boundary.last().unwrap();
        
        (first - last).length() <= tolerance
    }

    /// 验证边界是否自相交
    pub fn has_self_intersections(boundary: &[DVec2]) -> bool {
        let n = boundary.len();
        if n < 4 {
            return false;
        }
        
        for i in 0..n {
            let p1 = boundary[i];
            let p2 = boundary[(i + 1) % n];
            
            for j in (i + 2)..n {
                let p3 = boundary[j];
                let p4 = boundary[(j + 1) % n];
                
                // 检查线段p1-p2和p3-p4是否相交
                if Self::segments_intersect(p1, p2, p3, p4) {
                    return true;
                }
            }
        }
        
        false
    }

    /// 检查两线段是否相交
    fn segments_intersect(p1: DVec2, p2: DVec2, p3: DVec2, p4: DVec2) -> bool {
        let denom = (p1.x - p2.x) * (p3.y - p4.y) - (p1.y - p2.y) * (p3.x - p4.x);
        
        if denom.abs() < f64::EPSILON {
            return false; // 平行线
        }
        
        let t = ((p1.x - p3.x) * (p3.y - p4.y) - (p1.y - p3.y) * (p3.x - p4.x)) / denom;
        let u = -((p1.x - p2.x) * (p1.y - p3.y) - (p1.y - p2.y) * (p1.x - p3.x)) / denom;
        
        (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u)
    }

    /// 验证边界方向（外边界应为逆时针，洞应为顺时针）
    pub fn validate_orientation(boundary: &[DVec2], is_hole: bool) -> bool {
        let area = Self::calculate_signed_area(boundary);
        
        if is_hole {
            // 洞应该是顺时针（负面积）
            area < 0.0
        } else {
            // 外边界应该是逆时针（正面积）
            area > 0.0
        }
    }

    /// 计算有符号的多边形面积
    fn calculate_signed_area(points: &[DVec2]) -> f64 {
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
        
        area / 2.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dxf_analysis::{LineEntity, DxfAnalysisData};

    #[test]
    fn test_boundary_generator_creation() {
        let generator = BoundaryGenerator::new();
        assert_eq!(generator.min_room_area, 10000.0);
    }

    #[test]
    fn test_calculate_polygon_area() {
        let generator = BoundaryGenerator::new();
        
        // 测试一个简单的矩形
        let rect_points = vec![
            DVec2::new(0.0, 0.0),
            DVec2::new(10.0, 0.0),
            DVec2::new(10.0, 5.0),
            DVec2::new(0.0, 5.0),
        ];
        
        let area = generator.calculate_polygon_area(&rect_points);
        assert!((area - 50.0).abs() < 0.001);
    }

    #[test]
    fn test_boundary_validation() {
        // 测试闭合性
        let closed_boundary = vec![
            DVec2::new(0.0, 0.0),
            DVec2::new(10.0, 0.0),
            DVec2::new(10.0, 10.0),
            DVec2::new(0.0, 10.0),
            DVec2::new(0.0, 0.0), // 闭合多边形需要第一个点和最后一个点相同
        ];

        assert!(BoundaryValidator::is_closed(&closed_boundary, 1.0));

        let open_boundary = vec![
            DVec2::new(0.0, 0.0),
            DVec2::new(10.0, 0.0),
            DVec2::new(10.0, 10.0),
        ];

        assert!(!BoundaryValidator::is_closed(&open_boundary, 1.0));
    }

    #[test]
    fn test_generate_simple_boundary() {
        // 创建一个简单的矩形DXF数据
        let mut dxf_data = DxfAnalysisData::default();
        
        // 添加矩形的四条边
        dxf_data.lines.push(LineEntity {
            start: [0.0, 0.0],
            end: [10.0, 0.0],
            layer: "WALL".to_string(),
        });
        
        dxf_data.lines.push(LineEntity {
            start: [10.0, 0.0],
            end: [10.0, 10.0],
            layer: "WALL".to_string(),
        });
        
        dxf_data.lines.push(LineEntity {
            start: [10.0, 10.0],
            end: [0.0, 10.0],
            layer: "WALL".to_string(),
        });
        
        dxf_data.lines.push(LineEntity {
            start: [0.0, 10.0],
            end: [0.0, 0.0],
            layer: "WALL".to_string(),
        });
        
        let generator = BoundaryGenerator::new();
        let result = generator.generate_boundary(&dxf_data);
        
        assert!(!result.outer_boundary.is_empty());
        assert_eq!(result.statistics.total_loops_found, 1); // 应该找到一个闭合环
    }
}