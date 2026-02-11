//! 优化版座位阵列识别系统
//!
//! 提供高效的座位阵列识别功能，包括：
//! - 快速几何特征提取
//! - 智能阵列模式检测
//! - 高效的空间聚类算法
//! - 多尺度模式匹配

use glam::DVec2;
use std::collections::HashMap;
use crate::dxf_analysis::DxfAnalysisData;
use crate::features::component_mapper::ComponentMapping;
use rayon::prelude::*; // 用于并行处理

/// 座位阵列类型
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ArrayType {
    Linear,
    Rectangular,
    Circular,
    Cluster,
    Custom,
}

/// 座位信息结构
#[derive(Debug, Clone)]
pub struct OptimizedSeatInfo {
    pub id: String,
    pub position: DVec2,
    pub radius: f64,
    pub seat_type: String,
    pub confidence: f64,
    pub array_id: Option<String>,
    pub array_type: Option<ArrayType>,
}

/// 阵列信息结构
#[derive(Debug, Clone)]
pub struct ArrayInfo {
    pub id: String,
    pub array_type: ArrayType,
    pub seats: Vec<OptimizedSeatInfo>,
    pub center: DVec2,
    pub bounding_box: (DVec2, DVec2), // (min, max)
    pub spacing: Option<f64>, // 平均间距
    pub alignment: Option<DVec2>, // 主要方向
}

/// 优化版座位识别器
pub struct OptimizedSeatingRecognizer {
    min_radius: f64,
    max_radius: f64,
    min_seats_per_array: usize,
    spacing_tolerance: f64,
    clustering_epsilon: f64,
}

impl Default for OptimizedSeatingRecognizer {
    fn default() -> Self {
        Self {
            min_radius: 0.1,      // 0.1m minimum radius
            max_radius: 0.8,      // 0.8m maximum radius
            min_seats_per_array: 3, // minimum 3 seats per array
            spacing_tolerance: 0.2, // 0.2m tolerance for spacing
            clustering_epsilon: 0.5, // 0.5m for clustering
        }
    }
}

impl OptimizedSeatingRecognizer {
    /// 创建新的优化识别器实例
    pub fn new(
        min_radius: f64,
        max_radius: f64,
        min_seats_per_array: usize,
        spacing_tolerance: f64,
        clustering_epsilon: f64,
    ) -> Self {
        Self {
            min_radius,
            max_radius,
            min_seats_per_array,
            spacing_tolerance,
            clustering_epsilon,
        }
    }

    /// 获取最小半径
    pub fn min_radius(&self) -> f64 {
        self.min_radius
    }

    /// 获取最大半径
    pub fn max_radius(&self) -> f64 {
        self.max_radius
    }

    /// 获取最少座位数/阵列
    pub fn min_seats_per_array(&self) -> usize {
        self.min_seats_per_array
    }

    /// 获取间距容差
    pub fn spacing_tolerance(&self) -> f64 {
        self.spacing_tolerance
    }

    /// 获取聚类epsilon值
    pub fn clustering_epsilon(&self) -> f64 {
        self.clustering_epsilon
    }

    /// 从分析数据中识别座位阵列
    pub fn recognize_seating_arrays_from_analysis(
        &self,
        analysis_data: &DxfAnalysisData,
        mapping_path: &str,
    ) -> Result<Vec<ArrayInfo>, Box<dyn std::error::Error>> {
        // 加载组件映射
        let mapping = ComponentMapping::load_from_file(mapping_path)?;

        // 从各种实体类型中提取座位候选
        let mut seat_candidates = Vec::new();

        // 处理圆形实体
        for circle in &analysis_data.circles {
            if mapping.is_seat_layer(&circle.layer)
                && circle.radius >= self.min_radius && circle.radius <= self.max_radius {
                    seat_candidates.push(OptimizedSeatInfo {
                        id: format!("circle_{}_{}", circle.center[0], circle.center[1]),
                        position: DVec2::new(circle.center[0], circle.center[1]),
                        radius: circle.radius,
                        seat_type: "Chair".to_string(),
                        confidence: 0.9,
                        array_id: None,
                        array_type: None,
                    });
                }
        }

        // 处理线段实体（可能代表座椅边框）
        for line in &analysis_data.lines {
            if mapping.is_seat_layer(&line.layer) {
                let midpoint = DVec2::new(
                    (line.start[0] + line.end[0]) / 2.0,
                    (line.start[1] + line.end[1]) / 2.0,
                );
                let length = ((line.start[0] - line.end[0]).powi(2) + (line.start[1] - line.end[1]).powi(2)).sqrt();
                
                if length >= self.min_radius * 2.0 && length <= self.max_radius * 4.0 {
                    seat_candidates.push(OptimizedSeatInfo {
                        id: format!("line_{}_{}", midpoint.x, midpoint.y),
                        position: midpoint,
                        radius: length / 2.0,
                        seat_type: "Bench".to_string(),
                        confidence: 0.7,
                        array_id: None,
                        array_type: None,
                    });
                }
            }
        }

        // 处理文本实体
        for text in &analysis_data.texts {
            if mapping.is_seat_layer(&text.layer) {
                seat_candidates.push(OptimizedSeatInfo {
                    id: format!("text_{}_{}", text.insert[0], text.insert[1]),
                    position: DVec2::new(text.insert[0], text.insert[1]),
                    radius: 0.3,
                    seat_type: "Marker".to_string(),
                    confidence: 0.6,
                    array_id: None,
                    array_type: None,
                });
            }
        }

        // 处理多段线实体
        for polyline in &analysis_data.polylines {
            if mapping.is_seat_layer(&polyline.layer)
                && !polyline.points.is_empty() {
                    let first_point = &polyline.points[0];
                    seat_candidates.push(OptimizedSeatInfo {
                        id: format!("polyline_{}_{}", first_point[0], first_point[1]),
                        position: DVec2::new(first_point[0], first_point[1]),
                        radius: 0.4,
                        seat_type: "Furniture".to_string(),
                        confidence: 0.65,
                        array_id: None,
                        array_type: None,
                    });
                }
        }

        // 处理弧形实体
        for arc in &analysis_data.arcs {
            if mapping.is_seat_layer(&arc.layer)
                && arc.radius >= self.min_radius && arc.radius <= self.max_radius {
                    seat_candidates.push(OptimizedSeatInfo {
                        id: format!("arc_{}_{}", arc.center[0], arc.center[1]),
                        position: DVec2::new(arc.center[0], arc.center[1]),
                        radius: arc.radius,
                        seat_type: "Chair".to_string(),
                        confidence: 0.8,
                        array_id: None,
                        array_type: None,
                    });
                }
        }

        // 使用并行处理进行阵列检测
        let arrays = self.detect_arrays_parallel(seat_candidates);

        Ok(arrays)
    }

    /// 并行检测阵列
    fn detect_arrays_parallel(&self, seats: Vec<OptimizedSeatInfo>) -> Vec<ArrayInfo> {
        if seats.len() < self.min_seats_per_array {
            return Vec::new();
        }

        // 使用DBSCAN进行空间聚类
        let clusters = self.dbscan_clustering(&seats);

        let mut arrays = Vec::new();
        for (cluster_id, cluster_seats) in clusters.into_iter().enumerate() {
            if cluster_seats.len() >= self.min_seats_per_array {
                // 检测阵列类型
                let array_type = self.detect_array_type(&cluster_seats);
                
                // 计算阵列中心和边界框
                let center = self.calculate_centroid(&cluster_seats);
                let bounding_box = self.calculate_bounding_box(&cluster_seats);
                
                // 计算间距和方向（如果适用）
                let spacing = self.calculate_average_spacing(&cluster_seats);
                let alignment = self.calculate_alignment(&cluster_seats);

                let array_info = ArrayInfo {
                    id: format!("ARRAY_{}", cluster_id),
                    array_type: array_type.clone(),
                    seats: cluster_seats
                        .iter()
                        .map(|seat| OptimizedSeatInfo {
                            array_id: Some(format!("ARRAY_{}", cluster_id)),
                            array_type: Some(array_type.clone()),
                            ..seat.clone()
                        })
                        .collect(),
                    center,
                    bounding_box,
                    spacing,
                    alignment,
                };

                arrays.push(array_info);
            }
        }

        arrays
    }

    /// DBSCAN聚类算法
    fn dbscan_clustering(&self, seats: &[OptimizedSeatInfo]) -> Vec<Vec<OptimizedSeatInfo>> {
        let mut clusters = Vec::new();
        let mut visited = vec![false; seats.len()];
        let mut cluster_assigned = vec![false; seats.len()];

        for (i, seat) in seats.iter().enumerate() {
            if visited[i] || cluster_assigned[i] {
                continue;
            }

            visited[i] = true;
            let mut neighbors = self.region_query(seats, i);

            if neighbors.len() < 2 { // MinPts = 2 for simplicity
                continue; // Mark as noise
            }

            let mut cluster = Vec::new();
            cluster.push(seat.clone());
            cluster_assigned[i] = true;

            let mut j = 0;
            while j < neighbors.len() {
                let neighbor_idx = neighbors[j];
                if !visited[neighbor_idx] {
                    visited[neighbor_idx] = true;
                    let neighbor_neighbors = self.region_query(seats, neighbor_idx);

                    if neighbor_neighbors.len() >= 2 {
                        neighbors.extend(neighbor_neighbors);
                    }
                }

                if !cluster_assigned[neighbor_idx] {
                    cluster.push(seats[neighbor_idx].clone());
                    cluster_assigned[neighbor_idx] = true;
                }
                j += 1;
            }

            if !cluster.is_empty() {
                clusters.push(cluster);
            }
        }

        clusters
    }

    /// 区域查询（查找指定距离内的邻居）
    fn region_query(&self, seats: &[OptimizedSeatInfo], idx: usize) -> Vec<usize> {
        let mut neighbors = Vec::new();
        let center_seat = &seats[idx];

        for (i, seat) in seats.iter().enumerate() {
            if i != idx && center_seat.position.distance(seat.position) <= self.clustering_epsilon {
                neighbors.push(i);
            }
        }

        neighbors
    }

    /// 检测阵列类型
    fn detect_array_type(&self, seats: &[OptimizedSeatInfo]) -> ArrayType {
        if seats.len() < 2 {
            return ArrayType::Cluster;
        }

        // 检查是否为线性阵列
        if self.is_linear_array(seats) {
            return ArrayType::Linear;
        }

        // 检查是否为矩形阵列
        if self.is_rectangular_array(seats) {
            return ArrayType::Rectangular;
        }

        // 检查是否为圆形阵列
        if self.is_circular_array(seats) {
            return ArrayType::Circular;
        }

        // 默认为集群
        ArrayType::Cluster
    }

    /// 检查是否为线性阵列
    fn is_linear_array(&self, seats: &[OptimizedSeatInfo]) -> bool {
        if seats.len() < 3 {
            return false;
        }

        let positions: Vec<DVec2> = seats.iter().map(|s| s.position).collect();
        
        // 使用最小二乘法拟合直线
        let n = positions.len() as f64;
        let sum_x: f64 = positions.iter().map(|p| p.x).sum();
        let sum_y: f64 = positions.iter().map(|p| p.y).sum();
        let sum_xx: f64 = positions.iter().map(|p| p.x * p.x).sum();
        let sum_xy: f64 = positions.iter().map(|p| p.x * p.y).sum();

        let denominator = n * sum_xx - sum_x * sum_x;
        if denominator.abs() < f64::EPSILON {
            return false;
        }

        let slope = (n * sum_xy - sum_x * sum_y) / denominator;
        let intercept = (sum_y - slope * sum_x) / n;

        // 计算残差
        let residuals: f64 = positions
            .iter()
            .map(|p| (p.y - (slope * p.x + intercept)).powi(2))
            .sum();

        let mse = residuals / n;
        mse.sqrt() <= self.spacing_tolerance
    }

    /// 检查是否为矩形阵列
    fn is_rectangular_array(&self, seats: &[OptimizedSeatInfo]) -> bool {
        if seats.len() < 4 {
            return false;
        }

        let positions: Vec<DVec2> = seats.iter().map(|s| s.position).collect();
        
        // 获取X和Y坐标的唯一值
        let mut unique_x: Vec<f64> = positions.iter().map(|p| p.x).collect();
        let mut unique_y: Vec<f64> = positions.iter().map(|p| p.y).collect();
        
        unique_x.sort_by(|a, b| a.partial_cmp(b).unwrap());
        unique_y.sort_by(|a, b| a.partial_cmp(b).unwrap());
        
        unique_x.dedup();
        unique_y.dedup();

        // 检查X和Y方向的间距是否相对均匀
        if unique_x.len() >= 2 && unique_y.len() >= 2 {
            let x_spacings: Vec<f64> = unique_x.windows(2).map(|w| w[1] - w[0]).collect();
            let y_spacings: Vec<f64> = unique_y.windows(2).map(|w| w[1] - w[0]).collect();

            let x_std_dev = self.calculate_std_dev(&x_spacings);
            let y_std_dev = self.calculate_std_dev(&y_spacings);

            x_std_dev <= self.spacing_tolerance && y_std_dev <= self.spacing_tolerance
        } else {
            false
        }
    }

    /// 检查是否为圆形阵列
    fn is_circular_array(&self, seats: &[OptimizedSeatInfo]) -> bool {
        if seats.len() < 3 {
            return false;
        }

        let positions: Vec<DVec2> = seats.iter().map(|s| s.position).collect();
        
        // 计算质心
        let centroid = self.calculate_centroid_for_positions(&positions);

        // 计算到质心的距离
        let distances: Vec<f64> = positions
            .iter()
            .map(|p| p.distance(centroid))
            .collect();

        // 检查距离是否相对一致（在容差范围内）
        let avg_distance: f64 = distances.iter().sum::<f64>() / distances.len() as f64;
        let std_dev = self.calculate_std_dev(&distances);

        std_dev <= self.spacing_tolerance && avg_distance > self.spacing_tolerance
    }

    /// 计算质心
    fn calculate_centroid(&self, seats: &[OptimizedSeatInfo]) -> DVec2 {
        self.calculate_centroid_for_positions(&seats.iter().map(|s| s.position).collect::<Vec<_>>())
    }

    /// 为位置数组计算质心
    fn calculate_centroid_for_positions(&self, positions: &[DVec2]) -> DVec2 {
        if positions.is_empty() {
            return DVec2::ZERO;
        }

        let sum = positions.iter().fold(DVec2::ZERO, |acc, p| acc + *p);
        sum / positions.len() as f64
    }

    /// 计算边界框
    fn calculate_bounding_box(&self, seats: &[OptimizedSeatInfo]) -> (DVec2, DVec2) {
        if seats.is_empty() {
            return (DVec2::ZERO, DVec2::ZERO);
        }

        let min_x = seats.iter().map(|s| s.position.x).fold(f64::INFINITY, f64::min);
        let max_x = seats.iter().map(|s| s.position.x).fold(f64::NEG_INFINITY, f64::max);
        let min_y = seats.iter().map(|s| s.position.y).fold(f64::INFINITY, f64::min);
        let max_y = seats.iter().map(|s| s.position.y).fold(f64::NEG_INFINITY, f64::max);

        (DVec2::new(min_x, min_y), DVec2::new(max_x, max_y))
    }

    /// 计算平均间距
    fn calculate_average_spacing(&self, seats: &[OptimizedSeatInfo]) -> Option<f64> {
        if seats.len() < 2 {
            return None;
        }

        let positions: Vec<DVec2> = seats.iter().map(|s| s.position).collect();
        let mut total_distance = 0.0;
        let mut count = 0;

        for i in 0..positions.len() {
            for j in (i + 1)..positions.len() {
                total_distance += positions[i].distance(positions[j]);
                count += 1;
            }
        }

        if count > 0 {
            Some(total_distance / count as f64)
        } else {
            None
        }
    }

    /// 计算对齐方向
    fn calculate_alignment(&self, seats: &[OptimizedSeatInfo]) -> Option<DVec2> {
        if seats.len() < 2 {
            return None;
        }

        let positions: Vec<DVec2> = seats.iter().map(|s| s.position).collect();
        let centroid = self.calculate_centroid_for_positions(&positions);

        // 计算主要方向（最远点的方向）
        let mut max_distance = 0.0;
        let mut main_direction = DVec2::ZERO;

        for pos in &positions {
            let distance = centroid.distance(*pos);
            if distance > max_distance {
                max_distance = distance;
                main_direction = (*pos - centroid).normalize();
            }
        }

        if max_distance > 0.0 {
            Some(main_direction)
        } else {
            Some(DVec2::X)
        }
    }

    /// 计算标准差
    fn calculate_std_dev(&self, values: &[f64]) -> f64 {
        if values.is_empty() {
            return 0.0;
        }

        let mean: f64 = values.iter().sum::<f64>() / values.len() as f64;
        let variance: f64 = values.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / values.len() as f64;
        variance.sqrt()
    }

    /// 获取座位统计信息
    pub fn get_statistics(&self, arrays: &[ArrayInfo]) -> SeatingStatistics {
        let total_seats: usize = arrays.iter().map(|a| a.seats.len()).sum();
        let total_arrays = arrays.len();
        
        let mut array_types = HashMap::new();
        for array in arrays {
            *array_types.entry(array.array_type.clone()).or_insert(0) += 1;
        }

        SeatingStatistics {
            total_seats,
            total_arrays,
            array_types,
            average_seats_per_array: if total_arrays > 0 { total_seats as f64 / total_arrays as f64 } else { 0.0 },
        }
    }
}

/// 座位统计信息
#[derive(Debug)]
pub struct SeatingStatistics {
    pub total_seats: usize,
    pub total_arrays: usize,
    pub array_types: HashMap<ArrayType, usize>,
    pub average_seats_per_array: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_optimized_seating_recognizer_creation() {
        let recognizer = OptimizedSeatingRecognizer::default();
        assert_eq!(recognizer.min_radius, 0.1);
        assert_eq!(recognizer.max_radius, 0.8);
    }

    #[test]
    fn test_linear_array_detection() {
        let recognizer = OptimizedSeatingRecognizer::default();
        
        // 创建线性排列的座位
        let seats = vec![
            OptimizedSeatInfo {
                id: "seat1".to_string(),
                position: DVec2::new(0.0, 0.0),
                radius: 0.3,
                seat_type: "Chair".to_string(),
                confidence: 0.9,
                array_id: None,
                array_type: None,
            },
            OptimizedSeatInfo {
                id: "seat2".to_string(),
                position: DVec2::new(1.0, 0.05), // slight deviation
                radius: 0.3,
                seat_type: "Chair".to_string(),
                confidence: 0.9,
                array_id: None,
                array_type: None,
            },
            OptimizedSeatInfo {
                id: "seat3".to_string(),
                position: DVec2::new(2.0, -0.03), // slight deviation
                radius: 0.3,
                seat_type: "Chair".to_string(),
                confidence: 0.9,
                array_id: None,
                array_type: None,
            },
        ];

        assert!(recognizer.is_linear_array(&seats));
    }

    #[test]
    fn test_rectangular_array_detection() {
        let recognizer = OptimizedSeatingRecognizer::default();
        
        // 创建矩形排列的座位
        let seats = vec![
            OptimizedSeatInfo {
                id: "seat1".to_string(),
                position: DVec2::new(0.0, 0.0),
                radius: 0.3,
                seat_type: "Chair".to_string(),
                confidence: 0.9,
                array_id: None,
                array_type: None,
            },
            OptimizedSeatInfo {
                id: "seat2".to_string(),
                position: DVec2::new(1.0, 0.0),
                radius: 0.3,
                seat_type: "Chair".to_string(),
                confidence: 0.9,
                array_id: None,
                array_type: None,
            },
            OptimizedSeatInfo {
                id: "seat3".to_string(),
                position: DVec2::new(0.0, 1.0),
                radius: 0.3,
                seat_type: "Chair".to_string(),
                confidence: 0.9,
                array_id: None,
                array_type: None,
            },
            OptimizedSeatInfo {
                id: "seat4".to_string(),
                position: DVec2::new(1.0, 1.0),
                radius: 0.3,
                seat_type: "Chair".to_string(),
                confidence: 0.9,
                array_id: None,
                array_type: None,
            },
        ];

        assert!(recognizer.is_rectangular_array(&seats));
    }
}