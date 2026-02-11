//! 几何清洗模块
//! 
//! 实现端点吸附、线段合并、交点切分、去噪等功能

use glam::DVec2;
use std::collections::HashMap;

/// 几何实体枚举
#[derive(Debug, Clone)]
pub enum GeometricEntity {
    Line(LineEntity),
    Arc(ArcEntity),
    Circle(CircleEntity),
    Polyline(PolylineEntity),
}

/// 线段实体
#[derive(Debug, Clone)]
pub struct LineEntity {
    pub start: DVec2,
    pub end: DVec2,
    pub layer: String,
}

/// 圆弧实体
#[derive(Debug, Clone)]
pub struct ArcEntity {
    pub center: DVec2,
    pub radius: f64,
    pub start_angle: f64,
    pub end_angle: f64,
    pub layer: String,
}

/// 圆形实体
#[derive(Debug, Clone)]
pub struct CircleEntity {
    pub center: DVec2,
    pub radius: f64,
    pub layer: String,
}

/// 多段线实体
#[derive(Debug, Clone)]
pub struct PolylineEntity {
    pub points: Vec<DVec2>,
    pub layer: String,
}

/// 几何清洗配置
#[derive(Debug, Clone)]
pub struct GeometryCleanConfig {
    /// 端点吸附容差（单位：毫米）
    pub snap_tolerance: f64,
    /// 线段合并容差（单位：毫米）
    pub merge_tolerance: f64,
    /// 交点检测容差（单位：毫米）
    pub intersection_tolerance: f64,
    /// 最小实体尺寸（小于该值的实体将被删除）
    pub min_entity_size: f64,
}

impl Default for GeometryCleanConfig {
    fn default() -> Self {
        Self {
            snap_tolerance: 5.0,           // 5mm吸附容差
            merge_tolerance: 2.0,          // 2mm合并容差
            intersection_tolerance: 1.0,   // 1mm交点检测容差
            min_entity_size: 1.0,          // 1mm最小实体尺寸
        }
    }
}

/// 几何清洗器
pub struct GeometryCleaner {
    config: GeometryCleanConfig,
}

impl GeometryCleaner {
    /// 创建新的几何清洗器
    pub fn new(config: GeometryCleanConfig) -> Self {
        Self { config }
    }

    /// 清洗几何实体集合
    pub fn clean_geometry(&self, entities: Vec<GeometricEntity>) -> Vec<GeometricEntity> {
        let mut cleaned_entities = entities;

        // 1. 去除过小的实体
        cleaned_entities = self.remove_small_entities(cleaned_entities);

        // 2. 端点吸附
        cleaned_entities = self.snap_endpoints(cleaned_entities);

        // 3. 线段合并
        cleaned_entities = self.merge_lines(cleaned_entities);

        // 4. 交点检测与切分
        cleaned_entities = self.split_at_intersections(cleaned_entities);

        // 5. 去噪
        cleaned_entities = self.denoise(cleaned_entities);

        cleaned_entities
    }

    /// 移除过小的实体
    fn remove_small_entities(&self, entities: Vec<GeometricEntity>) -> Vec<GeometricEntity> {
        entities.into_iter()
            .filter(|entity| {
                match entity {
                    GeometricEntity::Line(line) => {
                        let length = (line.end - line.start).length();
                        length >= self.config.min_entity_size
                    },
                    GeometricEntity::Circle(circle) => {
                        circle.radius * 2.0 >= self.config.min_entity_size
                    },
                    GeometricEntity::Arc(arc) => {
                        arc.radius * 2.0 >= self.config.min_entity_size
                    },
                    GeometricEntity::Polyline(polyline) => {
                        if polyline.points.len() < 2 {
                            return false;
                        }
                        // 计算多段线的总长度
                        let mut total_length = 0.0;
                        for i in 1..polyline.points.len() {
                            total_length += (polyline.points[i] - polyline.points[i-1]).length();
                        }
                        total_length >= self.config.min_entity_size
                    }
                }
            })
            .collect()
    }

    /// 端点吸附
    fn snap_endpoints(&self, entities: Vec<GeometricEntity>) -> Vec<GeometricEntity> {
        let mut snapped_entities = Vec::new();
        let mut grid: HashMap<(i32, i32), Vec<DVec2>> = HashMap::new();

        // 将所有端点放入网格中以便快速查找
        for entity in &entities {
            match entity {
                GeometricEntity::Line(line) => {
                    self.add_point_to_grid(&mut grid, line.start);
                    self.add_point_to_grid(&mut grid, line.end);
                },
                GeometricEntity::Arc(arc) => {
                    // 计算圆弧的起点和终点
                    let start_angle_rad = arc.start_angle.to_radians();
                    let end_angle_rad = arc.end_angle.to_radians();

                    let start_point = DVec2::new(
                        arc.center.x + arc.radius * start_angle_rad.cos(),
                        arc.center.y + arc.radius * start_angle_rad.sin(),
                    );

                    let end_point = DVec2::new(
                        arc.center.x + arc.radius * end_angle_rad.cos(),
                        arc.center.y + arc.radius * end_angle_rad.sin(),
                    );

                    self.add_point_to_grid(&mut grid, start_point);
                    self.add_point_to_grid(&mut grid, end_point);
                },
                GeometricEntity::Circle(_) => {
                    // 圆没有端点，跳过
                },
                GeometricEntity::Polyline(polyline) => {
                    if !polyline.points.is_empty() {
                        self.add_point_to_grid(&mut grid, polyline.points[0]);
                        if polyline.points.len() > 1 {
                            self.add_point_to_grid(&mut grid, *polyline.points.last().unwrap());
                        }
                    }
                }
            }
        }

        // 创建端点映射表 - 使用字符串作为键
        let mut snap_map: HashMap<String, DVec2> = HashMap::new();
        for (_, points) in grid {
            if points.len() > 1 {
                // 找到聚类中心
                let cluster_center = self.calculate_cluster_center(&points);
                for point in points {
                    if (point - cluster_center).length() <= self.config.snap_tolerance {
                        let key = format!("{:.3}_{:.3}", point.x, point.y);
                        snap_map.insert(key, cluster_center);
                    }
                }
            }
        }

        // 应用端点吸附
        for entity in entities {
            let snapped_entity = match entity {
                GeometricEntity::Line(mut line) => {
                    let start_key = format!("{:.3}_{:.3}", line.start.x, line.start.y);
                    if let Some(snapped_start) = snap_map.get(&start_key) {
                        line.start = *snapped_start;
                    }
                    let end_key = format!("{:.3}_{:.3}", line.end.x, line.end.y);
                    if let Some(snapped_end) = snap_map.get(&end_key) {
                        line.end = *snapped_end;
                    }
                    GeometricEntity::Line(line)
                },
                GeometricEntity::Arc(arc) => {
                    // 计算圆弧的起点和终点
                    let start_angle_rad = arc.start_angle.to_radians();
                    let end_angle_rad = arc.end_angle.to_radians();

                    let _start_point = DVec2::new(
                        arc.center.x + arc.radius * start_angle_rad.cos(),
                        arc.center.y + arc.radius * start_angle_rad.sin(),
                    );

                    let _end_point = DVec2::new(
                        arc.center.x + arc.radius * end_angle_rad.cos(),
                        arc.center.y + arc.radius * end_angle_rad.sin(),
                    );

                    // 检查是否需要更新圆弧的几何参数
                    // （这里简化处理，实际上可能需要更复杂的几何计算）
                    GeometricEntity::Arc(arc)
                },
                GeometricEntity::Polyline(mut polyline) => {
                    if !polyline.points.is_empty() {
                        let start_key = format!("{:.3}_{:.3}", polyline.points[0].x, polyline.points[0].y);
                        if let Some(snapped_start) = snap_map.get(&start_key) {
                            polyline.points[0] = *snapped_start;
                        }
                        if polyline.points.len() > 1 {
                            let end_key = format!("{:.3}_{:.3}", polyline.points.last().unwrap().x, polyline.points.last().unwrap().y);
                            if let Some(snapped_end) = snap_map.get(&end_key) {
                                *polyline.points.last_mut().unwrap() = *snapped_end;
                            }
                        }
                    }
                    GeometricEntity::Polyline(polyline)
                },
                other => other, // 圆和其他实体不需要端点吸附
            };
            snapped_entities.push(snapped_entity);
        }

        snapped_entities
    }

    /// 将点添加到网格中
    fn add_point_to_grid(&self, grid: &mut HashMap<(i32, i32), Vec<DVec2>>, point: DVec2) {
        let grid_x = (point.x / self.config.snap_tolerance) as i32;
        let grid_y = (point.y / self.config.snap_tolerance) as i32;
        
        grid.entry((grid_x, grid_y))
            .or_default()
            .push(point);
    }

    /// 计算点集群的中心
    fn calculate_cluster_center(&self, points: &[DVec2]) -> DVec2 {
        let sum = points.iter().fold(DVec2::ZERO, |acc, p| acc + *p);
        sum / points.len() as f64
    }

    /// 合并线段
    fn merge_lines(&self, entities: Vec<GeometricEntity>) -> Vec<GeometricEntity> {
        let mut lines = Vec::new();
        let mut others = Vec::new();

        // 分离线段和其他实体
        for entity in entities {
            match entity {
                GeometricEntity::Line(line) => lines.push(line),
                _ => others.push(entity),
            }
        }

        // 合并线段
        let merged_lines = self.merge_line_list(lines);

        // 重新组合实体
        merged_lines.into_iter()
            .map(GeometricEntity::Line)
            .chain(others)
            .collect()
    }

    /// 合并线段列表
    fn merge_line_list(&self, mut lines: Vec<LineEntity>) -> Vec<LineEntity> {
        let mut merged = true;
        while merged {
            merged = false;
            let mut i = 0;
            while i < lines.len() {
                let mut j = i + 1;
                while j < lines.len() {
                    if let Some(merged_line) = self.try_merge_lines(&lines[i], &lines[j]) {
                        lines[i] = merged_line;
                        lines.remove(j);
                        merged = true;
                    } else {
                        j += 1;
                    }
                }
                i += 1;
            }
        }
        lines
    }

    /// 尝试合并两条线段
    fn try_merge_lines(&self, line1: &LineEntity, line2: &LineEntity) -> Option<LineEntity> {
        // 检查是否在同一图层
        if line1.layer != line2.layer {
            return None;
        }

        // 检查两条线段是否共线且接近
        if self.are_collinear_and_close(line1, line2) {
            // 确定连接方式
            let new_start;
            let new_end;

            let dist_start_start = (line1.start - line2.start).length();
            let dist_start_end = (line1.start - line2.end).length();
            let dist_end_start = (line1.end - line2.start).length();
            let dist_end_end = (line1.end - line2.end).length();

            // 找到距离最近的端点对
            let min_dist = dist_start_start.min(dist_start_end).min(dist_end_start).min(dist_end_end);

            if min_dist <= self.config.merge_tolerance {
                if dist_start_start <= self.config.merge_tolerance {
                    // line1.start 连接到 line2.start
                    new_start = line1.end;
                    new_end = line2.end;
                } else if dist_start_end <= self.config.merge_tolerance {
                    // line1.start 连接到 line2.end
                    new_start = line1.end;
                    new_end = line2.start;
                } else if dist_end_start <= self.config.merge_tolerance {
                    // line1.end 连接到 line2.start
                    new_start = line1.start;
                    new_end = line2.end;
                } else { // dist_end_end <= self.config.merge_tolerance
                    // line1.end 连接到 line2.end
                    new_start = line1.start;
                    new_end = line2.start;
                }

                return Some(LineEntity {
                    start: new_start,
                    end: new_end,
                    layer: line1.layer.clone(),
                });
            }
        }

        None
    }

    /// 检查两条线段是否共线且接近
    fn are_collinear_and_close(&self, line1: &LineEntity, line2: &LineEntity) -> bool {
        // 计算两条线段的方向向量
        let dir1 = (line1.end - line1.start).normalize();
        let dir2 = (line2.end - line2.start).normalize();

        // 检查方向是否相同或相反（共线）
        let parallel = (dir1.dot(dir2).abs() - 1.0).abs() < 0.01; // 角度误差小于约5.7度

        if !parallel {
            return false;
        }

        // 检查线段之间的距离是否小于容差
        // 计算line2到line1所在直线的距离
        let line_vec = line1.end - line1.start;
        let point_to_line1_start = line2.start - line1.start;
        // 使用2D向量的伪叉积来计算点到直线的距离
        let distance = (point_to_line1_start.perp_dot(line_vec) / line_vec.length()).abs();

        distance <= self.config.merge_tolerance
    }

    /// 在交点处切分线段
    fn split_at_intersections(&self, entities: Vec<GeometricEntity>) -> Vec<GeometricEntity> {
        // 为了简单起见，我们只处理线段之间的交点
        let mut lines = Vec::new();
        let mut others = Vec::new();

        // 分离线段和其他实体
        for entity in &entities {
            match entity {
                GeometricEntity::Line(line) => lines.push(line.clone()),
                _ => others.push(entity.clone()),
            }
        }

        // 计算所有线段对之间的交点
        let mut intersection_points = Vec::new();
        for i in 0..lines.len() {
            for j in (i + 1)..lines.len() {
                if let Some(intersection) = self.find_line_intersection(&lines[i], &lines[j]) {
                    intersection_points.push(intersection);
                }
            }
        }

        // 将交点添加到相应的线段上并分割
        let mut split_lines = Vec::new();
        for line in lines {
            let mut line_intersections = Vec::new();

            // 找到与此线段相关的所有交点
            for &intersection in &intersection_points {
                if self.is_point_on_line(&line, intersection) {
                    line_intersections.push(intersection);
                }
            }

            // 如果有交点，则分割线段
            if !line_intersections.is_empty() {
                let mut split_segments = self.split_line_at_points(line, &line_intersections);
                split_lines.append(&mut split_segments);
            } else {
                split_lines.push(line);
            }
        }

        // 合并分割后的线段和其他实体
        split_lines.into_iter()
            .map(GeometricEntity::Line)
            .chain(others)
            .collect()
    }

    /// 查找两条线段的交点
    fn find_line_intersection(&self, line1: &LineEntity, line2: &LineEntity) -> Option<DVec2> {
        let p1 = line1.start;
        let p2 = line1.end;
        let p3 = line2.start;
        let p4 = line2.end;

        let denom = (p1.x - p2.x) * (p3.y - p4.y) - (p1.y - p2.y) * (p3.x - p4.x);

        // 如果分母为0，则线段平行
        if denom.abs() < f64::EPSILON {
            return None;
        }

        let t = ((p1.x - p3.x) * (p3.y - p4.y) - (p1.y - p3.y) * (p3.x - p4.x)) / denom;
        let u = -((p1.x - p2.x) * (p1.y - p3.y) - (p1.y - p2.y) * (p1.x - p3.x)) / denom;

        // 检查交点是否在线段范围内
        if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
            let intersection = DVec2::new(
                p1.x + t * (p2.x - p1.x),
                p1.y + t * (p2.y - p1.y),
            );
            Some(intersection)
        } else {
            None
        }
    }

    /// 检查点是否在线段上
    fn is_point_on_line(&self, line: &LineEntity, point: DVec2) -> bool {
        // 计算点到线段的距离
        let line_vec = line.end - line.start;
        let point_vec = point - line.start;

        // 使用投影来判断点是否在线段附近
        let projection = point_vec.dot(line_vec) / line_vec.length_squared();

        // 检查投影是否在线段范围内，并且点到线段的距离小于容差
        if (0.0..=1.0).contains(&projection) {
            let closest_point = line.start + projection * line_vec.normalize();
            let distance = (point - closest_point).length();
            distance <= self.config.intersection_tolerance
        } else {
            false
        }
    }

    /// 在指定点处分割线段
    fn split_line_at_points(&self, line: LineEntity, split_points: &[DVec2]) -> Vec<LineEntity> {
        if split_points.is_empty() {
            return vec![line];
        }

        // 将分割点按照到线段起点的距离排序
        let mut sorted_points = split_points.to_vec();
        sorted_points.sort_by(|a, b| {
            let dist_a = (*a - line.start).length();
            let dist_b = (*b - line.start).length();
            dist_a.partial_cmp(&dist_b).unwrap_or(std::cmp::Ordering::Equal)
        });

        // 创建分割后的线段
        let mut result = Vec::new();
        let mut current_start = line.start;

        for &split_point in &sorted_points {
            // 创建从当前起点到分割点的线段
            if (split_point - current_start).length() > self.config.min_entity_size {
                result.push(LineEntity {
                    start: current_start,
                    end: split_point,
                    layer: line.layer.clone(),
                });
            }
            current_start = split_point;
        }

        // 创建从最后的分割点到原始终点的线段
        if (line.end - current_start).length() > self.config.min_entity_size {
            result.push(LineEntity {
                start: current_start,
                end: line.end,
                layer: line.layer,
            });
        }

        result
    }

    /// 去噪
    fn denoise(&self, entities: Vec<GeometricEntity>) -> Vec<GeometricEntity> {
        // 实现去噪逻辑，例如移除孤立的小实体、重复实体等
        entities
    }
}

impl Default for GeometryCleaner {
    fn default() -> Self {
        Self::new(GeometryCleanConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_geometry_cleaner_creation() {
        let cleaner = GeometryCleaner::default();
        assert_eq!(cleaner.config.snap_tolerance, 5.0);
    }

    #[test]
    fn test_remove_small_lines() {
        let config = GeometryCleanConfig {
            min_entity_size: 10.0,
            ..Default::default()
        };
        let cleaner = GeometryCleaner::new(config);

        let mut entities = Vec::new();
        entities.push(GeometricEntity::Line(LineEntity {
            start: DVec2::new(0.0, 0.0),
            end: DVec2::new(5.0, 0.0), // 长度为5，小于min_entity_size
            layer: "Test".to_string(),
        }));

        entities.push(GeometricEntity::Line(LineEntity {
            start: DVec2::new(0.0, 0.0),
            end: DVec2::new(15.0, 0.0), // 长度为15，大于min_entity_size
            layer: "Test".to_string(),
        }));

        let cleaned = cleaner.remove_small_entities(entities);
        assert_eq!(cleaned.len(), 1); // 只有一个实体应该保留
        if let GeometricEntity::Line(line) = &cleaned[0] {
            assert!((line.end.x - 15.0).abs() < 0.001);
        } else {
            panic!("Expected a line entity");
        }
    }

    #[test]
    fn test_merge_lines() {
        let config = GeometryCleanConfig {
            merge_tolerance: 2.0,
            ..Default::default()
        };
        let cleaner = GeometryCleaner::new(config);

        let lines = vec![
            LineEntity {
                start: DVec2::new(0.0, 0.0),
                end: DVec2::new(10.0, 0.0),
                layer: "Test".to_string(),
            },
            LineEntity {
                start: DVec2::new(10.0, 0.0), // 与第一条线段端点相连
                end: DVec2::new(20.0, 0.0),
                layer: "Test".to_string(),
            },
        ];

        let merged_lines = cleaner.merge_line_list(lines);
        assert_eq!(merged_lines.len(), 1); // 两条线段应该合并为一条
        let merged_line = &merged_lines[0];
        assert!((merged_line.start.x - 0.0).abs() < 0.001);
        assert!((merged_line.end.x - 20.0).abs() < 0.001);
    }
}