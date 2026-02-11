//! 座位关联性分析模块
//! 
//! 提供座位之间关联性分析功能，包括：
//! - 座位邻近关系分析
//! - 座位功能关联度计算
//! - 座位网络图构建
//! - 关联性可视化

use glam::DVec2;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
pub struct SeatRelationship {
    pub from_seat_id: String,
    pub to_seat_id: String,
    pub distance: f64,
    pub angle: f64,  // 相对于参考方向的角度（弧度）
    pub relationship_type: RelationshipType,
    pub strength: f64,  // 关联强度 (0.0-1.0)
    pub direction_vector: DVec2,
}

#[derive(Debug, Clone)]
pub enum RelationshipType {
    Adjacent,      // 相邻
    Facing,        // 面对面
    BackToBack,    // 背靠背
    SideBySide,    // 并排
    SharedTable,   // 共享桌子
    PathConnected, // 路径连接
    Functional,    // 功能关联
}

#[derive(Debug, Clone)]
pub struct SeatAssociationNetwork {
    pub relationships: Vec<SeatRelationship>,
    pub association_matrix: Vec<Vec<f64>>,  // 关联性矩阵
    pub centrality_scores: HashMap<String, f64>,  // 中心性得分
    pub clusters: Vec<Vec<String>>,  // 座位集群
}

pub struct SeatAssociator {
    pub proximity_threshold: f64,      // 邻近距离阈值
    pub facing_angle_threshold: f64,   // 面对面角度阈值（弧度）
    pub back_to_back_threshold: f64,   // 背靠背角度阈值（弧度）
    pub functional_radius: f64,        // 功能关联半径
    pub path_connection_distance: f64, // 路径连接距离
}

impl Default for SeatAssociator {
    fn default() -> Self {
        Self {
            proximity_threshold: 1.5,           // 1.5米内为邻近
            facing_angle_threshold: 0.3,        // 0.3弧度（约17度）内为面对面
            back_to_back_threshold: 0.2,        // 0.2弧度（约11度）内为背靠背
            functional_radius: 3.0,             // 3.0米内可能存在功能关联
            path_connection_distance: 2.0,      // 2.0米内可能存在路径连接
        }
    }
}

impl SeatAssociator {
    pub fn new() -> Self {
        Self::default()
    }

    /// 分析座位关联性
    pub fn analyze_associations(
        &self,
        seats: &[(String, DVec2, f64, DVec2)]  // (id, position, radius, direction)
    ) -> SeatAssociationNetwork {
        let n = seats.len();
        let mut relationships = Vec::new();
        let mut association_matrix = vec![vec![0.0; n]; n];
        let mut centrality_scores = HashMap::new();

        // 计算所有座位之间的关系
        for i in 0..n {
            for j in 0..n {
                if i == j {
                    continue;
                }

                let (id_i, pos_i, _, dir_i) = &seats[i];
                let (id_j, pos_j, _, dir_j) = &seats[j];

                let distance = pos_i.distance(*pos_j);
                let direction_vector = (*pos_j - *pos_i).normalize();
                let angle = direction_vector.y.atan2(direction_vector.x);

                // 计算关联类型和强度
                let (relationship_type, strength) = self.compute_relationship(
                    pos_i, pos_j, dir_i, dir_j, distance
                );

                if strength > 0.0 {
                    let relationship = SeatRelationship {
                        from_seat_id: id_i.clone(),
                        to_seat_id: id_j.clone(),
                        distance,
                        angle,
                        relationship_type,
                        strength,
                        direction_vector,
                    };

                    relationships.push(relationship);
                    association_matrix[i][j] = strength;
                }
            }
        }

        // 计算中心性得分
        for i in 0..n {
            let total_strength: f64 = association_matrix[i].iter().sum();
            centrality_scores.insert(seats[i].0.clone(), total_strength);
        }

        // 发现集群
        let clusters = self.find_clusters(&relationships, &seats);

        SeatAssociationNetwork {
            relationships,
            association_matrix,
            centrality_scores,
            clusters,
        }
    }

    /// 计算两个座位之间的关联类型和强度
    fn compute_relationship(
        &self,
        pos1: &DVec2,
        pos2: &DVec2,
        dir1: &DVec2,
        dir2: &DVec2,
        distance: f64
    ) -> (RelationshipType, f64) {
        let direction_to_other = (*pos2 - *pos1).normalize();
        let angle_diff_1 = (dir1.angle_between(direction_to_other)).abs();
        let angle_diff_2 = (dir2.angle_between(-direction_to_other)).abs();

        // 检查是否邻近
        if distance <= self.proximity_threshold {
            // 检查是否面对面
            if angle_diff_1 <= self.facing_angle_threshold && angle_diff_2 <= self.facing_angle_threshold {
                let strength = 1.0 - (distance / self.proximity_threshold);
                return (RelationshipType::Facing, strength.max(0.3));
            }

            // 检查是否背靠背
            let back_angle_1 = (dir1.angle_between(-direction_to_other)).abs();
            let back_angle_2 = (dir2.angle_between(direction_to_other)).abs();
            if back_angle_1 <= self.back_to_back_threshold && back_angle_2 <= self.back_to_back_threshold {
                let strength = 1.0 - (distance / self.proximity_threshold);
                return (RelationshipType::BackToBack, strength.max(0.3));
            }

            // 检查是否并排
            let side_angle = (dir1.angle_between(DVec2::new(-direction_to_other.y, direction_to_other.x))).abs();
            if side_angle <= 0.5 { // 约30度内为并排
                let strength = 0.7 * (1.0 - (distance / self.proximity_threshold));
                return (RelationshipType::SideBySide, strength.max(0.2));
            }

            // 默认为相邻
            let strength = 0.5 * (1.0 - (distance / self.proximity_threshold));
            return (RelationshipType::Adjacent, strength.max(0.1));
        }

        // 检查功能关联（距离较远但仍有关联）
        if distance <= self.functional_radius {
            let strength = 0.3 * (1.0 - (distance / self.functional_radius));
            return (RelationshipType::Functional, strength.max(0.1));
        }

        // 检查路径连接
        if distance <= self.path_connection_distance {
            let strength = 0.4 * (1.0 - (distance / self.path_connection_distance));
            return (RelationshipType::PathConnected, strength.max(0.1));
        }

        // 无显著关联
        (RelationshipType::Adjacent, 0.0) // 默认返回，但实际上强度为0
    }

    /// 发现座位集群
    fn find_clusters(
        &self,
        relationships: &[SeatRelationship],
        seats: &[(String, DVec2, f64, DVec2)]
    ) -> Vec<Vec<String>> {
        let mut clusters = Vec::new();
        let mut assigned = HashSet::new();

        // 使用连通分量算法发现集群
        for seat_tuple in seats {
            let seat_id = &seat_tuple.0;
            if assigned.contains(seat_id) {
                continue;
            }

            let mut current_cluster = vec![seat_id.clone()];
            assigned.insert(seat_id.clone());

            // 找到所有与当前座位直接或间接关联的座位
            let mut queue = vec![seat_id.clone()];
            while let Some(current_id) = queue.pop() {
                // 查找与当前座位有关联的所有座位
                for rel in relationships {
                    if rel.from_seat_id == current_id && rel.strength > 0.3 {
                        let target_id = &rel.to_seat_id;
                        if !assigned.contains(target_id) {
                            assigned.insert(target_id.clone());
                            current_cluster.push(target_id.clone());
                            queue.push(target_id.clone());
                        }
                    }
                }
            }

            if current_cluster.len() > 1 {
                clusters.push(current_cluster);
            }
        }

        clusters
    }

    /// 计算座位网络的关键指标
    pub fn compute_network_metrics(&self, network: &SeatAssociationNetwork) -> NetworkMetrics {
        let total_relationships = network.relationships.len();
        let total_seats = network.centrality_scores.len();
        
        let avg_strength: f64 = if total_relationships > 0 {
            network.relationships.iter().map(|r| r.strength).sum::<f64>() / total_relationships as f64
        } else {
            0.0
        };

        let mut strength_distribution = [0; 5]; // 5个区间: [0-0.2), [0.2-0.4), ..., [0.8-1.0]
        for rel in &network.relationships {
            let idx = (rel.strength * 5.0).min(4.0) as usize;
            strength_distribution[idx] += 1;
        }

        let avg_centrality: f64 = if total_seats > 0 {
            network.centrality_scores.values().sum::<f64>() / total_seats as f64
        } else {
            0.0
        };

        NetworkMetrics {
            total_relationships,
            total_seats,
            avg_strength,
            strength_distribution,
            avg_centrality,
            cluster_count: network.clusters.len(),
            largest_cluster_size: network.clusters.iter().map(Vec::len).max().unwrap_or(0),
        }
    }
}

#[derive(Debug)]
pub struct NetworkMetrics {
    pub total_relationships: usize,
    pub total_seats: usize,
    pub avg_strength: f64,
    pub strength_distribution: [usize; 5],  // 按强度区间分布
    pub avg_centrality: f64,
    pub cluster_count: usize,
    pub largest_cluster_size: usize,
}

impl SeatAssociationNetwork {
    /// 获取指定座位的关联座位
    pub fn get_related_seats(&self, seat_id: &str) -> Vec<(&SeatRelationship, f64)> {
        let mut related = Vec::new();
        
        for relationship in &self.relationships {
            if relationship.from_seat_id == seat_id {
                related.push((relationship, relationship.strength));
            }
        }
        
        // 按关联强度降序排列
        related.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        
        related
    }

    /// 获取网络密度
    pub fn density(&self) -> f64 {
        let n = self.centrality_scores.len();
        if n <= 1 {
            return 0.0;
        }
        
        let possible_connections = n * (n - 1); // 有向图
        if possible_connections == 0 {
            return 0.0;
        }
        
        let actual_connections = self.relationships.len();
        actual_connections as f64 / possible_connections as f64
    }

    /// 查找最中心的座位
    pub fn most_central_seats(&self, count: usize) -> Vec<(String, f64)> {
        let mut centrality_list: Vec<(String, f64)> = self.centrality_scores
            .iter()
            .map(|(id, score)| (id.clone(), *score))
            .collect();
        
        centrality_list.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        
        centrality_list.truncate(count);
        centrality_list
    }
}