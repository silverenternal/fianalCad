use egui::{Color32, ComboBox, DragValue, Slider, Ui};
use glam::DVec2;
use crate::algorithms::boundary_generator::{BoundaryGenerator, BoundaryResult};
use crate::algorithms::topology_builder::{TopologyGraph, EdgeId, Edge};
use crate::dxf_analysis::DxfAnalysisData;

/// 边界生成UI控制器
pub struct BoundaryGenerationUI {
    /// 边界生成器
    generator: BoundaryGenerator,
    /// 是否已生成边界
    boundary_generated: bool,
    /// 边界生成结果
    boundary_result: Option<BoundaryResult>,
    /// 参数设置
    min_room_area: f64,
    connection_tolerance: f64,
    column_radius_threshold: f64,
    /// 显示选项
    show_outer_boundary: bool,
    show_holes: bool,
    /// 交互模式
    interaction_mode: InteractionMode,
    /// 选边追踪状态
    edge_tracing_state: EdgeTracingState,
    /// 当前拓扑图（用于选边追踪）
    current_topology: Option<TopologyGraph>,
    /// 圈选区域状态
    lasso_selection_state: LassoSelectionState,
    /// 圈选区域内的实体
    selected_entities_in_lasso: Vec<usize>,
}

/// 交互模式
#[derive(Debug, Clone, PartialEq)]
pub enum InteractionMode {
    /// 默认模式
    Default,
    /// 选边追踪模式
    EdgeTracing,
    /// 圈选区域模式
    LassoSelection,
    /// 缺口修复模式
    GapRepair,
}

/// 选边追踪状态
#[derive(Debug, Clone, PartialEq)]
pub enum EdgeTracingState {
    /// 空闲状态
    Idle,
    /// 已选择起始边
    SelectedEdge(usize),
    /// 正在追踪路径
    TracingPath(Vec<usize>),
    /// 已完成闭合环
    CompletedLoop(Vec<usize>),
}

/// 圈选区域状态
#[derive(Debug, Clone, PartialEq)]
pub enum LassoSelectionState {
    /// 空闲状态
    Idle,
    /// 正在绘制选择区域
    Drawing(Vec<egui::Pos2>),
    /// 已完成选择区域
    Completed(Vec<egui::Pos2>),
}

impl Default for BoundaryGenerationUI {
    fn default() -> Self {
        Self::new()
    }
}

impl BoundaryGenerationUI {
    pub fn new() -> Self {
        Self {
            generator: BoundaryGenerator::new(),
            boundary_generated: false,
            boundary_result: None,
            min_room_area: 10000.0,
            connection_tolerance: 5.0,
            column_radius_threshold: 100.0,
            show_outer_boundary: true,
            show_holes: true,
            interaction_mode: InteractionMode::Default,
            edge_tracing_state: EdgeTracingState::Idle,
            current_topology: None,
            lasso_selection_state: LassoSelectionState::Idle,
            selected_entities_in_lasso: Vec::new(),
        }
    }

    /// 显示边界生成控制面板
    pub fn show_controls(&mut self, ui: &mut Ui) {
        ui.heading("Boundary Generation");

        // 参数调整
        ui.horizontal(|ui| {
            ui.label("Min Room Area:");
            ui.add(DragValue::new(&mut self.min_room_area).speed(100.0).suffix(" mm²"));
        });

        ui.horizontal(|ui| {
            ui.label("Connection Tolerance:");
            ui.add(DragValue::new(&mut self.connection_tolerance).speed(0.1).suffix(" mm"));
        });

        ui.horizontal(|ui| {
            ui.label("Column Radius Threshold:");
            ui.add(DragValue::new(&mut self.column_radius_threshold).speed(1.0).suffix(" mm"));
        });

        // 交互模式选择
        ui.label("Interaction Mode:");
        ComboBox::from_label("Mode")
            .selected_text(format!("{:?}", self.interaction_mode))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.interaction_mode, InteractionMode::Default, "Default");
                ui.selectable_value(&mut self.interaction_mode, InteractionMode::EdgeTracing, "Edge Tracing");
                ui.selectable_value(&mut self.interaction_mode, InteractionMode::LassoSelection, "Lasso Selection");
                ui.selectable_value(&mut self.interaction_mode, InteractionMode::GapRepair, "Gap Repair");
            });

        // 显示选项
        ui.checkbox(&mut self.show_outer_boundary, "Show Outer Boundary");
        ui.checkbox(&mut self.show_holes, "Show Holes");

        // 生成边界按钮
        if ui.button("Generate Boundaries").clicked() {
            self.boundary_generated = false; // 重置状态
        }

        // 修复边界按钮
        if ui.button("Repair Gaps Hierarchically").clicked() {
            if let Some(ref mut result) = self.boundary_result {
                result.outer_boundary = self.generator.repair_gaps_hierarchical(result.outer_boundary.clone());
            }
        }

        // 高级修复按钮
        if ui.button("Advanced Gap Repair").clicked() {
            if let Some(ref mut result) = self.boundary_result {
                // 使用默认参数进行高级修复（门位置为空）
                result.outer_boundary = self.generator.repair_gaps_hierarchical_with_params(
                    result.outer_boundary.clone(),
                    &[],  // 门位置
                    100.0,  // 门容差
                    &[]   // 修复操作
                );
            }
        }

        // 更智能的修复选项
        if self.interaction_mode == InteractionMode::GapRepair {
            ui.separator();
            ui.label("Advanced Gap Repair Options:");

            // 门洞位置输入
            ui.horizontal(|ui| {
                ui.label("Door Tolerance:");
                ui.add(DragValue::new(&mut self.connection_tolerance).speed(1.0).suffix(" mm"));
            });

            // 修复策略说明
            ui.label("Repair Strategy:");
            ui.label("1. Snap endpoints (distance < tolerance)");
            ui.label("2. Bridge short gaps (distance < max/3)");
            ui.label("3. Semantic completion (consider door positions)");
            ui.label("4. Manual repair operations");
        }

        // 导出场景按钮
        if ui.button("Export Scene").clicked() {
            self.export_scene();
        }

        // 显示统计信息
        if self.boundary_generated {
            if let Some(ref result) = self.boundary_result {
                ui.separator();
                ui.label("Boundary Statistics:");
                ui.label(format!("Loops Found: {}", result.statistics.total_loops_found));
                ui.label(format!("Outer Boundary Points: {}", result.statistics.outer_boundary_points));
                ui.label(format!("Total Holes: {}", result.statistics.total_holes));
                ui.label(format!("Total Hole Points: {}", result.statistics.total_hole_points));
            }
        }
    }

    /// 生成边界
    pub fn generate_boundaries(&mut self, dxf_data: &DxfAnalysisData) -> BoundaryResult {
        // 更新生成器参数
        let mut generator = BoundaryGenerator::new();
        generator.set_min_room_area(self.min_room_area);
        generator.set_connection_tolerance(self.connection_tolerance);
        generator.set_column_radius_threshold(self.column_radius_threshold);

        let result = generator.generate_boundary(dxf_data);
        self.boundary_result = Some(result.clone());
        self.boundary_generated = true;
        result
    }

    /// 绘制边界
    pub fn draw_boundaries(&self, painter: &egui::Painter, canvas_rect: egui::Rect, zoom: f32, pan_offset: egui::Vec2) {
        if !self.boundary_generated {
            return;
        }

        if let Some(ref result) = self.boundary_result {
            // 绘制外边界
            if self.show_outer_boundary && !result.outer_boundary.is_empty() {
                self.draw_boundary_loop(painter, canvas_rect, zoom, pan_offset, &result.outer_boundary, Color32::BLUE, 3.0);
            }

            // 绘制洞
            if self.show_holes {
                for hole in &result.holes {
                    if !hole.is_empty() {
                        self.draw_boundary_loop(painter, canvas_rect, zoom, pan_offset, hole, Color32::RED, 2.0);
                    }
                }
            }
        }

        // 绘制圈选区域（如果当前是圈选模式）
        if matches!(self.interaction_mode, InteractionMode::LassoSelection) {
            self.draw_lasso_selection(painter, canvas_rect);
        }
    }

    /// 绘制边界环
    fn draw_boundary_loop(&self, painter: &egui::Painter, canvas_rect: egui::Rect, zoom: f32, pan_offset: egui::Vec2, 
                         points: &[DVec2], color: Color32, stroke_width: f32) {
        if points.len() < 2 {
            return;
        }

        let (min_x, max_x, min_y, max_y) = self.get_bounds_for_points(points);
        
        let scale_x = canvas_rect.width() / (max_x - min_x).max(1.0) as f32 * zoom;
        let scale_y = canvas_rect.height() / (max_y - min_y).max(1.0) as f32 * zoom;
        let scale = scale_x.min(scale_y);

        let offset_x = canvas_rect.left() + (canvas_rect.width() - (max_x - min_x) as f32 * scale) / 2.0 + pan_offset.x;
        let offset_y = canvas_rect.top() + (canvas_rect.height() - (max_y - min_y) as f32 * scale) / 2.0 + pan_offset.y;

        let mut screen_points = Vec::new();
        for point in points {
            let x = offset_x + (point.x - min_x) as f32 * scale;
            let y = offset_y + (point.y - min_y) as f32 * scale;
            screen_points.push(egui::Pos2::new(x, y));
        }

        // 绘制闭合多边形
        painter.add(egui::Shape::closed_line(screen_points, egui::Stroke::new(stroke_width, color)));
    }

    /// 获取点集的边界
    fn get_bounds_for_points(&self, points: &[DVec2]) -> (f64, f64, f64, f64) {
        if points.is_empty() {
            return (0.0, 100.0, 0.0, 100.0);
        }

        let mut min_x = points[0].x;
        let mut max_x = points[0].x;
        let mut min_y = points[0].y;
        let mut max_y = points[0].y;

        for point in points {
            min_x = min_x.min(point.x);
            max_x = max_x.max(point.x);
            min_y = min_y.min(point.y);
            max_y = max_y.max(point.y);
        }

        // 添加边距
        let margin_x = (max_x - min_x) * 0.1;
        let margin_y = (max_y - min_y) * 0.1;

        (min_x - margin_x, max_x + margin_x, min_y - margin_y, max_y + margin_y)
    }

    /// 导出场景
    fn export_scene(&self) {
        if let Some(ref result) = self.boundary_result {
            // 这里应该实现场景导出逻辑
            println!("Exporting scene with {} outer points and {} holes", 
                     result.outer_boundary.len(), result.holes.len());
            
            // 创建场景文件
            use crate::io::scene_file::{SceneFile, SceneGeometry, BoundaryMaterialAssignment, BoundaryMaterial, AudioSource, SourceType, SceneMetadata, ProcessingParameters, TopologyParameters, BoundaryGenerationParameters};
            use crate::io::scene_file::SerializableDVec2;
            
            let scene = SceneFile {
                schema_version: "1.0".to_string(),
                units: "mm".to_string(),
                coordinate_system: "right-handed".to_string(),
                geometry: SceneGeometry {
                    outer_boundary: result.outer_boundary.iter().map(|p| SerializableDVec2::from(p)).collect(),
                    holes: result.holes.iter()
                        .map(|hole| hole.iter().map(|p| SerializableDVec2::from(p)).collect())
                        .collect(),
                },
                boundaries: vec![], // 这里应该根据实际情况填充边界材料信息
                sources: vec![], // 这里应该根据实际情况填充音源信息
                metadata: SceneMetadata {
                    created_at: chrono::Utc::now().to_rfc3339(),
                    modified_at: chrono::Utc::now().to_rfc3339(),
                    creator: "FinalCAD Boundary Generator".to_string(),
                    version: "1.0".to_string(),
                    processing_params: ProcessingParameters {
                        cleaning_tolerance: 0.1,
                        topology_params: TopologyParameters {
                            node_merge_tolerance: self.connection_tolerance,
                            edge_intersection_tolerance: self.connection_tolerance,
                        },
                        boundary_params: BoundaryGenerationParameters {
                            min_room_area: self.min_room_area,
                            connection_tolerance: self.connection_tolerance,
                            column_radius_threshold: self.column_radius_threshold,
                        },
                    },
                    validation_results: None,
                },
            };
            
            // 写入场景文件
            use std::fs::File;
            use std::io::Write;
            
            let serialized = match serde_json::to_string_pretty(&scene) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("Error serializing scene: {}", e);
                    return;
                }
            };
            
            let mut file = match File::create("output_scene.json") {
                Ok(f) => f,
                Err(e) => {
                    eprintln!("Error creating output file: {}", e);
                    return;
                }
            };
            
            if let Err(e) = file.write_all(serialized.as_bytes()) {
                eprintln!("Error writing to file: {}", e);
            } else {
                println!("Scene exported successfully to output_scene.json");
            }
        }
    }

    /// 获取当前交互模式
    pub fn get_interaction_mode(&self) -> &InteractionMode {
        &self.interaction_mode
    }

    /// 检查是否已生成边界
    pub fn is_boundary_generated(&self) -> bool {
        self.boundary_generated
    }

    /// 获取边界结果的引用
    pub fn get_boundary_result(&self) -> Option<&BoundaryResult> {
        self.boundary_result.as_ref()
    }

    /// 处理画布上的鼠标点击事件（用于选边追踪）
    pub fn handle_canvas_click(&mut self, pos: egui::Pos2, canvas_rect: egui::Rect, zoom: f32, pan_offset: egui::Vec2) -> bool {
        match self.interaction_mode {
            InteractionMode::EdgeTracing => {
                // 将屏幕坐标转换为世界坐标
                let world_pos = self.screen_to_world(pos, canvas_rect, zoom, pan_offset);

                // 根据当前追踪状态执行相应操作
                match &self.edge_tracing_state {
                    EdgeTracingState::Idle => {
                        // 在空闲状态下，尝试选择一条边
                        if let Some(edge_index) = self.find_closest_edge(world_pos) {
                            self.edge_tracing_state = EdgeTracingState::SelectedEdge(edge_index);
                            return true; // 表示事件已被处理
                        }
                    }
                    EdgeTracingState::SelectedEdge(edge_index) => {
                        // 从选定边开始追踪
                        if let Some(ref topology) = self.current_topology {
                            if let Some(traced_path) = self.trace_from_edge(topology, *edge_index) {
                                self.edge_tracing_state = EdgeTracingState::TracingPath(traced_path);
                                return true;
                            }
                        }
                    }
                    EdgeTracingState::TracingPath(path) => {
                        // 如果当前路径已闭合，完成环
                        if self.is_path_closed(path) {
                            self.edge_tracing_state = EdgeTracingState::CompletedLoop(path.clone());
                        } else {
                            // 否则尝试继续追踪或结束追踪
                            self.edge_tracing_state = EdgeTracingState::Idle;
                        }
                        return true;
                    }
                    EdgeTracingState::CompletedLoop(_) => {
                        // 如果已有完成的环，重置状态
                        self.edge_tracing_state = EdgeTracingState::Idle;
                        return true;
                    }
                }
                false
            }
            _ => false, // 其他模式不处理点击事件
        }
    }

    /// 将屏幕坐标转换为世界坐标
    fn screen_to_world(&self, screen_pos: egui::Pos2, canvas_rect: egui::Rect, zoom: f32, pan_offset: egui::Vec2) -> glam::DVec2 {
        if let Some(ref result) = self.boundary_result {
            if !result.outer_boundary.is_empty() {
                let points = &result.outer_boundary;
                let (min_x, max_x, min_y, max_y) = self.get_bounds_for_points(points);

                let scale_x = canvas_rect.width() / (max_x - min_x).max(1.0) as f32 * zoom;
                let scale_y = canvas_rect.height() / (max_y - min_y).max(1.0) as f32 * zoom;
                let scale = scale_x.min(scale_y);

                let offset_x = canvas_rect.left() + (canvas_rect.width() - (max_x - min_x) as f32 * scale) / 2.0 + pan_offset.x;
                let offset_y = canvas_rect.top() + (canvas_rect.height() - (max_y - min_y) as f32 * scale) / 2.0 + pan_offset.y;

                let world_x = ((screen_pos.x - offset_x) / scale) as f64 + min_x;
                let world_y = ((screen_pos.y - offset_y) / scale) as f64 + min_y;

                return glam::DVec2::new(world_x, world_y);
            }
        }

        // 如果没有边界结果，返回原坐标
        glam::DVec2::new(screen_pos.x as f64, screen_pos.y as f64)
    }

    /// 查找最近的边
    fn find_closest_edge(&self, world_pos: glam::DVec2) -> Option<usize> {
        if let Some(ref topology) = self.current_topology {
            let tolerance = 5.0 / self.connection_tolerance.max(1.0); // 根据缩放级别调整容差

            // 遍历所有边，找到距离点击位置最近的边
            let mut closest_edge_idx = None;
            let mut min_distance = f64::INFINITY;

            for (idx, (_edge_id, edge)) in topology.get_edges().iter().enumerate() {
                if let (Some(start_node), Some(end_node)) = (
                    topology.get_nodes().get(&edge.start_node),
                    topology.get_nodes().get(&edge.end_node)
                ) {
                    let start_pos = start_node.position;
                    let end_pos = end_node.position;

                    // 计算点到线段的距离
                    let distance = self.point_to_segment_distance(world_pos, start_pos, end_pos);

                    if distance < min_distance && distance < tolerance {
                        min_distance = distance;
                        closest_edge_idx = Some(idx);
                    }
                }
            }

            return closest_edge_idx;
        }

        None
    }

    /// 计算点到线段的距离
    fn point_to_segment_distance(&self, point: glam::DVec2, seg_start: glam::DVec2, seg_end: glam::DVec2) -> f64 {
        let seg_vec = seg_end - seg_start;
        let point_vec = point - seg_start;

        let seg_len_sq = seg_vec.length_squared();

        if seg_len_sq < f64::EPSILON {
            // 线段实际上是一个点
            return (point - seg_start).length();
        }

        // 投影参数
        let t = (point_vec.dot(seg_vec) / seg_len_sq).clamp(0.0, 1.0);

        let projection = seg_start + t * seg_vec;
        (point - projection).length()
    }

    /// 从指定边开始追踪路径
    fn trace_from_edge(&self, topology: &TopologyGraph, start_edge_idx: usize) -> Option<Vec<usize>> {
        // 获取所有边及其ID的映射，以便能够通过索引访问
        let edge_list: Vec<(&EdgeId, &Edge)> = topology.get_edges().iter().collect();
        if start_edge_idx >= edge_list.len() {
            return None;
        }

        // 获取起始边
        let (_, start_edge) = edge_list[start_edge_idx];

        // 获取起始边的两个节点
        let start_node = topology.get_nodes().get(&start_edge.start_node)?;
        let end_node = topology.get_nodes().get(&start_edge.end_node)?;

        // 尝试两个方向：从start_node开始或从end_node开始
        let mut best_path = None;
        let mut best_score = 0.0;

        // 方向1：从start_edge的end_node开始追踪
        if let Some((path1, score1)) = self.trace_from_node_with_score(topology, start_edge_idx, end_node.position, start_edge) {
            if score1 > best_score {
                best_score = score1;
                best_path = Some(path1);
            }
        }

        // 方向2：从start_edge的start_node开始追踪
        if let Some((path2, score2)) = self.trace_from_node_with_score(topology, start_edge_idx, start_node.position, start_edge) {
            if score2 > best_score {
                best_score = score2;
                best_path = Some(path2);
            }
        }

        best_path
    }

    /// 从指定节点开始追踪路径并返回带分数的结果
    fn trace_from_node_with_score(&self, topology: &TopologyGraph, start_edge_idx: usize, start_pos: DVec2, start_edge: &Edge) -> Option<(Vec<usize>, f64)> {
        let edge_list: Vec<(&EdgeId, &Edge)> = topology.get_edges().iter().collect();
        let mut path = vec![start_edge_idx];
        let mut visited_edges = std::collections::HashSet::new();
        visited_edges.insert(start_edge_idx);

        let mut current_pos = start_pos;
        let mut total_score = 0.0;

        // 追踪直到回到起始节点或无法继续
        for _step in 0..edge_list.len() {  // 防止无限循环
            // 获取当前节点连接的所有边
            let connected_edges = self.get_connected_edges_at_position_by_id(topology, current_pos, &visited_edges);

            if connected_edges.is_empty() {
                break; // 没有更多连接的边
            }

            // 选择"最可能延续"的边：优先小转角、同层/同属性
            let next_edge_result = self.select_best_next_edge_with_score(
                topology,
                &connected_edges,
                current_pos,
                start_pos,  // 用于检测是否闭合
                start_edge
            );

            if let Some((next_edge_idx, edge_score)) = next_edge_result {
                path.push(next_edge_idx);
                visited_edges.insert(next_edge_idx);
                total_score += edge_score;

                // 更新当前位置到下一个边的另一端
                if next_edge_idx < edge_list.len() {
                    let (_, next_edge) = edge_list[next_edge_idx];
                    let next_start_node = topology.get_nodes().get(&next_edge.start_node)?;
                    let next_end_node = topology.get_nodes().get(&next_edge.end_node)?;

                    // 确定下一个位置（不是当前的节点）
                    current_pos = if (next_start_node.position - current_pos).length() < self.connection_tolerance * 0.5 {
                        next_end_node.position
                    } else {
                        next_start_node.position
                    };

                    // 检查是否形成闭合环
                    if (current_pos - start_pos).length() <= self.connection_tolerance {
                        break; // 形成了闭合环
                    }
                } else {
                    break; // 索引超出范围
                }
            } else {
                break; // 无法找到合适的下一边
            }
        }

        if path.len() > 2 && (current_pos - start_pos).length() <= self.connection_tolerance {
            // 确保路径是闭合的，返回路径和总分数
            Some((path, total_score))
        } else {
            None
        }
    }

    /// 获取指定位置连接的边（排除已访问的边）- 使用EdgeId
    fn get_connected_edges_at_position_by_id<'a>(&self, topology: &'a TopologyGraph, pos: DVec2, visited_edges: &std::collections::HashSet<usize>) -> Vec<(usize, &'a Edge)> {
        let mut connected_edges = Vec::new();
        let tolerance = self.connection_tolerance * 0.5; // 使用较小的容差

        for (idx, (_, edge)) in topology.get_edges().iter().enumerate() {
            if visited_edges.contains(&idx) {
                continue; // 跳过已访问的边
            }

            let start_node = topology.get_nodes().get(&edge.start_node);
            let end_node = topology.get_nodes().get(&edge.end_node);

            if let (Some(start_node), Some(end_node)) = (start_node, end_node) {
                // 检查当前节点是否与指定位置匹配
                if (start_node.position - pos).length() <= tolerance {
                    connected_edges.push((idx, edge));
                } else if (end_node.position - pos).length() <= tolerance {
                    connected_edges.push((idx, edge));
                }
            }
        }

        connected_edges
    }

    /// 选择最佳的下一边并返回分数
    fn select_best_next_edge_with_score(&self,
                                      topology: &TopologyGraph,
                                      candidates: &[(usize, &Edge)],
                                      current_pos: DVec2,
                                      start_pos: DVec2,
                                      prev_edge: &Edge) -> Option<(usize, f64)> {
        if candidates.is_empty() {
            return None;
        }

        // 获取前一条边的方向向量
        let prev_node_start = topology.get_nodes().get(&prev_edge.start_node)?;
        let prev_node_end = topology.get_nodes().get(&prev_edge.end_node)?;

        let prev_direction = if (prev_node_start.position - current_pos).length() <= self.connection_tolerance * 0.5 {
            // 当前位置是起始节点，所以前进方向是从起始到结束
            prev_node_end.position - prev_node_start.position
        } else {
            // 当前位置是结束节点，所以前进方向是从结束到起始
            prev_node_start.position - prev_node_end.position
        }.normalize_or_zero();

        let mut best_candidate = None;
        let mut best_score = f64::NEG_INFINITY;

        for &(candidate_idx, candidate_edge) in candidates {
            let start_node = topology.get_nodes().get(&candidate_edge.start_node)?;
            let end_node = topology.get_nodes().get(&candidate_edge.end_node)?;

            // 确定候选边的前进方向（从当前节点到另一个节点）
            let next_pos = if (start_node.position - current_pos).length() <= self.connection_tolerance * 0.5 {
                end_node.position
            } else {
                start_node.position
            };

            let candidate_direction = (next_pos - current_pos).normalize_or_zero();

            // 计算得分：优先小转角、同层/同属性
            let angle_score = prev_direction.dot(candidate_direction).max(-1.0).min(1.0); // 限制在[-1, 1]范围内
            let layer_score = if candidate_edge.layer == prev_edge.layer { 1.0 } else { 0.0 }; // 同层加分

            // 计算边的长度
            let edge_length = candidate_edge.length(topology.get_nodes());
            let length_score = 1.0 / (1.0 + (edge_length / 1000.0)); // 边长越短得分越高（1米为参考长度）

            // 综合得分
            let total_score = angle_score * 0.6 + layer_score * 0.3 + length_score * 0.1; // 权重可以根据需要调整

            if total_score > best_score {
                best_score = total_score;
                best_candidate = Some((candidate_idx, total_score));
            }
        }

        best_candidate
    }

    /// 检查路径是否闭合
    fn is_path_closed(&self, path: &[usize]) -> bool {
        if path.len() < 3 {
            return false;
        }

        if let Some(ref topology) = self.current_topology {
            let edges: Vec<_> = topology.get_edges().values().collect();

            if path.len() > 0 {
                let first_edge = edges[path[0]];
                let last_edge = edges[*path.last().unwrap()];

                // 检查第一条边的起始节点是否与最后一条边的结束节点相同
                // 或者它们之间可以通过很小的间隙连接
                let first_start_node = topology.get_nodes().get(&first_edge.start_node);
                let last_end_node = topology.get_nodes().get(&last_edge.end_node);

                if let (Some(start_node), Some(end_node)) = (first_start_node, last_end_node) {
                    let distance = (start_node.position - end_node.position).length();
                    return distance <= self.connection_tolerance;
                }
            }
        }

        false
    }

    /// 更新当前拓扑图
    pub fn update_topology(&mut self, topology: TopologyGraph) {
        self.current_topology = Some(topology);
    }

    /// 处理画布上的鼠标点击事件（用于圈选区域）
    pub fn handle_lasso_selection(&mut self, pos: egui::Pos2, canvas_rect: egui::Rect, zoom: f32, pan_offset: egui::Vec2) -> bool {
        match self.interaction_mode {
            InteractionMode::LassoSelection => {
                match &self.lasso_selection_state {
                    LassoSelectionState::Idle => {
                        // 开始绘制圈选区域
                        self.lasso_selection_state = LassoSelectionState::Drawing(vec![pos]);
                        true
                    }
                    LassoSelectionState::Drawing(_) => {
                        // 添加点到圈选区域 - 我们需要重新获取可变引用
                        if let LassoSelectionState::Drawing(ref mut points) = self.lasso_selection_state {
                            points.push(pos);
                        }
                        true
                    }
                    LassoSelectionState::Completed(_) => {
                        // 如果已经完成选择，重置状态
                        self.lasso_selection_state = LassoSelectionState::Idle;
                        true
                    }
                }
            }
            _ => false, // 其他模式不处理圈选事件
        }
    }

    /// 处理画布上的鼠标释放事件（用于完成圈选区域）
    pub fn handle_lasso_release(&mut self, pos: egui::Pos2, canvas_rect: egui::Rect, zoom: f32, pan_offset: egui::Vec2) -> bool {
        match self.interaction_mode {
            InteractionMode::LassoSelection => {
                match &self.lasso_selection_state {
                    LassoSelectionState::Drawing(_) => {
                        // 添加最后的点 - 我们需要重新获取可变引用
                        if let LassoSelectionState::Drawing(ref mut points) = self.lasso_selection_state {
                            points.push(pos);

                            // 如果点的数量足够形成一个多边形
                            if points.len() >= 3 {
                                self.lasso_selection_state = LassoSelectionState::Completed(points.clone());

                                // 提取圈选区域内的实体
                                self.extract_entities_in_lasso_region(canvas_rect, zoom, pan_offset);

                                return true;
                            }
                        }
                    }
                    _ => {}
                }
                false
            }
            _ => false, // 其他模式不处理圈选事件
        }
    }

    /// 提取圈选区域内的实体
    fn extract_entities_in_lasso_region(&mut self, canvas_rect: egui::Rect, zoom: f32, pan_offset: egui::Vec2) {
        if let LassoSelectionState::Completed(ref points) = self.lasso_selection_state {
            // 将屏幕坐标转换为世界坐标
            let world_points = self.screen_points_to_world_points(points, canvas_rect, zoom, pan_offset);

            // 如果有拓扑图，提取圈选区域内的边
            if let Some(ref topology) = self.current_topology {
                let mut selected_edges = Vec::new();

                for (idx, (_edge_id, edge)) in topology.get_edges().iter().enumerate() {
                    if let (Some(start_node), Some(end_node)) = (
                        topology.get_nodes().get(&edge.start_node),
                        topology.get_nodes().get(&edge.end_node)
                    ) {
                        // 检查边的中点是否在圈选区域内
                        let mid_point = (start_node.position + end_node.position) / 2.0;

                        if self.point_in_polygon(mid_point, &world_points) {
                            selected_edges.push(idx);
                        } else {
                            // 检查边的端点是否在圈选区域内
                            if self.point_in_polygon(start_node.position, &world_points) ||
                               self.point_in_polygon(end_node.position, &world_points) {
                                selected_edges.push(idx);
                            }
                        }
                    }
                }

                self.selected_entities_in_lasso = selected_edges;
            }
        }
    }

    /// 从选中的边中提取闭合环
    fn extract_closed_loops_from_selected_edges(&mut self, topology: &TopologyGraph) {
        let selected_edge_indices = &self.selected_entities_in_lasso;
        let all_edges: Vec<_> = topology.get_edges().values().collect();

        // 创建一个只包含选中边的子图
        let mut subgraph_edges = std::collections::HashMap::new();
        for &idx in selected_edge_indices {
            if idx < all_edges.len() {
                let edge = all_edges[idx];
                subgraph_edges.insert(idx, edge);
            }
        }

        // 在子图中查找闭合环
        let mut loops = Vec::new();
        let mut visited_edges = std::collections::HashSet::new();

        for &start_idx in selected_edge_indices {
            if visited_edges.contains(&start_idx) {
                continue;
            }

            if let Some(loop_indices) = self.find_closed_loop_from_edge(topology, start_idx, &subgraph_edges, &mut visited_edges) {
                loops.push(loop_indices);
            }
        }

        // 将找到的环存储起来（这里可以进一步处理）
        // 例如，可以按面积排序，找出主区域和洞
        self.process_extracted_loops(&loops, topology);
    }

    /// 从指定边开始在子图中查找闭合环
    fn find_closed_loop_from_edge(&self,
                                  topology: &TopologyGraph,
                                  start_edge_idx: usize,
                                  subgraph_edges: &std::collections::HashMap<usize, &Edge>,
                                  visited_edges: &mut std::collections::HashSet<usize>) -> Option<Vec<usize>> {
        let all_edges: Vec<_> = topology.get_edges().values().collect();
        if start_edge_idx >= all_edges.len() {
            return None;
        }

        let start_edge = all_edges[start_edge_idx];
        let start_node = topology.get_nodes().get(&start_edge.start_node)?;
        let end_node = topology.get_nodes().get(&start_edge.end_node)?;

        // 尝试两个方向：从start_node开始或从end_node开始
        let mut best_path = None;

        // 方向1：从start_edge的end_node开始追踪
        if let Some(path1) = self.trace_path_in_subgraph(topology, start_edge_idx, end_node.position, subgraph_edges, visited_edges) {
            best_path = Some(path1);
        }

        // 方向2：从start_edge的start_node开始追踪
        if let Some(path2) = self.trace_path_in_subgraph(topology, start_edge_idx, start_node.position, subgraph_edges, visited_edges) {
            if best_path.as_ref().map_or(true, |p1: &Vec<usize>| path2.len() > p1.len()) {
                best_path = Some(path2);
            }
        }

        best_path
    }

    /// 在子图中追踪路径
    fn trace_path_in_subgraph(&self,
                              topology: &TopologyGraph,
                              start_edge_idx: usize,
                              start_pos: DVec2,
                              subgraph_edges: &std::collections::HashMap<usize, &Edge>,
                              visited_edges: &mut std::collections::HashSet<usize>) -> Option<Vec<usize>> {
        let all_edges: Vec<_> = topology.get_edges().values().collect();
        let mut path = vec![start_edge_idx];
        let mut current_visited_edges = visited_edges.clone();
        current_visited_edges.insert(start_edge_idx);

        let mut current_pos = start_pos;

        // 追踪直到回到起始节点或无法继续
        for _step in 0..all_edges.len() {  // 防止无限循环
            // 获取当前节点连接的所有子图边
            let connected_edges = self.get_connected_subgraph_edges(topology, current_pos, &current_visited_edges, subgraph_edges);

            if connected_edges.is_empty() {
                break; // 没有更多连接的边
            }

            // 选择下一个边（在子图中只需简单选择即可）
            if let Some(next_edge_idx) = connected_edges.first().copied() {
                path.push(next_edge_idx);
                current_visited_edges.insert(next_edge_idx);

                // 更新当前位置到下一个边的另一端
                if next_edge_idx < all_edges.len() {
                    let next_edge = all_edges[next_edge_idx];
                    let next_start_node = topology.get_nodes().get(&next_edge.start_node)?;
                    let next_end_node = topology.get_nodes().get(&next_edge.end_node)?;

                    // 确定下一个位置（不是当前的节点）
                    current_pos = if (next_start_node.position - current_pos).length() < self.connection_tolerance * 0.5 {
                        next_end_node.position
                    } else {
                        next_start_node.position
                    };

                    // 检查是否形成闭合环
                    if (current_pos - start_pos).length() <= self.connection_tolerance {
                        // 更新全局访问记录
                        for edge_idx in &path {
                            visited_edges.insert(*edge_idx);
                        }
                        return Some(path); // 形成了闭合环
                    }
                } else {
                    break; // 索引超出范围
                }
            } else {
                break; // 无法找到合适的下一边
            }
        }

        None // 没有形成闭合环
    }

    /// 获取指定位置连接的子图边
    fn get_connected_subgraph_edges(&self,
                                   topology: &TopologyGraph,
                                   pos: DVec2,
                                   visited_edges: &std::collections::HashSet<usize>,
                                   subgraph_edges: &std::collections::HashMap<usize, &Edge>) -> Vec<usize> {
        let mut connected_edges = Vec::new();
        let tolerance = self.connection_tolerance * 0.5; // 使用较小的容差

        for (&idx, edge) in subgraph_edges {
            if visited_edges.contains(&idx) {
                continue; // 跳过已访问的边
            }

            let start_node = topology.get_nodes().get(&edge.start_node);
            let end_node = topology.get_nodes().get(&edge.end_node);

            if let (Some(start_node), Some(end_node)) = (start_node, end_node) {
                // 检查当前节点是否与指定位置匹配
                if (start_node.position - pos).length() <= tolerance {
                    connected_edges.push(idx);
                } else if (end_node.position - pos).length() <= tolerance {
                    connected_edges.push(idx);
                }
            }
        }

        connected_edges
    }

    /// 处理提取到的环
    fn process_extracted_loops(&mut self, loops: &[Vec<usize>], topology: &TopologyGraph) {
        // 这里可以进一步处理提取到的环，例如：
        // - 计算每个环的面积
        // - 按面积排序
        // - 确定哪些是外边界，哪些是洞
        // - 为用户提供选择

        // 暂时只是打印信息
        println!("Found {} loops in lasso selection", loops.len());
        for (i, loop_edges) in loops.iter().enumerate() {
            println!("Loop {}: {} edges", i, loop_edges.len());
        }
    }

    /// 将屏幕点转换为世界点
    fn screen_points_to_world_points(&self, screen_points: &[egui::Pos2], canvas_rect: egui::Rect, zoom: f32, pan_offset: egui::Vec2) -> Vec<glam::DVec2> {
        if let Some(ref result) = self.boundary_result {
            if !result.outer_boundary.is_empty() {
                let points = &result.outer_boundary;
                let (min_x, max_x, min_y, max_y) = self.get_bounds_for_points(points);

                let scale_x = canvas_rect.width() / (max_x - min_x).max(1.0) as f32 * zoom;
                let scale_y = canvas_rect.height() / (max_y - min_y).max(1.0) as f32 * zoom;
                let scale = scale_x.min(scale_y);

                let offset_x = canvas_rect.left() + (canvas_rect.width() - (max_x - min_x) as f32 * scale) / 2.0 + pan_offset.x;
                let offset_y = canvas_rect.top() + (canvas_rect.height() - (max_y - min_y) as f32 * scale) / 2.0 + pan_offset.y;

                screen_points.iter().map(|p| {
                    let world_x = ((p.x - offset_x) / scale) as f64 + min_x;
                    let world_y = ((p.y - offset_y) / scale) as f64 + min_y;
                    glam::DVec2::new(world_x, world_y)
                }).collect()
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        }
    }

    /// 检查点是否在多边形内
    fn point_in_polygon(&self, point: glam::DVec2, polygon: &[glam::DVec2]) -> bool {
        if polygon.len() < 3 {
            return false;
        }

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

    /// 获取圈选区域内的实体
    pub fn get_selected_entities_in_lasso(&self) -> &[usize] {
        &self.selected_entities_in_lasso
    }

    /// 清除圈选区域
    pub fn clear_lasso_selection(&mut self) {
        self.lasso_selection_state = LassoSelectionState::Idle;
        self.selected_entities_in_lasso.clear();
    }

    /// 绘制圈选区域
    pub fn draw_lasso_selection(&self, painter: &egui::Painter, canvas_rect: egui::Rect) {
        match &self.lasso_selection_state {
            LassoSelectionState::Drawing(points) => {
                // 绘制正在绘制的圈选区域
                if points.len() > 1 {
                    painter.add(egui::Shape::line(
                        points.clone(),
                        egui::Stroke::new(2.0, egui::Color32::YELLOW),
                    ));
                }
            }
            LassoSelectionState::Completed(points) => {
                // 绘制完成的圈选区域
                if points.len() > 2 {
                    // 绘制多边形轮廓
                    let mut poly_points = points.clone();
                    poly_points.push(points[0]); // 闭合多边形

                    painter.add(egui::Shape::closed_line(
                        poly_points,
                        egui::Stroke::new(2.0, egui::Color32::GREEN),
                    ));

                    // 填充多边形（半透明）
                    if points.len() > 2 {
                        painter.add(egui::Shape::convex_polygon(
                            points.clone(),
                            egui::Color32::from_rgba_unmultiplied(0, 255, 0, 50), // 半透绿色
                            egui::Stroke::NONE,
                        ));
                    }
                }
            }
            LassoSelectionState::Idle => {
                // 什么都不绘制
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::DVec2;

    #[test]
    fn test_point_in_polygon_inside() {
        let ui = BoundaryGenerationUI::new();
        let polygon = vec![
            DVec2::new(0.0, 0.0),
            DVec2::new(4.0, 0.0),
            DVec2::new(4.0, 4.0),
            DVec2::new(0.0, 4.0),
        ];
        let point = DVec2::new(2.0, 2.0);

        assert!(ui.point_in_polygon(point, &polygon));
    }

    #[test]
    fn test_point_in_polygon_outside() {
        let ui = BoundaryGenerationUI::new();
        let polygon = vec![
            DVec2::new(0.0, 0.0),
            DVec2::new(4.0, 0.0),
            DVec2::new(4.0, 4.0),
            DVec2::new(0.0, 4.0),
        ];
        let point = DVec2::new(5.0, 5.0);

        assert!(!ui.point_in_polygon(point, &polygon));
    }

    #[test]
    fn test_point_in_polygon_on_vertex() {
        let ui = BoundaryGenerationUI::new();
        let polygon = vec![
            DVec2::new(0.0, 0.0),
            DVec2::new(4.0, 0.0),
            DVec2::new(4.0, 4.0),
            DVec2::new(0.0, 4.0),
        ];
        let point = DVec2::new(0.0, 0.0);

        // 点在顶点上，根据算法实现可能是inside或outside
        // 这里我们只是测试函数不会崩溃
        let _result = ui.point_in_polygon(point, &polygon);
    }

    #[test]
    fn test_screen_to_world_conversion() {
        let mut ui = BoundaryGenerationUI::new();

        // 创建一个简单的边界结果用于测试
        ui.boundary_result = Some(BoundaryResult {
            outer_boundary: vec![
                DVec2::new(0.0, 0.0),
                DVec2::new(100.0, 0.0),
                DVec2::new(100.0, 100.0),
                DVec2::new(0.0, 100.0),
            ],
            holes: vec![],
            statistics: BoundaryStatistics {
                total_loops_found: 1,
                outer_boundary_points: 4,
                total_holes: 0,
                total_hole_points: 0,
            },
        });

        // 测试屏幕到世界的坐标转换
        let screen_pos = egui::Pos2::new(100.0, 100.0);
        let canvas_rect = egui::Rect::from_min_size(egui::Pos2::new(0.0, 0.0), egui::Vec2::new(200.0, 200.0));
        let zoom = 1.0;
        let pan_offset = egui::Vec2::ZERO;

        let world_pos = ui.screen_to_world(screen_pos, canvas_rect, zoom, pan_offset);

        // 验证转换结果在合理范围内
        assert!(world_pos.x >= 0.0 && world_pos.x <= 100.0);
        assert!(world_pos.y >= 0.0 && world_pos.y <= 100.0);
    }
}