//! 企业级座位识别系统
//!
//! 提供高级座位识别功能，包括：
//! - 多种座位类型识别
//! - 智能上下文感知
//! - 质量评估和置信度计算
//! - 座位分组和排列分析
//! - 座位方向优化
//! - 统计分析

use crate::core::entities::{Entity, Point, Line, Circle};
use crate::core::extended_entity::BoundingBox;
use crate::core::document::Document;
use crate::dxf_analysis::{DxfAnalysisData, CircleEntity, TextEntity, LineEntity, PolylineEntity, ArcEntity};
use crate::features::component_mapper::ComponentMapping;
use crate::utils::error::{CadResult};
use glam::DVec2;

// 为了简化，我们在这里定义所需的类型
#[derive(Debug, Clone)]
pub enum SeatType {
    ConferenceChair,
    Chair,
    Sofa,
    Bench,
}

#[derive(Debug, Clone)]
pub struct SeatingRecognitionConfig {
    pub min_radius: f64,
    pub max_radius: f64,
    pub spacing_threshold: f64,
    pub quality_threshold: f64,
    pub type_confidence_threshold: f64,
    pub min_group_size: usize,
}

impl Default for SeatingRecognitionConfig {
    fn default() -> Self {
        Self {
            min_radius: 0.1,      // 0.1m minimum radius
            max_radius: 0.8,      // 0.8m maximum radius
            spacing_threshold: 1.0, // 1.0m spacing threshold
            quality_threshold: 0.5, // 50% quality threshold
            type_confidence_threshold: 0.6, // 60% confidence threshold
            min_group_size: 3,    // minimum 3 seats per group
        }
    }
}

#[derive(Debug, Clone)]
pub struct SeatInfo {
    pub id: String,
    pub position: DVec2,
    pub radius: f64,
    pub seat_type: SeatType,
    pub direction: DVec2,
    pub quality_score: f64,
    pub confidence: f64,
    pub group_id: Option<String>,
    pub visibility: f64,
    pub proximity: f64,
    pub alignment: f64,
    pub associated_entity_ids: Vec<String>,
}

#[derive(Debug)]
pub struct RecognitionStats {
    pub total_entities_processed: usize,
    pub seats_identified: usize,
    pub seats_filtered_out: usize,
    pub average_confidence: f64,
    pub processing_time_ms: u128,
}

/// 企业级座位识别器
pub struct EnterpriseSeatingRecognizer {
    pub config: SeatingRecognitionConfig,
}

impl EnterpriseSeatingRecognizer {
    /// 创建新的识别器实例
    pub fn new(config: SeatingRecognitionConfig) -> Self {
        Self { config }
    }

    /// 执行座位识别
    pub fn recognize_seating(&self, doc: &Document) -> CadResult<Vec<SeatInfo>> {
        let mut seats = Vec::new();

        // 遍历所有图层和实体
        for (layer_name, layer) in doc.layers() {
            // 检查是否为家具图层
            if self.is_furniture_layer(layer_name) {
                for (entity_id, entity) in layer.entities() {
                    // 尝试将实体识别为座位
                    if let Some(seat_info) = self.recognize_single_seat(entity_id, entity.as_ref(), doc)? {
                        seats.push(seat_info);
                    }
                }
            }
        }

        // 后处理座位数据
        let processed_seats = self.post_process_seats_from_doc(seats, doc)?;

        Ok(processed_seats)
    }

    /// 识别单个座位
    fn recognize_single_seat(&self, entity_id: &str, entity: &dyn Entity, doc: &Document) -> CadResult<Option<SeatInfo>> {
        // 检查实体是否符合座位的基本几何特征
        if !self.is_valid_seat_geometry(entity)? {
            return Ok(None);
        }
        
        // 计算座位的基本属性
        let position = self.get_entity_center(entity).unwrap_or_else(|| DVec2::new(0.0, 0.0));
        let radius = self.calculate_seat_radius(entity)?;
        
        // 检查半径是否在有效范围内
        if radius < self.config.min_radius || radius > self.config.max_radius {
            return Ok(None);
        }
        
        // 识别座位类型
        let seat_type = self.identify_seat_type(entity, doc)?;
        
        // 计算座位方向
        let direction = self.calculate_seat_direction(entity, doc)?;
        
        // 计算质量评分
        let quality_score = self.calculate_quality_score(entity, doc)?;
        
        // 计算置信度
        let confidence = self.calculate_confidence(entity, doc)?;
        
        // 计算可见性
        let visibility = self.calculate_visibility(entity, doc)?;
        
        // 计算邻近度
        let proximity = self.calculate_proximity(entity, doc)?;
        
        // 计算排列度
        let alignment = self.calculate_alignment(entity, doc)?;
        
        // 创建座位信息
        let seat_info = SeatInfo {
            id: entity_id.to_string(),
            position,
            radius,
            seat_type,
            direction,
            quality_score,
            confidence,
            group_id: None, // 后续处理中确定
            visibility,
            proximity,
            alignment,
            associated_entity_ids: vec![entity_id.to_string()],
        };
        
        Ok(Some(seat_info))
    }

    /// 检查实体是否符合座位的基本几何特征
    fn is_valid_seat_geometry(&self, entity: &dyn Entity) -> CadResult<bool> {
        // 检查实体是否为圆形或近似圆形
        if let Some(circle) = entity.as_any().downcast_ref::<Circle>() {
            return Ok(circle.radius() >= self.config.min_radius && circle.radius() <= self.config.max_radius);
        }
        
        // 检查实体是否为点（可能表示座位中心）
        if entity.as_any().downcast_ref::<Point>().is_some() {
            return Ok(true); // 点可以作为座位中心
        }
        
        // 检查实体是否为线段（可能表示座椅边框）
        if let Some(line) = entity.as_any().downcast_ref::<Line>() {
            let length = self.get_entity_length(line);
            // 检查线段长度是否在合理范围内
            return Ok(length >= self.config.min_radius * 2.0 && length <= self.config.max_radius * 4.0);
        }
        
        // 对于其他类型的实体，检查其边界框是否接近正方形
        let bbox = self.get_entity_bounding_box(entity);
        let width = bbox.max.x - bbox.min.x;
        let height = bbox.max.y - bbox.min.y;
        let aspect_ratio = width.max(height) / width.min(height);
        
        // 如果长宽比小于某个阈值，认为是近似正方形，可能是座椅
        Ok(aspect_ratio <= 2.0 && width <= self.config.max_radius * 2.0 && height <= self.config.max_radius * 2.0)
    }

    /// 计算座位半径
    fn calculate_seat_radius(&self, entity: &dyn Entity) -> CadResult<f64> {
        if let Some(circle) = entity.as_any().downcast_ref::<Circle>() {
            return Ok(circle.radius());
        }
        
        if let Some(line) = entity.as_any().downcast_ref::<Line>() {
            return Ok(self.get_entity_length(line) / 2.0); // 将线段长度的一半作为半径
        }
        
        // 对于其他实体，使用边界框的平均尺寸
        let bbox = self.get_entity_bounding_box(entity);
        let width = bbox.max.x - bbox.min.x;
        let height = bbox.max.y - bbox.min.y;
        Ok((width + height) / 4.0) // 平均尺寸的一半
    }

    /// 识别座位类型
    fn identify_seat_type(&self, entity: &dyn Entity, _doc: &Document) -> CadResult<SeatType> {
        // 基于几何特征识别类型
        let radius = self.calculate_seat_radius(entity)?;
        
        if radius <= 0.25 {
            Ok(SeatType::ConferenceChair)
        } else if radius <= 0.4 {
            Ok(SeatType::Chair)
        } else if radius <= 0.6 {
            Ok(SeatType::Sofa)
        } else {
            Ok(SeatType::Bench)
        }
    }

    /// 计算座位方向
    fn calculate_seat_direction(&self, entity: &dyn Entity, _doc: &Document) -> CadResult<DVec2> {
        // 对于圆形实体，默认方向为X轴正方向
        if entity.as_any().downcast_ref::<Circle>().is_some() {
            return Ok(DVec2::new(1.0, 0.0));
        }

        // 对于线段实体，使用线段的方向
        if let Some(line) = entity.as_any().downcast_ref::<Line>() {
            let dx = line.end().x - line.start().x;
            let dy = line.end().y - line.start().y;
            let length = (dx * dx + dy * dy).sqrt();
            if length > 0.0 {
                return Ok(DVec2::new(dx / length, dy / length));
            }
        }

        // 默认方向
        Ok(DVec2::new(1.0, 0.0))
    }

    /// 计算质量评分
    fn calculate_quality_score(&self, entity: &dyn Entity, doc: &Document) -> CadResult<f64> {
        let mut score = 0.0_f64;
        
        // 基于几何特征的质量评分
        let radius = self.calculate_seat_radius(entity)?;
        let ideal_radius = (self.config.min_radius + self.config.max_radius) / 2.0;
        let radius_score = 1.0 - ((radius - ideal_radius) / ideal_radius).abs().min(1.0);
        score += radius_score * 0.3;
        
        // 基于形状的质量评分
        let shape_score = self.calculate_shape_score(entity)?;
        score += shape_score * 0.3;
        
        // 基于上下文的质量评分
        let context_score = self.calculate_context_score(entity, doc)?;
        score += context_score * 0.4;
        
        Ok(score.clamp(0.0, 1.0))
    }

    /// 计算形状评分
    fn calculate_shape_score(&self, entity: &dyn Entity) -> CadResult<f64> {
        // 对于圆形，形状评分为1.0
        if entity.as_any().downcast_ref::<Circle>().is_some() {
            return Ok(1.0);
        }
        
        // 对于其他形状，基于边界框的长宽比评分
        let bbox = self.get_entity_bounding_box(entity);
        let width = bbox.max.x - bbox.min.x;
        let height = bbox.max.y - bbox.min.y;
        let aspect_ratio = width.max(height) / width.min(height);
        
        // 长宽比越接近1，形状评分越高
        let ratio_score = 1.0 - (aspect_ratio - 1.0).abs().min(1.0);
        Ok(ratio_score)
    }

    /// 计算上下文评分
    fn calculate_context_score(&self, entity: &dyn Entity, doc: &Document) -> CadResult<f64> {
        // 检查附近是否有桌子、讲台等设施
        let position = self.get_entity_center(entity).unwrap_or_else(|| DVec2::new(0.0, 0.0));
        let nearby_entities = self.find_nearby_entities(position, 2.0, doc)?;
        
        let mut score = 0.5_f64; // 基础分数
        
        // 如果附近有桌子，增加分数
        for (_, nearby_entity) in &nearby_entities {
            if self.is_table_like(nearby_entity.as_ref()) {
                score += 0.2;
            }
        }
        
        // 如果附近有讲台或舞台，增加分数
        for (_, nearby_entity) in &nearby_entities {
            if self.is_stage_like(nearby_entity.as_ref()) {
                score += 0.3;
            }
        }
        
        Ok(score.clamp(0.0, 1.0))
    }

    /// 计算置信度
    fn calculate_confidence(&self, entity: &dyn Entity, doc: &Document) -> CadResult<f64> {
        let quality_score = self.calculate_quality_score(entity, doc)?;
        let context_score = self.calculate_context_score(entity, doc)?;
        
        // 置信度是质量和上下文评分的加权平均
        let confidence = (quality_score * 0.6 + context_score * 0.4).clamp(0.0, 1.0);
        
        Ok(confidence)
    }

    /// 计算可见性
    fn calculate_visibility(&self, entity: &dyn Entity, doc: &Document) -> CadResult<f64> {
        let _position = self.get_entity_center(entity).unwrap_or_else(|| DVec2::new(0.0, 0.0));
        
        // 检查该位置是否被其他实体遮挡
        let mut visible_area = 1.0_f64;
        
        for layer in doc.layers().values() {
            for other_entity in layer.entities().values() {
                if other_entity.id() != entity.id() {
                    // 检查遮挡情况
                    if self.entities_overlap(entity, other_entity.as_ref())? {
                        // 根据遮挡程度减少可见性
                        visible_area *= 0.8; // 简化的遮挡模型
                    }
                }
            }
        }
        
        Ok(visible_area.clamp(0.0, 1.0))
    }

    /// 计算邻近度
    fn calculate_proximity(&self, entity: &dyn Entity, doc: &Document) -> CadResult<f64> {
        let position = self.get_entity_center(entity).unwrap_or_else(|| DVec2::new(0.0, 0.0));
        let nearby_seats = self.find_nearby_seats(position, self.config.spacing_threshold, doc)?;
        
        // 邻近度基于附近座位的数量和距离
        let count_factor = (nearby_seats.len() as f64 / 10.0).min(1.0); // 最多考虑10个附近座位
        let distance_factor = if nearby_seats.is_empty() {
            0.0
        } else {
            let avg_distance: f64 = nearby_seats.iter()
                .map(|(_, pos)| position.distance(*pos))
                .sum::<f64>() / nearby_seats.len() as f64;
            (1.0 - avg_distance / self.config.spacing_threshold).max(0.0)
        };
        
        Ok((count_factor * 0.6 + distance_factor * 0.4).clamp(0.0, 1.0))
    }

    /// 计算排列度
    fn calculate_alignment(&self, entity: &dyn Entity, doc: &Document) -> CadResult<f64> {
        let position = self.get_entity_center(entity).unwrap_or_else(|| DVec2::new(0.0, 0.0));
        let nearby_seats = self.find_nearby_seats(position, self.config.spacing_threshold * 2.0, doc)?;
        
        if nearby_seats.len() < 2 {
            return Ok(0.0);
        }
        
        // 检测排列模式
        let alignment_score = self.detect_alignment_pattern(&position, &nearby_seats)?;
        
        Ok(alignment_score.clamp(0.0, 1.0))
    }

    /// 检测排列模式
    fn detect_alignment_pattern(&self, center_pos: &DVec2, nearby_seats: &[(String, DVec2)]) -> CadResult<f64> {
        // 简化的排列检测：检查是否大致在一条直线上或一个圆上
        if nearby_seats.len() < 3 {
            return Ok(0.0);
        }
        
        // 检查线性排列
        let linear_alignment = self.check_linear_alignment(center_pos, nearby_seats)?;
        
        // 检查圆形排列
        let circular_alignment = self.check_circular_alignment(center_pos, nearby_seats)?;
        
        // 返回最高排列度
        Ok(linear_alignment.max(circular_alignment))
    }

    /// 检查线性排列
    fn check_linear_alignment(&self, center_pos: &DVec2, nearby_seats: &[(String, DVec2)]) -> CadResult<f64> {
        // 简化的线性排列检测
        let positions: Vec<DVec2> = nearby_seats.iter().map(|(_, pos)| *pos).collect();
        
        // 计算主要方向
        let mut avg_direction = DVec2::new(0.0, 0.0);
        for pos in &positions {
            let diff = DVec2::new(pos.x - center_pos.x, pos.y - center_pos.y);
            avg_direction += diff.normalize();
        }
        avg_direction = avg_direction.normalize();
        
        // 检查其他点是否大致沿此方向排列
        let mut aligned_count = 0;
        for pos in &positions {
            let diff = DVec2::new(pos.x - center_pos.x, pos.y - center_pos.y);
            let dot_product = avg_direction.dot(diff.normalize());
            if dot_product.abs() > 0.8 { // 余弦值大于0.8表示角度小于约37度
                aligned_count += 1;
            }
        }
        
        Ok((aligned_count as f64 / positions.len() as f64).clamp(0.0, 1.0))
    }

    /// 检查圆形排列
    fn check_circular_alignment(&self, center_pos: &DVec2, nearby_seats: &[(String, DVec2)]) -> CadResult<f64> {
        // 简化的圆形排列检测
        if nearby_seats.is_empty() {
            return Ok(0.0);
        }
        
        // 计算平均半径
        let avg_radius: f64 = nearby_seats.iter()
            .map(|(_, pos)| center_pos.distance(*pos))
            .sum::<f64>() / nearby_seats.len() as f64;
        
        // 检查点是否大致在同一半径上
        let mut consistent_radius_count = 0;
        for (_, pos) in nearby_seats {
            let distance = center_pos.distance(*pos);
            if (distance - avg_radius).abs() < avg_radius * 0.2 { // 半径变化不超过20%
                consistent_radius_count += 1;
            }
        }
        
        Ok((consistent_radius_count as f64 / nearby_seats.len() as f64).clamp(0.0, 1.0))
    }

    /// 后处理座位数据（基于文档）
    fn post_process_seats_from_doc(&self, mut seats: Vec<SeatInfo>, doc: &Document) -> CadResult<Vec<SeatInfo>> {
        // 1. 分组座位
        let grouped_seats = self.group_seats(&mut seats, doc)?;

        // 2. 优化座位方向
        let oriented_seats = self.optimize_seat_orientations(grouped_seats, doc)?;

        // 3. 过滤低质量座位
        let filtered_seats = self.filter_low_quality_seats(oriented_seats)?;

        Ok(filtered_seats)
    }

    /// 分组座位
    fn group_seats(&self, seats: &mut [SeatInfo], _doc: &Document) -> CadResult<Vec<SeatInfo>> {
        // 使用聚类算法将相近的座位分组
        let mut groups: Vec<Vec<usize>> = Vec::new();
        let mut used = vec![false; seats.len()];
        
        for i in 0..seats.len() {
            if used[i] {
                continue;
            }
            
            let mut current_group = vec![i];
            used[i] = true;
            
            // 查找与当前座位相近的其他座位
            for j in (i + 1)..seats.len() {
                if used[j] {
                    continue;
                }
                
                let dist = seats[i].position.distance(seats[j].position);
                if dist <= self.config.spacing_threshold * 1.5 {
                    current_group.push(j);
                    used[j] = true;
                }
            }
            
            if current_group.len() >= self.config.min_group_size {
                groups.push(current_group);
            }
        }
        
        // 为每个组分配组ID
        for (group_idx, group) in groups.iter().enumerate() {
            let group_id = format!("GROUP_{}", group_idx);
            for &seat_idx in group {
                seats[seat_idx].group_id = Some(group_id.clone());
            }
        }
        
        Ok(seats.to_vec())
    }

    /// 优化座位方向
    fn optimize_seat_orientations(&self, mut seats: Vec<SeatInfo>, doc: &Document) -> CadResult<Vec<SeatInfo>> {
        // 基于环境特征（如舞台、讲台方向）优化座位方向
        let stage_direction = self.find_stage_direction(doc)?;
        
        for seat in &mut seats {
            // 如果检测到舞台方向，尝试将座位朝向舞台
            if let Some(stage_dir) = stage_direction {
                // 计算从座位到舞台的向量
                let to_stage = DVec2::new(
                    stage_dir.x - seat.position.x,
                    stage_dir.y - seat.position.y,
                ).normalize();
                
                // 检查当前方向与理想方向的差异
                let dot_product = seat.direction.dot(to_stage);
                if dot_product < 0.0 {
                    // 如果方向相反，翻转方向
                    seat.direction = -seat.direction;
                }
            }
        }
        
        Ok(seats)
    }

    /// 过滤低质量座位
    fn filter_low_quality_seats(&self, seats: Vec<SeatInfo>) -> CadResult<Vec<SeatInfo>> {
        Ok(seats.into_iter()
            .filter(|seat| {
                seat.quality_score >= self.config.quality_threshold &&
                seat.confidence >= self.config.type_confidence_threshold
            })
            .collect())
    }

    /// 查找舞台方向
    fn find_stage_direction(&self, doc: &Document) -> CadResult<Option<DVec2>> {
        // 简化的舞台查找：查找标记为舞台的实体
        for (layer_name, layer) in doc.layers() {
            if layer_name.to_lowercase().contains("stage") || 
               layer_name.to_lowercase().contains("podium") ||
               layer_name.to_lowercase().contains("讲台") ||
               layer_name.to_lowercase().contains("舞台") {
                for entity in layer.entities().values() {
                    if let Some(center) = self.get_entity_center(entity.as_ref()) {
                        return Ok(Some(center));
                    }
                }
            }
        }
        
        Ok(None)
    }

    /// 检查是否为家具图层
    fn is_furniture_layer(&self, layer_name: &str) -> bool {
        let lower_name = layer_name.to_lowercase();
        lower_name.contains("furn") || 
        lower_name.contains("seat") || 
        lower_name.contains("chair") || 
        lower_name.contains("家具") ||
        lower_name.contains("桌子") ||
        lower_name.contains("table")
    }

    /// 检查实体是否类似桌子
    fn is_table_like(&self, entity: &dyn Entity) -> bool {
        // 简化的桌子检测：检查是否为较大的矩形或圆形实体
        let bbox = self.get_entity_bounding_box(entity);
        let area = (bbox.max.x - bbox.min.x) * (bbox.max.y - bbox.min.y);
        
        // 如果面积较大（比如大于0.5平方米），可能是桌子
        area > 0.5
    }

    /// 检查实体是否类似舞台
    fn is_stage_like(&self, entity: &dyn Entity) -> bool {
        // 简化的舞台检测：检查是否为大型矩形实体
        let bbox = self.get_entity_bounding_box(entity);
        let area = (bbox.max.x - bbox.min.x) * (bbox.max.y - bbox.min.y);
        
        // 如果面积很大（比如大于10平方米），可能是舞台
        area > 10.0
    }

    /// 检查两个实体是否重叠
    fn entities_overlap(&self, entity1: &dyn Entity, entity2: &dyn Entity) -> CadResult<bool> {
        let bbox1 = self.get_entity_bounding_box(entity1);
        let bbox2 = self.get_entity_bounding_box(entity2);
        
        // 简单的边界框重叠检测
        Ok(bbox1.min.x <= bbox2.max.x && 
           bbox1.max.x >= bbox2.min.x && 
           bbox1.min.y <= bbox2.max.y && 
           bbox1.max.y >= bbox2.min.y)
    }

    /// 查找附近的实体
    fn find_nearby_entities(&self, center: DVec2, radius: f64, doc: &Document) -> CadResult<Vec<(String, Box<dyn Entity>)>> {
        let mut nearby = Vec::new();
        
        for layer in doc.layers().values() {
            for (entity_id, entity) in layer.entities() {
                if let Some(entity_center) = self.get_entity_center(entity.as_ref()) {
                    let distance = center.distance(entity_center);
                    if distance <= radius {
                        nearby.push((entity_id.clone(), entity.clone()));
                    }
                }
            }
        }
        
        Ok(nearby)
    }

    /// 查找附近的座位
    fn find_nearby_seats(&self, center: DVec2, radius: f64, doc: &Document) -> CadResult<Vec<(String, DVec2)>> {
        let mut nearby = Vec::new();
        
        for (layer_name, layer) in doc.layers() {
            if self.is_furniture_layer(layer_name) {
                for (entity_id, entity) in layer.entities() {
                    if let Some(entity_center) = self.get_entity_center(entity.as_ref()) {
                        let distance = center.distance(entity_center);
                        if distance <= radius {
                            nearby.push((entity_id.clone(), entity_center));
                        }
                    }
                }
            }
        }
        
        Ok(nearby)
    }

    /// 获取实体的中心点
    fn get_entity_center(&self, entity: &dyn Entity) -> Option<DVec2> {
        if let Some(point) = entity.as_any().downcast_ref::<Point>() {
            Some(*point.position())
        } else if let Some(line) = entity.as_any().downcast_ref::<Line>() {
            Some(DVec2::new(
                (line.start().x + line.end().x) / 2.0,
                (line.start().y + line.end().y) / 2.0,
            ))
        } else { entity.as_any().downcast_ref::<Circle>().map(|circle| *circle.center()) }
    }

    /// 获取实体的长度
    fn get_entity_length(&self, entity: &dyn Entity) -> f64 {
        if let Some(line) = entity.as_any().downcast_ref::<Line>() {
            let dx = line.end().x - line.start().x;
            let dy = line.end().y - line.start().y;
            (dx * dx + dy * dy).sqrt()
        } else if let Some(circle) = entity.as_any().downcast_ref::<Circle>() {
            2.0 * std::f64::consts::PI * circle.radius()
        } else {
            0.0
        }
    }

    /// 获取实体的边界框
    fn get_entity_bounding_box(&self, entity: &dyn Entity) -> BoundingBox {
        if let Some(point) = entity.as_any().downcast_ref::<Point>() {
            BoundingBox {
                min: *point.position(),
                max: *point.position(),
            }
        } else if let Some(line) = entity.as_any().downcast_ref::<Line>() {
            let min_x = line.start().x.min(line.end().x);
            let min_y = line.start().y.min(line.end().y);
            let max_x = line.start().x.max(line.end().x);
            let max_y = line.start().y.max(line.end().y);

            BoundingBox {
                min: DVec2::new(min_x, min_y),
                max: DVec2::new(max_x, max_y),
            }
        } else if let Some(circle) = entity.as_any().downcast_ref::<Circle>() {
            let r = circle.radius();
            BoundingBox {
                min: DVec2::new(circle.center().x - r, circle.center().y - r),
                max: DVec2::new(circle.center().x + r, circle.center().y + r),
            }
        } else {
            BoundingBox {
                min: DVec2::new(0.0, 0.0),
                max: DVec2::new(0.0, 0.0),
            }
        }
    }
}

impl EnterpriseSeatingRecognizer {
    /// 基于映射文件执行座位识别
    pub fn recognize_seating_from_analysis(&self, analysis_data: &DxfAnalysisData, mapping_path: &str) -> CadResult<Vec<SeatInfo>> {
        let mapping = ComponentMapping::load_from_file(mapping_path)
            .map_err(|e| crate::utils::error::CadError::IoError(std::io::Error::other(
                format!("Failed to load component mapping: {}", e)
            )))?;

        let mut seats = Vec::new();

        // 检查圆形实体
        for circle in &analysis_data.circles {
            if mapping.is_seat_layer(&circle.layer) {
                let seat_info = self.create_seat_info_from_circle(circle, &mapping)?;
                seats.push(seat_info);
            }
        }

        // 检查文本实体（可能代表点）
        for text in &analysis_data.texts {
            if mapping.is_seat_layer(&text.layer) {
                let seat_info = self.create_seat_info_from_text(text, &mapping)?;
                seats.push(seat_info);
            }
        }

        // 检查线段实体
        for line in &analysis_data.lines {
            if mapping.is_seat_layer(&line.layer) {
                let seat_info = self.create_seat_info_from_line(line, &mapping)?;
                seats.push(seat_info);
            }
        }

        // 检查多段线实体
        for polyline in &analysis_data.polylines {
            if mapping.is_seat_layer(&polyline.layer) {
                let seat_info = self.create_seat_info_from_polyline(polyline, &mapping)?;
                seats.push(seat_info);
            }
        }

        // 检查弧形实体
        for arc in &analysis_data.arcs {
            if mapping.is_seat_layer(&arc.layer) {
                let seat_info = self.create_seat_info_from_arc(arc, &mapping)?;
                seats.push(seat_info);
            }
        }

        // 后处理座位数据
        let processed_seats = self.post_process_seats(seats, analysis_data)?;

        Ok(processed_seats)
    }

    /// 从圆形实体创建座位信息
    fn create_seat_info_from_circle(&self, circle: &CircleEntity, mapping: &ComponentMapping) -> CadResult<SeatInfo> {
        let position = DVec2::new(circle.center[0], circle.center[1]);
        let radius = circle.radius;

        // 检查半径是否在有效范围内
        if radius < self.config.min_radius || radius > self.config.max_radius {
            return Err(crate::utils::error::CadError::InvalidEntity(
                format!("Circle radius {} is out of range [{}, {}]",
                       radius, self.config.min_radius, self.config.max_radius)));
        }

        // 识别座位类型
        let seat_type = self.identify_seat_type_from_layer(&circle.layer, radius)?;

        // 计算方向（对于圆形，默认为X轴正方向）
        let direction = DVec2::new(1.0, 0.0);

        // 计算质量评分
        let quality_score = self.calculate_quality_score_from_geometry(radius, &circle.layer)?;

        // 计算置信度
        let confidence = self.calculate_confidence_from_mapping(mapping, &circle.layer)?;

        // 计算可见性、邻近度和排列度
        let visibility = 1.0; // 基于映射的识别通常具有较高可见性
        let proximity = 0.5; // 需要后续处理
        let alignment = 0.5; // 需要后续处理

        Ok(SeatInfo {
            id: format!("circle_{}_{}", circle.center[0], circle.center[1]),
            position,
            radius,
            seat_type,
            direction,
            quality_score,
            confidence,
            group_id: None,
            visibility,
            proximity,
            alignment,
            associated_entity_ids: vec![format!("circle_{}_{}", circle.center[0], circle.center[1])],
        })
    }

    /// 从文本实体创建座位信息
    fn create_seat_info_from_text(&self, text: &TextEntity, mapping: &ComponentMapping) -> CadResult<SeatInfo> {
        let position = DVec2::new(text.insert[0], text.insert[1]);
        let radius = 0.3; // 默认半径

        // 识别座位类型
        let seat_type = self.identify_seat_type_from_layer(&text.layer, radius)?;

        // 计算方向
        let direction = DVec2::new(1.0, 0.0);

        // 计算质量评分
        let quality_score = self.calculate_quality_score_from_geometry(radius, &text.layer)?;

        // 计算置信度
        let confidence = self.calculate_confidence_from_mapping(mapping, &text.layer)?;

        // 计算其他指标
        let visibility = 1.0;
        let proximity = 0.5;
        let alignment = 0.5;

        Ok(SeatInfo {
            id: format!("text_{}_{}", text.insert[0], text.insert[1]),
            position,
            radius,
            seat_type,
            direction,
            quality_score,
            confidence,
            group_id: None,
            visibility,
            proximity,
            alignment,
            associated_entity_ids: vec![format!("text_{}_{}", text.insert[0], text.insert[1])],
        })
    }

    /// 从线段实体创建座位信息
    fn create_seat_info_from_line(&self, line: &LineEntity, mapping: &ComponentMapping) -> CadResult<SeatInfo> {
        let midpoint_x = (line.start[0] + line.end[0]) / 2.0;
        let midpoint_y = (line.start[1] + line.end[1]) / 2.0;
        let position = DVec2::new(midpoint_x, midpoint_y);
        let length = ((line.start[0] - line.end[0]).powi(2) + (line.start[1] - line.end[1]).powi(2)).sqrt();
        let radius = length / 2.0;

        // 检查半径是否在有效范围内
        if radius < self.config.min_radius || radius > self.config.max_radius {
            return Err(crate::utils::error::CadError::InvalidEntity(
                format!("Line-derived radius {} is out of range [{}, {}]",
                       radius, self.config.min_radius, self.config.max_radius)));
        }

        // 识别座位类型
        let seat_type = self.identify_seat_type_from_layer(&line.layer, radius)?;

        // 计算方向（线段方向）
        let direction = DVec2::new(
            (line.end[0] - line.start[0]) / length,
            (line.end[1] - line.start[1]) / length,
        ).normalize();

        // 计算质量评分
        let quality_score = self.calculate_quality_score_from_geometry(radius, &line.layer)?;

        // 计算置信度
        let confidence = self.calculate_confidence_from_mapping(mapping, &line.layer)?;

        // 计算其他指标
        let visibility = 1.0;
        let proximity = 0.5;
        let alignment = 0.5;

        Ok(SeatInfo {
            id: format!("line_{}_{}", midpoint_x, midpoint_y),
            position,
            radius,
            seat_type,
            direction,
            quality_score,
            confidence,
            group_id: None,
            visibility,
            proximity,
            alignment,
            associated_entity_ids: vec![format!("line_{}_{}", midpoint_x, midpoint_y)],
        })
    }

    /// 从多段线实体创建座位信息
    fn create_seat_info_from_polyline(&self, polyline: &PolylineEntity, mapping: &ComponentMapping) -> CadResult<SeatInfo> {
        if polyline.points.is_empty() {
            return Err(crate::utils::error::CadError::InvalidEntity(
                "Polyline has no points".to_string()));
        }

        let first_point = &polyline.points[0];
        let position = DVec2::new(first_point[0], first_point[1]);
        let radius = 0.5; // 默认半径

        // 识别座位类型
        let seat_type = self.identify_seat_type_from_layer(&polyline.layer, radius)?;

        // 计算方向
        let direction = DVec2::new(1.0, 0.0);

        // 计算质量评分
        let quality_score = self.calculate_quality_score_from_geometry(radius, &polyline.layer)?;

        // 计算置信度
        let confidence = self.calculate_confidence_from_mapping(mapping, &polyline.layer)?;

        // 计算其他指标
        let visibility = 1.0;
        let proximity = 0.5;
        let alignment = 0.5;

        Ok(SeatInfo {
            id: format!("polyline_{}_{}", first_point[0], first_point[1]),
            position,
            radius,
            seat_type,
            direction,
            quality_score,
            confidence,
            group_id: None,
            visibility,
            proximity,
            alignment,
            associated_entity_ids: vec![format!("polyline_{}_{}", first_point[0], first_point[1])],
        })
    }

    /// 从弧形实体创建座位信息
    fn create_seat_info_from_arc(&self, arc: &ArcEntity, mapping: &ComponentMapping) -> CadResult<SeatInfo> {
        let position = DVec2::new(arc.center[0], arc.center[1]);
        let radius = arc.radius;

        // 检查半径是否在有效范围内
        if radius < self.config.min_radius || radius > self.config.max_radius {
            return Err(crate::utils::error::CadError::InvalidEntity(
                format!("Arc radius {} is out of range [{}, {}]",
                       radius, self.config.min_radius, self.config.max_radius)));
        }

        // 识别座位类型
        let seat_type = self.identify_seat_type_from_layer(&arc.layer, radius)?;

        // 计算方向
        let direction = DVec2::new(1.0, 0.0);

        // 计算质量评分
        let quality_score = self.calculate_quality_score_from_geometry(radius, &arc.layer)?;

        // 计算置信度
        let confidence = self.calculate_confidence_from_mapping(mapping, &arc.layer)?;

        // 计算其他指标
        let visibility = 1.0;
        let proximity = 0.5;
        let alignment = 0.5;

        Ok(SeatInfo {
            id: format!("arc_{}_{}", arc.center[0], arc.center[1]),
            position,
            radius,
            seat_type,
            direction,
            quality_score,
            confidence,
            group_id: None,
            visibility,
            proximity,
            alignment,
            associated_entity_ids: vec![format!("arc_{}_{}", arc.center[0], arc.center[1])],
        })
    }

    /// 基于图层和几何特征识别座位类型
    fn identify_seat_type_from_layer(&self, layer: &str, radius: f64) -> CadResult<SeatType> {
        // 首先基于半径进行初步分类
        let preliminary_type = if radius <= 0.25 {
            SeatType::ConferenceChair
        } else if radius <= 0.4 {
            SeatType::Chair
        } else if radius <= 0.6 {
            SeatType::Sofa
        } else {
            SeatType::Bench
        };

        // 可以根据图层名称进一步细化类型
        let lower_layer = layer.to_lowercase();
        if lower_layer.contains("conference") || lower_layer.contains("会议") {
            Ok(SeatType::ConferenceChair)
        } else if lower_layer.contains("sofa") || lower_layer.contains("沙发") {
            Ok(SeatType::Sofa)
        } else if lower_layer.contains("bench") || lower_layer.contains("长凳") {
            Ok(SeatType::Bench)
        } else {
            Ok(preliminary_type)
        }
    }

    /// 基于几何特征计算质量评分
    fn calculate_quality_score_from_geometry(&self, radius: f64, layer: &str) -> CadResult<f64> {
        let mut score = 0.0_f64;

        // 基于半径的质量评分
        let ideal_radius = (self.config.min_radius + self.config.max_radius) / 2.0;
        let radius_score = 1.0 - ((radius - ideal_radius) / ideal_radius).abs().min(1.0);
        score += radius_score * 0.5;

        // 基于图层名称的质量评分
        let layer_score = if layer.to_lowercase().contains("seat") ||
                         layer.to_lowercase().contains("chair") ||
                         layer.to_lowercase().contains("家具") {
            1.0
        } else {
            0.7
        };
        score += layer_score * 0.5;

        Ok(score.clamp(0.0, 1.0))
    }

    /// 基于映射计算置信度
    fn calculate_confidence_from_mapping(&self, mapping: &ComponentMapping, layer: &str) -> CadResult<f64> {
        // 如果图层在映射中被识别为座位相关组件，则置信度较高
        if mapping.is_seat_layer(layer) {
            Ok(0.9) // 高置信度
        } else {
            // 检查是否是家具相关图层
            let lower_layer = layer.to_lowercase();
            if lower_layer.contains("furn") ||
               lower_layer.contains("seat") ||
               lower_layer.contains("chair") ||
               lower_layer.contains("家具") {
                Ok(0.7) // 中等置信度
            } else {
                Ok(0.3) // 低置信度
            }
        }
    }

    /// 后处理座位数据（基于分析数据）
    fn post_process_seats(&self, mut seats: Vec<SeatInfo>, analysis_data: &DxfAnalysisData) -> CadResult<Vec<SeatInfo>> {
        // 1. 分组座位
        let grouped_seats = self.group_seats_from_analysis(&mut seats, analysis_data)?;

        // 2. 优化座位方向
        let oriented_seats = self.optimize_seat_orientations_from_analysis(grouped_seats, analysis_data)?;

        // 3. 过滤低质量座位
        let filtered_seats = self.filter_low_quality_seats(oriented_seats)?;

        Ok(filtered_seats)
    }

    /// 基于分析数据分组座位
    fn group_seats_from_analysis(&self, seats: &mut [SeatInfo], _analysis_data: &DxfAnalysisData) -> CadResult<Vec<SeatInfo>> {
        // 使用聚类算法将相近的座位分组
        let mut groups: Vec<Vec<usize>> = Vec::new();
        let mut used = vec![false; seats.len()];

        for i in 0..seats.len() {
            if used[i] {
                continue;
            }

            let mut current_group = vec![i];
            used[i] = true;

            // 查找与当前座位相近的其他座位
            for j in (i + 1)..seats.len() {
                if used[j] {
                    continue;
                }

                let dist = seats[i].position.distance(seats[j].position);
                if dist <= self.config.spacing_threshold * 1.5 {
                    current_group.push(j);
                    used[j] = true;
                }
            }

            if current_group.len() >= self.config.min_group_size {
                groups.push(current_group);
            }
        }

        // 为每个组分配组ID
        for (group_idx, group) in groups.iter().enumerate() {
            let group_id = format!("GROUP_{}", group_idx);
            for &seat_idx in group {
                seats[seat_idx].group_id = Some(group_id.clone());
            }
        }

        Ok(seats.to_vec())
    }

    /// 基于分析数据优化座位方向
    fn optimize_seat_orientations_from_analysis(&self, mut seats: Vec<SeatInfo>, analysis_data: &DxfAnalysisData) -> CadResult<Vec<SeatInfo>> {
        // 基于环境特征（如舞台、讲台方向）优化座位方向
        let stage_position = self.find_stage_position_from_analysis(analysis_data)?;

        for seat in &mut seats {
            // 如果检测到舞台位置，尝试将座位朝向舞台
            if let Some(stage_pos) = stage_position {
                // 计算从座位到舞台的向量
                let to_stage = DVec2::new(
                    stage_pos.x - seat.position.x,
                    stage_pos.y - seat.position.y,
                ).normalize();

                // 将座位方向设置为朝向舞台
                seat.direction = to_stage;
            }
        }

        Ok(seats)
    }

    /// 从分析数据中查找舞台位置
    fn find_stage_position_from_analysis(&self, analysis_data: &DxfAnalysisData) -> CadResult<Option<DVec2>> {
        // 查找标记为舞台的实体
        for circle in &analysis_data.circles {
            let lower_layer = circle.layer.to_lowercase();
            if lower_layer.contains("stage") ||
               lower_layer.contains("podium") ||
               lower_layer.contains("讲台") ||
               lower_layer.contains("舞台") {
                return Ok(Some(DVec2::new(circle.center[0], circle.center[1])));
            }
        }

        for polyline in &analysis_data.polylines {
            let lower_layer = polyline.layer.to_lowercase();
            if (lower_layer.contains("stage") ||
               lower_layer.contains("podium") ||
               lower_layer.contains("讲台") ||
               lower_layer.contains("舞台"))
                && !polyline.points.is_empty() {
                    let first_point = &polyline.points[0];
                    return Ok(Some(DVec2::new(first_point[0], first_point[1])));
                }
        }

        Ok(None)
    }
}

impl Default for EnterpriseSeatingRecognizer {
    fn default() -> Self {
        Self::new(SeatingRecognitionConfig::default())
    }
}