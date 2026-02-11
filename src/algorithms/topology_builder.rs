//! 拓扑构建模块
//! 
//! 实现节点-边图数据结构，半边结构用于面枚举

use glam::DVec2;
use std::collections::{HashMap, HashSet};

/// 拓扑图结构
pub struct TopologyGraph {
    /// 节点集合
    nodes: HashMap<NodeId, Node>,
    /// 边集合
    edges: HashMap<EdgeId, Edge>,
    /// 面集合
    faces: HashMap<FaceId, Face>,
    /// 节点索引（用于快速查找接近的节点）
    node_index: HashMap<(i32, i32), Vec<NodeId>>,
}

/// 节点ID
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(pub usize);

impl NodeId {
    pub fn new(id: usize) -> Self {
        NodeId(id)
    }
}

/// 边ID
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EdgeId(pub usize);

/// 面ID
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FaceId(pub usize);

/// 节点结构
#[derive(Debug, Clone)]
pub struct Node {
    /// 节点位置
    pub position: DVec2,
    /// 连接到此节点的边
    pub connected_edges: Vec<EdgeId>,
    /// 节点类型（例如：交叉点、端点等）
    pub node_type: NodeType,
}

/// 节点类型
#[derive(Debug, Clone, PartialEq)]
pub enum NodeType {
    /// 端点（只有1条边连接）
    Endpoint,
    /// 连接点（2条边连接）
    Junction,
    /// 交叉点（3条或更多边连接）
    Intersection,
}

/// 边结构
#[derive(Debug, Clone)]
pub struct Edge {
    /// 起始节点ID
    pub start_node: NodeId,
    /// 结束节点ID
    pub end_node: NodeId,
    /// 边所属的图层
    pub layer: String,
    /// 边的几何类型
    pub geometry_type: GeometryType,
    /// 是否为闭合边（如圆或闭合多段线）
    pub is_closed: bool,
}

impl Edge {
    /// 计算边的长度
    pub fn length(&self, nodes: &HashMap<NodeId, Node>) -> f64 {
        if let (Some(start_node), Some(end_node)) = (nodes.get(&self.start_node), nodes.get(&self.end_node)) {
            (start_node.position - end_node.position).length()
        } else {
            0.0
        }
    }
}

/// 几何类型
#[derive(Debug, Clone, PartialEq)]
pub enum GeometryType {
    /// 直线
    Line,
    /// 圆弧
    Arc,
    /// 圆
    Circle,
    /// 多段线
    Polyline,
}

/// 面结构
#[derive(Debug, Clone)]
pub struct Face {
    /// 构成面的边的有序列表
    pub boundary_edges: Vec<EdgeId>,
    /// 面的面积
    pub area: f64,
    /// 面的类型（外部边界、内部洞等）
    pub face_type: FaceType,
}

/// 面类型
#[derive(Debug, Clone, PartialEq)]
pub enum FaceType {
    /// 外部边界（最大面积的面）
    OuterBoundary,
    /// 内部洞
    Hole,
    /// 普通房间或区域
    Room,
}

impl TopologyGraph {
    /// 创建新的拓扑图
    pub fn new() -> Self {
        Self {
            nodes: HashMap::new(),
            edges: HashMap::new(),
            faces: HashMap::new(),
            node_index: HashMap::new(),
        }
    }

    /// 添加节点
    pub fn add_node(&mut self, position: DVec2, _layer: String) -> NodeId {
        let node_id = NodeId(self.nodes.len());
        
        // 检查是否已有接近的节点
        let grid_pos = self.grid_position(position);
        if let Some(existing_nodes) = self.node_index.get(&grid_pos) {
            for &existing_node_id in existing_nodes {
                if let Some(existing_node) = self.nodes.get(&existing_node_id) {
                    if (existing_node.position - position).length() < 1.0 { // 1mm容差
                        return existing_node_id; // 返回已存在的节点ID
                    }
                }
            }
        }

        let node = Node {
            position,
            connected_edges: Vec::new(),
            node_type: NodeType::Endpoint, // 初始设为端点，后续会更新
        };

        self.nodes.insert(node_id, node);
        
        // 更新节点索引
        self.node_index
            .entry(grid_pos)
            .or_default()
            .push(node_id);

        node_id
    }

    /// 添加边
    pub fn add_edge(&mut self, start_pos: DVec2, end_pos: DVec2, layer: String) -> EdgeId {
        let start_node_id = self.add_node(start_pos, layer.clone());
        let end_node_id = self.add_node(end_pos, layer.clone());

        let edge_id = EdgeId(self.edges.len());
        let edge = Edge {
            start_node: start_node_id,
            end_node: end_node_id,
            layer,
            geometry_type: GeometryType::Line,
            is_closed: false,
        };

        self.edges.insert(edge_id, edge);

        // 更新节点的连接边列表
        if let Some(start_node) = self.nodes.get_mut(&start_node_id) {
            if !start_node.connected_edges.contains(&edge_id) {
                start_node.connected_edges.push(edge_id);
            }
        }

        if let Some(end_node) = self.nodes.get_mut(&end_node_id) {
            if !end_node.connected_edges.contains(&edge_id) {
                end_node.connected_edges.push(edge_id);
            }
        }

        // 更新节点类型
        self.update_node_types();

        edge_id
    }

    /// 添加多段线
    pub fn add_polyline(&mut self, points: &[DVec2], layer: String, closed: bool) -> Vec<EdgeId> {
        let mut edge_ids = Vec::new();

        if points.len() < 2 {
            return edge_ids;
        }

        for i in 0..points.len() - 1 {
            let start_pos = points[i];
            let end_pos = points[i + 1];
            let edge_id = self.add_edge(start_pos, end_pos, layer.clone());
            edge_ids.push(edge_id);
        }

        // 如果是闭合多段线，连接首尾
        if closed && points.len() >= 3 {
            let start_pos = *points.last().unwrap();
            let end_pos = points[0];
            let edge_id = self.add_edge(start_pos, end_pos, layer.clone());
            edge_ids.push(edge_id);
        }

        edge_ids
    }

    /// 更新节点类型
    fn update_node_types(&mut self) {
        for node in self.nodes.values_mut() {
            let degree = node.connected_edges.len();
            node.node_type = match degree {
                0 => NodeType::Endpoint, // 孤立点
                1 => NodeType::Endpoint,
                2 => NodeType::Junction,
                _ => NodeType::Intersection,
            };
        }
    }

    /// 计算网格位置（用于空间索引）
    fn grid_position(&self, pos: DVec2) -> (i32, i32) {
        const GRID_SIZE: f64 = 10.0; // 10mm网格大小
        ((pos.x / GRID_SIZE) as i32, (pos.y / GRID_SIZE) as i32)
    }

    /// 查找闭合环（改进版本）
    pub fn find_closed_loops(&self) -> Vec<Vec<EdgeId>> {
        let mut loops = Vec::new();
        let mut visited_edges = HashSet::new();

        for &edge_id in self.edges.keys() {
            if visited_edges.contains(&edge_id) {
                continue;
            }

            if let Some(loop_edges) = self.find_loop_from_edge(edge_id, &visited_edges) {
                loops.push(loop_edges.clone());
                for &loop_edge_id in &loop_edges {
                    visited_edges.insert(loop_edge_id);
                }
            }
        }

        loops
    }

    /// 从给定边开始查找环（改进版）
    fn find_loop_from_edge(&self, start_edge_id: EdgeId, visited_edges: &HashSet<EdgeId>) -> Option<Vec<EdgeId>> {
        if visited_edges.contains(&start_edge_id) {
            return None;
        }

        let start_edge = self.edges.get(&start_edge_id)?;
        let start_node = start_edge.start_node;
        let mut path = vec![start_edge_id];
        let current_node_id = start_edge.end_node;

        // 使用改进的深度优先搜索寻找环
        let result = self.dfs_find_cycle_improved(start_node, current_node_id, &mut path, visited_edges);

        result
    }

    /// 改进的深度优先搜索寻找环
    fn dfs_find_cycle_improved(&self, start_node: NodeId, current_node: NodeId, path: &mut Vec<EdgeId>, visited_edges: &HashSet<EdgeId>) -> Option<Vec<EdgeId>> {
        if path.len() > self.edges.len() {
            // 防止无限循环
            return None;
        }

        // 获取当前节点的所有未访问邻接边
        if let Some(current_node_obj) = self.nodes.get(&current_node) {
            for &edge_id in &current_node_obj.connected_edges {
                if visited_edges.contains(&edge_id) || path.contains(&edge_id) {
                    continue;
                }

                if let Some(edge) = self.edges.get(&edge_id) {
                    // 确定下一个节点
                    let next_node = if edge.start_node == current_node {
                        edge.end_node
                    } else if edge.end_node == current_node {
                        edge.start_node
                    } else {
                        continue; // 边不连接到当前节点
                    };

                    // 添加边到路径
                    path.push(edge_id);

                    // 检查是否形成了环
                    if next_node == start_node {
                        return Some(path.clone()); // 找到了环
                    }

                    // 递归搜索
                    if let Some(result) = self.dfs_find_cycle_improved(start_node, next_node, path, visited_edges) {
                        return Some(result);
                    }

                    // 回溯
                    path.pop();
                }
            }
        }

        None // 未找到环
    }

    /// 检查两个节点是否直接连接
    fn nodes_are_connected(&self, node1: NodeId, node2: NodeId) -> bool {
        if let Some(node_obj) = self.nodes.get(&node1) {
            for &edge_id in &node_obj.connected_edges {
                if let Some(edge) = self.edges.get(&edge_id) {
                    if edge.start_node == node2 || edge.end_node == node2 {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// 查找连接两个节点的边
    fn find_connecting_edge(&self, node1: NodeId, node2: NodeId) -> Option<EdgeId> {
        if let Some(node_obj) = self.nodes.get(&node1) {
            for &edge_id in &node_obj.connected_edges {
                if let Some(edge) = self.edges.get(&edge_id) {
                    if (edge.start_node == node1 && edge.end_node == node2) ||
                       (edge.start_node == node2 && edge.end_node == node1) {
                        return Some(edge_id);
                    }
                }
            }
        }
        None
    }

    /// 获取所有节点
    pub fn get_nodes(&self) -> &HashMap<NodeId, Node> {
        &self.nodes
    }

    /// 获取所有边
    pub fn get_edges(&self) -> &HashMap<EdgeId, Edge> {
        &self.edges
    }

    /// 获取所有面
    pub fn get_faces(&self) -> &HashMap<FaceId, Face> {
        &self.faces
    }
}

impl Default for TopologyGraph {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_topology_graph_creation() {
        let graph = TopologyGraph::new();
        assert_eq!(graph.get_nodes().len(), 0);
        assert_eq!(graph.get_edges().len(), 0);
    }

    #[test]
    fn test_add_node() {
        let mut graph = TopologyGraph::new();
        let pos = DVec2::new(10.0, 20.0);
        let node_id = graph.add_node(pos, "TestLayer".to_string());
        
        assert_eq!(graph.get_nodes().len(), 1);
        let node = graph.get_nodes().get(&node_id).unwrap();
        assert_eq!(node.position, pos);
    }

    #[test]
    fn test_add_edge() {
        let mut graph = TopologyGraph::new();
        let start_pos = DVec2::new(0.0, 0.0);
        let end_pos = DVec2::new(10.0, 0.0);
        let edge_id = graph.add_edge(start_pos, end_pos, "TestLayer".to_string());
        
        assert_eq!(graph.get_edges().len(), 1);
        assert_eq!(graph.get_nodes().len(), 2); // 两个端点
        
        let edge = graph.get_edges().get(&edge_id).unwrap();
        let start_node = graph.get_nodes().get(&edge.start_node).unwrap();
        let end_node = graph.get_nodes().get(&edge.end_node).unwrap();
        
        assert_eq!(start_node.position, start_pos);
        assert_eq!(end_node.position, end_pos);
    }

    #[test]
    fn test_add_rectangle() {
        let mut graph = TopologyGraph::new();
        let points = vec![
            DVec2::new(0.0, 0.0),
            DVec2::new(10.0, 0.0),
            DVec2::new(10.0, 10.0),
            DVec2::new(0.0, 10.0),
        ];
        
        let edge_ids = graph.add_polyline(&points, "TestLayer".to_string(), true);
        
        assert_eq!(edge_ids.len(), 4); // 4条边
        assert_eq!(graph.get_nodes().len(), 4); // 4个节点
        
        // 检查是否有闭合环
        let loops = graph.find_closed_loops();
        assert_eq!(loops.len(), 1); // 应该找到一个闭合环
        assert_eq!(loops[0].len(), 4); // 环应该由4条边组成
    }
}

#[cfg(test)]
mod tests_edge_extension {
    use super::*;

    #[test]
    fn test_edge_length() {
        let mut nodes = HashMap::new();
        let node1_id = NodeId(0);
        let node2_id = NodeId(1);

        nodes.insert(node1_id, Node {
            position: DVec2::new(0.0, 0.0),
            connected_edges: vec![],
            node_type: NodeType::Endpoint,
        });

        nodes.insert(node2_id, Node {
            position: DVec2::new(3.0, 4.0),
            connected_edges: vec![],
            node_type: NodeType::Endpoint,
        });

        let edge = Edge {
            start_node: node1_id,
            end_node: node2_id,
            layer: "TestLayer".to_string(),
            geometry_type: GeometryType::Line,
            is_closed: false,
        };

        let length = edge.length(&nodes);
        assert!((length - 5.0).abs() < f64::EPSILON); // 3-4-5直角三角形
    }

    #[test]
    fn test_edge_length_missing_nodes() {
        let nodes = HashMap::new(); // 空节点集合

        let edge = Edge {
            start_node: NodeId(0),
            end_node: NodeId(1),
            layer: "TestLayer".to_string(),
            geometry_type: GeometryType::Line,
            is_closed: false,
        };

        let length = edge.length(&nodes);
        assert_eq!(length, 0.0); // 应该返回0当节点不存在时
    }
}