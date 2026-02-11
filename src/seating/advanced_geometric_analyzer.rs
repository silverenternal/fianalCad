//! 高级几何分析模块
//! 
//! 提供更复杂的几何分析功能，包括：
//! - 复杂形状识别
//! - 多尺度几何分析
//! - 形状相似性比较
//! - 几何关系推理

use glam::DVec2;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct GeometricFeature {
    pub center: DVec2,
    pub area: f64,
    pub perimeter: f64,
    pub aspect_ratio: f64,
    pub circularity: f64,  // 接近圆形的程度 (4π*area/perimeter²)
    pub bounding_box: (DVec2, DVec2), // (min, max)
    pub convexity: f64,   // 凸度
    pub eccentricity: f64, // 离心率
}

impl GeometricFeature {
    pub fn new(center: DVec2, area: f64, perimeter: f64, aspect_ratio: f64, bounding_box: (DVec2, DVec2)) -> Self {
        let circularity = if perimeter > 0.0 {
            4.0 * std::f64::consts::PI * area / (perimeter * perimeter)
        } else {
            0.0
        };
        
        let convexity = 1.0; // 简化实现，实际应根据凸包计算
        let eccentricity = 0.0; // 简化实现
        
        Self {
            center,
            area,
            perimeter,
            aspect_ratio,
            circularity,
            bounding_box,
            convexity,
            eccentricity,
        }
    }
    
    /// 计算两个几何特征的相似度
    pub fn similarity(&self, other: &GeometricFeature, weights: &SimilarityWeights) -> f64 {
        let mut similarity = 0.0;
        let mut weight_sum = 0.0;
        
        // 圆度相似度
        let circularity_sim = 1.0 - (self.circularity - other.circularity).abs().min(1.0);
        similarity += weights.circularity * circularity_sim;
        weight_sum += weights.circularity;
        
        // 长宽比相似度
        let aspect_ratio_sim = 1.0 - (self.aspect_ratio - other.aspect_ratio).abs() / 
                               (self.aspect_ratio.max(other.aspect_ratio).max(1.0));
        similarity += weights.aspect_ratio * aspect_ratio_sim;
        weight_sum += weights.aspect_ratio;
        
        // 面积相似度
        let area_sim = 1.0 - (self.area - other.area).abs() / 
                      (self.area.max(other.area).max(1.0));
        similarity += weights.area * area_sim;
        weight_sum += weights.area;
        
        // 如果权重总和为0，返回默认值
        if weight_sum == 0.0 {
            return 0.0;
        }
        
        similarity / weight_sum
    }
}

#[derive(Debug, Clone)]
pub struct SimilarityWeights {
    pub circularity: f64,
    pub aspect_ratio: f64,
    pub area: f64,
}

impl Default for SimilarityWeights {
    fn default() -> Self {
        Self {
            circularity: 0.4,
            aspect_ratio: 0.4,
            area: 0.2,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SpatialRelationship {
    pub distance: f64,
    pub angle: f64,  // 相对于参考点的角度（弧度）
    pub direction_vector: DVec2, // 从参考点到目标点的方向向量
    pub relationship_type: RelationshipType,
}

#[derive(Debug, Clone)]
pub enum RelationshipType {
    Adjacent,      // 相邻
    Aligned,       // 对齐
    Symmetric,     // 对称
    Clustered,     // 聚集
    Isolated,      // 孤立
}

pub struct AdvancedGeometricAnalyzer {
    pub min_area_threshold: f64,
    pub max_area_threshold: f64,
    pub proximity_threshold: f64,
    pub alignment_tolerance: f64,
    pub symmetry_tolerance: f64,
}

impl Default for AdvancedGeometricAnalyzer {
    fn default() -> Self {
        Self {
            min_area_threshold: 0.01,      // 最小面积阈值
            max_area_threshold: 10.0,      // 最大面积阈值（排除墙壁等大型结构）
            proximity_threshold: 1.5,      // 邻近距离阈值
            alignment_tolerance: 0.1,      // 对齐容差（弧度）
            symmetry_tolerance: 0.2,       // 对称容差
        }
    }
}

impl AdvancedGeometricAnalyzer {
    pub fn new() -> Self {
        Self::default()
    }
    
    /// 从点集合计算几何特征
    pub fn compute_features_from_points(&self, points: &[DVec2]) -> Option<GeometricFeature> {
        if points.is_empty() {
            return None;
        }
        
        // 计算中心点
        let center = points.iter()
            .fold(DVec2::ZERO, |sum, p| sum + *p) / points.len() as f64;
        
        // 计算边界框
        let mut min_x = f64::INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        
        for point in points {
            min_x = min_x.min(point.x);
            min_y = min_y.min(point.y);
            max_x = max_x.max(point.x);
            max_y = max_y.max(point.y);
        }
        
        let bounding_box = (DVec2::new(min_x, min_y), DVec2::new(max_x, max_y));
        
        // 计算宽度和高度
        let width = max_x - min_x;
        let height = max_y - min_y;
        
        // 计算面积（使用边界框面积作为近似）
        let area = width * height;
        
        // 计算周长（使用边界框周长作为近似）
        let perimeter = 2.0 * (width + height);
        
        // 计算长宽比
        let aspect_ratio = width.max(height) / width.min(height).max(1e-6);
        
        // 如果面积不在有效范围内，返回None
        if area < self.min_area_threshold || area > self.max_area_threshold {
            return None;
        }
        
        Some(GeometricFeature::new(center, area, perimeter, aspect_ratio, bounding_box))
    }
    
    /// 从圆形实体计算几何特征
    pub fn compute_features_from_circle(&self, center: DVec2, radius: f64) -> Option<GeometricFeature> {
        let area = std::f64::consts::PI * radius * radius;
        let perimeter = 2.0 * std::f64::consts::PI * radius;
        let aspect_ratio = 1.0; // 圆形的长宽比为1
        
        if area < self.min_area_threshold || area > self.max_area_threshold {
            return None;
        }
        
        let bounding_box = (
            DVec2::new(center.x - radius, center.y - radius),
            DVec2::new(center.x + radius, center.y + radius)
        );
        
        Some(GeometricFeature::new(center, area, perimeter, aspect_ratio, bounding_box))
    }
    
    /// 从矩形实体计算几何特征
    pub fn compute_features_from_rectangle(&self, center: DVec2, width: f64, height: f64) -> Option<GeometricFeature> {
        let area = width * height;
        let perimeter = 2.0 * (width + height);
        let aspect_ratio = width.max(height) / width.min(height).max(1e-6);
        
        if area < self.min_area_threshold || area > self.max_area_threshold {
            return None;
        }
        
        let half_width = width / 2.0;
        let half_height = height / 2.0;
        let bounding_box = (
            DVec2::new(center.x - half_width, center.y - half_height),
            DVec2::new(center.x + half_width, center.y + half_height)
        );
        
        Some(GeometricFeature::new(center, area, perimeter, aspect_ratio, bounding_box))
    }
    
    /// 分析空间关系
    pub fn analyze_spatial_relationships(&self, features: &[GeometricFeature]) -> Vec<Vec<SpatialRelationship>> {
        let n = features.len();
        let mut relationships = vec![Vec::new(); n];
        
        for i in 0..n {
            for j in 0..n {
                if i == j {
                    continue;
                }
                
                let feat_i = &features[i];
                let feat_j = &features[j];
                
                let distance = feat_i.center.distance(feat_j.center);
                let direction_vector = (feat_j.center - feat_i.center).normalize();
                let angle = direction_vector.y.atan2(direction_vector.x);
                
                let relationship_type = self.classify_relationship(
                    distance, 
                    &feat_i.center, 
                    &feat_j.center, 
                    features
                );
                
                relationships[i].push(SpatialRelationship {
                    distance,
                    angle,
                    direction_vector,
                    relationship_type,
                });
            }
        }
        
        relationships
    }
    
    /// 分类空间关系类型
    fn classify_relationship(&self, distance: f64, pos1: &DVec2, pos2: &DVec2, all_features: &[GeometricFeature]) -> RelationshipType {
        // 检查是否相邻
        if distance <= self.proximity_threshold {
            return RelationshipType::Adjacent;
        }
        
        // 检查是否对齐（在同一直线上）
        if self.is_aligned(pos1, pos2, all_features) {
            return RelationshipType::Aligned;
        }
        
        // 检查是否对称（相对于某中心点）
        if self.is_symmetric(pos1, pos2, all_features) {
            return RelationshipType::Symmetric;
        }
        
        // 检查是否属于同一集群
        if self.is_clustered(pos1, pos2, all_features) {
            return RelationshipType::Clustered;
        }
        
        RelationshipType::Isolated
    }
    
    /// 检查两点是否对齐（在同一直线上）
    fn is_aligned(&self, pos1: &DVec2, pos2: &DVec2, all_features: &[GeometricFeature]) -> bool {
        // 计算pos1到pos2的向量
        let line_vec = *pos2 - *pos1;
        let line_dir = line_vec.normalize();
        
        // 检查其他点是否在这条直线上
        for feat in all_features {
            if &feat.center == pos1 || &feat.center == pos2 {
                continue;
            }
            
            // 计算点到直线的距离
            let point_vec = feat.center - *pos1;
            let projection_length = point_vec.dot(line_dir);
            let projected_point = *pos1 + line_dir * projection_length;
            let distance_to_line = feat.center.distance(projected_point);
            
            if distance_to_line < self.alignment_tolerance {
                return true;
            }
        }
        
        false
    }
    
    /// 检查两点是否相对于某中心对称
    fn is_symmetric(&self, pos1: &DVec2, pos2: &DVec2, all_features: &[GeometricFeature]) -> bool {
        // 计算中点（潜在的对称中心）
        let center = (*pos1 + *pos2) * 0.5;
        
        // 检查其他点是否也呈现对称性
        let mut symmetric_pairs = 0;
        let mut total_checked = 0;
        
        for i in 0..all_features.len() {
            for j in (i + 1)..all_features.len() {
                if i == j {
                    continue;
                }
                
                total_checked += 1;
                
                let feat1 = &all_features[i];
                let feat2 = &all_features[j];
                
                // 检查这两个点是否相对于计算的中心对称
                let mid_point = (feat1.center + feat2.center) * 0.5;
                if mid_point.distance(center) < self.symmetry_tolerance {
                    symmetric_pairs += 1;
                }
            }
        }
        
        // 如果大部分点都呈现对称性，则认为存在对称关系
        if total_checked > 0 {
            symmetric_pairs as f64 / total_checked as f64 > 0.3  // 30%的点对称即可
        } else {
            false
        }
    }
    
    /// 检查两点是否属于同一集群
    fn is_clustered(&self, pos1: &DVec2, pos2: &DVec2, all_features: &[GeometricFeature]) -> bool {
        let distance = pos1.distance(*pos2);
        
        // 如果距离小于阈值，则直接认为是集群
        if distance < self.proximity_threshold {
            return true;
        }
        
        // 使用密度可达性概念：如果两点可以通过一系列相邻点连接
        self.is_density_reachable(pos1, pos2, all_features)
    }
    
    /// 密度可达性检查
    fn is_density_reachable(&self, start: &DVec2, end: &DVec2, all_features: &[GeometricFeature]) -> bool {
        let mut visited = vec![false; all_features.len()];
        let mut queue = vec![start];
        
        while let Some(current_pos) = queue.pop() {
            // 检查是否到达目标点
            if current_pos.distance(*end) < self.proximity_threshold {
                return true;
            }
            
            // 找到所有相邻的点
            for (i, feat) in all_features.iter().enumerate() {
                if visited[i] {
                    continue;
                }
                
                if current_pos.distance(feat.center) < self.proximity_threshold {
                    visited[i] = true;
                    queue.push(&feat.center);
                }
            }
        }
        
        false
    }
    
    /// 识别几何模式 - 优化版本
    pub fn identify_geometric_patterns(&self, features: &[GeometricFeature]) -> Vec<GeometricPattern> {
        let mut patterns = Vec::new();

        if features.len() < 2 {
            return patterns;
        }

        // 根据特征数量决定是否执行复杂分析
        if features.len() > 100 {
            // 对于大量特征，只执行快速分析
            if let Some(pattern) = self.identify_linear_pattern(features) {
                patterns.push(pattern);
            }
            if let Some(pattern) = self.identify_circular_pattern(features) {
                patterns.push(pattern);
            }
            if let Some(pattern) = self.identify_cluster_pattern(features) {
                patterns.push(pattern);
            }
        } else {
            // 对于较少特征，执行完整分析
            // 识别线性模式
            if let Some(pattern) = self.identify_linear_pattern(features) {
                patterns.push(pattern);
            }

            // 识别环形模式
            if let Some(pattern) = self.identify_circular_pattern(features) {
                patterns.push(pattern);
            }

            // 识别网格模式
            if let Some(pattern) = self.identify_grid_pattern(features) {
                patterns.push(pattern);
            }

            // 识别集群模式
            if let Some(pattern) = self.identify_cluster_pattern(features) {
                patterns.push(pattern);
            }

            // 识别U形模式
            if let Some(pattern) = self.identify_u_shape_pattern(features) {
                patterns.push(pattern);
            }

            // 识别T形模式
            if let Some(pattern) = self.identify_t_shape_pattern(features) {
                patterns.push(pattern);
            }

            // 识别放射状模式
            if let Some(pattern) = self.identify_radial_pattern(features) {
                patterns.push(pattern);
            }
        }

        patterns
    }

    /// 识别U形模式
    fn identify_u_shape_pattern(&self, features: &[GeometricFeature]) -> Option<GeometricPattern> {
        if features.len() < 4 {
            return None;
        }

        // U形模式通常由三个部分组成：两条平行的线和一条连接它们的线
        // 尝试找到这样的结构

        // 计算所有点的中心
        let centroid = features.iter()
            .fold(DVec2::ZERO, |sum, f| sum + f.center) / features.len() as f64;

        // 按照相对于中心的角度对点进行分组
        let mut angle_groups: HashMap<i32, Vec<usize>> = HashMap::new();
        for (i, feature) in features.iter().enumerate() {
            let angle = (feature.center.y - centroid.y).atan2(feature.center.x - centroid.x);
            let angle_deg = (angle.to_degrees() / 45.0).round() as i32; // 每45度一组
            angle_groups.entry(angle_deg).or_insert_with(Vec::new).push(i);
        }

        // 检查是否形成了U形结构
        let significant_groups: Vec<_> = angle_groups.iter()
            .filter(|(_, indices)| indices.len() >= 2)
            .collect();

        // 如果有3-4个主要方向的点群，可能是U形
        if significant_groups.len() >= 3 && significant_groups.len() <= 4 {
            // 计算U形的规整度
            let regularity = self.calculate_u_shape_regularity(features, &significant_groups);

            if regularity > 0.6 { // 如果规整度超过阈值
                Some(GeometricPattern::UShape {
                    center: centroid,
                    regularity,
                    features_indices: (0..features.len()).collect(),
                })
            } else {
                None
            }
        } else {
            None
        }
    }

    /// 计算U形规整度
    fn calculate_u_shape_regularity(&self, _features: &[GeometricFeature], groups: &[(&i32, &Vec<usize>)]) -> f64 {
        // 简化的U形规整度计算
        // 检查各组之间的角度分布是否符合U形特征
        let mut total_regularity = 0.0;
        let mut count = 0;

        for i in 0..groups.len() {
            for j in (i + 1)..groups.len() {
                let angle_diff = (groups[i].0 - groups[j].0).abs();
                // 在U形中，某些角度应该接近180度（相对）
                if angle_diff == 2 || angle_diff == 4 { // 90度或180度差值
                    total_regularity += 1.0;
                }
                count += 1;
            }
        }

        if count > 0 {
            total_regularity / count as f64
        } else {
            0.0
        }
    }

    /// 识别T形模式
    fn identify_t_shape_pattern(&self, features: &[GeometricFeature]) -> Option<GeometricPattern> {
        if features.len() < 3 {
            return None;
        }

        // T形模式通常有一条主线和一条垂直交叉线
        // 尝试找到这样的结构

        // 使用主成分分析找到主要方向
        let directions = self.find_principal_directions(features);

        if directions.len() >= 2 {
            // 检查两个方向是否近似垂直
            let dot_product = directions[0].dot(directions[1]).abs();
            if dot_product < 0.3 { // 角度大于约72度
                // 检查是否有一个方向上的点明显多于另一个方向
                let mut primary_counts = vec![0; features.len()];
                let mut secondary_counts = vec![0; features.len()];

                for (i, feature) in features.iter().enumerate() {
                    let proj_primary = feature.center.dot(directions[0]);
                    let proj_secondary = feature.center.dot(directions[1]);

                    // 统计在各个投影值附近的点数
                    for (j, other_feature) in features.iter().enumerate() {
                        if i == j { continue; }

                        let other_proj_primary = other_feature.center.dot(directions[0]);
                        let other_proj_secondary = other_feature.center.dot(directions[1]);

                        if (proj_primary - other_proj_primary).abs() < self.alignment_tolerance {
                            primary_counts[i] += 1;
                        }
                        if (proj_secondary - other_proj_secondary).abs() < self.alignment_tolerance {
                            secondary_counts[i] += 1;
                        }
                    }
                }

                // 检查是否形成了T形结构（一个方向上有很多点，另一个方向上有中等数量的点）
                let max_primary = *primary_counts.iter().max().unwrap_or(&0);
                let max_secondary = *secondary_counts.iter().max().unwrap_or(&0);

                if max_primary >= 3 && max_secondary >= 2 && max_primary > max_secondary {
                    Some(GeometricPattern::TShape {
                        stem_direction: directions[0],
                        cross_direction: directions[1],
                        regularity: self.t_shape_regularity(features, &directions[0], &directions[1]),
                        features_indices: (0..features.len()).collect(),
                    })
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        }
    }

    /// 计算T形规整度
    fn t_shape_regularity(&self, features: &[GeometricFeature], stem_dir: &DVec2, cross_dir: &DVec2) -> f64 {
        // 计算T形的规整度
        let mut stem_alignment = 0.0;
        let mut cross_alignment = 0.0;

        for feature in features {
            // 检查点在茎方向上的对齐程度
            let mut min_dist_to_stem = f64::INFINITY;
            let mut min_dist_to_cross = f64::INFINITY;

            // 简化的对齐度计算
            for other_feature in features {
                if other_feature.center == feature.center { continue; }

                // 计算到茎线的距离
                let to_other = other_feature.center - feature.center;
                let projection_on_stem = to_other.dot(*stem_dir);
                let projected_point = feature.center + *stem_dir * projection_on_stem;
                let dist_to_stem = other_feature.center.distance(projected_point);

                if dist_to_stem < min_dist_to_stem {
                    min_dist_to_stem = dist_to_stem;
                }

                // 计算到横线的距离
                let projection_on_cross = to_other.dot(*cross_dir);
                let projected_point_cross = feature.center + *cross_dir * projection_on_cross;
                let dist_to_cross = other_feature.center.distance(projected_point_cross);

                if dist_to_cross < min_dist_to_cross {
                    min_dist_to_cross = dist_to_cross;
                }
            }

            if min_dist_to_stem < self.alignment_tolerance {
                stem_alignment += 1.0;
            }
            if min_dist_to_cross < self.alignment_tolerance {
                cross_alignment += 1.0;
            }
        }

        let total_points = features.len() as f64;
        if total_points > 0.0 {
            (stem_alignment + cross_alignment) / (2.0 * total_points)
        } else {
            0.0
        }
    }

    /// 识别放射状模式
    fn identify_radial_pattern(&self, features: &[GeometricFeature]) -> Option<GeometricPattern> {
        if features.len() < 3 {
            return None;
        }

        // 计算所有点的中心
        let centroid = features.iter()
            .fold(DVec2::ZERO, |sum, f| sum + f.center) / features.len() as f64;

        // 计算每个点相对于中心的角度
        let mut angles: Vec<f64> = features.iter()
            .map(|f| (f.center.y - centroid.y).atan2(f.center.x - centroid.x))
            .collect();

        // 检查角度分布是否均匀（放射状模式的特点）
        angles.sort_by(|a, b| a.partial_cmp(b).unwrap());

        // 计算角度间隔
        let mut intervals = Vec::new();
        for i in 0..angles.len() {
            let next_i = (i + 1) % angles.len();
            let interval = if next_i == 0 {
                // 处理跨越-π到π的情况
                (angles[0] + 2.0 * std::f64::consts::PI) - angles[i]
            } else {
                angles[next_i] - angles[i]
            };
            intervals.push(interval);
        }

        // 计算角度间隔的均匀性
        let mean_interval = 2.0 * std::f64::consts::PI / features.len() as f64;
        let variance: f64 = intervals.iter()
            .map(|interval| (interval - mean_interval).powi(2))
            .sum::<f64>() / intervals.len() as f64;
        let std_dev = variance.sqrt();

        // 如果角度分布相对均匀，且距离中心的距离也相对一致，则认为是放射状
        let distances: Vec<f64> = features.iter()
            .map(|f| f.center.distance(centroid))
            .collect();

        let dist_mean = distances.iter().sum::<f64>() / distances.len() as f64;
        let dist_variance: f64 = distances.iter()
            .map(|d| (d - dist_mean).powi(2))
            .sum::<f64>() / distances.len() as f64;
        let dist_std_dev = dist_variance.sqrt();

        // 综合角度均匀性和距离一致性
        let angular_uniformity = 1.0 - (std_dev / mean_interval).min(1.0);
        let radial_consistency = 1.0 - (dist_std_dev / dist_mean).min(1.0);

        let overall_regularity = (angular_uniformity + radial_consistency) / 2.0;

        if overall_regularity > 0.6 && dist_mean > self.proximity_threshold * 0.5 {
            Some(GeometricPattern::Radial {
                center: centroid,
                regularity: overall_regularity,
                features_indices: (0..features.len()).collect(),
            })
        } else {
            None
        }
    }
    
    /// 识别线性模式
    fn identify_linear_pattern(&self, features: &[GeometricFeature]) -> Option<GeometricPattern> {
        if features.len() < 3 {
            return None;
        }
        
        // 尝试找到最佳拟合直线
        let n = features.len();
        let centroid = features.iter()
            .fold(DVec2::ZERO, |sum, f| sum + f.center) / n as f64;
        
        // 计算协方差矩阵以找到主轴
        let mut cov_xx = 0.0;
        let mut cov_xy = 0.0;
        let mut cov_yy = 0.0;
        
        for feature in features {
            let dx = feature.center.x - centroid.x;
            let dy = feature.center.y - centroid.y;
            cov_xx += dx * dx;
            cov_xy += dx * dy;
            cov_yy += dy * dy;
        }
        
        // 简化的主成分分析
        // 计算特征值和特征向量
        let trace = cov_xx + cov_yy;
        let det = cov_xx * cov_yy - cov_xy * cov_xy;
        let eigen_diff = (trace * trace - 4.0 * det).sqrt();
        
        let lambda1 = (trace + eigen_diff) / 2.0;
        let lambda2 = (trace - eigen_diff) / 2.0;
        
        // 主轴方向（对应最大特征值的特征向量）
        let axis_direction = if (cov_xx - lambda2).abs() > 1e-6 {
            DVec2::new(-cov_xy, cov_xx - lambda2).normalize()
        } else {
            DVec2::new(lambda2 - cov_yy, -cov_xy).normalize()
        };
        
        // 计算点到拟合直线的平均距离
        let avg_distance_to_line = features.iter()
            .map(|f| {
                let point_vec = f.center - centroid;
                let projection_length = point_vec.dot(axis_direction);
                let projected_point = centroid + axis_direction * projection_length;
                f.center.distance(projected_point)
            })
            .sum::<f64>() / n as f64;
        
        // 如果平均距离小于阈值，认为是线性模式
        if avg_distance_to_line < self.alignment_tolerance {
            Some(GeometricPattern::Linear {
                direction: axis_direction,
                centroid,
                spread: (lambda1 / (lambda1 + lambda2 + 1e-6)).sqrt(),
                features_indices: (0..n).collect(),
            })
        } else {
            None
        }
    }
    
    /// 识别环形模式
    fn identify_circular_pattern(&self, features: &[GeometricFeature]) -> Option<GeometricPattern> {
        if features.len() < 3 {
            return None;
        }
        
        // 计算所有点的质心作为潜在圆心
        let centroid = features.iter()
            .fold(DVec2::ZERO, |sum, f| sum + f.center) / features.len() as f64;
        
        // 计算到质心的平均距离（作为半径）
        let avg_radius = features.iter()
            .map(|f| f.center.distance(centroid))
            .sum::<f64>() / features.len() as f64;
        
        // 计算距离的标准差
        let radius_variance = features.iter()
            .map(|f| {
                let dist = f.center.distance(centroid);
                (dist - avg_radius).powi(2)
            })
            .sum::<f64>() / features.len() as f64;
        
        let radius_std_dev = radius_variance.sqrt();
        
        // 如果半径的标准差相对于平均半径较小，认为是环形模式
        if avg_radius > 1e-6 && radius_std_dev / avg_radius < 0.3 {
            Some(GeometricPattern::Circular {
                center: centroid,
                radius: avg_radius,
                regularity: 1.0 - (radius_std_dev / avg_radius).min(1.0),
                features_indices: (0..features.len()).collect(),
            })
        } else {
            None
        }
    }
    
    /// 识别网格模式
    fn identify_grid_pattern(&self, features: &[GeometricFeature]) -> Option<GeometricPattern> {
        if features.len() < 4 {
            return None;
        }
        
        // 尝试找到两组正交的方向
        // 使用聚类方法找到主要方向
        let directions = self.find_principal_directions(features);
        
        if directions.len() >= 2 {
            // 检查两个方向是否近似正交
            let dot_product = directions[0].dot(directions[1]).abs();
            if dot_product < 0.2 { // 角度大于约78度（接近90度）
                // 检查是否形成规则网格
                if self.is_regular_grid(features, &directions[0], &directions[1]) {
                    Some(GeometricPattern::Grid {
                        primary_direction: directions[0],
                        secondary_direction: directions[1],
                        regularity: self.grid_regularity(features, &directions[0], &directions[1]),
                        features_indices: (0..features.len()).collect(),
                    })
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        }
    }
    
    /// 找到主要方向
    fn find_principal_directions(&self, features: &[GeometricFeature]) -> Vec<DVec2> {
        let n = features.len();
        if n < 2 {
            return vec![];
        }
        
        let centroid = features.iter()
            .fold(DVec2::ZERO, |sum, f| sum + f.center) / n as f64;
        
        // 计算协方差矩阵
        let mut cov_xx = 0.0;
        let mut cov_xy = 0.0;
        let mut cov_yy = 0.0;
        
        for feature in features {
            let dx = feature.center.x - centroid.x;
            let dy = feature.center.y - centroid.y;
            cov_xx += dx * dx;
            cov_xy += dx * dy;
            cov_yy += dy * dy;
        }
        
        // 计算特征值和特征向量
        let trace = cov_xx + cov_yy;
        let det = cov_xx * cov_yy - cov_xy * cov_xy;
        let eigen_diff = (trace * trace - 4.0 * det).sqrt();
        
        let lambda1 = (trace + eigen_diff) / 2.0;
        let lambda2 = (trace - eigen_diff) / 2.0;
        
        // 两个主轴方向
        let axis1 = if (cov_xx - lambda2).abs() > 1e-6 {
            DVec2::new(-cov_xy, cov_xx - lambda2).normalize()
        } else {
            DVec2::new(lambda2 - cov_yy, -cov_xy).normalize()
        };
        
        let axis2 = if (cov_xx - lambda1).abs() > 1e-6 {
            DVec2::new(-cov_xy, cov_xx - lambda1).normalize()
        } else {
            DVec2::new(lambda1 - cov_yy, -cov_xy).normalize()
        };
        
        // 返回按特征值大小排序的方向（最大的特征值对应最主要的方差方向）
        if lambda1 >= lambda2 {
            vec![axis1, axis2]
        } else {
            vec![axis2, axis1]
        }
    }
    
    /// 检查是否为规则网格
    fn is_regular_grid(&self, features: &[GeometricFeature], dir1: &DVec2, dir2: &DVec2) -> bool {
        // 投影所有点到两个方向上
        let mut projections1: Vec<f64> = features.iter()
            .map(|f| f.center.dot(*dir1))
            .collect();
        
        let mut projections2: Vec<f64> = features.iter()
            .map(|f| f.center.dot(*dir2))
            .collect();
        
        projections1.sort_by(|a, b| a.partial_cmp(b).unwrap());
        projections2.sort_by(|a, b| a.partial_cmp(b).unwrap());
        
        // 检查投影值是否呈现规律间隔
        let intervals1: Vec<f64> = projections1.windows(2).map(|w| w[1] - w[0]).collect();
        let intervals2: Vec<f64> = projections2.windows(2).map(|w| w[1] - w[0]).collect();
        
        // 检查间隔的规律性
        self.has_regular_intervals(&intervals1) || self.has_regular_intervals(&intervals2)
    }
    
    /// 检查间隔是否规律
    fn has_regular_intervals(&self, intervals: &[f64]) -> bool {
        if intervals.len() < 2 {
            return false;
        }
        
        let mean_interval: f64 = intervals.iter().sum::<f64>() / intervals.len() as f64;
        if mean_interval < 1e-6 {
            return false;
        }
        
        let variance: f64 = intervals.iter()
            .map(|interval| (interval - mean_interval).powi(2))
            .sum::<f64>() / intervals.len() as f64;
        let std_dev = variance.sqrt();
        
        // 如果标准差相对于平均值较小，则认为间隔是规律的
        std_dev / mean_interval < 0.3
    }
    
    /// 计算网格规整度
    fn grid_regularity(&self, features: &[GeometricFeature], dir1: &DVec2, dir2: &DVec2) -> f64 {
        // 计算投影值的规律性
        let mut projections1: Vec<f64> = features.iter()
            .map(|f| f.center.dot(*dir1))
            .collect();
        
        let mut projections2: Vec<f64> = features.iter()
            .map(|f| f.center.dot(*dir2))
            .collect();
        
        projections1.sort_by(|a, b| a.partial_cmp(b).unwrap());
        projections2.sort_by(|a, b| a.partial_cmp(b).unwrap());
        
        let intervals1: Vec<f64> = projections1.windows(2).map(|w| w[1] - w[0]).collect();
        let intervals2: Vec<f64> = projections2.windows(2).map(|w| w[1] - w[0]).collect();
        
        let reg1 = self.interval_regularity(&intervals1);
        let reg2 = self.interval_regularity(&intervals2);
        
        (reg1 + reg2) / 2.0
    }
    
    /// 计算间隔规整度
    fn interval_regularity(&self, intervals: &[f64]) -> f64 {
        if intervals.len() < 2 {
            return 0.0;
        }
        
        let mean_interval: f64 = intervals.iter().sum::<f64>() / intervals.len() as f64;
        if mean_interval < 1e-6 {
            return 0.0;
        }
        
        let variance: f64 = intervals.iter()
            .map(|interval| (interval - mean_interval).powi(2))
            .sum::<f64>() / intervals.len() as f64;
        let std_dev = variance.sqrt();
        
        // 规整度 = 1 - (标准差/平均值)，限制在[0,1]范围内
        (1.0 - (std_dev / mean_interval)).max(0.0)
    }
    
    /// 识别集群模式 - 优化版本
    fn identify_cluster_pattern(&self, features: &[GeometricFeature]) -> Option<GeometricPattern> {
        if features.len() < 3 {
            return None;
        }

        // 使用更高效的密度聚类方法
        let n = features.len();
        let mut clusters = Vec::new();
        let mut assigned = vec![false; n];

        for i in 0..n {
            if assigned[i] {
                continue;
            }

            let mut cluster = vec![i];
            assigned[i] = true;

            // 使用队列进行广度优先搜索
            let mut queue = std::collections::VecDeque::new();
            queue.push_back(i);

            while let Some(current_idx) = queue.pop_front() {
                let current_pos = features[current_idx].center;

                // 优化：只检查未分配的点
                for j in 0..n {
                    if assigned[j] || j == current_idx {
                        continue;
                    }

                    if current_pos.distance(features[j].center) < self.proximity_threshold {
                        cluster.push(j);
                        assigned[j] = true;
                        queue.push_back(j);
                    }
                }
            }

            // 只有当集群足够大时才记录
            if cluster.len() >= 3 {
                clusters.push(cluster);
            }
        }

        if !clusters.is_empty() {
            // 返回最大的集群
            if let Some(largest_cluster) = clusters.iter().max_by_key(|c| c.len()) {
                let cluster_features: Vec<&GeometricFeature> = largest_cluster.iter()
                    .map(|&idx| &features[idx])
                    .collect();

                let centroid = cluster_features.iter()
                    .fold(DVec2::ZERO, |sum, f| sum + f.center) / cluster_features.len() as f64;

                Some(GeometricPattern::Cluster {
                    centroid,
                    size: largest_cluster.len(),
                    density: self.calculate_cluster_density(&cluster_features),
                    features_indices: largest_cluster.clone(),
                })
            } else {
                None
            }
        } else {
            None
        }
    }
    
    /// 计算集群密度
    fn calculate_cluster_density(&self, features: &[&GeometricFeature]) -> f64 {
        if features.len() < 2 {
            return 0.0;
        }
        
        let n = features.len();
        let mut total_inverse_distance = 0.0;
        
        for i in 0..n {
            for j in (i + 1)..n {
                let distance = features[i].center.distance(features[j].center);
                if distance > 0.0 {
                    total_inverse_distance += 1.0 / distance;
                }
            }
        }
        
        // 归一化密度值
        let pair_count = n * (n - 1) / 2;
        if pair_count > 0 {
            total_inverse_distance / pair_count as f64
        } else {
            0.0
        }
    }
}

#[derive(Debug, Clone)]
pub enum GeometricPattern {
    Linear {
        direction: DVec2,
        centroid: DVec2,
        spread: f64,  // 线性分布的离散程度
        features_indices: Vec<usize>,
    },
    Circular {
        center: DVec2,
        radius: f64,
        regularity: f64,  // 圆形分布的规整度
        features_indices: Vec<usize>,
    },
    Grid {
        primary_direction: DVec2,
        secondary_direction: DVec2,
        regularity: f64,  // 网格分布的规整度
        features_indices: Vec<usize>,
    },
    Cluster {
        centroid: DVec2,
        size: usize,
        density: f64,  // 集群密度
        features_indices: Vec<usize>,
    },
    UShape {
        center: DVec2,
        regularity: f64,  // U形分布的规整度
        features_indices: Vec<usize>,
    },
    TShape {
        stem_direction: DVec2,
        cross_direction: DVec2,
        regularity: f64,  // T形分布的规整度
        features_indices: Vec<usize>,
    },
    Radial {
        center: DVec2,
        regularity: f64,  // 放射状分布的规整度
        features_indices: Vec<usize>,
    },
}