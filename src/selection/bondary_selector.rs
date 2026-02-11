//! 交互式边界选择器
//!
//! 实现用户交互选择边界的两种模式：
//! 1. 选边追踪模式（Edge Picking + Auto Trace）
//! 2. 圈选区域模式（Lasso/Polygon Selection）

use std::collections::{HashMap, HashSet};
use glam::DVec2;
use crate::algorithms::topology_builder::{TopologyGraph, EdgeId, NodeId};
use crate::selection::enterprise_selector::EnterpriseEntitySelector;

/// 边界选择器
pub struct BoundarySelector {
    /// 企业级实体选择器
    entity_selector: EnterpriseEntitySelector,
    /// 当前选中的边界边
    selected_boundary_edges: HashSet<EdgeId>,
    /// 选中的边界点
    selected_boundary_nodes: HashSet<NodeId>,
    /// 选择模式
    pub selection_mode: BoundarySelectionMode,
    /// 连通组件分析
    connectivity_analysis: ConnectivityAnalyzer,
}

/// 边界选择模式
#[derive(Debug, Clone, PartialEq)]
pub enum BoundarySelectionMode {
    /// 选边追踪模式
    EdgePickingAutoTrace,
    /// 圈选区域模式
    LassoPolygonSelection,
    /// 点击选择模式
    ClickSelection,
    /// 窗口选择模式
    WindowSelection,
}

/// 连通性分析器
struct ConnectivityAnalyzer {
    /// 节点邻接表
    adjacency_list: HashMap<NodeId, Vec<EdgeId>>,
}

impl ConnectivityAnalyzer {
    /// 创建新的连通性分析器
    pub fn new() -> Self {
        Self {
            adjacency_list: HashMap::new(),
        }
    }

    /// 从拓扑图构建邻接表
    pub fn build_from_topology(&mut self, topology: &TopologyGraph) {
        self.adjacency_list.clear();
        
        for (edge_id, edge) in topology.get_edges() {
            // 为起始节点添加边
            self.adjacency_list
                .entry(edge.start_node)
                .or_default()
                .push(*edge_id);
                
            // 为结束节点添加边（如果是无向图）
            if edge.end_node != edge.start_node {
                self.adjacency_list
                    .entry(edge.end_node)
                    .or_default()
                    .push(*edge_id);
            }
        }
    }

    /// 查找从指定边开始的连通组件
    pub fn find_connected_component(&self, start_edge: EdgeId, topology: &TopologyGraph) -> HashSet<EdgeId> {
        let mut visited_edges = HashSet::new();
        let mut queue = vec![start_edge];
        visited_edges.insert(start_edge);

        while let Some(current_edge_id) = queue.pop() {
            if let Some(edge) = topology.get_edges().get(&current_edge_id) {
                // 检查起始节点连接的所有边
                if let Some(edges_from_start) = self.adjacency_list.get(&edge.start_node) {
                    for &neighbor_edge_id in edges_from_start {
                        if !visited_edges.contains(&neighbor_edge_id) {
                            visited_edges.insert(neighbor_edge_id);
                            queue.push(neighbor_edge_id);
                        }
                    }
                }

                // 检查结束节点连接的所有边
                if let Some(edges_from_end) = self.adjacency_list.get(&edge.end_node) {
                    for &neighbor_edge_id in edges_from_end {
                        if !visited_edges.contains(&neighbor_edge_id) {
                            visited_edges.insert(neighbor_edge_id);
                            queue.push(neighbor_edge_id);
                        }
                    }
                }
            }
        }

        visited_edges
    }

    /// 查找闭合环
    pub fn find_closed_loops(&self, topology: &TopologyGraph) -> Vec<Vec<EdgeId>> {
        let mut loops = Vec::new();
        let mut visited_edges = HashSet::new();

        for edge_id in topology.get_edges().keys() {
            if !visited_edges.contains(edge_id) {
                let loop_edges = self.traverse_until_loop(*edge_id, topology, &mut visited_edges);
                if !loop_edges.is_empty() {
                    loops.push(loop_edges);
                }
            }
        }

        loops
    }

    /// 遍历直到找到环
    fn traverse_until_loop(&self, start_edge: EdgeId, 
                          topology: &TopologyGraph, 
                          visited_edges: &mut HashSet<EdgeId>) -> Vec<EdgeId> {
        let mut path = Vec::new();
        let mut current_edge = start_edge;
        let mut current_node = if let Some(edge) = topology.get_edges().get(&current_edge) {
            edge.end_node
        } else {
            return Vec::new(); // 起始边不存在
        };

        while !visited_edges.contains(&current_edge) {
            path.push(current_edge);
            visited_edges.insert(current_edge);

            // 查找从当前节点出发的下一个边
            if let Some(next_edges) = self.adjacency_list.get(&current_node) {
                // 找到不在路径中的下一个边
                let mut next_edge_opt = None;
                for &next_edge in next_edges {
                    if !path.contains(&next_edge) && !visited_edges.contains(&next_edge) {
                        next_edge_opt = Some(next_edge);
                        break;
                    }
                }

                if let Some(next_edge) = next_edge_opt {
                    current_edge = next_edge;
                    // 更新当前节点
                    if let Some(edge) = topology.get_edges().get(&current_edge) {
                        if edge.start_node == current_node {
                            current_node = edge.end_node;
                        } else {
                            current_node = edge.start_node;
                        }
                    } else {
                        break; // 边不存在，终止遍历
                    }
                } else {
                    // 没有可用的下一个边，终止遍历
                    break;
                }
            } else {
                // 当前节点没有连接的边，终止遍历
                break;
            }
        }

        // 检查是否形成了环
        if path.len() > 2 {
            // 检查首尾节点是否相同
            if let (Some(first_edge), Some(last_edge)) = (path.first(), path.last()) {
                if let (Some(first), Some(last)) = (
                    topology.get_edges().get(first_edge),
                    topology.get_edges().get(last_edge)
                ) {
                    // 如果首边的起始节点等于尾边的结束节点（或相反），则形成环
                    if first.start_node == last.end_node || first.end_node == last.start_node {
                        return path;
                    }
                }
            }
        }

        Vec::new() // 没有形成环
    }
}

impl BoundarySelector {
    /// 创建新的边界选择器
    pub fn new() -> Self {
        Self {
            entity_selector: EnterpriseEntitySelector::new(),
            selected_boundary_edges: HashSet::new(),
            selected_boundary_nodes: HashSet::new(),
            selection_mode: BoundarySelectionMode::EdgePickingAutoTrace,
            connectivity_analysis: ConnectivityAnalyzer::new(),
        }
    }

    /// 设置选择模式
    pub fn set_selection_mode(&mut self, mode: BoundarySelectionMode) {
        self.selection_mode = mode;
    }

    /// 选边追踪模式 - 选择一条边后自动追踪连通的边界
    pub fn edge_picking_auto_trace(&mut self, clicked_edge: EdgeId, topology: &TopologyGraph) -> Result<(), String> {
        // 构建连通性分析
        self.connectivity_analysis.build_from_topology(topology);

        // 查找连通组件
        let connected_edges = self.connectivity_analysis.find_connected_component(clicked_edge, topology);

        // 更新选中的边界边
        self.selected_boundary_edges = connected_edges;

        Ok(())
    }

    /// 圈选区域模式 - 选择一个多边形区域内的所有边界
    pub fn lasso_polygon_selection(&mut self, polygon_vertices: &[DVec2], topology: &TopologyGraph) -> Result<(), String> {
        // 清空当前选择
        self.selected_boundary_edges.clear();
        self.selected_boundary_nodes.clear();

        // 检查每条边的中点是否在多边形内
        for (edge_id, edge) in topology.get_edges() {
            if let (Some(start_node), Some(end_node)) = (
                topology.get_nodes().get(&edge.start_node),
                topology.get_nodes().get(&edge.end_node)
            ) {
                // 计算边的中点
                let midpoint = (start_node.position + end_node.position) / 2.0;

                // 检查中点是否在多边形内
                if self.point_in_polygon(&midpoint, polygon_vertices) {
                    self.selected_boundary_edges.insert(*edge_id);
                    
                    // 同时选中边的两个端点
                    self.selected_boundary_nodes.insert(edge.start_node);
                    self.selected_boundary_nodes.insert(edge.end_node);
                }
            }
        }

        Ok(())
    }

    /// 点击选择模式 - 选择最近的边界元素
    pub fn click_selection(&mut self, click_point: DVec2, topology: &TopologyGraph, tolerance: f64) -> Result<(), String> {
        // 清空当前选择
        self.selected_boundary_edges.clear();
        self.selected_boundary_nodes.clear();

        // 查找最近的边
        let mut min_distance = f64::MAX;
        let mut closest_edge: Option<EdgeId> = None;

        for (edge_id, edge) in topology.get_edges() {
            if let (Some(start_node), Some(end_node)) = (
                topology.get_nodes().get(&edge.start_node),
                topology.get_nodes().get(&edge.end_node)
            ) {
                // 计算点到线段的距离
                let distance = self.point_to_segment_distance(click_point, start_node.position, end_node.position);

                if distance < min_distance && distance <= tolerance {
                    min_distance = distance;
                    closest_edge = Some(*edge_id);
                }
            }
        }

        // 如果找到了最近的边，则选择它及其连通组件
        if let Some(edge_id) = closest_edge {
            self.edge_picking_auto_trace(edge_id, topology)?;
        }

        Ok(())
    }

    /// 窗口选择模式 - 选择矩形窗口内的所有边界
    pub fn window_selection(&mut self, window_min: DVec2, window_max: DVec2, topology: &TopologyGraph) -> Result<(), String> {
        // 清空当前选择
        self.selected_boundary_edges.clear();
        self.selected_boundary_nodes.clear();

        // 创建表示窗口的多边形
        let window_polygon = vec![
            window_min,
            DVec2::new(window_max.x, window_min.y),
            window_max,
            DVec2::new(window_min.x, window_max.y),
            window_min, // 闭合多边形
        ];

        // 使用圈选模式的逻辑
        self.lasso_polygon_selection(&window_polygon, topology)
    }

    /// 获取选中的边界边
    pub fn get_selected_boundary_edges(&self) -> &HashSet<EdgeId> {
        &self.selected_boundary_edges
    }

    /// 获取选中的边界点
    pub fn get_selected_boundary_nodes(&self) -> &HashSet<NodeId> {
        &self.selected_boundary_nodes
    }

    /// 清空选择
    pub fn clear_selection(&mut self) {
        self.selected_boundary_edges.clear();
        self.selected_boundary_nodes.clear();
        self.entity_selector.clear_selection();
    }

    /// 检查点是否在多边形内（射线投射算法）
    pub fn point_in_polygon(&self, point: &DVec2, polygon: &[DVec2]) -> bool {
        let mut inside = false;
        let mut j = polygon.len() - 1;

        for i in 0..polygon.len() {
            let xi = polygon[i].x;
            let yi = polygon[i].y;
            let xj = polygon[j].x;
            let yj = polygon[j].y;

            let intersect = ((yi > point.y) != (yj > point.y))
                && (point.x < (xj - xi) * (point.y - yi) / (yj - yi) + xi);
            if intersect {
                inside = !inside;
            }
            j = i;
        }

        inside
    }

    /// 计算点到线段的距离
    pub fn point_to_segment_distance(&self, point: DVec2, seg_start: DVec2, seg_end: DVec2) -> f64 {
        let seg_vec = seg_end - seg_start;
        let point_vec = point - seg_start;
        
        let seg_len_sq = seg_vec.length_squared();
        
        if seg_len_sq == 0.0 {
            // 线段实际上是一个点
            return (point - seg_start).length();
        }

        let t = (point_vec.dot(seg_vec) / seg_len_sq).clamp(0.0, 1.0);
        let projection = seg_start + t * seg_vec;
        
        (point - projection).length()
    }

    /// 获取连通的闭合环
    pub fn get_connected_loops(&self, topology: &TopologyGraph) -> Vec<Vec<EdgeId>> {
        self.connectivity_analysis.find_closed_loops(topology)
    }

    /// 选择闭合环
    pub fn select_closed_loop(&mut self, loop_edges: Vec<EdgeId>) {
        self.selected_boundary_edges.extend(loop_edges);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algorithms::topology_builder::TopologyGraph;

    #[test]
    fn test_boundary_selector_creation() {
        let selector = BoundarySelector::new();
        assert_eq!(selector.get_selected_boundary_edges().len(), 0);
        assert_eq!(selector.get_selected_boundary_nodes().len(), 0);
    }

    #[test]
    fn test_selection_modes() {
        let mut selector = BoundarySelector::new();
        
        selector.set_selection_mode(BoundarySelectionMode::EdgePickingAutoTrace);
        assert_eq!(selector.selection_mode, BoundarySelectionMode::EdgePickingAutoTrace);
        
        selector.set_selection_mode(BoundarySelectionMode::LassoPolygonSelection);
        assert_eq!(selector.selection_mode, BoundarySelectionMode::LassoPolygonSelection);
    }

    #[test]
    fn test_point_in_polygon() {
        let selector = BoundarySelector::new();
        
        // 创建一个简单的矩形多边形
        let rectangle = vec![
            DVec2::new(0.0, 0.0),
            DVec2::new(10.0, 0.0),
            DVec2::new(10.0, 10.0),
            DVec2::new(0.0, 10.0),
            DVec2::new(0.0, 0.0), // 闭合
        ];
        
        // 测试内部点
        assert!(selector.point_in_polygon(&DVec2::new(5.0, 5.0), &rectangle));
        
        // 测试外部点
        assert!(!selector.point_in_polygon(&DVec2::new(15.0, 5.0), &rectangle));
    }
}