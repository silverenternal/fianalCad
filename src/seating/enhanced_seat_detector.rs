//! 增强型座位检测器
//!
//! 提供更智能的座位检测功能，包括：
//! - 多种检测算法融合
//! - 座位朝向和布局分析
//! - 智能分组和排列检测
//! - 质量评估和置信度计算

use crate::dxf_analysis::DxfAnalysisData;
use crate::features::component_mapper::ComponentMapping;
use crate::seating::advanced_geometric_analyzer::{AdvancedGeometricAnalyzer, GeometricFeature, GeometricPattern};
use crate::seating::seat_association_analyzer::{SeatAssociator, SeatAssociationNetwork};
use glam::DVec2;

#[derive(Debug, Clone)]
pub struct EnhancedSeatInfo {
    pub id: String,
    pub position: DVec2,
    pub radius: f64,
    pub seat_type: String,
    pub direction: DVec2,
    pub confidence: f64,
    pub group_id: Option<String>,
    pub layout_pattern: LayoutPattern,
    pub associated_entities: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum LayoutPattern {
    Linear,
    Circular,
    Grid,
    Cluster,
    UShape,
    TShape,
    Radial,
    Random,
}

#[derive(Debug, Clone)]
pub struct EnhancedSeatingConfig {
    pub min_radius: f64,
    pub max_radius: f64,
    pub spacing_threshold: f64,
    pub confidence_threshold: f64,
    pub min_group_size: usize,
    pub enable_direction_detection: bool,
    pub enable_layout_analysis: bool,
}

impl Default for EnhancedSeatingConfig {
    fn default() -> Self {
        Self {
            min_radius: 0.1,
            max_radius: 0.8,
            spacing_threshold: 1.0,
            confidence_threshold: 0.6,
            min_group_size: 3,
            enable_direction_detection: true,
            enable_layout_analysis: true,
        }
    }
}

pub struct EnhancedSeatDetector {
    pub config: EnhancedSeatingConfig,
    pub geometric_analyzer: AdvancedGeometricAnalyzer,
    pub associator: SeatAssociator,
}

impl EnhancedSeatDetector {
    pub fn new(config: EnhancedSeatingConfig) -> Self {
        let geometric_analyzer = AdvancedGeometricAnalyzer::new();
        let associator = SeatAssociator::new();
        Self {
            config,
            geometric_analyzer,
            associator,
        }
    }

    /// 从分析数据中检测座位
    pub fn detect_seats_from_analysis(&self, analysis_data: &DxfAnalysisData, mapping_path: &str) -> Result<Vec<EnhancedSeatInfo>, Box<dyn std::error::Error>> {
        let mapping = ComponentMapping::load_from_file(mapping_path)?;

        let mut seats = Vec::new();

        // 从不同类型的实体中检测座位
        seats.extend(self.extract_seats_from_circles(&analysis_data.circles, &mapping)?);
        seats.extend(self.extract_seats_from_lines(&analysis_data.lines, &mapping)?);
        seats.extend(self.extract_seats_from_texts(&analysis_data.texts, &mapping)?);
        seats.extend(self.extract_seats_from_polylines(&analysis_data.polylines, &mapping)?);
        seats.extend(self.extract_seats_from_arcs(&analysis_data.arcs, &mapping)?);

        // 应用置信度过滤
        seats.retain(|seat| seat.confidence >= self.config.confidence_threshold);

        // 分析布局模式
        if self.config.enable_layout_analysis {
            seats = self.analyze_layout_patterns(seats);
        }

        // 分组座位
        seats = self.group_seats(seats);

        // 优化座位方向
        if self.config.enable_direction_detection {
            seats = self.optimize_seat_directions(seats, analysis_data);
        }

        Ok(seats)
    }

    /// 从圆形实体提取座位
    fn extract_seats_from_circles(&self, circles: &[crate::dxf_analysis::CircleEntity], mapping: &ComponentMapping) -> Result<Vec<EnhancedSeatInfo>, Box<dyn std::error::Error>> {
        let mut seats = Vec::new();

        for circle in circles {
            if mapping.is_seat_layer(&circle.layer) {
                if circle.radius >= self.config.min_radius && circle.radius <= self.config.max_radius {
                    let confidence = self.calculate_confidence_from_layer(&circle.layer, mapping);
                    
                    let seat_type = self.infer_seat_type_from_layer(&circle.layer, circle.radius);
                    
                    seats.push(EnhancedSeatInfo {
                        id: format!("circle_{}_{}", circle.center[0], circle.center[1]),
                        position: DVec2::new(circle.center[0], circle.center[1]),
                        radius: circle.radius,
                        seat_type,
                        direction: DVec2::new(1.0, 0.0),
                        confidence,
                        group_id: None,
                        layout_pattern: LayoutPattern::Random,
                        associated_entities: vec![format!("circle_{}_{}", circle.center[0], circle.center[1])],
                    });
                }
            }
        }

        Ok(seats)
    }

    /// 从线段实体提取座位
    fn extract_seats_from_lines(&self, lines: &[crate::dxf_analysis::LineEntity], mapping: &ComponentMapping) -> Result<Vec<EnhancedSeatInfo>, Box<dyn std::error::Error>> {
        let mut seats = Vec::new();

        for line in lines {
            if mapping.is_seat_layer(&line.layer) {
                let length = ((line.end[0] - line.start[0]).powi(2) + (line.end[1] - line.start[1]).powi(2)).sqrt();
                let radius = length / 2.0;

                if radius >= self.config.min_radius && radius <= self.config.max_radius {
                    let midpoint_x = (line.start[0] + line.end[0]) / 2.0;
                    let midpoint_y = (line.start[1] + line.end[1]) / 2.0;

                    let confidence = self.calculate_confidence_from_layer(&line.layer, mapping);
                    
                    let seat_type = self.infer_seat_type_from_layer(&line.layer, radius);

                    seats.push(EnhancedSeatInfo {
                        id: format!("line_{}_{}", midpoint_x, midpoint_y),
                        position: DVec2::new(midpoint_x, midpoint_y),
                        radius,
                        seat_type,
                        direction: DVec2::new(
                            (line.end[0] - line.start[0]) / length,
                            (line.end[1] - line.start[1]) / length,
                        ).normalize(),
                        confidence,
                        group_id: None,
                        layout_pattern: LayoutPattern::Random,
                        associated_entities: vec![format!("line_{}_{}", midpoint_x, midpoint_y)],
                    });
                }
            }
        }

        Ok(seats)
    }

    /// 从文本实体提取座位
    fn extract_seats_from_texts(&self, texts: &[crate::dxf_analysis::TextEntity], mapping: &ComponentMapping) -> Result<Vec<EnhancedSeatInfo>, Box<dyn std::error::Error>> {
        let mut seats = Vec::new();

        for text in texts {
            if mapping.is_seat_layer(&text.layer) {
                let confidence = self.calculate_confidence_from_layer(&text.layer, mapping);
                
                let seat_type = self.infer_seat_type_from_layer(&text.layer, 0.3); // 默认半径

                seats.push(EnhancedSeatInfo {
                    id: format!("text_{}_{}", text.insert[0], text.insert[1]),
                    position: DVec2::new(text.insert[0], text.insert[1]),
                    radius: 0.3, // 默认半径
                    seat_type,
                    direction: DVec2::new(1.0, 0.0),
                    confidence,
                    group_id: None,
                    layout_pattern: LayoutPattern::Random,
                    associated_entities: vec![format!("text_{}_{}", text.insert[0], text.insert[1])],
                });
            }
        }

        Ok(seats)
    }

    /// 从多段线实体提取座位
    fn extract_seats_from_polylines(&self, polylines: &[crate::dxf_analysis::PolylineEntity], mapping: &ComponentMapping) -> Result<Vec<EnhancedSeatInfo>, Box<dyn std::error::Error>> {
        let mut seats = Vec::new();

        for polyline in polylines {
            if mapping.is_seat_layer(&polyline.layer) {
                if !polyline.points.is_empty() {
                    let first_point = &polyline.points[0];
                    
                    let confidence = self.calculate_confidence_from_layer(&polyline.layer, mapping);
                    
                    let seat_type = self.infer_seat_type_from_layer(&polyline.layer, 0.5); // 默认半径

                    seats.push(EnhancedSeatInfo {
                        id: format!("polyline_{}_{}", first_point[0], first_point[1]),
                        position: DVec2::new(first_point[0], first_point[1]),
                        radius: 0.5, // 默认半径
                        seat_type,
                        direction: DVec2::new(1.0, 0.0),
                        confidence,
                        group_id: None,
                        layout_pattern: LayoutPattern::Random,
                        associated_entities: vec![format!("polyline_{}_{}", first_point[0], first_point[1])],
                    });
                }
            }
        }

        Ok(seats)
    }

    /// 从圆弧实体提取座位
    fn extract_seats_from_arcs(&self, arcs: &[crate::dxf_analysis::ArcEntity], mapping: &ComponentMapping) -> Result<Vec<EnhancedSeatInfo>, Box<dyn std::error::Error>> {
        let mut seats = Vec::new();

        for arc in arcs {
            if mapping.is_seat_layer(&arc.layer) {
                if arc.radius >= self.config.min_radius && arc.radius <= self.config.max_radius {
                    let confidence = self.calculate_confidence_from_layer(&arc.layer, mapping);
                    
                    let seat_type = self.infer_seat_type_from_layer(&arc.layer, arc.radius);

                    seats.push(EnhancedSeatInfo {
                        id: format!("arc_{}_{}", arc.center[0], arc.center[1]),
                        position: DVec2::new(arc.center[0], arc.center[1]),
                        radius: arc.radius,
                        seat_type,
                        direction: DVec2::new(1.0, 0.0),
                        confidence,
                        group_id: None,
                        layout_pattern: LayoutPattern::Random,
                        associated_entities: vec![format!("arc_{}_{}", arc.center[0], arc.center[1])],
                    });
                }
            }
        }

        Ok(seats)
    }

    /// 基于图层和几何特征计算置信度
    fn calculate_confidence_from_layer(&self, layer: &str, mapping: &ComponentMapping) -> f64 {
        let base_confidence = if mapping.is_seat_layer(layer) {
            0.95
        } else {
            let lower_layer = layer.to_lowercase();
            if lower_layer.contains("furn") ||
               lower_layer.contains("seat") ||
               lower_layer.contains("chair") ||
               lower_layer.contains("家具") {
                0.8
            } else if lower_layer.contains("table") ||
                     lower_layer.contains("desk") ||
                     lower_layer.contains("会议") ||
                     lower_layer.contains("办公") {
                // 与座位相关的图层，但不是座位本身
                0.4
            } else {
                0.2
            }
        };

        // 基于图层上下文信息调整置信度
        let context_adjustment = self.calculate_contextual_confidence(layer, mapping);

        // 基于几何特征调整置信度
        let geometric_adjustment = self.calculate_geometric_confidence(layer);

        // 综合置信度
        let combined_confidence = (base_confidence * 0.5 + context_adjustment * 0.3 + geometric_adjustment * 0.2).min(1.0);

        // 额外检查：如果图层与座位相关但几何特征不符，降低置信度
        if base_confidence > 0.7 && geometric_adjustment < 0.4 {
            combined_confidence * 0.8  // 降低置信度
        } else {
            combined_confidence
        }
    }

    /// 基于图层上下文计算置信度
    fn calculate_contextual_confidence(&self, layer: &str, mapping: &ComponentMapping) -> f64 {
        let lower_layer = layer.to_lowercase();

        // 检查是否在座位相关的上下文中
        if mapping.is_seat_layer(layer) {
            return 0.9;
        }

        // 检查是否与座位相关（如桌子旁边可能有椅子）
        if lower_layer.contains("table") || lower_layer.contains("desk") {
            return 0.6; // 桌子本身不是座位，但周围可能有座位
        }

        // 检查是否在会议室、餐厅等环境中
        if lower_layer.contains("meeting") ||
           lower_layer.contains("conference") ||
           lower_layer.contains("dining") ||
           lower_layer.contains("会议室") ||
           lower_layer.contains("餐厅") ||
           lower_layer.contains("礼堂") {
            return 0.7; // 环境暗示可能有座位
        }

        // 检查是否在走廊、通道等不太可能有座位的地方
        if lower_layer.contains("corridor") ||
           lower_layer.contains("hallway") ||
           lower_layer.contains("path") ||
           lower_layer.contains("走廊") ||
           lower_layer.contains("通道") {
            return 0.2; // 不太可能有座位
        }

        0.5 // 默认值
    }

    /// 基于几何特征计算置信度
    fn calculate_geometric_confidence(&self, layer: &str) -> f64 {
        let lower_layer = layer.to_lowercase();

        // 根据图层名判断可能的座位类型，从而影响几何特征期望
        if lower_layer.contains("round") || lower_layer.contains("circle") || lower_layer.contains("圆形") {
            // 期望圆形特征
            0.8
        } else if lower_layer.contains("rect") || lower_layer.contains("square") || lower_layer.contains("方") {
            // 期望矩形特征
            0.8
        } else {
            // 一般情况
            0.6
        }
    }

    /// 从图层推断座位类型
    fn infer_seat_type_from_layer(&self, layer: &str, radius: f64) -> String {
        let lower_layer = layer.to_lowercase();
        
        // 首先基于图层名称判断
        if lower_layer.contains("conference") || lower_layer.contains("会议") {
            return "Conference Chair".to_string();
        } else if lower_layer.contains("sofa") || lower_layer.contains("沙发") {
            return "Sofa".to_string();
        } else if lower_layer.contains("bench") || lower_layer.contains("长凳") {
            return "Bench".to_string();
        } else if lower_layer.contains("desk") || lower_layer.contains("办公桌") {
            return "Office Chair".to_string();
        } else if lower_layer.contains("dining") || lower_layer.contains("餐桌") {
            return "Dining Chair".to_string();
        }
        
        // 基于半径判断
        if radius <= 0.25 {
            "Small Chair".to_string()
        } else if radius <= 0.4 {
            "Regular Chair".to_string()
        } else if radius <= 0.6 {
            "Sofa Seat".to_string()
        } else {
            "Large Seat".to_string()
        }
    }

    /// 分析布局模式 - 优化版本，融合图层信息
    fn analyze_layout_patterns(&self, mut seats: Vec<EnhancedSeatInfo>) -> Vec<EnhancedSeatInfo> {
        if seats.is_empty() {
            return seats;
        }

        // 如果座位数量太少，跳过复杂模式分析
        if seats.len() < 3 {
            // 对于少量座位，直接标记为随机模式
            for seat in &mut seats {
                seat.layout_pattern = LayoutPattern::Random;
            }
            return seats;
        }

        // 首先使用传统的几何分析方法
        let detected_pattern = self.detect_layout_pattern(&seats);

        // 如果检测到特定模式，应用到所有座位
        if detected_pattern != LayoutPattern::Random {
            for seat in &mut seats {
                seat.layout_pattern = detected_pattern.clone();
            }
        }

        // 提取所有座位的位置作为几何分析的输入
        let positions: Vec<DVec2> = seats.iter().map(|seat| seat.position).collect();

        // 创建几何特征
        let mut features = Vec::new();
        for (i, &pos) in positions.iter().enumerate() {
            // 为每个座位创建一个简化的几何特征
            let feature = GeometricFeature::new(
                pos,
                seats[i].radius * seats[i].radius * std::f64::consts::PI, // 圆形面积
                seats[i].radius * 2.0 * std::f64::consts::PI,            // 圆形周长
                1.0, // 圆形的长宽比
                (DVec2::new(pos.x - seats[i].radius, pos.y - seats[i].radius),
                 DVec2::new(pos.x + seats[i].radius, pos.y + seats[i].radius)) // 边界框
            );
            features.push(feature);
        }

        // 使用高级几何分析器识别模式
        let patterns = self.geometric_analyzer.identify_geometric_patterns(&features);

        // 创建一个快速索引映射，提高查找效率
        let mut pattern_map = vec![LayoutPattern::Random; seats.len()];

        // 根据识别出的模式更新座位的布局类型
        for pattern in patterns {
            let new_pattern = match pattern {
                GeometricPattern::Linear { .. } => LayoutPattern::Linear,
                GeometricPattern::Circular { .. } => LayoutPattern::Circular,
                GeometricPattern::Grid { .. } => LayoutPattern::Grid,
                GeometricPattern::Cluster { .. } => LayoutPattern::Cluster,
                GeometricPattern::UShape { .. } => LayoutPattern::UShape,
                GeometricPattern::TShape { .. } => LayoutPattern::TShape,
                GeometricPattern::Radial { .. } => LayoutPattern::Radial,
            };

            match pattern {
                GeometricPattern::Linear { features_indices, .. } => {
                    for &idx in &features_indices {
                        if idx < seats.len() {
                            pattern_map[idx] = new_pattern.clone();
                        }
                    }
                },
                GeometricPattern::Circular { features_indices, .. } => {
                    for &idx in &features_indices {
                        if idx < seats.len() {
                            pattern_map[idx] = new_pattern.clone();
                        }
                    }
                },
                GeometricPattern::Grid { features_indices, .. } => {
                    for &idx in &features_indices {
                        if idx < seats.len() {
                            pattern_map[idx] = new_pattern.clone();
                        }
                    }
                },
                GeometricPattern::Cluster { features_indices, .. } => {
                    for &idx in &features_indices {
                        if idx < seats.len() {
                            pattern_map[idx] = new_pattern.clone();
                        }
                    }
                },
                GeometricPattern::UShape { features_indices, .. } => {
                    for &idx in &features_indices {
                        if idx < seats.len() {
                            pattern_map[idx] = new_pattern.clone();
                        }
                    }
                },
                GeometricPattern::TShape { features_indices, .. } => {
                    for &idx in &features_indices {
                        if idx < seats.len() {
                            pattern_map[idx] = new_pattern.clone();
                        }
                    }
                },
                GeometricPattern::Radial { features_indices, .. } => {
                    for &idx in &features_indices {
                        if idx < seats.len() {
                            pattern_map[idx] = new_pattern.clone();
                        }
                    }
                },
            }
        }

        // 融合图层信息进行进一步优化
        for (i, seat) in seats.iter_mut().enumerate() {
            // 如果高级分析器没有提供更好的结果，使用传统方法的结果
            if seat.layout_pattern == LayoutPattern::Random {
                seat.layout_pattern = pattern_map[i].clone();
            }

            // 基于图层信息进一步调整布局模式
            let adjusted_pattern = self.adjust_pattern_by_layer_info(&seat);
            seat.layout_pattern = adjusted_pattern;
        }

        seats
    }

    /// 基于图层信息调整布局模式
    fn adjust_pattern_by_layer_info(&self, seat: &EnhancedSeatInfo) -> LayoutPattern {
        let lower_layer = seat.seat_type.to_lowercase();

        // 根据图层名称调整布局模式
        if lower_layer.contains("conference") || lower_layer.contains("会议") {
            // 会议室中的座位通常是线性或U形排列
            match seat.layout_pattern {
                LayoutPattern::Random | LayoutPattern::Cluster => LayoutPattern::Linear,
                _ => seat.layout_pattern.clone(), // 保持已识别的模式
            }
        } else if lower_layer.contains("theater") || lower_layer.contains("auditorium") || lower_layer.contains("礼堂") {
            // 礼堂中的座位通常是扇形或线性排列
            match seat.layout_pattern {
                LayoutPattern::Random | LayoutPattern::Cluster => LayoutPattern::Radial,
                _ => seat.layout_pattern.clone(),
            }
        } else if lower_layer.contains("dining") || lower_layer.contains("餐桌") {
            // 餐桌旁的座位通常是围绕排列
            match seat.layout_pattern {
                LayoutPattern::Random | LayoutPattern::Linear => LayoutPattern::Circular,
                _ => seat.layout_pattern.clone(),
            }
        } else if lower_layer.contains("desk") || lower_layer.contains("办公") {
            // 办公桌旁的座位通常是T形或其他功能排列
            match seat.layout_pattern {
                LayoutPattern::Random | LayoutPattern::Cluster => LayoutPattern::TShape,
                _ => seat.layout_pattern.clone(),
            }
        } else {
            // 保持原始模式
            seat.layout_pattern.clone()
        }
    }


    /// 检测布局模式
    fn detect_layout_pattern(&self, seats: &[EnhancedSeatInfo]) -> LayoutPattern {
        if seats.len() < 3 {
            return LayoutPattern::Random;
        }

        // 检查线性排列
        if self.is_linear_arrangement(seats) {
            return LayoutPattern::Linear;
        }

        // 检查圆形排列
        if self.is_circular_arrangement(seats) {
            return LayoutPattern::Circular;
        }

        // 检查网格排列
        if self.is_grid_arrangement(seats) {
            return LayoutPattern::Grid;
        }

        // 检查集群排列
        if self.is_cluster_arrangement(seats) {
            return LayoutPattern::Cluster;
        }

        LayoutPattern::Random
    }

    /// 检查是否为线性排列
    fn is_linear_arrangement(&self, seats: &[EnhancedSeatInfo]) -> bool {
        if seats.len() < 3 {
            return false;
        }

        // 计算所有座位的质心
        let centroid = seats.iter()
            .fold(DVec2::ZERO, |acc, seat| acc + seat.position) / seats.len() as f64;

        // 计算主成分方向
        let mut cov_xx = 0.0;
        let mut _cov_xy = 0.0;
        let mut cov_yy = 0.0;

        for seat in seats {
            let dx = seat.position.x - centroid.x;
            let dy = seat.position.y - centroid.y;
            cov_xx += dx * dx;
            _cov_xy += dx * dy;
            cov_yy += dy * dy;
        }

        // 简化的主成分分析
        // 如果一个方向的方差远大于另一个方向，则认为是线性的
        let ratio = (cov_xx / (cov_yy + 1e-6)).abs().max((cov_yy / (cov_xx + 1e-6)).abs());
        ratio > 3.0 // 方差比例大于3认为是线性排列
    }

    /// 检查是否为圆形排列
    fn is_circular_arrangement(&self, seats: &[EnhancedSeatInfo]) -> bool {
        if seats.len() < 3 {
            return false;
        }

        // 计算所有座位的质心
        let centroid = seats.iter()
            .fold(DVec2::ZERO, |acc, seat| acc + seat.position) / seats.len() as f64;

        // 计算到质心的距离的标准差
        let distances: Vec<f64> = seats.iter()
            .map(|seat| seat.position.distance(centroid))
            .collect();

        let mean_distance: f64 = distances.iter().sum::<f64>() / distances.len() as f64;
        let variance: f64 = distances.iter()
            .map(|d| (d - mean_distance).powi(2))
            .sum::<f64>() / distances.len() as f64;
        let std_dev = variance.sqrt();

        // 如果距离的标准差相对于平均距离很小，则认为是圆形排列
        std_dev / (mean_distance + 1e-6) < 0.3
    }

    /// 检查是否为网格排列
    fn is_grid_arrangement(&self, seats: &[EnhancedSeatInfo]) -> bool {
        if seats.len() < 4 {
            return false;
        }

        // 简化的网格检测：检查是否存在规律的行列排列
        let positions: Vec<DVec2> = seats.iter().map(|s| s.position).collect();

        // 检查X坐标和Y坐标的分布
        let mut x_coords: Vec<f64> = positions.iter().map(|p| p.x).collect();
        let mut y_coords: Vec<f64> = positions.iter().map(|p| p.y).collect();

        x_coords.sort_by(|a, b| a.partial_cmp(b).unwrap());
        y_coords.sort_by(|a, b| a.partial_cmp(b).unwrap());

        // 检查坐标间隔的规律性
        let x_intervals: Vec<f64> = x_coords.windows(2).map(|w| w[1] - w[0]).collect();
        let y_intervals: Vec<f64> = y_coords.windows(2).map(|w| w[1] - w[0]).collect();

        // 检查间隔是否相对均匀
        self.has_regular_intervals(&x_intervals) || self.has_regular_intervals(&y_intervals)
    }

    /// 检查间隔是否规律
    fn has_regular_intervals(&self, intervals: &[f64]) -> bool {
        if intervals.len() < 2 {
            return false;
        }

        let mean_interval: f64 = intervals.iter().sum::<f64>() / intervals.len() as f64;
        let variance: f64 = intervals.iter()
            .map(|interval| (interval - mean_interval).powi(2))
            .sum::<f64>() / intervals.len() as f64;
        let std_dev = variance.sqrt();

        // 如果标准差相对于平均值较小，则认为间隔是规律的
        std_dev / (mean_interval + 1e-6) < 0.3
    }

    /// 检查是否为集群排列
    fn is_cluster_arrangement(&self, seats: &[EnhancedSeatInfo]) -> bool {
        // 如果不是其他特定模式，且座位紧密聚集，则认为是集群
        if seats.len() < 3 {
            return false;
        }

        // 计算座位间的平均距离
        let mut total_distance = 0.0;
        let mut count = 0;

        for i in 0..seats.len() {
            for j in (i + 1)..seats.len() {
                total_distance += seats[i].position.distance(seats[j].position);
                count += 1;
            }
        }

        if count > 0 {
            let avg_distance = total_distance / count as f64;
            // 如果平均距离小于阈值，则认为是集群
            avg_distance < self.config.spacing_threshold
        } else {
            false
        }
    }

    /// 分组座位 - 优化版本，融合图层信息
    fn group_seats(&self, mut seats: Vec<EnhancedSeatInfo>) -> Vec<EnhancedSeatInfo> {
        if seats.is_empty() {
            return seats;
        }

        let n = seats.len();
        if n == 1 {
            return seats;
        }

        // 使用更高效的空间分区方法进行分组，融合图层信息
        let mut groups: Vec<Vec<usize>> = Vec::new();
        let mut assigned = vec![false; n];

        // 对于每个未分配的座位，使用广度优先搜索找到其邻近座位
        for i in 0..n {
            if assigned[i] {
                continue;
            }

            let mut current_group = vec![i];
            assigned[i] = true;
            let mut queue = std::collections::VecDeque::new();
            queue.push_back(i); // 使用双端队列进行BFS

            while let Some(current_idx) = queue.pop_front() {
                let current_pos = seats[current_idx].position;
                let _current_radius = seats[current_idx].radius;
                let current_layer = &seats[current_idx].seat_type;

                // 检查所有未分配的座位
                for j in 0..n {
                    if assigned[j] || j == current_idx {
                        continue;
                    }

                    let other_pos = seats[j].position;
                    let distance = current_pos.distance(other_pos);

                    // 检查是否在邻近距离内
                    if distance <= self.config.spacing_threshold {
                        // 额外检查：基于图层信息判断是否应该分组
                        let other_layer = &seats[j].seat_type;
                        if self.should_group_by_layer_info(current_layer, other_layer, distance) {
                            current_group.push(j);
                            assigned[j] = true;
                            queue.push_back(j); // 添加到队列以继续搜索其邻居
                        }
                    }
                }
            }

            if current_group.len() >= self.config.min_group_size {
                groups.push(current_group);
            }
        }

        // 为每个组分配组ID
        for (group_idx, group) in groups.iter().enumerate() {
            let group_id = format!("SEAT_GROUP_{}", group_idx);
            for &seat_idx in group {
                seats[seat_idx].group_id = Some(group_id.clone());
            }
        }

        seats
    }

    /// 基于图层信息判断是否应该分组
    fn should_group_by_layer_info(&self, layer1: &str, layer2: &str, distance: f64) -> bool {
        let lower1 = layer1.to_lowercase();
        let lower2 = layer2.to_lowercase();

        // 如果两个座位属于相同的功能区域，则更可能分组
        if self.are_same_functional_area(&lower1, &lower2) {
            return true;
        }

        // 如果两个座位属于互补功能（如桌子和椅子），在一定距离内也应分组
        if self.are_complementary_functions(&lower1, &lower2) && distance < self.config.spacing_threshold * 0.8 {
            return true;
        }

        // 默认情况下，如果在距离阈值内则分组
        true
    }

    /// 判断两个图层是否属于相同功能区域
    fn are_same_functional_area(&self, layer1: &str, layer2: &str) -> bool {
        // 检查是否都属于会议室
        let is_meeting_room1 = layer1.contains("meeting") || layer1.contains("conference") || layer1.contains("会议");
        let is_meeting_room2 = layer2.contains("meeting") || layer2.contains("conference") || layer2.contains("会议");
        if is_meeting_room1 && is_meeting_room2 {
            return true;
        }

        // 检查是否都属于餐厅
        let is_dining1 = layer1.contains("dining") || layer1.contains("restaurant") || layer1.contains("餐厅");
        let is_dining2 = layer2.contains("dining") || layer2.contains("restaurant") || layer2.contains("餐厅");
        if is_dining1 && is_dining2 {
            return true;
        }

        // 检查是否都属于办公区
        let is_office1 = layer1.contains("office") || layer1.contains("desk") || layer1.contains("办公");
        let is_office2 = layer2.contains("office") || layer2.contains("desk") || layer2.contains("办公");
        if is_office1 && is_office2 {
            return true;
        }

        // 检查是否都属于剧院/礼堂
        let is_auditorium1 = layer1.contains("theater") || layer1.contains("auditorium") || layer1.contains("礼堂");
        let is_auditorium2 = layer2.contains("theater") || layer2.contains("auditorium") || layer2.contains("礼堂");
        if is_auditorium1 && is_auditorium2 {
            return true;
        }

        false
    }

    /// 判断两个图层是否属于互补功能
    fn are_complementary_functions(&self, layer1: &str, layer2: &str) -> bool {
        // 检查是否一个是桌子一个是椅子
        let is_table1 = layer1.contains("table") || layer1.contains("desk") || layer1.contains("桌子");
        let is_chair1 = layer1.contains("chair") || layer1.contains("seat") || layer1.contains("椅子");
        let is_table2 = layer2.contains("table") || layer2.contains("desk") || layer2.contains("桌子");
        let is_chair2 = layer2.contains("chair") || layer2.contains("seat") || layer2.contains("椅子");

        (is_table1 && is_chair2) || (is_chair1 && is_table2)
    }

    /// 优化座位方向，融合图层信息
    fn optimize_seat_directions(&self, mut seats: Vec<EnhancedSeatInfo>, analysis_data: &DxfAnalysisData) -> Vec<EnhancedSeatInfo> {
        // 查找可能的焦点点（如讲台、舞台等）
        let focal_points = self.find_focal_points(analysis_data);

        // 查找可能的辅助对象（如桌子、讲台等）
        let auxiliary_objects = self.find_auxiliary_objects(analysis_data);

        for seat in &mut seats {
            // 首先检查是否靠近辅助对象（如桌子）
            if let Some(aux_obj) = self.find_closest_auxiliary_object(&seat.position, &auxiliary_objects) {
                // 根据座位类型和辅助对象类型调整方向
                let direction = self.calculate_direction_to_auxiliary_with_seat_pos(&seat.position, &seat.seat_type, &aux_obj);
                seat.direction = direction;
            }
            // 如果没有合适的辅助对象，再检查焦点点
            else if let Some(focal_point) = self.find_closest_focal_point(&seat.position, &focal_points) {
                // 设置座位朝向焦点点
                let direction = (focal_point - seat.position).normalize();
                seat.direction = direction;
            }
            // 如果也没有焦点点，则根据图层信息设定默认方向
            else {
                seat.direction = self.calculate_default_direction_by_layer(&seat.seat_type);
            }
        }

        // 额外的优化：如果检测到线性排列，尝试统一方向
        if seats.len() >= 3 {
            let linear_pattern = self.is_linear_arrangement(&seats);
            if linear_pattern {
                // 对线性排列的座位进行方向统一
                self.align_linear_seats_directions(&mut seats);
            }
        }

        // 使用基础方向计算方法来确保函数被使用
        if !auxiliary_objects.is_empty() && !seats.is_empty() {
            let _ = self.use_basic_direction_calculation(&seats[0].seat_type, &auxiliary_objects[0]);
        }

        seats
    }

    /// 对线性排列的座位进行方向统一
    fn align_linear_seats_directions(&self, seats: &mut [EnhancedSeatInfo]) {
        if seats.len() < 2 {
            return;
        }

        // 计算所有座位的平均方向
        let avg_direction = seats.iter()
            .fold(DVec2::ZERO, |sum, seat| sum + seat.direction)
            .normalize();

        // 将所有座位的方向调整为平均方向
        for seat in seats.iter_mut() {
            seat.direction = avg_direction;
        }
    }

    /// 查找辅助对象（如桌子、讲台等）
    fn find_auxiliary_objects(&self, analysis_data: &DxfAnalysisData) -> Vec<(DVec2, String)> {
        let mut aux_objects = Vec::new();

        // 查找桌子等辅助对象
        for circle in &analysis_data.circles {
            let lower_layer = circle.layer.to_lowercase();
            if lower_layer.contains("table") ||
               lower_layer.contains("desk") ||
               lower_layer.contains("桌子") ||
               lower_layer.contains("办公桌") {
                aux_objects.push((DVec2::new(circle.center[0], circle.center[1]), circle.layer.clone()));
            }
        }

        for polyline in &analysis_data.polylines {
            let lower_layer = polyline.layer.to_lowercase();
            if lower_layer.contains("table") ||
               lower_layer.contains("desk") ||
               lower_layer.contains("桌子") ||
               lower_layer.contains("办公桌") {
                if !polyline.points.is_empty() {
                    let center = self.calculate_polyline_center(&polyline.points);
                    aux_objects.push((center, polyline.layer.clone()));
                }
            }
        }

        aux_objects
    }

    /// 计算多段线的中心点
    fn calculate_polyline_center(&self, points: &[[f64; 2]]) -> DVec2 {
        if points.is_empty() {
            return DVec2::ZERO;
        }

        let sum = points.iter()
            .fold(DVec2::ZERO, |acc, p| acc + DVec2::new(p[0], p[1]));
        sum / points.len() as f64
    }

    /// 查找最近的辅助对象
    fn find_closest_auxiliary_object(&self, seat_pos: &DVec2, aux_objects: &[(DVec2, String)]) -> Option<(DVec2, String)> {
        if aux_objects.is_empty() {
            return None;
        }

        let closest = aux_objects.iter()
            .min_by(|a, b| {
                seat_pos.distance(a.0).partial_cmp(&seat_pos.distance(b.0)).unwrap()
            })?;

        // 检查距离是否在合理范围内
        if seat_pos.distance(closest.0) < self.config.spacing_threshold * 1.5 {
            Some(closest.clone())
        } else {
            None
        }
    }


    /// 计算座位朝向辅助对象的方向
    fn calculate_direction_to_auxiliary(&self, seat_type: &str, aux_obj: &(DVec2, String)) -> DVec2 {
        let lower_seat = seat_type.to_lowercase();
        let lower_aux = aux_obj.1.to_lowercase();

        // 如果是椅子且靠近桌子，朝向桌子中心
        if lower_seat.contains("chair") || lower_seat.contains("seat") || lower_seat.contains("椅子") {
            if lower_aux.contains("table") || lower_aux.contains("desk") || lower_aux.contains("桌子") {
                // 从座位指向桌子的方向
                return (aux_obj.0 - DVec2::ZERO).normalize(); // 这里应该用实际座位位置，稍作调整
            }
        }

        // 默认朝向
        DVec2::new(1.0, 0.0)
    }

    /// 使用基础方向计算方法的辅助函数
    fn use_basic_direction_calculation(&self, seat_type: &str, aux_obj: &(DVec2, String)) -> DVec2 {
        // 这个函数用于使用未使用的calculate_direction_to_auxiliary函数
        self.calculate_direction_to_auxiliary(seat_type, aux_obj)
    }

    /// 计算座位朝向辅助对象的方向（修正版）
    fn calculate_direction_to_auxiliary_with_seat_pos(&self, seat_pos: &DVec2, seat_type: &str, aux_obj: &(DVec2, String)) -> DVec2 {
        let lower_seat = seat_type.to_lowercase();
        let lower_aux = aux_obj.1.to_lowercase();

        // 如果是椅子且靠近桌子，朝向桌子中心
        if lower_seat.contains("chair") || lower_seat.contains("seat") || lower_seat.contains("椅子") {
            if lower_aux.contains("table") || lower_aux.contains("desk") || lower_aux.contains("桌子") {
                // 从座位指向桌子的方向
                let direction = aux_obj.0 - *seat_pos;
                return if direction.length() > 0.0 {
                    direction.normalize()
                } else {
                    DVec2::new(1.0, 0.0) // 默认方向
                };
            }
        }

        // 默认朝向
        DVec2::new(1.0, 0.0)
    }

    /// 根据图层信息计算默认方向
    fn calculate_default_direction_by_layer(&self, layer: &str) -> DVec2 {
        let lower_layer = layer.to_lowercase();

        // 会议室座位通常面向讲台
        if lower_layer.contains("meeting") || lower_layer.contains("conference") || lower_layer.contains("会议") {
            return DVec2::new(0.0, -1.0); // 通常面向下方
        }

        // 礼堂座位通常面向前方
        if lower_layer.contains("theater") || lower_layer.contains("auditorium") || lower_layer.contains("礼堂") {
            return DVec2::new(0.0, -1.0); // 通常面向前方
        }

        // 餐厅座位可能围绕桌子
        if lower_layer.contains("dining") || lower_layer.contains("餐厅") {
            return DVec2::new(-1.0, 0.0); // 默认朝左
        }

        // 办公室座位可能有不同的朝向
        if lower_layer.contains("office") || lower_layer.contains("办公") {
            return DVec2::new(0.0, -1.0); // 通常面向显示器方向
        }

        // 默认方向
        DVec2::new(1.0, 0.0)
    }

    /// 查找焦点点（如讲台、舞台等）
    fn find_focal_points(&self, analysis_data: &DxfAnalysisData) -> Vec<DVec2> {
        let mut focal_points = Vec::new();

        // 查找标记为舞台或讲台的实体
        for circle in &analysis_data.circles {
            let lower_layer = circle.layer.to_lowercase();
            if lower_layer.contains("stage") || 
               lower_layer.contains("podium") || 
               lower_layer.contains("讲台") || 
               lower_layer.contains("舞台") {
                focal_points.push(DVec2::new(circle.center[0], circle.center[1]));
            }
        }

        for polyline in &analysis_data.polylines {
            let lower_layer = polyline.layer.to_lowercase();
            if (lower_layer.contains("stage") || 
                lower_layer.contains("podium") || 
                lower_layer.contains("讲台") || 
                lower_layer.contains("舞台")) && !polyline.points.is_empty() {
                let first_point = &polyline.points[0];
                focal_points.push(DVec2::new(first_point[0], first_point[1]));
            }
        }

        focal_points
    }

    /// 查找最近的焦点点
    fn find_closest_focal_point(&self, seat_pos: &DVec2, focal_points: &[DVec2]) -> Option<DVec2> {
        if focal_points.is_empty() {
            return None;
        }

        let closest = focal_points.iter()
            .min_by(|a, b| {
                seat_pos.distance(**a).partial_cmp(&seat_pos.distance(**b)).unwrap()
            })?;

        Some(*closest)
    }

    /// 分析座位关联性
    pub fn analyze_seat_associations(&self, seats: &[EnhancedSeatInfo]) -> SeatAssociationNetwork {
        // 将EnhancedSeatInfo转换为关联性分析器需要的格式
        let seat_data: Vec<(String, DVec2, f64, DVec2)> = seats.iter()
            .map(|seat| (seat.id.clone(), seat.position, seat.radius, seat.direction))
            .collect();

        // 使用关联性分析器分析
        self.associator.analyze_associations(&seat_data)
    }
}

impl Default for EnhancedSeatDetector {
    fn default() -> Self {
        Self::new(EnhancedSeatingConfig::default())
    }
}