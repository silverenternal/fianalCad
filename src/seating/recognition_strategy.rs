use crate::core::entities::Entity;
use crate::core::document::Document;
use crate::dxf_analysis::DxfAnalysisData;
use crate::features::component_mapper::ComponentMapping;
use glam::DVec2;

/// 识别策略枚举
#[derive(Debug, Clone, PartialEq)]
pub enum RecognitionStrategy {
    /// 基于图层名称的识别
    LayerBased { layer_keywords: Vec<String> },
    /// 基于几何算法的识别
    Algorithmic { min_radius: f64, max_radius: f64 },
    /// 混合识别策略
    Hybrid {
        layer_keywords: Vec<String>,
        min_radius: f64,
        max_radius: f64
    },
}

/// 座位信息结构
#[derive(Debug, Clone)]
pub struct SeatInfo {
    pub id: String,
    pub position: DVec2,
    pub radius: f64,
    pub source_type: SourceType,
}

/// 识别来源类型
#[derive(Debug, Clone)]
pub enum SourceType {
    Layer(String),      // 来自图层
    Algorithmic,        // 来自算法
    Hybrid,             // 来自混合策略
}

/// 识别策略trait
pub trait SeatingRecognition {
    /// 从文档中识别座位
    fn recognize_seats(&self, doc: &Document) -> Vec<SeatInfo>;

    /// 从分析数据中识别座位（基于映射文件）
    fn recognize_seats_from_analysis(&self, analysis_data: &DxfAnalysisData, mapping_path: &str) -> Result<Vec<SeatInfo>, Box<dyn std::error::Error>>;

    /// 获取策略描述
    fn description(&self) -> String;
}

impl SeatingRecognition for RecognitionStrategy {
    fn recognize_seats(&self, doc: &Document) -> Vec<SeatInfo> {
        // 旧的实现保持不变，但我们可以考虑在未来弃用
        match self {
            RecognitionStrategy::LayerBased { layer_keywords } => {
                self.recognize_by_layers(doc, layer_keywords)
            },
            RecognitionStrategy::Algorithmic { min_radius, max_radius } => {
                self.recognize_by_algorithm(doc, *min_radius, *max_radius)
            },
            RecognitionStrategy::Hybrid {
                layer_keywords,
                min_radius,
                max_radius
            } => {
                // 先按图层识别，再按算法识别，合并结果
                let mut seats = self.recognize_by_layers(doc, layer_keywords);
                let algorithmic_seats = self.recognize_by_algorithm(doc, *min_radius, *max_radius);

                // 避免重复识别，只添加新发现的座位
                for alg_seat in algorithmic_seats {
                    let is_duplicate = seats.iter().any(|existing_seat| {
                        (existing_seat.position.x - alg_seat.position.x).abs() < 0.01 &&
                        (existing_seat.position.y - alg_seat.position.y).abs() < 0.01
                    });

                    if !is_duplicate {
                        seats.push(alg_seat);
                    }
                }

                seats
            }
        }
    }

    fn recognize_seats_from_analysis(&self, analysis_data: &DxfAnalysisData, mapping_path: &str) -> Result<Vec<SeatInfo>, Box<dyn std::error::Error>> {
        let mapping = ComponentMapping::load_from_file(mapping_path)?;

        let mut seating_candidates = Vec::new();

        // 检查圆形实体
        for circle in &analysis_data.circles {
            if mapping.is_seat_layer(&circle.layer) {
                seating_candidates.push(SeatInfo {
                    id: format!("circle_{}_{}", circle.center[0], circle.center[1]), // 使用位置作为唯一ID
                    position: glam::DVec2::new(circle.center[0], circle.center[1]),
                    radius: circle.radius,
                    source_type: SourceType::Layer(circle.layer.clone()),
                });
            }
        }

        // 检查文本实体（可能代表点）
        for text in &analysis_data.texts {
            if mapping.is_seat_layer(&text.layer) {
                seating_candidates.push(SeatInfo {
                    id: format!("text_{}_{}", text.insert[0], text.insert[1]), // 使用位置作为唯一ID
                    position: glam::DVec2::new(text.insert[0], text.insert[1]),
                    radius: 0.3, // 默认半径
                    source_type: SourceType::Layer(text.layer.clone()),
                });
            }
        }

        // 检查其他实体类型
        for line in &analysis_data.lines {
            if mapping.is_seat_layer(&line.layer) {
                // 使用线段中点作为座位位置
                let midpoint_x = (line.start[0] + line.end[0]) / 2.0;
                let midpoint_y = (line.start[1] + line.end[1]) / 2.0;
                let length = ((line.start[0] - line.end[0]).powi(2) + (line.start[1] - line.end[1]).powi(2)).sqrt();

                seating_candidates.push(SeatInfo {
                    id: format!("line_{}_{}", midpoint_x, midpoint_y),
                    position: glam::DVec2::new(midpoint_x, midpoint_y),
                    radius: length / 2.0,
                    source_type: SourceType::Layer(line.layer.clone()),
                });
            }
        }

        for polyline in &analysis_data.polylines {
            if mapping.is_seat_layer(&polyline.layer) {
                // 使用多段线的第一个点作为座位位置（或者可以计算重心）
                if !polyline.points.is_empty() {
                    let first_point = &polyline.points[0];
                    seating_candidates.push(SeatInfo {
                        id: format!("polyline_{}_{}", first_point[0], first_point[1]),
                        position: glam::DVec2::new(first_point[0], first_point[1]),
                        radius: 0.5, // 默认半径
                        source_type: SourceType::Layer(polyline.layer.clone()),
                    });
                }
            }
        }

        for arc in &analysis_data.arcs {
            if mapping.is_seat_layer(&arc.layer) {
                seating_candidates.push(SeatInfo {
                    id: format!("arc_{}_{}", arc.center[0], arc.center[1]),
                    position: glam::DVec2::new(arc.center[0], arc.center[1]),
                    radius: arc.radius,
                    source_type: SourceType::Layer(arc.layer.clone()),
                });
            }
        }

        Ok(seating_candidates)
    }

    fn description(&self) -> String {
        match self {
            RecognitionStrategy::LayerBased { layer_keywords } => {
                format!("Layer-based recognition (keywords: {:?})", layer_keywords)
            },
            RecognitionStrategy::Algorithmic { min_radius, max_radius } => {
                format!("Algorithmic recognition (radius: {}-{})", min_radius, max_radius)
            },
            RecognitionStrategy::Hybrid { layer_keywords, min_radius, max_radius } => {
                format!(
                    "Hybrid recognition (layers: {:?}, radius: {}-{})",
                    layer_keywords, min_radius, max_radius
                )
            }
        }
    }
}

impl RecognitionStrategy {
    /// 按图层识别座位
    fn recognize_by_layers(&self, doc: &Document, layer_keywords: &[String]) -> Vec<SeatInfo> {
        let mut seating_candidates = Vec::new();

        for (layer_name, layer) in doc.layers() {
            // 检查图层名称是否包含关键词
            let matches_keyword = layer_keywords.iter().any(|keyword| {
                layer_name.to_lowercase().contains(&keyword.to_lowercase())
            });

            if matches_keyword {
                for (entity_id, entity) in layer.entities() {
                    // 检查实体是否为点（INSERT在解析时转换为点）
                    if let Some(point) = entity.as_any().downcast_ref::<crate::core::entities::Point>() {
                        seating_candidates.push(SeatInfo {
                            id: entity_id.clone(),
                            position: *point.position(),
                            radius: 0.3, // 默认半径
                            source_type: SourceType::Layer(layer_name.clone()),
                        });
                    }
                    // 也检查圆形实体
                    else if let Some(circle) = entity.as_any().downcast_ref::<crate::core::entities::Circle>() {
                        seating_candidates.push(SeatInfo {
                            id: entity_id.clone(),
                            position: *circle.center(),
                            radius: circle.radius(),
                            source_type: SourceType::Layer(layer_name.clone()),
                        });
                    }
                }
            }
        }

        seating_candidates
    }

    /// 按算法识别座位
    fn recognize_by_algorithm(&self, doc: &Document, min_radius: f64, max_radius: f64) -> Vec<SeatInfo> {
        let mut seating_candidates = Vec::new();

        for layer in doc.layers().values() {
            for (entity_id, entity) in layer.entities() {
                // 检查圆形实体是否符合半径要求
                if let Some(circle) = entity.as_any().downcast_ref::<crate::core::entities::Circle>() {
                    if circle.radius() >= min_radius && circle.radius() <= max_radius {
                        seating_candidates.push(SeatInfo {
                            id: entity_id.clone(),
                            position: *circle.center(),
                            radius: circle.radius(),
                            source_type: SourceType::Algorithmic,
                        });
                    }
                }
                // 检查小尺寸的矩形或直线，可能代表座椅
                else if let Some(line) = entity.as_any().downcast_ref::<crate::core::entities::Line>() {
                    let length = (*line.start() - *line.end()).length();
                    if length >= min_radius && length <= max_radius {
                        // 使用线段中点作为座位位置
                        let midpoint = (*line.start() + *line.end()) * 0.5;
                        seating_candidates.push(SeatInfo {
                            id: entity_id.clone(),
                            position: midpoint,
                            radius: length / 2.0,
                            source_type: SourceType::Algorithmic,
                        });
                    }
                }
            }
        }

        seating_candidates
    }

    /// 从分析数据中识别座位（基于图层）
    fn recognize_by_layers_from_analysis(&self, analysis_data: &DxfAnalysisData, layer_keywords: &[String]) -> Vec<SeatInfo> {
        let mut seating_candidates = Vec::new();

        // 检查圆形实体
        for circle in &analysis_data.circles {
            let matches_keyword = layer_keywords.iter().any(|keyword| {
                circle.layer.to_lowercase().contains(&keyword.to_lowercase())
            });

            if matches_keyword {
                seating_candidates.push(SeatInfo {
                    id: format!("circle_{}_{}", circle.center[0], circle.center[1]), // 使用位置作为唯一ID
                    position: glam::DVec2::new(circle.center[0], circle.center[1]),
                    radius: circle.radius,
                    source_type: SourceType::Layer(circle.layer.clone()),
                });
            }
        }

        // 检查文本实体（可能代表点）
        for text in &analysis_data.texts {
            let matches_keyword = layer_keywords.iter().any(|keyword| {
                text.layer.to_lowercase().contains(&keyword.to_lowercase())
            });

            if matches_keyword {
                seating_candidates.push(SeatInfo {
                    id: format!("text_{}_{}", text.insert[0], text.insert[1]), // 使用位置作为唯一ID
                    position: glam::DVec2::new(text.insert[0], text.insert[1]),
                    radius: 0.3, // 默认半径
                    source_type: SourceType::Layer(text.layer.clone()),
                });
            }
        }

        // 检查线段实体
        for line in &analysis_data.lines {
            let matches_keyword = layer_keywords.iter().any(|keyword| {
                line.layer.to_lowercase().contains(&keyword.to_lowercase())
            });

            if matches_keyword {
                // 使用线段中点作为座位位置
                let midpoint_x = (line.start[0] + line.end[0]) / 2.0;
                let midpoint_y = (line.start[1] + line.end[1]) / 2.0;
                let length = ((line.start[0] - line.end[0]).powi(2) + (line.start[1] - line.end[1]).powi(2)).sqrt();

                seating_candidates.push(SeatInfo {
                    id: format!("line_{}_{}", midpoint_x, midpoint_y),
                    position: glam::DVec2::new(midpoint_x, midpoint_y),
                    radius: length / 2.0,
                    source_type: SourceType::Layer(line.layer.clone()),
                });
            }
        }

        // 检查多段线实体
        for polyline in &analysis_data.polylines {
            let matches_keyword = layer_keywords.iter().any(|keyword| {
                polyline.layer.to_lowercase().contains(&keyword.to_lowercase())
            });

            if matches_keyword {
                // 使用多段线的第一个点作为座位位置（或者可以计算重心）
                if !polyline.points.is_empty() {
                    let first_point = &polyline.points[0];
                    seating_candidates.push(SeatInfo {
                        id: format!("polyline_{}_{}", first_point[0], first_point[1]),
                        position: glam::DVec2::new(first_point[0], first_point[1]),
                        radius: 0.5, // 默认半径
                        source_type: SourceType::Layer(polyline.layer.clone()),
                    });
                }
            }
        }

        // 检查圆弧实体
        for arc in &analysis_data.arcs {
            let matches_keyword = layer_keywords.iter().any(|keyword| {
                arc.layer.to_lowercase().contains(&keyword.to_lowercase())
            });

            if matches_keyword {
                seating_candidates.push(SeatInfo {
                    id: format!("arc_{}_{}", arc.center[0], arc.center[1]),
                    position: glam::DVec2::new(arc.center[0], arc.center[1]),
                    radius: arc.radius,
                    source_type: SourceType::Layer(arc.layer.clone()),
                });
            }
        }

        seating_candidates
    }

    /// 从分析数据中按算法识别座位
    fn recognize_by_algorithm_from_analysis(&self, analysis_data: &DxfAnalysisData, min_radius: f64, max_radius: f64) -> Vec<SeatInfo> {
        let mut seating_candidates = Vec::new();

        // 检查圆形实体是否符合半径要求
        for circle in &analysis_data.circles {
            if circle.radius >= min_radius && circle.radius <= max_radius {
                seating_candidates.push(SeatInfo {
                    id: format!("circle_{}", seating_candidates.len()),
                    position: glam::DVec2::new(circle.center[0], circle.center[1]),
                    radius: circle.radius,
                    source_type: SourceType::Algorithmic,
                });
            }
        }

        seating_candidates
    }

    /// 从分析数据中识别座位（混合策略）
    fn recognize_by_hybrid_from_analysis(&self, analysis_data: &DxfAnalysisData, layer_keywords: &[String], min_radius: f64, max_radius: f64) -> Vec<SeatInfo> {
        let mut seating_candidates = Vec::new();

        // 先按图层识别
        seating_candidates.extend(self.recognize_by_layers_from_analysis(analysis_data, layer_keywords));

        // 再按算法识别，避免重复
        for circle in &analysis_data.circles {
            if circle.radius >= min_radius && circle.radius <= max_radius {
                // 检查是否已经通过图层策略识别过了
                let is_duplicate = seating_candidates.iter().any(|existing_seat| {
                    (existing_seat.position.x - circle.center[0]).abs() < 0.01 &&
                    (existing_seat.position.y - circle.center[1]).abs() < 0.01
                });

                if !is_duplicate {
                    seating_candidates.push(SeatInfo {
                        id: format!("circle_{}", seating_candidates.len()),
                        position: glam::DVec2::new(circle.center[0], circle.center[1]),
                        radius: circle.radius,
                        source_type: SourceType::Hybrid,
                    });
                }
            }
        }

        seating_candidates
    }

    /// 从分析数据中识别座位
    pub fn recognize_seating_from_analysis(&self, analysis_data: &DxfAnalysisData) -> Vec<SeatInfo> {
        match self {
            RecognitionStrategy::LayerBased { layer_keywords } => {
                self.recognize_by_layers_from_analysis(analysis_data, layer_keywords)
            },
            RecognitionStrategy::Algorithmic { min_radius, max_radius } => {
                self.recognize_by_algorithm_from_analysis(analysis_data, *min_radius, *max_radius)
            },
            RecognitionStrategy::Hybrid { layer_keywords, min_radius, max_radius } => {
                self.recognize_by_hybrid_from_analysis(analysis_data, layer_keywords, *min_radius, *max_radius)
            }
        }
    }

    /// 获取策略名称
    pub fn get_name(&self) -> String {
        match self {
            RecognitionStrategy::LayerBased { .. } => "Layer-based recognition".to_string(),
            RecognitionStrategy::Algorithmic { .. } => "Algorithmic recognition".to_string(),
            RecognitionStrategy::Hybrid { .. } => "Hybrid recognition".to_string(),
        }
    }
}