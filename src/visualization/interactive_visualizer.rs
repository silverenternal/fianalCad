use egui::{Color32, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2};
use glam::DVec2;
use crate::core::boundary_detection::BoundaryDetector;
use crate::dxf_analysis::DxfAnalysisData;
use crate::algorithms::gap_detector::{GapDetector, GapInfo};
use crate::validation::geometric_validator::{GeometricValidator, ValidationResult, DataQualityReport};
use crate::visualization::door_detector::{DoorDetector, DoorInfo};
use crate::seating::recognition_strategy::{SeatInfo as OriginalSeatInfo, RecognitionStrategy, SeatingRecognition};
use crate::seating::enhanced_seat_detector::{EnhancedSeatDetector, EnhancedSeatInfo, EnhancedSeatingConfig, LayoutPattern};
use crate::visualization::boundary_generation_ui::{BoundaryGenerationUI};
use crate::algorithms::topology_builder::TopologyGraph;
use log::debug;

/// Interactive visualizer that allows users to specify materials for walls, columns, and other elements
pub struct InteractiveVisualizer {
    detector: BoundaryDetector,
    dxf_data: Option<DxfAnalysisData>,  // 添加原始DXF数据以支持更多实体类型
    selected_element: Option<ElementSelection>,
    material_input: String,
    zoom: f32,
    pan_offset: Vec2,
    drag_start: Option<Vec2>,
    show_material_dialog: bool, // 控制材质分配对话框的显示
    dialog_closed_by_user: bool, // 记录弹窗是否被用户主动关闭
    current_material: String,   // 当前材质输入
    gap_detector: GapDetector,  // 新增：间隙检测器
    detected_gaps: Vec<GapInfo>, // 新增：检测到的间隙
    pub show_gaps: bool,           // 新增：是否显示间隙
    gap_detection_active: bool, // 新增：是否已运行间隙检测
    validation_result: Option<ValidationResult>, // 新增：几何验证结果
    quality_report: Option<DataQualityReport>,  // 新增：数据质量报告
    pub show_validation: bool,     // 新增：是否显示验证结果
    validation_active: bool,   // 新增：是否已运行验证
    door_detector: DoorDetector, // 新增：门检测器
    detected_doors: Vec<DoorInfo>, // 新增：检测到的门
    pub show_doors: bool,          // 新增：是否显示门
    door_detection_active: bool, // 新增：是否已运行门检测
    door_size_min_width: f64,  // 新增：门尺寸参数
    door_size_max_width: f64,
    door_size_min_height: f64,
    door_size_max_height: f64,
    // 新增：座椅识别相关字段
    seating_recognition_active: bool, // 是否已运行座椅识别
    detected_seats: Vec<OriginalSeatInfo>,    // 检测到的座椅（原始类型）
    enhanced_detected_seats: Vec<EnhancedSeatInfo>, // 检测到的增强型座椅
    pub show_seats: bool,                 // 是否显示座椅
    pub show_enhanced_seats: bool,        // 是否显示增强型座椅
    seat_recognition_strategy: RecognitionStrategy, // 座椅识别策略
    enhanced_seat_detector: EnhancedSeatDetector,   // 增强型座位检测器
    boundary_generation_ui: BoundaryGenerationUI,   // 边界生成UI
}

#[derive(Debug, Clone, PartialEq)]
enum ElementSelection {
    Wall(usize),
    Column(usize),
    Line(usize),
    Circle(usize),
    Arc(usize),
    Text(usize),
    Point(usize),
    Seat(usize),  // 新增：座椅选择
    EnhancedSeat(usize),  // 新增：增强型座椅选择
}

impl InteractiveVisualizer {
    /// Create a new interactive visualizer
    pub fn new(detector: BoundaryDetector, dxf_data: Option<DxfAnalysisData>) -> Self {
        let door_detector = DoorDetector::new();
        let (min_w, max_w, min_h, max_h) = door_detector.get_door_size_range();

        // 默认使用基于图层的座椅识别策略
        let seat_recognition_strategy = RecognitionStrategy::LayerBased {
            layer_keywords: vec![
                "seat".to_string(),
                "chair".to_string(),
                "furniture".to_string(),
                "furn".to_string(),
                "sofa".to_string(),
                "stool".to_string(),
                "bench".to_string(),
                "armchair".to_string(),
                "couch".to_string(),
                "recliner".to_string(),
                "ottoman".to_string(),
                "barstool".to_string(),
                "dining".to_string(),
                "desk".to_string(),
                "office".to_string(),
                "meeting".to_string(),
                "conference".to_string(),
                "waiting".to_string(),
                "lobby".to_string(),
                "reception".to_string(),
                "cafeteria".to_string(),
                "auditorium".to_string(),
                "theater".to_string(),
                "cinema".to_string(),
                "classroom".to_string(),
                "training".to_string(),
                "workstation".to_string(),
                "ergonomic".to_string(),
                "swivel".to_string(),
                "executive".to_string(),
                "manager".to_string(),
                "visitor".to_string(),
                "highback".to_string(),
                "lowback".to_string(),
                "side".to_string(),
                "accent".to_string(),
                "lounge".to_string(),
                "loveseat".to_string(),
                "sectional".to_string(),
                "daybed".to_string(),
                "chaise".to_string(),
                "rocking".to_string(),
                "folding".to_string(),
                "stacking".to_string(),
                "plastic".to_string(),
                "wooden".to_string(),
                "metal".to_string(),
                "leather".to_string(),
                "fabric".to_string(),
                "upholstered".to_string(),
                "mesh".to_string(),
                "task".to_string(),
                "kneeling".to_string(),
                "kitchen".to_string(),
                "bar".to_string(),
                "banquet".to_string(),
                "ceremonial".to_string(),
                "throne".to_string(),
                "wheel".to_string(),
                "ergo".to_string(),
                "sit-stand".to_string(),
                "standing".to_string(),
                "perching".to_string(),
                "saddle".to_string(),
                "sitting".to_string(),
                "seating".to_string(),
                "fixture".to_string(),
                "fitout".to_string(),
            ]
        };

        let enhanced_seat_detector = EnhancedSeatDetector::default();

        Self {
            detector,
            dxf_data,
            selected_element: None,
            material_input: String::new(),
            zoom: 1.0,
            pan_offset: Vec2::ZERO,
            drag_start: None,
            show_material_dialog: false,
            dialog_closed_by_user: false,
            current_material: String::new(),
            gap_detector: GapDetector::new(),
            detected_gaps: Vec::new(),
            show_gaps: false,
            gap_detection_active: false,
            validation_result: None,
            quality_report: None,
            show_validation: false,
            validation_active: false,
            door_detector,
            detected_doors: Vec::new(),
            show_doors: false,
            door_detection_active: false,
            door_size_min_width: min_w,
            door_size_max_width: max_w,
            door_size_min_height: min_h,
            door_size_max_height: max_h,
            // 初始化座椅相关字段
            seating_recognition_active: false,
            detected_seats: Vec::new(),
            enhanced_detected_seats: Vec::new(),
            show_seats: false,
            show_enhanced_seats: false,
            seat_recognition_strategy,
            enhanced_seat_detector,
            // 初始化边界生成UI
            boundary_generation_ui: BoundaryGenerationUI::new(),
        }
    }

    /// Show the visualization interface
    pub fn show(&mut self, ui: &mut Ui) {
        debug!("InteractiveVisualizer::show called");
        ui.heading("CAD Boundary and Material Recognition System");

        // Show control panel
        egui::SidePanel::right("control_panel")
            .min_width(200.0)
            .show(ui.ctx(), |ui| {
                self.show_control_panel(ui);
            });

        // Show drawing canvas
        egui::CentralPanel::default().show(ui.ctx(), |ui| {
            self.show_canvas(ui);
        });

        // Show material assignment dialog if needed
        self.show_material_dialog(ui.ctx());
    }

    /// Show control panel
    fn show_control_panel(&mut self, ui: &mut Ui) {
        // 添加垂直滚动区域以解决内容超出可视区域的问题
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.heading("Control Panel");

        // Show statistics
        ui.label(format!("Wall Count: {}", self.detector.walls.len()));
        ui.label(format!("Column Count: {}", self.detector.columns.len()));
        ui.label(format!("Convex Hull Boundary Points: {}", self.detector.convex_boundary.len()));

        // 显示DXF数据统计
        if let Some(dxf_data) = &self.dxf_data {
            ui.label(format!("Line Entities: {}", dxf_data.lines.len()));
            ui.label(format!("Circle Entities: {}", dxf_data.circles.len()));
            ui.label(format!("Arc Entities: {}", dxf_data.arcs.len()));
            ui.label(format!("Text Entities: {}", dxf_data.texts.len()));
            // Note: There is no points field in DxfAnalysisData, so this line is not applicable
            // ui.label(format!("Point Entities: {}", dxf_data.points.len()));
        }

        // Show currently selected element
        if let Some(selection) = &self.selected_element {
            ui.separator();
            ui.heading("Current Selection");

            match selection {
                ElementSelection::Wall(index) => {
                    if let Some(wall) = self.detector.walls.get(*index) {
                        ui.label(format!("Wall #{} (Layer: {})", index, wall.layer));
                        ui.label(format!("Start: ({:.2}, {:.2})", wall.start.x, wall.start.y));
                        ui.label(format!("End: ({:.2}, {:.2})", wall.end.x, wall.end.y));

                        let current_material = wall.material.as_deref().unwrap_or("Unassigned");
                        ui.label(format!("Current Material: {}", current_material));

                        if ui.button("Assign Material").clicked() {
                            self.current_material = current_material.to_string();
                            self.show_material_dialog = true;
                        }
                    }
                }
                ElementSelection::Column(index) => {
                    if let Some(column) = self.detector.columns.get(*index) {
                        ui.label(format!("Column #{} (Layer: {})", index, column.layer));
                        ui.label(format!("Center: ({:.2}, {:.2})", column.center.x, column.center.y));
                        ui.label(format!("Radius: {:.2}", column.radius));

                        let current_material = column.material.as_deref().unwrap_or("Unassigned");
                        ui.label(format!("Current Material: {}", current_material));

                        if ui.button("Assign Material").clicked() {
                            self.current_material = current_material.to_string();
                            self.show_material_dialog = true;
                        }
                    }
                }
                ElementSelection::Line(index) => {
                    if let Some(line) = self.dxf_data.as_ref().and_then(|data| data.lines.get(*index)) {
                        ui.label(format!("Line #{} (Layer: {})", index, line.layer));
                        ui.label(format!("Start: ({:.2}, {:.2})", line.start[0], line.start[1]));
                        ui.label(format!("End: ({:.2}, {:.2})", line.end[0], line.end[1]));

                        if ui.button("Select").clicked() {
                            // 对于普通线条，可以选择但不分配材质
                        }
                    }
                }
                ElementSelection::Circle(index) => {
                    if let Some(circle) = self.dxf_data.as_ref().and_then(|data| data.circles.get(*index)) {
                        ui.label(format!("Circle #{} (Layer: {})", index, circle.layer));
                        ui.label(format!("Center: ({:.2}, {:.2})", circle.center[0], circle.center[1]));
                        ui.label(format!("Radius: {:.2}", circle.radius));

                        if ui.button("Select").clicked() {
                            // 对于圆形，可以选择但不分配材质
                        }
                    }
                }
                ElementSelection::Arc(index) => {
                    if let Some(arc) = self.dxf_data.as_ref().and_then(|data| data.arcs.get(*index)) {
                        ui.label(format!("Arc #{} (Layer: {})", index, arc.layer));
                        ui.label(format!("Center: ({:.2}, {:.2})", arc.center[0], arc.center[1]));
                        ui.label(format!("Radius: {:.2}", arc.radius));
                        ui.label(format!("Start Angle: {:.2}", arc.start_angle));
                        ui.label(format!("End Angle: {:.2}", arc.end_angle));

                        if ui.button("Select").clicked() {
                            // 对于弧形，可以选择但不分配材质
                        }
                    }
                }
                ElementSelection::Text(index) => {
                    if let Some(text) = self.dxf_data.as_ref().and_then(|data| data.texts.get(*index)) {
                        ui.label(format!("Text #{} (Layer: {})", index, text.layer));
                        ui.label(format!("Position: ({:.2}, {:.2})", text.insert[0], text.insert[1]));
                        ui.label(format!("Content: {}", text.content));

                        if ui.button("Select").clicked() {
                            // 对于文本，可以选择但不分配材质
                        }
                    }
                }
                ElementSelection::Point(_) => {
                    // Note: There is no points field in DxfAnalysisData, so this section is not applicable
                    // If points are added later, they would be handled here
                }
                ElementSelection::Seat(index) => {
                    if let Some(seat) = self.detected_seats.get(*index) {
                        ui.label(format!("Seat #{}", index));
                        ui.label(format!("Position: ({:.2}, {:.2})", seat.position.x, seat.position.y));
                        ui.label(format!("Radius: {:.2}", seat.radius));
                        ui.label(format!("Source Type: {:?}", seat.source_type));

                        if ui.button("Select").clicked() {
                            // 对于座椅，可以选择但不分配材质
                        }
                    }
                }
                ElementSelection::EnhancedSeat(index) => {
                    if let Some(seat) = self.enhanced_detected_seats.get(*index) {
                        ui.label(format!("Enhanced Seat #{}", index));
                        ui.label(format!("Position: ({:.2}, {:.2})", seat.position.x, seat.position.y));
                        ui.label(format!("Radius: {:.2}", seat.radius));
                        ui.label(format!("Type: {}", seat.seat_type));
                        ui.label(format!("Confidence: {:.2}", seat.confidence));

                        let pattern_name = match seat.layout_pattern {
                            LayoutPattern::Linear => "Linear",
                            LayoutPattern::Circular => "Circular",
                            LayoutPattern::Grid => "Grid",
                            LayoutPattern::Cluster => "Cluster",
                            LayoutPattern::UShape => "U-Shape",
                            LayoutPattern::TShape => "T-Shape",
                            LayoutPattern::Radial => "Radial",
                            LayoutPattern::Random => "Random",
                        };
                        ui.label(format!("Layout Pattern: {}", pattern_name));

                        if let Some(ref group_id) = seat.group_id {
                            ui.label(format!("Group: {}", group_id));
                        }

                        if ui.button("Select").clicked() {
                            // 对于增强型座椅，可以选择但不分配材质
                        }
                    }
                }
            }
        }

        // Reset selection button
        if ui.button("Clear Selection").clicked() {
            self.selected_element = None;
            // 清除选择时不关闭弹窗（保留用户正在编辑的状态）
            // self.show_material_dialog = false;
        }

        // Gap detection controls
        ui.separator();
        ui.heading("Gap Detection");

        if ui.button("Detect Gaps").clicked() {
            self.detected_gaps = self.gap_detector.detect_gaps(&self.detector.convex_boundary);
            self.gap_detection_active = !self.detected_gaps.is_empty();
            self.show_gaps = self.gap_detection_active;
        }

        if ui.button("Repair Gaps").clicked() {
            let repaired_boundary = self.gap_detector.repair_gaps(self.detector.convex_boundary.clone());
            self.detector.convex_boundary = repaired_boundary;
            // Re-detect gaps after repair
            self.detected_gaps = self.gap_detector.detect_gaps(&self.detector.convex_boundary);
            self.gap_detection_active = !self.detected_gaps.is_empty();
            self.show_gaps = self.gap_detection_active;
        }

        ui.checkbox(&mut self.show_gaps, "Show Detected Gaps");

        // Show gap detection results
        if self.gap_detection_active {
            ui.label(format!("Detected {} gaps", self.detected_gaps.len()));

            if !self.detected_gaps.is_empty() {
                ui.collapsing("Gap Details", |ui| {
                    for (i, gap) in self.detected_gaps.iter().enumerate() {
                        ui.label(format!("Gap {}: Distance {:.2}, Type: {:?}",
                                         i, gap.distance, gap.gap_type));
                    }
                });
            }
        }

        // Validation controls
        ui.separator();
        ui.heading("Geometry Validation");

        if ui.button("Run Validation").clicked() {
            // Create a BoundaryResult from the current detector data
            use crate::algorithms::boundary_generator::BoundaryResult;
            let boundary_result = BoundaryResult {
                outer_boundary: self.detector.convex_boundary.clone(),
                holes: vec![], // 简单起见，暂时不处理孔洞
                statistics: crate::algorithms::boundary_generator::BoundaryStatistics {
                    total_loops_found: 1,
                    outer_boundary_points: self.detector.convex_boundary.len(),
                    total_holes: 0,
                    total_hole_points: 0,
                },
            };

            self.validation_result = Some(GeometricValidator::validate_geometric_consistency(&boundary_result));
            self.quality_report = Some(GeometricValidator::evaluate_data_quality(&boundary_result));
            self.validation_active = true;
            self.show_validation = true;
        }

        ui.checkbox(&mut self.show_validation, "Show Validation Results");

        // Show validation results
        if self.validation_active {
            if let Some(ref result) = self.validation_result {
                ui.label(format!("Validation: {}", if result.is_valid { "PASSED" } else { "FAILED" }));

                if !result.issues.is_empty() {
                    ui.collapsing("Issues Found", |ui| {
                        for (i, issue) in result.issues.iter().enumerate() {
                            match issue {
                                crate::validation::geometric_validator::ValidationIssue::OpenBoundary { boundary_type, points_count } => {
                                    ui.label(format!("Issue {}: Open boundary ({} points) - {:?}", i, points_count, boundary_type));
                                },
                                crate::validation::geometric_validator::ValidationIssue::SelfIntersectingBoundary { boundary_type } => {
                                    ui.label(format!("Issue {}: Self-intersecting boundary - {:?}", i, boundary_type));
                                },
                                crate::validation::geometric_validator::ValidationIssue::WrongOrientation { boundary_type } => {
                                    ui.label(format!("Issue {}: Wrong orientation - {:?}", i, boundary_type));
                                },
                                crate::validation::geometric_validator::ValidationIssue::TooSmallArea { boundary_type, area } => {
                                    ui.label(format!("Issue {}: Too small area ({:.2}) - {:?}", i, area, boundary_type));
                                },
                            }
                        }
                    });
                }
            }

            if let Some(ref quality) = self.quality_report {
                ui.label(format!("Quality Score: {:.2}/100", quality.overall_score));

                ui.collapsing("Quality Factors", |ui| {
                    for (i, factor) in quality.factors.iter().enumerate() {
                        match factor {
                            crate::validation::geometric_validator::QualityFactor::BoundarySmoothness { boundary_type, score } => {
                                ui.label(format!("Factor {}: Smoothness for {:?}: {:.2}", i, boundary_type, score));
                            },
                            crate::validation::geometric_validator::QualityFactor::BoundaryDensity { boundary_type, score } => {
                                ui.label(format!("Factor {}: Density for {:?}: {:.2}", i, boundary_type, score));
                            },
                        }
                    }
                });

                match &quality.recommendation {
                    crate::validation::geometric_validator::QualityRecommendation::Excellent(msg) |
                    crate::validation::geometric_validator::QualityRecommendation::Good(msg) |
                    crate::validation::geometric_validator::QualityRecommendation::Fair(msg) |
                    crate::validation::geometric_validator::QualityRecommendation::Poor(msg) => {
                        ui.label(format!("Recommendation: {}", msg));
                    }
                }
            }
        }

        // Boundary generation controls
        ui.separator();
        ui.heading("Boundary Generation");

        // 显示边界生成控制
        self.boundary_generation_ui.show_controls(ui);

        // 如果点击了生成边界按钮
        if ui.button("Generate Boundaries from DXF").clicked() {
            if let Some(ref dxf_data) = self.dxf_data {
                let boundary_result = self.boundary_generation_ui.generate_boundaries(dxf_data);

                // 构建拓扑图并更新到边界生成UI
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

                // 添加圆弧到拓扑图（简化处理，仅添加起点和终点）
                for arc in &dxf_data.arcs {
                    let start_angle_rad = arc.start_angle.to_radians();
                    let end_angle_rad = arc.end_angle.to_radians();

                    let start_point = DVec2::new(
                        arc.center[0] + arc.radius * start_angle_rad.cos(),
                        arc.center[1] + arc.radius * start_angle_rad.sin(),
                    );

                    let end_point = DVec2::new(
                        arc.center[0] + arc.radius * end_angle_rad.cos(),
                        arc.center[1] + arc.radius * end_angle_rad.sin(),
                    );

                    topology.add_edge(start_point, end_point, arc.layer.clone());
                }

                // 更新边界生成UI中的拓扑图
                self.boundary_generation_ui.update_topology(topology);

                // 将生成的边界更新到detector中
                self.detector.convex_boundary = boundary_result.outer_boundary.clone();
            }
        }

        // Door detection controls
        ui.separator();
        ui.heading("Door Detection");

        ui.horizontal(|ui| {
            ui.label("Min Width:");
            ui.add(egui::DragValue::new(&mut self.door_size_min_width).speed(1.0).suffix("mm"));
            ui.label("Max Width:");
            ui.add(egui::DragValue::new(&mut self.door_size_max_width).speed(1.0).suffix("mm"));
        });

        ui.horizontal(|ui| {
            ui.label("Min Height:");
            ui.add(egui::DragValue::new(&mut self.door_size_min_height).speed(1.0).suffix("mm"));
            ui.label("Max Height:");
            ui.add(egui::DragValue::new(&mut self.door_size_max_height).speed(1.0).suffix("mm"));
        });

        if ui.button("Update Door Size Range").clicked() {
            // 更新门检测器的尺寸范围
            // 注意：这里我们只是更新本地参数，实际的检测器参数需要在检测时使用
        }

        if ui.button("Detect Doors").clicked() {
            // 使用异步处理来避免UI阻塞
            let dxf_data_clone = self.dxf_data.clone();
            let ctx = ui.ctx().clone();

            std::thread::spawn(move || {
                let doors = Self::detect_doors_from_dxf_data_static(&dxf_data_clone);

                // 通知主线程更新UI
                ctx.request_repaint();

                // 在实际应用中，我们需要一种机制将结果传回主线程
                // 这里我们只是触发重绘，实际的门数据会在主线程中重新计算
            });

            // 同步执行（在实际应用中，这将是异步的，但为了保持数据一致性，我们暂时同步）
            self.detected_doors = self.detect_doors_from_dxf_data(&self.dxf_data);
            self.door_detection_active = !self.detected_doors.is_empty();
            self.show_doors = self.door_detection_active;
        }

        ui.checkbox(&mut self.show_doors, "Show Detected Doors");

        // Show door detection results
        if self.door_detection_active {
            ui.label(format!("Detected {} doors", self.detected_doors.len()));

            if !self.detected_doors.is_empty() {
                ui.collapsing("Door Details", |ui| {
                    for (i, door) in self.detected_doors.iter().enumerate() {
                        ui.label(format!("Door {}: Position({:.2}, {:.2}), Size({:.2}x{:.2}), Layer: {}, Confidence: {:.2}",
                                         i, door.x, door.y, door.width, door.height, door.layer, door.confidence));
                    }
                });
            }
        }

        // Seating detection controls
        ui.separator();
        ui.heading("Seating Detection");

        if ui.button("Detect Standard Seats").clicked() {
            if let Some(ref dxf_data) = self.dxf_data {
                // Load the component mapping file
                let mapping_path = "building_components_mapping.json";

                match self.seat_recognition_strategy.recognize_seats_from_analysis(dxf_data, mapping_path) {
                    Ok(seats) => {
                        self.detected_seats = seats;
                        self.seating_recognition_active = !self.detected_seats.is_empty();
                        self.show_seats = self.seating_recognition_active;
                    }
                    Err(e) => {
                        eprintln!("Error detecting seats: {}", e);
                        // 尝试使用默认策略进行识别
                        let default_strategy = RecognitionStrategy::LayerBased {
                            layer_keywords: vec![
                                "seat".to_string(),
                                "chair".to_string(),
                                "furniture".to_string(),
                                "furn".to_string(),
                                "sofa".to_string(),
                                "stool".to_string(),
                                "bench".to_string(),
                                "armchair".to_string(),
                                "couch".to_string(),
                                "recliner".to_string(),
                                "ottoman".to_string(),
                                "barstool".to_string(),
                                "dining".to_string(),
                                "desk".to_string(),
                                "office".to_string(),
                                "meeting".to_string(),
                                "conference".to_string(),
                                "waiting".to_string(),
                                "lobby".to_string(),
                                "reception".to_string(),
                                "cafeteria".to_string(),
                                "auditorium".to_string(),
                                "theater".to_string(),
                                "cinema".to_string(),
                                "classroom".to_string(),
                                "training".to_string(),
                                "workstation".to_string(),
                                "ergonomic".to_string(),
                                "swivel".to_string(),
                                "executive".to_string(),
                                "manager".to_string(),
                                "visitor".to_string(),
                                "highback".to_string(),
                                "lowback".to_string(),
                                "side".to_string(),
                                "accent".to_string(),
                                "lounge".to_string(),
                                "loveseat".to_string(),
                                "sectional".to_string(),
                                "daybed".to_string(),
                                "chaise".to_string(),
                                "rocking".to_string(),
                                "folding".to_string(),
                                "stacking".to_string(),
                                "plastic".to_string(),
                                "wooden".to_string(),
                                "metal".to_string(),
                                "leather".to_string(),
                                "fabric".to_string(),
                                "upholstered".to_string(),
                                "mesh".to_string(),
                                "task".to_string(),
                                "kneeling".to_string(),
                                "kitchen".to_string(),
                                "bar".to_string(),
                                "banquet".to_string(),
                                "ceremonial".to_string(),
                                "throne".to_string(),
                                "wheel".to_string(),
                                "ergo".to_string(),
                                "sit-stand".to_string(),
                                "standing".to_string(),
                                "perching".to_string(),
                                "saddle".to_string(),
                                "sitting".to_string(),
                                "seating".to_string(),
                                "fixture".to_string(),
                                "fitout".to_string(),
                            ]
                        };

                        if let Ok(seats) = default_strategy.recognize_seats_from_analysis(dxf_data, mapping_path) {
                            self.detected_seats = seats;
                            self.seating_recognition_active = !self.detected_seats.is_empty();
                            self.show_seats = self.seating_recognition_active;
                        }
                    }
                }
            }
        }

        if ui.button("Detect Enhanced Seats").clicked() {
            if let Some(ref dxf_data) = self.dxf_data {
                // Load the component mapping file
                let mapping_path = "building_components_mapping.json";

                match self.enhanced_seat_detector.detect_seats_from_analysis(dxf_data, mapping_path) {
                    Ok(seats) => {
                        self.enhanced_detected_seats = seats;
                        self.seating_recognition_active = !self.enhanced_detected_seats.is_empty();
                        self.show_enhanced_seats = self.seating_recognition_active;
                    }
                    Err(e) => {
                        eprintln!("Error detecting enhanced seats: {}", e);
                    }
                }
            }
        }

        ui.checkbox(&mut self.show_seats, "Show Standard Seats");
        ui.checkbox(&mut self.show_enhanced_seats, "Show Enhanced Seats");

        // Show seating detection results
        if self.seating_recognition_active {
            ui.label(format!("Detected {} standard seats", self.detected_seats.len()));
            ui.label(format!("Detected {} enhanced seats", self.enhanced_detected_seats.len()));

            if !self.detected_seats.is_empty() {
                ui.collapsing("Standard Seat Details", |ui| {
                    for (i, seat) in self.detected_seats.iter().enumerate() {
                        ui.label(format!("Seat {}: Position({:.2}, {:.2}), Radius: {:.2}, Type: {:?}",
                                         i, seat.position.x, seat.position.y, seat.radius, seat.source_type));
                    }
                });
            }

            if !self.enhanced_detected_seats.is_empty() {
                ui.collapsing("Enhanced Seat Details", |ui| {
                    for (i, seat) in self.enhanced_detected_seats.iter().enumerate() {
                        ui.label(format!("Enhanced Seat {}: Position({:.2}, {:.2}), Radius: {:.2}, Type: {}, Confidence: {:.2}, Pattern: {:?}",
                                         i, seat.position.x, seat.position.y, seat.radius, seat.seat_type, seat.confidence, seat.layout_pattern));
                    }
                });
            }
        }

        // Batch processing controls
        ui.separator();
        ui.heading("Batch Processing");

        if ui.button("Batch Process Files").clicked() {
            // 在实际应用中，这里会打开文件选择对话框并处理多个文件
            // 为了演示目的，我们只显示一个消息
            use rfd::FileDialog;
            if let Some(paths) = FileDialog::new()
                .add_filter("CAD files", &["dxf", "pdf", "dwg"])
                .add_filter("DXF files", &["dxf"])
                .pick_files() {

                // 这里可以实现批量处理逻辑
                std::thread::spawn(move || {
                    for path in &paths {
                        let path_str = path.to_string_lossy().to_string();
                        println!("Processing file: {}", path_str);
                        // 实际的处理逻辑会在这里
                    }
                });
            }
        }

        // Show all elements list
        ui.separator();
        ui.heading("Element List");

        ui.collapsing("Wall List", |ui| {
            for (i, wall) in self.detector.walls.iter().enumerate() {
                let material = wall.material.as_deref().unwrap_or("Unassigned");
                if ui.selectable_label(self.selected_element == Some(ElementSelection::Wall(i)),
                                      format!("{}: {} (Material: {})", i, wall.layer, material)).clicked() {
                    self.selected_element = Some(ElementSelection::Wall(i));
                }
            }
        });

        ui.collapsing("Column List", |ui| {
            for (i, column) in self.detector.columns.iter().enumerate() {
                let material = column.material.as_deref().unwrap_or("Unassigned");
                if ui.selectable_label(self.selected_element == Some(ElementSelection::Column(i)),
                                      format!("{}: {} (Material: {})", i, column.layer, material)).clicked() {
                    self.selected_element = Some(ElementSelection::Column(i));
                }
            }
        });

        // 显示其他实体列表
        if let Some(dxf_data) = &self.dxf_data {
            ui.collapsing("Line List", |ui| {
                for (i, line) in dxf_data.lines.iter().enumerate() {
                    if ui.selectable_label(self.selected_element == Some(ElementSelection::Line(i)),
                                          format!("{}: {} (Start: {:.2}, {:.2})", i, line.layer, line.start[0], line.start[1])).clicked() {
                        self.selected_element = Some(ElementSelection::Line(i));
                    }
                }
            });

            ui.collapsing("Circle List", |ui| {
                for (i, circle) in dxf_data.circles.iter().enumerate() {
                    if ui.selectable_label(self.selected_element == Some(ElementSelection::Circle(i)),
                                          format!("{}: {} (R: {:.2})", i, circle.layer, circle.radius)).clicked() {
                        self.selected_element = Some(ElementSelection::Circle(i));
                    }
                }
            });

            ui.collapsing("Arc List", |ui| {
                for (i, arc) in dxf_data.arcs.iter().enumerate() {
                    if ui.selectable_label(self.selected_element == Some(ElementSelection::Arc(i)),
                                          format!("{}: {} (R: {:.2})", i, arc.layer, arc.radius)).clicked() {
                        self.selected_element = Some(ElementSelection::Arc(i));
                    }
                }
            });

            ui.collapsing("Text List", |ui| {
                for (i, text) in dxf_data.texts.iter().enumerate() {
                    if ui.selectable_label(self.selected_element == Some(ElementSelection::Text(i)),
                                          format!("{}: {} ({})", i, text.layer, text.content)).clicked() {
                        self.selected_element = Some(ElementSelection::Text(i));
                    }
                }
            });

            // Note: There is no points field in DxfAnalysisData, so this section is not applicable
            // If points are added later, they would be handled here
        }

        // 显示座椅列表
        if self.seating_recognition_active {
            ui.collapsing("Standard Seat List", |ui| {
                for (i, seat) in self.detected_seats.iter().enumerate() {
                    if ui.selectable_label(self.selected_element == Some(ElementSelection::Seat(i)),
                                          format!("{}: Position({:.2}, {:.2}), Radius: {:.2}, Type: {:?}",
                                                  i, seat.position.x, seat.position.y, seat.radius, seat.source_type)).clicked() {
                        self.selected_element = Some(ElementSelection::Seat(i));
                    }
                }
            });

            ui.collapsing("Enhanced Seat List", |ui| {
                for (i, seat) in self.enhanced_detected_seats.iter().enumerate() {
                    let pattern_name = match seat.layout_pattern {
                        LayoutPattern::Linear => "Linear",
                        LayoutPattern::Circular => "Circular",
                        LayoutPattern::Grid => "Grid",
                        LayoutPattern::Cluster => "Cluster",
                        LayoutPattern::UShape => "U-Shape",
                        LayoutPattern::TShape => "T-Shape",
                        LayoutPattern::Radial => "Radial",
                        LayoutPattern::Random => "Random",
                    };
                    if ui.selectable_label(self.selected_element == Some(ElementSelection::EnhancedSeat(i)),
                                          format!("{}: Pos({:.2}, {:.2}), R:{:.2}, Type:{}, Conf:{:.2}, Patt:{}",
                                                  i, seat.position.x, seat.position.y, seat.radius, seat.seat_type.chars().take(10).collect::<String>(), seat.confidence, pattern_name)).clicked() {
                        self.selected_element = Some(ElementSelection::EnhancedSeat(i));
                    }
                }
            });
        }
    }); // 结束滚动区域
    }

    /// Show drawing canvas
    fn show_canvas(&mut self, ui: &mut Ui) {
        let (response, painter) = ui.allocate_painter(ui.available_size_before_wrap(), Sense::click_and_drag());

        // Handle keyboard shortcuts
        self.handle_keyboard_shortcuts(ui.ctx());

        // Handle zoom and pan
        self.handle_zoom_and_pan(&response);

        // Handle element selection on canvas
        self.handle_canvas_selection(&response);

        // If an element is selected but the material dialog isn't showing, show it
        // But only if the dialog wasn't just closed by user action
        if self.selected_element.is_some() && !self.show_material_dialog && !self.dialog_closed_by_user {
            // Update current material input
            if let Some(ref selection) = self.selected_element {
                match selection {
                    ElementSelection::Wall(index) => {
                        if let Some(wall) = self.detector.walls.get(*index) {
                            if let Some(material) = &wall.material {
                                self.current_material = material.clone();
                            } else {
                                self.current_material = String::new();
                            }
                        }
                    },
                    ElementSelection::Column(index) => {
                        if let Some(column) = self.detector.columns.get(*index) {
                            if let Some(material) = &column.material {
                                self.current_material = material.clone();
                            } else {
                                self.current_material = String::new();
                            }
                        }
                    }
                    ElementSelection::Line(_) | ElementSelection::Circle(_) | ElementSelection::Arc(_) |
                    ElementSelection::Text(_) | ElementSelection::Point(_) | ElementSelection::Seat(_) |
                    ElementSelection::EnhancedSeat(_) => {
                        // 对于其他实体类型，不设置材质
                    }
                }
            }
            self.show_material_dialog = true;
            self.dialog_closed_by_user = false; // Reset the flag when showing dialog
        }

        // Calculate canvas rectangle
        let rect = response.rect;

        // First, draw all raw DXF entities (standard CAD rendering)
        if let Some(dxf_data) = &self.dxf_data {
            self.draw_lines(&painter, rect, dxf_data);
            self.draw_circles(&painter, rect, dxf_data);
            self.draw_arcs(&painter, rect, dxf_data);
            self.draw_texts(&painter, rect, dxf_data);
            self.draw_polylines(&painter, rect, dxf_data);  // 添加多段线绘制
            self.draw_splines(&painter, rect, dxf_data);    // 添加样条曲线绘制
            self.draw_ellipses(&painter, rect, dxf_data);   // 添加椭圆绘制
            self.draw_hatches(&painter, rect, dxf_data);    // 添加填充绘制
            self.draw_points(&painter, rect, dxf_data);
        }

        // Then, draw detected elements on top (walls, columns, etc.)
        // Draw convex hull boundary
        self.draw_convex_boundary(&painter, rect);

        // Draw walls
        self.draw_walls(&painter, rect);

        // Draw columns
        self.draw_columns(&painter, rect);

        // Draw doors if enabled
        if self.show_doors && self.door_detection_active {
            self.draw_doors(&painter, rect);
        }

        // Draw seats if enabled
        if self.show_seats && self.seating_recognition_active {
            self.draw_seats(&painter, rect);
        }

        // Draw enhanced seats if enabled
        if self.show_enhanced_seats && self.seating_recognition_active {
            self.draw_enhanced_seats(&painter, rect);
        }

        // Draw axes
        self.draw_axes(&painter, rect);

        // Handle mouse clicks for interactive modes (like edge tracing and lasso selection)
        if response.clicked() {
            // Check if we're in edge tracing mode
            if self.boundary_generation_ui.get_interaction_mode() == &crate::visualization::boundary_generation_ui::InteractionMode::EdgeTracing {
                // Pass the click event to the boundary generation UI for edge tracing
                let handled = self.boundary_generation_ui.handle_canvas_click(response.interact_pointer_pos().unwrap(), rect, self.zoom, self.pan_offset);

                if handled {
                    // Event was handled by edge tracing, no need to process other selections
                }
            }
            // Check if we're in lasso selection mode
            else if self.boundary_generation_ui.get_interaction_mode() == &crate::visualization::boundary_generation_ui::InteractionMode::LassoSelection {
                // Pass the click event to the boundary generation UI for lasso selection
                let handled = self.boundary_generation_ui.handle_lasso_selection(response.interact_pointer_pos().unwrap(), rect, self.zoom, self.pan_offset);

                if handled {
                    // Event was handled by lasso selection
                }
            }
        }

        // Handle mouse release for lasso selection
        if response.secondary_clicked() || (response.drag_released() && response.drag_started()) {
            // Check if we're in lasso selection mode
            if self.boundary_generation_ui.get_interaction_mode() == &crate::visualization::boundary_generation_ui::InteractionMode::LassoSelection {
                // Pass the release event to the boundary generation UI for completing lasso selection
                let handled = self.boundary_generation_ui.handle_lasso_release(response.interact_pointer_pos().unwrap(), rect, self.zoom, self.pan_offset);

                if handled {
                    // Event was handled by lasso selection
                }
            }
        }

        // Change cursor to pointing hand when hovering over elements
        if response.hovered() {
            let canvas_rect = response.rect;

            // Convert screen coordinates to world coordinates
            let (min_x, max_x, min_y, max_y) = self.get_bounds();
            let scale_x = canvas_rect.width() / (max_x - min_x).max(1.0) as f32 * self.zoom;
            let scale_y = canvas_rect.height() / (max_y - min_y).max(1.0) as f32 * self.zoom;
            let scale = scale_x.min(scale_y);

            let offset_x = canvas_rect.left() + (canvas_rect.width() - (max_x - min_x) as f32 * scale) / 2.0 + self.pan_offset.x;
            let offset_y = canvas_rect.top() + (canvas_rect.height() - (max_y - min_y) as f32 * scale) / 2.0 + self.pan_offset.y;

            if let Some(mouse_pos) = response.hover_pos() {
                let world_x = (mouse_pos.x - offset_x) / scale + min_x as f32;
                let world_y = (mouse_pos.y - offset_y) / scale + min_y as f32;

                let mouse_world_pos = DVec2::new(world_x as f64, world_y as f64);

                // Check if mouse is near any wall
                for wall in &self.detector.walls {
                    let dist = self.distance_to_line_segment(mouse_world_pos, wall.start, wall.end);
                    if dist < 50.0 / self.zoom as f64 { // Increased tolerance for hover detection
                        ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
                        break;
                    }
                }

                // Check if mouse is near any column
                for column in &self.detector.columns {
                    let dist = (mouse_world_pos - column.center).length();
                    if dist <= column.radius + 30.0 / self.zoom as f64 { // Increased tolerance for hover detection
                        ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
                        break;
                    }
                }

                // Check if mouse is near any line entity
                if let Some(dxf_data) = &self.dxf_data {
                    for line in &dxf_data.lines {
                        let dist = self.distance_to_line_segment_array(mouse_world_pos, line.start, line.end);
                        if dist < 50.0 / self.zoom as f64 {
                            ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
                            break;
                        }
                    }

                    // Check if mouse is near any circle entity
                    for circle in &dxf_data.circles {
                        let dist = (mouse_world_pos - DVec2::from(circle.center)).length();
                        if (dist - circle.radius).abs() < 30.0 / self.zoom as f64 {
                            ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
                            break;
                        }
                    }

                    // Check if mouse is near any arc entity
                    for arc in &dxf_data.arcs {
                        let dist = (mouse_world_pos - DVec2::from(arc.center)).length();
                        if (dist - arc.radius).abs() < 30.0 / self.zoom as f64 {
                            // Additional check to see if the point is within the arc angle range
                            let angle = (mouse_world_pos.y - arc.center[1]).atan2(mouse_world_pos.x - arc.center[0]);
                            let start_angle = arc.start_angle.to_radians();
                            let end_angle = arc.end_angle.to_radians();

                            let is_in_angle_range = if start_angle <= end_angle {
                                angle >= start_angle && angle <= end_angle
                            } else {
                                angle >= start_angle || angle <= end_angle
                            };

                            if is_in_angle_range {
                                ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
                                break;
                            }
                        }
                    }

                    // Note: There is no points field in DxfAnalysisData, so this section is not applicable
                    // If points are added later, they would be handled here
                }
            }

            // Check if mouse is near any seat
            if let Some(mouse_pos) = response.hover_pos() {
                let world_x = (mouse_pos.x - offset_x) / scale + min_x as f32;
                let world_y = (mouse_pos.y - offset_y) / scale + min_y as f32;
                let mouse_world_pos = DVec2::new(world_x as f64, world_y as f64);

                for seat in &self.detected_seats {
                    let dist = (mouse_world_pos - seat.position).length();
                    if dist <= seat.radius + 30.0 / self.zoom as f64 {
                        ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
                        break;
                    }
                }

                // Check if mouse is near any enhanced seat
                for seat in &self.enhanced_detected_seats {
                    let dist = (mouse_world_pos - seat.position).length();
                    if dist <= seat.radius + 30.0 / self.zoom as f64 {
                        ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
                        break;
                    }
                }
            }
        }
    }

    /// Handle element selection on canvas
    fn handle_canvas_selection(&mut self, response: &Response) {
        if response.clicked() {
            let click_pos = response.interact_pointer_pos().unwrap();
            let canvas_rect = response.rect;

            // Convert screen coordinates to world coordinates
            let (min_x, max_x, min_y, max_y) = self.get_bounds();
            let scale_x = canvas_rect.width() / (max_x - min_x).max(1.0) as f32 * self.zoom;
            let scale_y = canvas_rect.height() / (max_y - min_y).max(1.0) as f32 * self.zoom;
            let scale = scale_x.min(scale_y);

            let offset_x = canvas_rect.left() + (canvas_rect.width() - (max_x - min_x) as f32 * scale) / 2.0 + self.pan_offset.x;
            let offset_y = canvas_rect.top() + (canvas_rect.height() - (max_y - min_y) as f32 * scale) / 2.0 + self.pan_offset.y;

            let world_x = (click_pos.x - offset_x) / scale + min_x as f32;
            let world_y = (click_pos.y - offset_y) / scale + min_y as f32;

            let click_world_pos = DVec2::new(world_x as f64, world_y as f64);

            // Check if clicked near a wall
            for (i, wall) in self.detector.walls.iter().enumerate() {
                // Calculate distance from point to line segment
                let dist = self.distance_to_line_segment(click_world_pos, wall.start, wall.end);
                // Increased tolerance significantly to make clicking easier
                if dist < 50.0 / self.zoom as f64 { // Tolerance inversely proportional to zoom level
                    self.selected_element = Some(ElementSelection::Wall(i));
                    // Set up material dialog
                    if let Some(material) = &wall.material {
                        self.current_material = material.clone();
                    } else {
                        self.current_material = String::new();
                    }
                    self.show_material_dialog = true; // 点击元素时打开弹窗，不主动关闭
                    return; // Found a wall, stop searching
                }
            }

            // Check if clicked near a column
            for (i, column) in self.detector.columns.iter().enumerate() {
                let dist = (click_world_pos - column.center).length();
                // Increased tolerance significantly to make clicking easier
                if dist <= column.radius + 30.0 / self.zoom as f64 { // Tolerance inversely proportional to zoom level
                    self.selected_element = Some(ElementSelection::Column(i));
                    // Set up material dialog
                    if let Some(material) = &column.material {
                        self.current_material = material.clone();
                    } else {
                        self.current_material = String::new();
                    }
                    self.show_material_dialog = true; // 点击元素时打开弹窗，不主动关闭
                    return; // Found a column, stop searching
                }
            }

            // Check if clicked near other DXF entities
            if let Some(dxf_data) = &self.dxf_data {
                // Check if clicked near a line entity
                for (i, line) in dxf_data.lines.iter().enumerate() {
                    let dist = self.distance_to_line_segment_array(click_world_pos, line.start, line.end);
                    if dist < 50.0 / self.zoom as f64 {
                        self.selected_element = Some(ElementSelection::Line(i));
                        self.show_material_dialog = false; // 不为普通线条打开材质对话框
                        return; // Found a line, stop searching
                    }
                }

                // Check if clicked near a circle entity
                for (i, circle) in dxf_data.circles.iter().enumerate() {
                    let dist = (click_world_pos - DVec2::from(circle.center)).length();
                    if (dist - circle.radius).abs() < 30.0 / self.zoom as f64 {
                        self.selected_element = Some(ElementSelection::Circle(i));
                        self.show_material_dialog = false; // 不为圆打开材质对话框
                        return; // Found a circle, stop searching
                    }
                }

                // Check if clicked near an arc entity
                for (i, arc) in dxf_data.arcs.iter().enumerate() {
                    let dist = (click_world_pos - DVec2::from(arc.center)).length();
                    if (dist - arc.radius).abs() < 30.0 / self.zoom as f64 {
                        // Additional check to see if the point is within the arc angle range
                        let angle = (click_world_pos.y - arc.center[1]).atan2(click_world_pos.x - arc.center[0]);
                        let start_angle = arc.start_angle.to_radians();
                        let end_angle = arc.end_angle.to_radians();

                        let is_in_angle_range = if start_angle <= end_angle {
                            angle >= start_angle && angle <= end_angle
                        } else {
                            angle >= start_angle || angle <= end_angle
                        };

                        if is_in_angle_range {
                            self.selected_element = Some(ElementSelection::Arc(i));
                            self.show_material_dialog = false; // 不为弧形打开材质对话框
                            return; // Found an arc, stop searching
                        }
                    }
                }

                // Check if clicked near a text entity
                for (i, text) in dxf_data.texts.iter().enumerate() {
                    let dist = (click_world_pos - DVec2::from(text.insert)).length();
                    if dist < 50.0 / self.zoom as f64 {
                        self.selected_element = Some(ElementSelection::Text(i));
                        self.show_material_dialog = false; // 不为文本打开材质对话框
                        return; // Found a text, stop searching
                    }
                }

                // Note: There is no points field in DxfAnalysisData, so this section is not applicable
                // If points are added later, they would be handled here
            }

            // Check if clicked near a seat
            for (i, seat) in self.detected_seats.iter().enumerate() {
                let dist = (click_world_pos - seat.position).length();
                // Increased tolerance significantly to make clicking easier
                if dist <= seat.radius + 30.0 / self.zoom as f64 { // Tolerance inversely proportional to zoom level
                    self.selected_element = Some(ElementSelection::Seat(i));
                    self.show_material_dialog = false; // 不为座椅打开材质对话框（可选）
                    return; // Found a seat, stop searching
                }
            }

            // Check if clicked near an enhanced seat
            for (i, seat) in self.enhanced_detected_seats.iter().enumerate() {
                let dist = (click_world_pos - seat.position).length();
                // Increased tolerance significantly to make clicking easier
                if dist <= seat.radius + 30.0 / self.zoom as f64 { // Tolerance inversely proportional to zoom level
                    self.selected_element = Some(ElementSelection::EnhancedSeat(i));
                    self.show_material_dialog = false; // 不为增强型座椅打开材质对话框（可选）
                    return; // Found an enhanced seat, stop searching
                }
            }

            // 点击非元素区域时：保留弹窗（如果已打开），仅清除选择
            self.selected_element = None;
            // 关键：移除「关闭弹窗」的逻辑，弹窗仅由自身按钮/X按钮关闭
            // self.show_material_dialog = false;
        }
    }

    /// Draw lines from DXF data
    fn draw_lines(&self, painter: &egui::Painter, canvas_rect: Rect, dxf_data: &DxfAnalysisData) {
        let (min_x, max_x, min_y, max_y) = self.get_bounds();
        let scale_x = canvas_rect.width() / (max_x - min_x).max(1.0) as f32 * self.zoom;
        let scale_y = canvas_rect.height() / (max_y - min_y).max(1.0) as f32 * self.zoom;
        let scale = scale_x.min(scale_y);

        let offset_x = canvas_rect.left() + (canvas_rect.width() - (max_x - min_x) as f32 * scale) / 2.0 + self.pan_offset.x;
        let offset_y = canvas_rect.top() + (canvas_rect.height() - (max_y - min_y) as f32 * scale) / 2.0 + self.pan_offset.y;

        // Pre-calculate selected line indices for faster lookup
        let selected_line_idx = if let Some(ElementSelection::Line(idx)) = self.selected_element {
            Some(idx)
        } else {
            None
        };

        for (i, line) in dxf_data.lines.iter().enumerate() {
            let start_x = offset_x + (line.start[0] - min_x) as f32 * scale;
            let start_y = offset_y + (line.start[1] - min_y) as f32 * scale;
            let end_x = offset_x + (line.end[0] - min_x) as f32 * scale;
            let end_y = offset_y + (line.end[1] - min_y) as f32 * scale;

            let stroke = if Some(i) == selected_line_idx {
                Stroke::new(3.0, Color32::YELLOW) // Selected lines in yellow with thicker line
            } else {
                Stroke::new(1.0, Color32::LIGHT_GRAY) // Other lines in light gray
            };

            painter.line_segment([Pos2::new(start_x, start_y), Pos2::new(end_x, end_y)], stroke);
        }
    }

    /// Draw circles from DXF data
    fn draw_circles(&self, painter: &egui::Painter, canvas_rect: Rect, dxf_data: &DxfAnalysisData) {
        let (min_x, max_x, min_y, max_y) = self.get_bounds();
        let scale_x = canvas_rect.width() / (max_x - min_x).max(1.0) as f32 * self.zoom;
        let scale_y = canvas_rect.height() / (max_y - min_y).max(1.0) as f32 * self.zoom;
        let scale = scale_x.min(scale_y);

        let offset_x = canvas_rect.left() + (canvas_rect.width() - (max_x - min_x) as f32 * scale) / 2.0 + self.pan_offset.x;
        let offset_y = canvas_rect.top() + (canvas_rect.height() - (max_y - min_y) as f32 * scale) / 2.0 + self.pan_offset.y;

        // Pre-calculate selected circle indices for faster lookup
        let selected_circle_idx = if let Some(ElementSelection::Circle(idx)) = self.selected_element {
            Some(idx)
        } else {
            None
        };

        for (i, circle) in dxf_data.circles.iter().enumerate() {
            let center_x = offset_x + (circle.center[0] - min_x) as f32 * scale;
            let center_y = offset_y + (circle.center[1] - min_y) as f32 * scale;

            // Calculate circle radius on screen
            let screen_radius = (circle.radius * scale as f64) as f32;
            let screen_radius = screen_radius.max(2.0); // Minimum display radius

            let fill_color = if Some(i) == selected_circle_idx {
                Color32::YELLOW.gamma_multiply(0.3) // Selected circles in semi-transparent yellow
            } else {
                Color32::LIGHT_BLUE.gamma_multiply(0.2) // Other circles in semi-transparent light blue
            };

            // Draw filled circle
            painter.circle_filled(Pos2::new(center_x, center_y), screen_radius, fill_color);

            // Draw border
            let stroke = if Some(i) == selected_circle_idx {
                Stroke::new(2.0, Color32::YELLOW) // Thicker border for selected circles
            } else {
                Stroke::new(1.0, Color32::DARK_GRAY)
            };
            painter.circle_stroke(Pos2::new(center_x, center_y), screen_radius, stroke);
        }
    }

    /// Draw arcs from DXF data
    fn draw_arcs(&self, painter: &egui::Painter, canvas_rect: Rect, dxf_data: &DxfAnalysisData) {
        let (min_x, max_x, min_y, max_y) = self.get_bounds();
        let scale_x = canvas_rect.width() / (max_x - min_x).max(1.0) as f32 * self.zoom;
        let scale_y = canvas_rect.height() / (max_y - min_y).max(1.0) as f32 * self.zoom;
        let scale = scale_x.min(scale_y);

        let offset_x = canvas_rect.left() + (canvas_rect.width() - (max_x - min_x) as f32 * scale) / 2.0 + self.pan_offset.x;
        let offset_y = canvas_rect.top() + (canvas_rect.height() - (max_y - min_y) as f32 * scale) / 2.0 + self.pan_offset.y;

        // Pre-calculate selected arc indices for faster lookup
        let selected_arc_idx = if let Some(ElementSelection::Arc(idx)) = self.selected_element {
            Some(idx)
        } else {
            None
        };

        for (i, arc) in dxf_data.arcs.iter().enumerate() {
            let center_x = offset_x + (arc.center[0] - min_x) as f32 * scale;
            let center_y = offset_y + (arc.center[1] - min_y) as f32 * scale;

            // Calculate arc radius on screen
            let screen_radius = (arc.radius * scale as f64) as f32;
            let screen_radius = screen_radius.max(2.0); // Minimum display radius

            // Generate points along the arc
            let start_angle = arc.start_angle.to_radians() as f32;
            let end_angle = arc.end_angle.to_radians() as f32;

            // Handle angles that cross the 2π boundary
            let angle_diff = if end_angle >= start_angle {
                end_angle - start_angle
            } else {
                end_angle + 2.0 * std::f32::consts::PI - start_angle
            };

            let num_segments = (angle_diff as f64 * screen_radius as f64 / 5.0).max(4.0) as usize; // Adjust resolution based on arc size
            let mut points = Vec::with_capacity(num_segments + 1);

            for j in 0..=num_segments {
                let fraction = j as f32 / num_segments as f32;
                let angle = start_angle + fraction * angle_diff;
                let x = center_x + (angle.cos() as f32) * screen_radius;
                let y = center_y + (angle.sin() as f32) * screen_radius;
                points.push(Pos2::new(x, y));
            }

            let stroke = if Some(i) == selected_arc_idx {
                Stroke::new(3.0, Color32::YELLOW) // Selected arcs in yellow with thicker line
            } else {
                Stroke::new(1.0, Color32::LIGHT_GRAY) // Other arcs in light gray
            };

            painter.add(egui::Shape::line(points, stroke));
        }
    }

    /// Draw texts from DXF data
    fn draw_texts(&self, painter: &egui::Painter, canvas_rect: Rect, dxf_data: &DxfAnalysisData) {
        let (min_x, max_x, min_y, max_y) = self.get_bounds();
        let scale_x = canvas_rect.width() / (max_x - min_x).max(1.0) as f32 * self.zoom;
        let scale_y = canvas_rect.height() / (max_y - min_y).max(1.0) as f32 * self.zoom;
        let scale = scale_x.min(scale_y);

        let offset_x = canvas_rect.left() + (canvas_rect.width() - (max_x - min_x) as f32 * scale) / 2.0 + self.pan_offset.x;
        let offset_y = canvas_rect.top() + (canvas_rect.height() - (max_y - min_y) as f32 * scale) / 2.0 + self.pan_offset.y;

        // Pre-calculate selected text indices for faster lookup
        let selected_text_idx = if let Some(ElementSelection::Text(idx)) = self.selected_element {
            Some(idx)
        } else {
            None
        };

        for (i, text) in dxf_data.texts.iter().enumerate() {
            let pos_x = offset_x + (text.insert[0] - min_x) as f32 * scale;
            let pos_y = offset_y + (text.insert[1] - min_y) as f32 * scale;

            let text_color = if Some(i) == selected_text_idx {
                Color32::YELLOW // Selected text in yellow
            } else {
                Color32::WHITE // Other text in white
            };

            // Draw text background if selected
            if Some(i) == selected_text_idx {
                let font_id = egui::FontId::proportional(14.0);
                let galley = painter.layout_no_wrap(text.content.clone(), font_id, text_color);
                let bg_rect = egui::Rect::from_min_size(
                    Pos2::new(pos_x - 5.0, pos_y - 5.0),
                    egui::Vec2::new(galley.size().x + 10.0, galley.size().y + 10.0)
                );
                painter.rect(bg_rect, 0.0, Color32::DARK_GRAY, Stroke::new(1.0, Color32::YELLOW));
            }

            painter.text(
                Pos2::new(pos_x, pos_y),
                egui::Align2::LEFT_TOP,
                &text.content,
                egui::FontId::proportional(14.0),
                text_color,
            );
        }
    }

    /// Draw points from DXF data
    fn draw_points(&self, painter: &egui::Painter, canvas_rect: Rect, dxf_data: &DxfAnalysisData) {
        let (min_x, max_x, min_y, max_y) = self.get_bounds();
        let scale_x = canvas_rect.width() / (max_x - min_x).max(1.0) as f32 * self.zoom;
        let scale_y = canvas_rect.height() / (max_y - min_y).max(1.0) as f32 * self.zoom;
        let scale = scale_x.min(scale_y);

        let offset_x = canvas_rect.left() + (canvas_rect.width() - (max_x - min_x) as f32 * scale) / 2.0 + self.pan_offset.x;
        let offset_y = canvas_rect.top() + (canvas_rect.height() - (max_y - min_y) as f32 * scale) / 2.0 + self.pan_offset.y;

        // 绘制点实体
        for point in &dxf_data.points {
            let x = (point.position[0] as f32 - min_x as f32) * scale + offset_x;
            let y = (point.position[1] as f32 - min_y as f32) * scale + offset_y;

            // 使用蓝色绘制点
            painter.circle_filled(
                egui::Pos2::new(x, y),
                3.0, // 点的半径
                egui::Color32::BLUE,
            );
        }
    }

    /// Draw polylines from DXF data
    fn draw_polylines(&self, painter: &egui::Painter, canvas_rect: Rect, dxf_data: &DxfAnalysisData) {
        let (min_x, max_x, min_y, max_y) = self.get_bounds();
        let scale_x = canvas_rect.width() / (max_x - min_x).max(1.0) as f32 * self.zoom;
        let scale_y = canvas_rect.height() / (max_y - min_y).max(1.0) as f32 * self.zoom;
        let scale = scale_x.min(scale_y);

        let offset_x = canvas_rect.left() + (canvas_rect.width() - (max_x - min_x) as f32 * scale) / 2.0 + self.pan_offset.x;
        let offset_y = canvas_rect.top() + (canvas_rect.height() - (max_y - min_y) as f32 * scale) / 2.0 + self.pan_offset.y;

        // 绘制多段线实体
        for polyline in &dxf_data.polylines {
            if polyline.points.len() < 2 {
                continue; // 至少需要两个点才能绘制线段
            }

            let mut points = Vec::new();
            for point in &polyline.points {
                let x = (point[0] as f32 - min_x as f32) * scale + offset_x;
                let y = (point[1] as f32 - min_y as f32) * scale + offset_y;
                points.push(egui::Pos2::new(x, y));
            }

            // 使用灰色绘制多段线
            let stroke = egui::Stroke::new(1.0, egui::Color32::GRAY);
            painter.add(egui::Shape::line(points, stroke));
        }
    }

    /// Draw splines from DXF data
    fn draw_splines(&self, painter: &egui::Painter, canvas_rect: Rect, dxf_data: &DxfAnalysisData) {
        let (min_x, max_x, min_y, max_y) = self.get_bounds();
        let scale_x = canvas_rect.width() / (max_x - min_x).max(1.0) as f32 * self.zoom;
        let scale_y = canvas_rect.height() / (max_y - min_y).max(1.0) as f32 * self.zoom;
        let scale = scale_x.min(scale_y);

        let offset_x = canvas_rect.left() + (canvas_rect.width() - (max_x - min_x) as f32 * scale) / 2.0 + self.pan_offset.x;
        let offset_y = canvas_rect.top() + (canvas_rect.height() - (max_y - min_y) as f32 * scale) / 2.0 + self.pan_offset.y;

        // 绘制样条曲线实体
        for spline in &dxf_data.splines {
            if spline.points.len() < 2 {
                continue; // 至少需要两个点才能绘制线段
            }

            let mut points = Vec::new();
            for point in &spline.points {
                let x = (point[0] as f32 - min_x as f32) * scale + offset_x;
                let y = (point[1] as f32 - min_y as f32) * scale + offset_y;
                points.push(egui::Pos2::new(x, y));
            }

            // 使用浅蓝色绘制样条曲线
            let stroke = egui::Stroke::new(1.0, egui::Color32::LIGHT_BLUE);
            painter.add(egui::Shape::line(points, stroke));
        }
    }

    /// Draw ellipses from DXF data
    fn draw_ellipses(&self, painter: &egui::Painter, canvas_rect: Rect, dxf_data: &DxfAnalysisData) {
        let (min_x, max_x, min_y, max_y) = self.get_bounds();
        let scale_x = canvas_rect.width() / (max_x - min_x).max(1.0) as f32 * self.zoom;
        let scale_y = canvas_rect.height() / (max_y - min_y).max(1.0) as f32 * self.zoom;
        let scale = scale_x.min(scale_y);

        let offset_x = canvas_rect.left() + (canvas_rect.width() - (max_x - min_x) as f32 * scale) / 2.0 + self.pan_offset.x;
        let offset_y = canvas_rect.top() + (canvas_rect.height() - (max_y - min_y) as f32 * scale) / 2.0 + self.pan_offset.y;

        // 绘制椭圆实体
        for ellipse in &dxf_data.ellipses {
            // 计算椭圆参数
            let center_x = (ellipse.center[0] as f32 - min_x as f32) * scale + offset_x;
            let center_y = (ellipse.center[1] as f32 - min_y as f32) * scale + offset_y;

            // 主轴长度
            let major_len = ((ellipse.major_axis[0].powi(2) + ellipse.major_axis[1].powi(2)).sqrt() as f32) * scale;
            let minor_len = major_len * ellipse.ratio as f32;

            // 椭圆旋转角度
            let rotation = ellipse.major_axis[1].atan2(ellipse.major_axis[0]);

            // 使用橙色绘制椭圆（使用RGB值定义橙色）
            let orange_color = egui::Color32::from_rgb(255, 165, 0); // Orange RGB
            let stroke = egui::Stroke::new(1.0, orange_color);

            // 由于egui没有直接绘制椭圆的API，我们将椭圆近似为多段线
            let num_segments = 32; // 椭圆的段数
            let mut ellipse_points = Vec::new();

            for i in 0..=num_segments {
                let angle = 2.0 * std::f32::consts::PI * i as f32 / num_segments as f32;
                let px = center_x + major_len * angle.cos();
                let py = center_y + minor_len * angle.sin();
                ellipse_points.push(egui::Pos2::new(px, py));
            }

            painter.add(egui::Shape::line(ellipse_points, stroke));
        }
    }

    /// Draw hatches from DXF data
    fn draw_hatches(&self, painter: &egui::Painter, canvas_rect: Rect, dxf_data: &DxfAnalysisData) {
        let (min_x, max_x, min_y, max_y) = self.get_bounds();
        let scale_x = canvas_rect.width() / (max_x - min_x).max(1.0) as f32 * self.zoom;
        let scale_y = canvas_rect.height() / (max_y - min_y).max(1.0) as f32 * self.zoom;
        let scale = scale_x.min(scale_y);

        let offset_x = canvas_rect.left() + (canvas_rect.width() - (max_x - min_x) as f32 * scale) / 2.0 + self.pan_offset.x;
        let offset_y = canvas_rect.top() + (canvas_rect.height() - (max_y - min_y) as f32 * scale) / 2.0 + self.pan_offset.y;

        // 绘制填充实体（绘制边界）
        for hatch in &dxf_data.hatches {
            for path in &hatch.boundary_paths {
                if path.len() < 2 {
                    continue; // 至少需要两个点才能绘制线段
                }

                let mut points = Vec::new();
                for point in path {
                    let x = (point[0] as f32 - min_x as f32) * scale + offset_x;
                    let y = (point[1] as f32 - min_y as f32) * scale + offset_y;
                    points.push(egui::Pos2::new(x, y));
                }

                // 使用绿色虚线绘制填充边界
                let stroke = egui::Stroke::new(1.0, egui::Color32::GREEN);
                painter.add(egui::Shape::line(points, stroke));
            }
        }
    }

    /// Calculate distance from point to line segment
    fn distance_to_line_segment(&self, point: DVec2, start: DVec2, end: DVec2) -> f64 {
        let length_sq = (end - start).length_squared();
        if length_sq == 0.0 {
            return (point - start).length(); // Start and end are the same point
        }

        // Consider the line extending from start to end, parametrize point as start + t * (end - start)
        let t = ((point - start).dot(end - start)) / length_sq;

        if t < 0.0 {
            // Beyond the start of the segment
            (point - start).length()
        } else if t > 1.0 {
            // Beyond the end of the segment
            (point - end).length()
        } else {
            // Projection falls on the segment
            let projection = start + t * (end - start);
            (point - projection).length()
        }
    }

    /// Calculate distance from point to line segment with array inputs
    fn distance_to_line_segment_array(&self, point: DVec2, start: [f64; 2], end: [f64; 2]) -> f64 {
        let start_vec = DVec2::from(start);
        let end_vec = DVec2::from(end);
        self.distance_to_line_segment(point, start_vec, end_vec)
    }

    /// Handle zoom and pan
    fn handle_zoom_and_pan(&mut self, response: &Response) {
        // Pan
        if response.dragged_by(egui::PointerButton::Primary) {
            self.pan_offset += response.drag_delta();
        }

        // Zoom
        let scroll_delta = response.ctx.input(|i| i.raw_scroll_delta.y);
        if scroll_delta.abs() > 0.01 { // Reduced threshold for more responsive zoom
            if let Some(hover_pos) = response.hover_pos() {
                // Calculate zoom factor based on scroll amount for smoother zooming
                let zoom_factor: f32 = (scroll_delta * 0.03).exp(); // Reduced from 0.1 to 0.03 for less sensitivity

                // Maintain zoom center at mouse position
                let rel_pos = hover_pos - response.rect.center();
                self.pan_offset = self.pan_offset * zoom_factor - rel_pos * (zoom_factor - 1.0);
                self.zoom *= zoom_factor;

                // Clamp zoom to reasonable values
                self.zoom = self.zoom.clamp(0.01, 100.0); // Extended range for more flexibility
            }
        }

        // Keyboard shortcuts for navigation
        response.ctx.input(|input| {
            // Zoom in/out with +/- keys
            if input.key_pressed(egui::Key::Plus) || input.key_pressed(egui::Key::Equals) {
                let zoom_factor = 1.2;
                self.zoom *= zoom_factor;
                self.zoom = self.zoom.clamp(0.01, 100.0);
            }
            if input.key_pressed(egui::Key::Minus) {
                let zoom_factor = 0.8;
                self.zoom *= zoom_factor;
                self.zoom = self.zoom.clamp(0.01, 100.0);
            }

            // Reset view with '0' key
            if input.key_pressed(egui::Key::Num0) {
                self.zoom = 1.0;
                self.pan_offset = egui::Vec2::ZERO;
            }

            // Pan with arrow keys
            let pan_speed = 20.0 / self.zoom; // Adjust pan speed based on zoom level
            if input.key_down(egui::Key::ArrowUp) {
                self.pan_offset.y += pan_speed;
            }
            if input.key_down(egui::Key::ArrowDown) {
                self.pan_offset.y -= pan_speed;
            }
            if input.key_down(egui::Key::ArrowLeft) {
                self.pan_offset.x += pan_speed;
            }
            if input.key_down(egui::Key::ArrowRight) {
                self.pan_offset.x -= pan_speed;
            }
        });
    }

    /// Draw convex hull boundary
    fn draw_convex_boundary(&self, painter: &egui::Painter, canvas_rect: Rect) {
        if self.detector.convex_boundary.is_empty() {
            return;
        }

        // Find bounding box for coordinate transformation
        let (min_x, max_x, min_y, max_y) = self.get_bounds();

        // Handle edge case where all points have the same coordinates
        let width_range = (max_x - min_x).abs();
        let height_range = (max_y - min_y).abs();
        let width_range = if width_range < f64::EPSILON { 1.0 } else { width_range };
        let height_range = if height_range < f64::EPSILON { 1.0 } else { height_range };

        let scale_x = canvas_rect.width() / width_range as f32 * self.zoom;
        let scale_y = canvas_rect.height() / height_range as f32 * self.zoom;
        let scale = scale_x.min(scale_y); // Maintain aspect ratio

        // Calculate offset to center the graphics
        let offset_x = canvas_rect.left() + (canvas_rect.width() - width_range as f32 * scale) / 2.0 + self.pan_offset.x;
        let offset_y = canvas_rect.top() + (canvas_rect.height() - height_range as f32 * scale) / 2.0 + self.pan_offset.y;

        // Draw convex hull boundary
        let mut points = Vec::new();
        for point in &self.detector.convex_boundary {
            let x = offset_x + (point.x - min_x) as f32 * scale;
            let y = offset_y + (point.y - min_y) as f32 * scale;
            points.push(Pos2::new(x, y));
        }

        // Draw the convex hull appropriately based on the number of points
        match points.len() {
            0 => {
                // No points to draw
            }
            1 => {
                // Single point - draw as a larger dot to make it more visible
                painter.circle_filled(points[0], 6.0, Color32::BLUE);
            }
            2 => {
                // Two points - draw a line segment with visible endpoints
                painter.line_segment([points[0], points[1]], Stroke::new(2.5, Color32::BLUE));
                painter.circle_filled(points[0], 4.0, Color32::BLUE);
                painter.circle_filled(points[1], 4.0, Color32::BLUE);
            }
            _ => {
                // Three or more points - draw a closed polygon with thicker stroke for better visibility
                painter.add(egui::Shape::closed_line(points.clone(), Stroke::new(3.0, Color32::BLUE)));

                // Optionally draw vertices as well to make the polygon more visible
                for point in &points {
                    painter.circle_filled(*point, 3.0, Color32::LIGHT_BLUE);
                }
            }
        }

        // Draw gaps if enabled
        if self.show_gaps && self.gap_detection_active {
            for gap in &self.detected_gaps {
                let start_x = offset_x + (gap.start_point.x - min_x) as f32 * scale;
                let start_y = offset_y + (gap.start_point.y - min_y) as f32 * scale;
                let end_x = offset_x + (gap.end_point.x - min_x) as f32 * scale;
                let end_y = offset_y + (gap.end_point.y - min_y) as f32 * scale;

                // Use different colors based on gap type
                let gap_color = match gap.gap_type {
                    crate::algorithms::gap_detector::GapType::SmallGap => Color32::YELLOW,
                    crate::algorithms::gap_detector::GapType::MediumGap => Color32::LIGHT_RED, // Use LIGHT_RED instead of ORANGE
                    crate::algorithms::gap_detector::GapType::LargeGap => Color32::RED,
                };

                // Draw gap as dashed line
                painter.line_segment(
                    [Pos2::new(start_x, start_y), Pos2::new(end_x, end_y)],
                    Stroke::new(2.0, gap_color)
                );

                // Draw gap endpoints
                painter.circle_filled(Pos2::new(start_x, start_y), 4.0, gap_color);
                painter.circle_filled(Pos2::new(end_x, end_y), 4.0, gap_color);
            }
        }

        // Draw advanced boundary generation results if available
        self.boundary_generation_ui.draw_boundaries(painter, canvas_rect, self.zoom, self.pan_offset);
    }

    /// Draw walls
    fn draw_walls(&mut self, painter: &egui::Painter, canvas_rect: Rect) {
        let (min_x, max_x, min_y, max_y) = self.get_bounds();
        let scale_x = canvas_rect.width() / (max_x - min_x).max(1.0) as f32 * self.zoom;
        let scale_y = canvas_rect.height() / (max_y - min_y).max(1.0) as f32 * self.zoom;
        let scale = scale_x.min(scale_y);

        let offset_x = canvas_rect.left() + (canvas_rect.width() - (max_x - min_x) as f32 * scale) / 2.0 + self.pan_offset.x;
        let offset_y = canvas_rect.top() + (canvas_rect.height() - (max_y - min_y) as f32 * scale) / 2.0 + self.pan_offset.y;

        // Pre-calculate selected wall indices for faster lookup
        let selected_wall_idx = if let Some(ElementSelection::Wall(idx)) = self.selected_element {
            Some(idx)
        } else {
            None
        };

        for (i, wall) in self.detector.walls.iter().enumerate() {
            let start_x = offset_x + (wall.start.x - min_x) as f32 * scale;
            let start_y = offset_y + (wall.start.y - min_y) as f32 * scale;
            let end_x = offset_x + (wall.end.x - min_x) as f32 * scale;
            let end_y = offset_y + (wall.end.y - min_y) as f32 * scale;

            let stroke = if Some(i) == selected_wall_idx {
                Stroke::new(5.0, Color32::YELLOW) // Selected walls in yellow with much thicker line
            } else if wall.material.is_some() {
                Stroke::new(2.0, Color32::GREEN) // Walls with assigned material in green
            } else {
                Stroke::new(2.0, Color32::RED) // Walls without assigned material in red
            };

            painter.line_segment([Pos2::new(start_x, start_y), Pos2::new(end_x, end_y)], stroke);
        }
    }

    /// Draw columns
    fn draw_columns(&mut self, painter: &egui::Painter, canvas_rect: Rect) {
        let (min_x, max_x, min_y, max_y) = self.get_bounds();
        let scale_x = canvas_rect.width() / (max_x - min_x).max(1.0) as f32 * self.zoom;
        let scale_y = canvas_rect.height() / (max_y - min_y).max(1.0) as f32 * self.zoom;
        let scale = scale_x.min(scale_y);

        let offset_x = canvas_rect.left() + (canvas_rect.width() - (max_x - min_x) as f32 * scale) / 2.0 + self.pan_offset.x;
        let offset_y = canvas_rect.top() + (canvas_rect.height() - (max_y - min_y) as f32 * scale) / 2.0 + self.pan_offset.y;

        // Pre-calculate selected column indices for faster lookup
        let selected_column_idx = if let Some(ElementSelection::Column(idx)) = self.selected_element {
            Some(idx)
        } else {
            None
        };

        for (i, column) in self.detector.columns.iter().enumerate() {
            let center_x = offset_x + (column.center.x - min_x) as f32 * scale;
            let center_y = offset_y + (column.center.y - min_y) as f32 * scale;

            // Set color based on whether material is assigned
            let fill_color = if Some(i) == selected_column_idx {
                Color32::YELLOW // Selected columns in yellow
            } else if column.material.is_some() {
                Color32::GREEN // Columns with assigned material in green
            } else {
                Color32::LIGHT_BLUE // Columns without assigned material in light blue
            };

            // Calculate column radius on screen
            let screen_radius = (column.radius * scale as f64) as f32;
            let screen_radius = screen_radius.max(3.0); // Minimum display radius

            painter.circle_filled(Pos2::new(center_x, center_y), screen_radius, fill_color);

            // Draw border
            let stroke = if Some(i) == selected_column_idx {
                Stroke::new(3.0, Color32::BLACK) // Thicker border for selected columns
            } else {
                Stroke::new(1.0, Color32::DARK_GRAY)
            };
            painter.circle_stroke(Pos2::new(center_x, center_y), screen_radius, stroke);

            // If selected, draw an additional highlight ring
            if Some(i) == selected_column_idx {
                let highlight_radius = screen_radius + 5.0; // Slightly larger than the column
                painter.circle_stroke(Pos2::new(center_x, center_y), highlight_radius, Stroke::new(2.0, Color32::GOLD));
            }
        }
    }

    /// Draw axes
    fn draw_axes(&self, painter: &egui::Painter, canvas_rect: Rect) {
        let (min_x, max_x, min_y, max_y) = self.get_bounds();
        let scale_x = canvas_rect.width() / (max_x - min_x).max(1.0) as f32 * self.zoom;
        let scale_y = canvas_rect.height() / (max_y - min_y).max(1.0) as f32 * self.zoom;
        let scale = scale_x.min(scale_y);

        let offset_x = canvas_rect.left() + (canvas_rect.width() - (max_x - min_x) as f32 * scale) / 2.0 + self.pan_offset.x;
        let offset_y = canvas_rect.top() + (canvas_rect.height() - (max_y - min_y) as f32 * scale) / 2.0 + self.pan_offset.y;

        // X-axis
        painter.line_segment([
            Pos2::new(canvas_rect.left(), offset_y),
            Pos2::new(canvas_rect.right(), offset_y)
        ], Stroke::new(1.0, Color32::GRAY));

        // Y-axis
        painter.line_segment([
            Pos2::new(offset_x, canvas_rect.top()),
            Pos2::new(offset_x, canvas_rect.bottom())
        ], Stroke::new(1.0, Color32::GRAY));
    }

    /// Handle keyboard shortcuts
    fn handle_keyboard_shortcuts(&mut self, ctx: &egui::Context) {
        // Handle Escape key to clear selection (only if dialog is not open)
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if self.show_material_dialog {
                // If dialog is open, close it
                self.show_material_dialog = false;
            } else {
                // If dialog is not open, clear selection
                self.selected_element = None;
            }
        }

        // Handle Delete key to remove material assignment
        if ctx.input(|i| i.key_pressed(egui::Key::Delete)) {
            if let Some(selection) = &self.selected_element {
                match selection {
                    ElementSelection::Wall(index) => {
                        self.detector.set_wall_material(*index, String::new()); // Clear material
                    }
                    ElementSelection::Column(index) => {
                        self.detector.set_column_material(*index, String::new()); // Clear material
                    }
                    ElementSelection::Line(_) | ElementSelection::Circle(_) | ElementSelection::Arc(_) |
                    ElementSelection::Text(_) | ElementSelection::Point(_) | ElementSelection::Seat(_) |
                    ElementSelection::EnhancedSeat(_) => {
                        // 对于其他实体类型，不需要清除材质
                    }
                }
            }
        }

        // Handle Ctrl+Z for zoom reset
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Z)) {
            self.zoom = 1.0;
            self.pan_offset = egui::Vec2::ZERO;
        }

        // Handle Ctrl+0 for fit to view
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Num0)) {
            self.fit_to_view();
        }

        // Handle Ctrl+1 for actual size
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Num1)) {
            self.actual_size();
        }
    }

    /// Fit view to show all content
    pub fn fit_to_view(&mut self) {
        if let Some(ref dxf_data) = self.dxf_data {
            // Calculate bounding box of all entities
            let mut min_x = f64::INFINITY;
            let mut max_x = f64::NEG_INFINITY;
            let mut min_y = f64::INFINITY;
            let mut max_y = f64::NEG_INFINITY;

            // Check all entity types
            for line in &dxf_data.lines {
                min_x = min_x.min(line.start[0]).min(line.end[0]);
                max_x = max_x.max(line.start[0]).max(line.end[0]);
                min_y = min_y.min(line.start[1]).min(line.end[1]);
                max_y = max_y.max(line.start[1]).max(line.end[1]);
            }

            for circle in &dxf_data.circles {
                min_x = min_x.min(circle.center[0] - circle.radius);
                max_x = max_x.max(circle.center[0] + circle.radius);
                min_y = min_y.min(circle.center[1] - circle.radius);
                max_y = max_y.max(circle.center[1] + circle.radius);
            }

            for arc in &dxf_data.arcs {
                // For arcs, approximate the bounding box
                min_x = min_x.min(arc.center[0] - arc.radius);
                max_x = max_x.max(arc.center[0] + arc.radius);
                min_y = min_y.min(arc.center[1] - arc.radius);
                max_y = max_y.max(arc.center[1] + arc.radius);
            }

            for text in &dxf_data.texts {
                min_x = min_x.min(text.insert[0]);
                max_x = max_x.max(text.insert[0]);
                min_y = min_y.min(text.insert[1]);
                max_y = max_y.max(text.insert[1]);
            }

            for polyline in &dxf_data.polylines {
                for point in &polyline.points {
                    min_x = min_x.min(point[0]);
                    max_x = max_x.max(point[0]);
                    min_y = min_y.min(point[1]);
                    max_y = max_y.max(point[1]);
                }
            }

            // If no entities found, use a default view
            if min_x == f64::INFINITY {
                min_x = -100.0;
                max_x = 100.0;
                min_y = -100.0;
                max_y = 100.0;
            }

            // Add padding
            let padding = (max_x - min_x) * 0.1;
            min_x -= padding;
            max_x += padding;
            min_y -= padding;
            max_y += padding;

            // Calculate zoom to fit all content
            let canvas_width = 1000.0; // Approximate canvas size
            let canvas_height = 800.0;

            let content_width = (max_x - min_x) as f32;
            let content_height = (max_y - min_y) as f32;

            let zoom_x = canvas_width / content_width;
            let zoom_y = canvas_height / content_height;
            self.zoom = zoom_x.min(zoom_y) * 0.8; // Use 80% of calculated zoom to add extra margin

            // Center the view
            let center_x = ((min_x + max_x) / 2.0) as f32;
            let center_y = ((min_y + max_y) / 2.0) as f32;

            self.pan_offset = egui::Vec2::ZERO; // Reset pan first
            // Then calculate the offset to center the content
            let current_center_x = canvas_width / 2.0;
            let current_center_y = canvas_height / 2.0;

            let target_center_x = (center_x as f32) * self.zoom;
            let target_center_y = (center_y as f32) * self.zoom;

            self.pan_offset.x = current_center_x - target_center_x;
            self.pan_offset.y = current_center_y - target_center_y;
        }
    }

    /// Set view to actual size (1:1 scale)
    pub fn actual_size(&mut self) {
        self.zoom = 1.0;
        self.pan_offset = egui::Vec2::ZERO;
    }

    /// Show material assignment dialog
    fn show_material_dialog(&mut self, ctx: &egui::Context) {
        debug!("show_material_dialog called, show_material_dialog={}", self.show_material_dialog);

        // Only show dialog if it's supposed to be open
        if !self.show_material_dialog {
            debug!("Dialog not shown because show_material_dialog is false");
            return;
        }

        // Use a persistent ID and check the window's actual state
        let mut dialog_open = true;

        egui::Window::new("Assign Material")
            .id(egui::Id::new("assign_material_window"))
            .open(&mut dialog_open)
            .resizable(false)
            .show(ctx, |ui| {
                debug!("Material dialog window opened");

                ui.label("Enter material name:");

                ui.text_edit_singleline(&mut self.current_material);

                ui.horizontal(|ui| {
                    if ui.button("Apply").clicked() {
                        debug!("Apply button clicked");
                        if let Some(selection) = &self.selected_element {
                            match selection {
                                ElementSelection::Wall(index) => {
                                    self.detector.set_wall_material(*index, self.current_material.clone());
                                    debug!("Applied material '{}' to wall {}", self.current_material, index);
                                }
                                ElementSelection::Column(index) => {
                                    self.detector.set_column_material(*index, self.current_material.clone());
                                    debug!("Applied material '{}' to column {}", self.current_material, index);
                                }
                                ElementSelection::Line(_) | ElementSelection::Circle(_) | ElementSelection::Arc(_) |
                                ElementSelection::Text(_) | ElementSelection::Point(_) | ElementSelection::Seat(_) |
                                ElementSelection::EnhancedSeat(_) => {
                                    // 对于其他实体类型，不应用材质
                                }
                            }
                        }
                        // Apply后不关闭弹窗（核心修改：保留弹窗）
                    }

                    if ui.button("OK").clicked() {
                        debug!("OK button clicked");
                        // Apply material if user has entered one
                        if !self.current_material.is_empty() {
                            if let Some(selection) = &self.selected_element {
                                match selection {
                                    ElementSelection::Wall(index) => {
                                        self.detector.set_wall_material(*index, self.current_material.clone());
                                    }
                                    ElementSelection::Column(index) => {
                                        self.detector.set_column_material(*index, self.current_material.clone());
                                    }
                                    ElementSelection::Line(_) | ElementSelection::Circle(_) | ElementSelection::Arc(_) |
                                    ElementSelection::Text(_) | ElementSelection::Point(_) | ElementSelection::Seat(_) |
                                    ElementSelection::EnhancedSeat(_) => {
                                        // 对于其他实体类型，不应用材质
                                    }
                                }
                            }
                        }
                        self.show_material_dialog = false; // 仅OK按钮关闭弹窗
                        self.dialog_closed_by_user = true; // Mark that dialog was closed by user
                    }

                    if ui.button("Cancel").clicked() {
                        debug!("Cancel button clicked");
                        self.show_material_dialog = false; // 仅Cancel按钮关闭弹窗
                        self.dialog_closed_by_user = true; // Mark that dialog was closed by user
                    }
                });

                // Add a hint about keeping the dialog open
                ui.label("Note: Dialog stays open until OK or Cancel is pressed");
            });

        debug!("Dialog window closed by X button: {}, updating show_material_dialog", !dialog_open);

        // 仅当弹窗被X按钮关闭时，才更新状态（保证弹窗关闭唯一入口）
        if !dialog_open {
            self.show_material_dialog = false;
            self.dialog_closed_by_user = true; // Mark that dialog was closed by user
        }
    }

    /// Get bounding box of all points
    fn get_bounds(&self) -> (f64, f64, f64, f64) {
        let mut all_points = Vec::new();

        // Add convex hull boundary points
        for point in &self.detector.convex_boundary {
            all_points.push(*point);
        }

        // Add wall endpoints
        for wall in &self.detector.walls {
            all_points.push(wall.start);
            all_points.push(wall.end);
        }

        // Add column center points
        for column in &self.detector.columns {
            all_points.push(column.center);
        }

        // Add other DXF entities if available
        if let Some(dxf_data) = &self.dxf_data {
            for line in &dxf_data.lines {
                all_points.push(DVec2::from(line.start));
                all_points.push(DVec2::from(line.end));
            }

            for circle in &dxf_data.circles {
                all_points.push(DVec2::from(circle.center));
                // Also add points around the circle circumference
                for i in 0..8 {
                    let angle = (i as f64) * std::f64::consts::PI / 4.0;
                    let x = circle.center[0] + circle.radius * angle.cos();
                    let y = circle.center[1] + circle.radius * angle.sin();
                    all_points.push(DVec2::new(x, y));
                }
            }

            for arc in &dxf_data.arcs {
                all_points.push(DVec2::from(arc.center));
                // Add start and end points of the arc
                let start_angle = arc.start_angle.to_radians() as f64;
                let end_angle = arc.end_angle.to_radians() as f64;
                let start_x = arc.center[0] + arc.radius * start_angle.cos();
                let start_y = arc.center[1] + arc.radius * start_angle.sin();
                let end_x = arc.center[0] + arc.radius * end_angle.cos();
                let end_y = arc.center[1] + arc.radius * end_angle.sin();
                all_points.push(DVec2::new(start_x, start_y));
                all_points.push(DVec2::new(end_x, end_y));
            }

            for text in &dxf_data.texts {
                all_points.push(DVec2::from(text.insert));
            }

            // Note: There is no points field in DxfAnalysisData, so this section is not applicable
            // If points are added later, they would be handled here
        }

        if all_points.is_empty() {
            return (0.0, 100.0, 0.0, 100.0); // Default boundary
        }

        let mut min_x = all_points[0].x;
        let mut max_x = all_points[0].x;
        let mut min_y = all_points[0].y;
        let mut max_y = all_points[0].y;

        for point in all_points {
            min_x = min_x.min(point.x);
            max_x = max_x.max(point.x);
            min_y = min_y.min(point.y);
            max_y = max_y.max(point.y);
        }

        // Add some margins
        let margin_x = (max_x - min_x) * 0.1;
        let margin_y = (max_y - min_y) * 0.1;

        (min_x - margin_x, max_x + margin_x, min_y - margin_y, max_y + margin_y)
    }

    /// Get a reference to the detector
    pub fn get_detector(&self) -> &BoundaryDetector {
        &self.detector
    }

    /// Get a mutable reference to the detector
    pub fn get_detector_mut(&mut self) -> &mut BoundaryDetector {
        &mut self.detector
    }

    /// Zoom in
    pub fn zoom_in(&mut self) {
        self.zoom *= 1.2;
        self.zoom = self.zoom.clamp(0.01, 100.0);
    }

    /// Zoom out
    pub fn zoom_out(&mut self) {
        self.zoom *= 0.8;
        self.zoom = self.zoom.clamp(0.01, 100.0);
    }




    /// Run seat detection
    pub fn run_seat_detection(&mut self) {
        if let Some(ref dxf_data) = self.dxf_data {
            // Load the component mapping file
            let mapping_path = "building_components_mapping.json";

            match self.seat_recognition_strategy.recognize_seats_from_analysis(dxf_data, mapping_path) {
                Ok(seats) => {
                    self.detected_seats = seats;
                    self.seating_recognition_active = !self.detected_seats.is_empty();
                    self.show_seats = self.seating_recognition_active;
                }
                Err(e) => {
                    eprintln!("Error detecting seats: {}", e);
                    // 尝试使用默认策略进行识别
                    let default_strategy = RecognitionStrategy::LayerBased {
                        layer_keywords: vec![
                            "seat".to_string(),
                            "chair".to_string(),
                            "furniture".to_string(),
                            "furn".to_string(),
                            "sofa".to_string(),
                            "stool".to_string(),
                            "bench".to_string(),
                            "armchair".to_string(),
                            "couch".to_string(),
                            "recliner".to_string(),
                            "ottoman".to_string(),
                            "barstool".to_string(),
                            "dining".to_string(),
                            "desk".to_string(),
                            "office".to_string(),
                            "meeting".to_string(),
                            "conference".to_string(),
                            "waiting".to_string(),
                            "lobby".to_string(),
                            "reception".to_string(),
                            "cafeteria".to_string(),
                            "auditorium".to_string(),
                            "theater".to_string(),
                            "cinema".to_string(),
                            "classroom".to_string(),
                            "training".to_string(),
                            "workstation".to_string(),
                            "ergonomic".to_string(),
                            "swivel".to_string(),
                            "executive".to_string(),
                            "manager".to_string(),
                            "visitor".to_string(),
                            "highback".to_string(),
                            "lowback".to_string(),
                            "side".to_string(),
                            "accent".to_string(),
                            "lounge".to_string(),
                            "loveseat".to_string(),
                            "sectional".to_string(),
                            "daybed".to_string(),
                            "chaise".to_string(),
                            "rocking".to_string(),
                            "folding".to_string(),
                            "stacking".to_string(),
                            "plastic".to_string(),
                            "wooden".to_string(),
                            "metal".to_string(),
                            "leather".to_string(),
                            "fabric".to_string(),
                            "upholstered".to_string(),
                            "mesh".to_string(),
                            "task".to_string(),
                            "kneeling".to_string(),
                            "kitchen".to_string(),
                            "bar".to_string(),
                            "banquet".to_string(),
                            "ceremonial".to_string(),
                            "throne".to_string(),
                            "wheel".to_string(),
                            "ergo".to_string(),
                            "sit-stand".to_string(),
                            "standing".to_string(),
                            "perching".to_string(),
                            "saddle".to_string(),
                            "sitting".to_string(),
                            "seating".to_string(),
                            "fixture".to_string(),
                            "fitout".to_string(),
                        ]
                    };

                    if let Ok(seats) = default_strategy.recognize_seats_from_analysis(dxf_data, mapping_path) {
                        self.detected_seats = seats;
                        self.seating_recognition_active = !self.detected_seats.is_empty();
                        self.show_seats = self.seating_recognition_active;
                    }
                }
            }
        }
    }

    /// Run door detection
    pub fn run_door_detection(&mut self) {
        // 同步执行门检测
        self.detected_doors = self.detect_doors_from_dxf_data(&self.dxf_data);
        self.door_detection_active = !self.detected_doors.is_empty();
        self.show_doors = self.door_detection_active;
    }

    /// Run boundary detection
    pub fn run_boundary_detection(&mut self) {
        if let Some(ref dxf_data) = self.dxf_data {
            // 使用边界生成UI中的生成器来生成边界
            let result = self.boundary_generation_ui.generate_boundaries(dxf_data);

            // 构建拓扑图并更新到边界生成UI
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

            // 添加圆弧到拓扑图（简化处理，仅添加起点和终点）
            for arc in &dxf_data.arcs {
                let start_angle_rad = arc.start_angle.to_radians();
                let end_angle_rad = arc.end_angle.to_radians();

                let start_point = DVec2::new(
                    arc.center[0] + arc.radius * start_angle_rad.cos(),
                    arc.center[1] + arc.radius * start_angle_rad.sin(),
                );

                let end_point = DVec2::new(
                    arc.center[0] + arc.radius * end_angle_rad.cos(),
                    arc.center[1] + arc.radius * end_angle_rad.sin(),
                );

                topology.add_edge(start_point, end_point, arc.layer.clone());
            }

            // 更新边界生成UI中的拓扑图
            self.boundary_generation_ui.update_topology(topology);

            // 将生成的边界更新到detector中
            self.detector.convex_boundary = result.outer_boundary.clone();
        }
    }

    /// Detect doors from DXF data
    fn detect_doors_from_dxf_data(&self, dxf_data: &Option<DxfAnalysisData>) -> Vec<DoorInfo> {
        let mut doors = Vec::new();

        if let Some(data) = dxf_data {
            // 预先计算常用的置信度阈值以避免重复计算
            let confidence_threshold = 0.5;

            // 检测线条类型的门
            for line in &data.lines {
                let dx = line.end[0] - line.start[0];
                let dy = line.end[1] - line.start[1];
                let length = (dx * dx + dy * dy).sqrt();

                // 快速筛选：先检查长度是否在合理范围内，避免不必要的置信度计算
                if length < self.door_size_min_width || length > self.door_size_max_width {
                    continue;
                }

                // 使用置信度评分系统
                let confidence = self.door_detector.calculate_confidence_score(length, 2000.0, &line.layer, "LINE");

                if confidence >= confidence_threshold { // 使用置信度阈值
                    let center_x = (line.start[0] + line.end[0]) / 2.0;
                    let center_y = (line.start[1] + line.end[1]) / 2.0;

                    let match_rule = if self.door_detector.is_door_layer(&line.layer) {
                        "图层关键词+几何特征匹配".to_string()
                    } else {
                        "几何特征匹配".to_string()
                    };

                    doors.push(DoorInfo::new(
                        center_x,
                        center_y,
                        length,
                        2000.0, // 假设标准门高
                        line.layer.clone(),
                        "LINE".to_string(),
                        format!("confidence: {:.2}, {}", confidence, match_rule),
                    ));
                }
            }

            // 检测圆形类型的门（如弧形门）
            for circle in &data.circles {
                let diameter = circle.radius * 2.0;

                // 快速筛选：先检查直径是否在合理范围内
                if diameter < self.door_size_min_width || diameter > self.door_size_max_width {
                    continue;
                }

                let confidence = self.door_detector.calculate_confidence_score(diameter, diameter, &circle.layer, "CIRCLE");

                if confidence >= confidence_threshold { // 使用置信度阈值
                    let match_rule = if self.door_detector.is_door_layer(&circle.layer) {
                        "图层关键词+几何特征匹配".to_string()
                    } else {
                        "几何特征匹配".to_string()
                    };

                    doors.push(DoorInfo::new(
                        circle.center[0],
                        circle.center[1],
                        diameter,
                        diameter,
                        circle.layer.clone(),
                        "CIRCLE".to_string(),
                        format!("confidence: {:.2}, {}", confidence, match_rule),
                    ));
                }
            }

            // 检测多段线类型的门
            for polyline in &data.polylines {
                if polyline.points.is_empty() {
                    continue;
                }

                // 计算多段线的边界框
                let mut min_x = f64::INFINITY;
                let mut min_y = f64::INFINITY;
                let mut max_x = f64::NEG_INFINITY;
                let mut max_y = f64::NEG_INFINITY;

                for point in &polyline.points {
                    min_x = min_x.min(point[0]);
                    min_y = min_y.min(point[1]);
                    max_x = max_x.max(point[0]);
                    max_y = max_y.max(point[1]);
                }

                let width = max_x - min_x;
                let height = max_y - min_y;

                // 快速筛选：先检查尺寸是否在合理范围内
                if width < self.door_size_min_width || width > self.door_size_max_width ||
                   height < self.door_size_min_height || height > self.door_size_max_height {
                    continue;
                }

                let center_x = (min_x + max_x) / 2.0;
                let center_y = (min_y + max_y) / 2.0;

                // 使用置信度评分系统
                let confidence = self.door_detector.calculate_confidence_score(width, height, &polyline.layer, "LWPOLYLINE");

                // 额外检查：排除过大的矩形（可能是房间或区域标记）
                if confidence >= confidence_threshold && width <= 4000.0 && height <= 4000.0 {
                    let match_rule = if self.door_detector.is_door_layer(&polyline.layer) {
                        "图层关键词+几何特征匹配".to_string()
                    } else {
                        "几何特征匹配".to_string()
                    };

                    doors.push(DoorInfo::new(
                        center_x,
                        center_y,
                        width,
                        height,
                        polyline.layer.clone(),
                        "LWPOLYLINE".to_string(),
                        format!("confidence: {:.2}, {}", confidence, match_rule),
                    ));
                }
            }
        }

        doors
    }

    /// Static helper function for detecting doors (used in async contexts)
    fn detect_doors_from_dxf_data_static(dxf_data: &Option<DxfAnalysisData>) -> Vec<DoorInfo> {
        // 创建一个临时的门检测器实例
        let door_detector = DoorDetector::new();
        let (min_w, max_w, min_h, max_h) = door_detector.get_door_size_range();

        let mut doors = Vec::new();

        if let Some(data) = dxf_data {
            // 预先计算常用的置信度阈值以避免重复计算
            let confidence_threshold = 0.5;

            // 检测线条类型的门
            for line in &data.lines {
                let dx = line.end[0] - line.start[0];
                let dy = line.end[1] - line.start[1];
                let length = (dx * dx + dy * dy).sqrt();

                // 快速筛选：先检查长度是否在合理范围内，避免不必要的置信度计算
                if length < min_w || length > max_w {
                    continue;
                }

                // 使用置信度评分系统
                let confidence = door_detector.calculate_confidence_score(length, 2000.0, &line.layer, "LINE");

                if confidence >= confidence_threshold { // 使用置信度阈值
                    let center_x = (line.start[0] + line.end[0]) / 2.0;
                    let center_y = (line.start[1] + line.end[1]) / 2.0;

                    let match_rule = if door_detector.is_door_layer(&line.layer) {
                        "图层关键词+几何特征匹配".to_string()
                    } else {
                        "几何特征匹配".to_string()
                    };

                    doors.push(DoorInfo::new(
                        center_x,
                        center_y,
                        length,
                        2000.0, // 偌设标准门高
                        line.layer.clone(),
                        "LINE".to_string(),
                        format!("confidence: {:.2}, {}", confidence, match_rule),
                    ));
                }
            }

            // 检测圆形类型的门（如弧形门）
            for circle in &data.circles {
                let diameter = circle.radius * 2.0;

                // 快速筛选：先检查直径是否在合理范围内
                if diameter < min_w || diameter > max_w {
                    continue;
                }

                let confidence = door_detector.calculate_confidence_score(diameter, diameter, &circle.layer, "CIRCLE");

                if confidence >= confidence_threshold { // 使用置信度阈值
                    let match_rule = if door_detector.is_door_layer(&circle.layer) {
                        "图层关键词+几何特征匹配".to_string()
                    } else {
                        "几何特征匹配".to_string()
                    };

                    doors.push(DoorInfo::new(
                        circle.center[0],
                        circle.center[1],
                        diameter,
                        diameter,
                        circle.layer.clone(),
                        "CIRCLE".to_string(),
                        format!("confidence: {:.2}, {}", confidence, match_rule),
                    ));
                }
            }

            // 检测多段线类型的门
            for polyline in &data.polylines {
                if polyline.points.is_empty() {
                    continue;
                }

                // 计算多段线的边界框
                let mut min_x = f64::INFINITY;
                let mut min_y = f64::INFINITY;
                let mut max_x = f64::NEG_INFINITY;
                let mut max_y = f64::NEG_INFINITY;

                for point in &polyline.points {
                    min_x = min_x.min(point[0]);
                    min_y = min_y.min(point[1]);
                    max_x = max_x.max(point[0]);
                    max_y = max_y.max(point[1]);
                }

                let width = max_x - min_x;
                let height = max_y - min_y;

                // 快速筛选：先检查尺寸是否在合理范围内
                if width < min_w || width > max_w ||
                   height < min_h || height > max_h {
                    continue;
                }

                let center_x = (min_x + max_x) / 2.0;
                let center_y = (min_y + max_y) / 2.0;

                // 使用置信度评分系统
                let confidence = door_detector.calculate_confidence_score(width, height, &polyline.layer, "LWPOLYLINE");

                // 额外检查：排除过大的矩形（可能是房间或区域标记）
                if confidence >= confidence_threshold && width <= 4000.0 && height <= 4000.0 {
                    let match_rule = if door_detector.is_door_layer(&polyline.layer) {
                        "图层关键词+几何特征匹配".to_string()
                    } else {
                        "几何特征匹配".to_string()
                    };

                    doors.push(DoorInfo::new(
                        center_x,
                        center_y,
                        width,
                        height,
                        polyline.layer.clone(),
                        "LWPOLYLINE".to_string(),
                        format!("confidence: {:.2}, {}", confidence, match_rule),
                    ));
                }
            }
        }

        doors
    }

    /// Draw detected doors on the canvas
    fn draw_doors(&self, painter: &egui::Painter, canvas_rect: Rect) {
        if self.detected_doors.is_empty() {
            return;
        }

        // Find bounding box for coordinate transformation
        let (min_x, max_x, min_y, max_y) = self.get_bounds();
        let scale_x = canvas_rect.width() / (max_x - min_x).max(1.0) as f32 * self.zoom;
        let scale_y = canvas_rect.height() / (max_y - min_y).max(1.0) as f32 * self.zoom;
        let scale = scale_x.min(scale_y); // Maintain aspect ratio

        // Calculate offset to center the graphics
        let offset_x = canvas_rect.left() + (canvas_rect.width() - (max_x - min_x) as f32 * scale) / 2.0 + self.pan_offset.x;
        let offset_y = canvas_rect.top() + (canvas_rect.height() - (max_y - min_y) as f32 * scale) / 2.0 + self.pan_offset.y;

        // Pre-calculate common values to reduce repeated computations
        let adjusted_min_x = min_x as f32 * scale;
        let adjusted_min_y = min_y as f32 * scale;

        // Draw each detected door
        for door in &self.detected_doors {
            // Calculate door corners
            let half_width = door.width / 2.0;
            let half_height = door.height / 2.0;

            let x1 = offset_x + (door.x as f32 - half_width as f32) * scale - adjusted_min_x;
            let y1 = offset_y + (door.y as f32 - half_height as f32) * scale - adjusted_min_y;
            let x2 = offset_x + (door.x as f32 + half_width as f32) * scale - adjusted_min_x;
            let y2 = offset_y + (door.y as f32 + half_height as f32) * scale - adjusted_min_y;

            // Draw door frame
            let stroke = Stroke::new(2.0, Color32::YELLOW); // Yellow for doors

            // Draw rectangle
            painter.rect_stroke(
                egui::Rect::from_min_max(Pos2::new(x1, y1), Pos2::new(x2, y2)),
                0.0, // No rounding
                stroke
            );

            // Optionally draw a label with confidence
            // Only draw label if confidence is high enough to reduce visual clutter
            if door.confidence > 0.7 {
                let label_pos = Pos2::new(x1, y1 - 15.0);
                // Reuse font ID to avoid recreating it for each door
                painter.text(
                    label_pos,
                    egui::Align2::LEFT_BOTTOM,
                    format!("Door ({:.1}%)", door.confidence * 100.0),
                    egui::FontId::proportional(10.0),
                    Color32::YELLOW,
                );
            }
        }
    }

    /// Draw detected seats on the canvas
    fn draw_seats(&self, painter: &egui::Painter, canvas_rect: Rect) {
        if !self.show_seats || self.detected_seats.is_empty() {
            return;
        }

        // Find bounding box for coordinate transformation
        let (min_x, max_x, min_y, max_y) = self.get_bounds();
        let scale_x = canvas_rect.width() / (max_x - min_x).max(1.0) as f32 * self.zoom;
        let scale_y = canvas_rect.height() / (max_y - min_y).max(1.0) as f32 * self.zoom;
        let scale = scale_x.min(scale_y); // Maintain aspect ratio

        // Calculate offset to center the graphics
        let offset_x = canvas_rect.left() + (canvas_rect.width() - (max_x - min_x) as f32 * scale) / 2.0 + self.pan_offset.x;
        let offset_y = canvas_rect.top() + (canvas_rect.height() - (max_y - min_y) as f32 * scale) / 2.0 + self.pan_offset.y;

        // Draw each detected seat
        for seat in &self.detected_seats {
            // Convert seat position to screen coordinates
            let screen_x = offset_x + (seat.position.x as f32 - min_x as f32) * scale;
            let screen_y = offset_y + (seat.position.y as f32 - min_y as f32) * scale;

            // Calculate seat radius on screen
            let screen_radius = (seat.radius * scale as f64) as f32;
            let screen_radius = screen_radius.max(3.0).min(15.0); // Limit the display size for visibility

            // Choose color based on source type
            let fill_color = match seat.source_type {
                crate::seating::recognition_strategy::SourceType::Layer(_) => Color32::from_rgb(0, 255, 255).gamma_multiply(0.4), // Cyan for layer-based
                crate::seating::recognition_strategy::SourceType::Algorithmic => Color32::from_rgb(128, 0, 128).gamma_multiply(0.4), // Purple for algorithmic
                crate::seating::recognition_strategy::SourceType::Hybrid => Color32::from_rgb(255, 165, 0).gamma_multiply(0.4), // Orange for hybrid
            };

            // Draw filled seat circle
            painter.circle_filled(Pos2::new(screen_x, screen_y), screen_radius, fill_color);

            // Draw border
            let stroke = Stroke::new(1.5, Color32::DARK_GREEN);
            painter.circle_stroke(Pos2::new(screen_x, screen_y), screen_radius, stroke);

            // Optionally draw a small label
            // Only draw label if zoom level is high enough to reduce visual clutter
            if self.zoom > 2.0 {
                let label_pos = Pos2::new(screen_x + screen_radius + 2.0, screen_y - 10.0);
                painter.text(
                    label_pos,
                    egui::Align2::LEFT_CENTER,
                    "S",
                    egui::FontId::proportional(8.0),
                    Color32::WHITE,
                );
            }
        }
    }

    /// Draw enhanced detected seats on the canvas
    fn draw_enhanced_seats(&self, painter: &egui::Painter, canvas_rect: Rect) {
        if !self.show_enhanced_seats || self.enhanced_detected_seats.is_empty() {
            return;
        }

        // Find bounding box for coordinate transformation
        let (min_x, max_x, min_y, max_y) = self.get_bounds();
        let scale_x = canvas_rect.width() / (max_x - min_x).max(1.0) as f32 * self.zoom;
        let scale_y = canvas_rect.height() / (max_y - min_y).max(1.0) as f32 * self.zoom;
        let scale = scale_x.min(scale_y); // Maintain aspect ratio

        // Calculate offset to center the graphics
        let offset_x = canvas_rect.left() + (canvas_rect.width() - (max_x - min_x) as f32 * scale) / 2.0 + self.pan_offset.x;
        let offset_y = canvas_rect.top() + (canvas_rect.height() - (max_y - min_y) as f32 * scale) / 2.0 + self.pan_offset.y;

        // Draw each detected seat
        for seat in &self.enhanced_detected_seats {
            // Convert seat position to screen coordinates
            let screen_x = offset_x + (seat.position.x as f32 - min_x as f32) * scale;
            let screen_y = offset_y + (seat.position.y as f32 - min_y as f32) * scale;

            // Calculate seat radius on screen
            let screen_radius = (seat.radius * scale as f64) as f32;
            let screen_radius = screen_radius.max(3.0).min(15.0); // Limit the display size for visibility

            // Choose color based on layout pattern and confidence
            let fill_color = match seat.layout_pattern {
                LayoutPattern::Linear => {
                    if seat.confidence > 0.8 {
                        egui::Color32::from_rgb(0, 0, 255).gamma_multiply(0.4) // Blue for high-confidence linear
                    } else if seat.confidence > 0.6 {
                        egui::Color32::from_rgb(100, 100, 255).gamma_multiply(0.4) // Light blue for medium
                    } else {
                        egui::Color32::from_rgb(200, 200, 255).gamma_multiply(0.4) // Pale blue for low
                    }
                },
                LayoutPattern::Circular => {
                    if seat.confidence > 0.8 {
                        egui::Color32::from_rgb(255, 0, 255).gamma_multiply(0.4) // Magenta for high-confidence circular
                    } else if seat.confidence > 0.6 {
                        egui::Color32::from_rgb(255, 100, 255).gamma_multiply(0.4) // Light magenta for medium
                    } else {
                        egui::Color32::from_rgb(255, 200, 255).gamma_multiply(0.4) // Pale magenta for low
                    }
                },
                LayoutPattern::Grid => {
                    if seat.confidence > 0.8 {
                        egui::Color32::from_rgb(0, 255, 255).gamma_multiply(0.4) // Cyan for high-confidence grid
                    } else if seat.confidence > 0.6 {
                        egui::Color32::from_rgb(100, 255, 255).gamma_multiply(0.4) // Light cyan for medium
                    } else {
                        egui::Color32::from_rgb(200, 255, 255).gamma_multiply(0.4) // Pale cyan for low
                    }
                },
                LayoutPattern::Cluster => {
                    if seat.confidence > 0.8 {
                        egui::Color32::from_rgb(255, 165, 0).gamma_multiply(0.4) // Orange for high-confidence cluster
                    } else if seat.confidence > 0.6 {
                        egui::Color32::from_rgb(255, 200, 100).gamma_multiply(0.4) // Light orange for medium
                    } else {
                        egui::Color32::from_rgb(255, 230, 180).gamma_multiply(0.4) // Pale orange for low
                    }
                },
                LayoutPattern::UShape => {
                    if seat.confidence > 0.8 {
                        egui::Color32::from_rgb(128, 0, 128).gamma_multiply(0.4) // Purple for high-confidence U-shape
                    } else if seat.confidence > 0.6 {
                        egui::Color32::from_rgb(180, 100, 180).gamma_multiply(0.4) // Light purple for medium
                    } else {
                        egui::Color32::from_rgb(220, 200, 220).gamma_multiply(0.4) // Pale purple for low
                    }
                },
                LayoutPattern::TShape => {
                    if seat.confidence > 0.8 {
                        egui::Color32::from_rgb(255, 192, 203).gamma_multiply(0.4) // Pink for high-confidence T-shape
                    } else if seat.confidence > 0.6 {
                        egui::Color32::from_rgb(255, 210, 220).gamma_multiply(0.4) // Light pink for medium
                    } else {
                        egui::Color32::from_rgb(255, 240, 245).gamma_multiply(0.4) // Pale pink for low
                    }
                },
                LayoutPattern::Radial => {
                    if seat.confidence > 0.8 {
                        egui::Color32::from_rgb(0, 128, 0).gamma_multiply(0.4) // Green for high-confidence radial
                    } else if seat.confidence > 0.6 {
                        egui::Color32::from_rgb(100, 200, 100).gamma_multiply(0.4) // Light green for medium
                    } else {
                        egui::Color32::from_rgb(200, 240, 200).gamma_multiply(0.4) // Pale green for low
                    }
                },
                LayoutPattern::Random => {
                    if seat.confidence > 0.8 {
                        egui::Color32::from_rgb(128, 128, 128).gamma_multiply(0.4) // Gray for high-confidence random
                    } else if seat.confidence > 0.6 {
                        egui::Color32::from_rgb(180, 180, 180).gamma_multiply(0.4) // Light gray for medium
                    } else {
                        egui::Color32::from_rgb(220, 220, 220).gamma_multiply(0.4) // Pale gray for low
                    }
                },
            };

            // Draw filled seat circle
            painter.circle_filled(Pos2::new(screen_x, screen_y), screen_radius, fill_color);

            // Draw border - use a darker version of the fill color based on pattern
            let border_color = match seat.layout_pattern {
                LayoutPattern::Linear => egui::Color32::from_rgb(0, 0, 139), // Dark blue
                LayoutPattern::Circular => egui::Color32::from_rgb(139, 0, 139), // Dark magenta
                LayoutPattern::Grid => egui::Color32::from_rgb(0, 139, 139), // Dark cyan
                LayoutPattern::Cluster => egui::Color32::from_rgb(200, 100, 0), // Darker orange
                LayoutPattern::UShape => egui::Color32::from_rgb(128, 0, 128), // Dark purple
                LayoutPattern::TShape => egui::Color32::from_rgb(139, 0, 0), // Dark red
                LayoutPattern::Radial => egui::Color32::DARK_GREEN,
                LayoutPattern::Random => egui::Color32::DARK_GRAY,
            };
            let stroke = Stroke::new(1.5, border_color);
            painter.circle_stroke(Pos2::new(screen_x, screen_y), screen_radius, stroke);

            // Draw direction indicator if enabled
            if self.enhanced_seat_detector.config.enable_direction_detection {
                let dir_end_x = screen_x + (seat.direction.x as f32 * screen_radius * 1.5);
                let dir_end_y = screen_y + (seat.direction.y as f32 * screen_radius * 1.5);

                painter.line_segment(
                    [Pos2::new(screen_x, screen_y), Pos2::new(dir_end_x, dir_end_y)],
                    Stroke::new(1.0, egui::Color32::BLUE)
                );
            }

            // Optionally draw a small label with confidence, type and pattern
            // Only draw label if zoom level is high enough to reduce visual clutter
            if self.zoom > 2.0 {
                let label_pos = Pos2::new(screen_x + screen_radius + 2.0, screen_y - 10.0);
                let pattern_char = match seat.layout_pattern {
                    LayoutPattern::Linear => "L",
                    LayoutPattern::Circular => "C",
                    LayoutPattern::Grid => "G",
                    LayoutPattern::Cluster => "CL",
                    LayoutPattern::UShape => "U",
                    LayoutPattern::TShape => "T",
                    LayoutPattern::Radial => "R",
                    LayoutPattern::Random => "?",
                };
                painter.text(
                    label_pos,
                    egui::Align2::LEFT_CENTER,
                    format!("{}({:.0}%)", pattern_char, seat.confidence * 100.0),
                    egui::FontId::proportional(8.0),
                    egui::Color32::WHITE,
                );
            }
        }
    }
}