use crate::core::document::Document;
use crate::algorithms::convex_hull::convex_hull;
use crate::core::entities::{Point, Line, Circle};
use crate::dxf_analysis::{analyze_dxf_with_subprocess, DxfAnalysisData};
use crate::features::component_mapper::ComponentMapping;
use image::{ImageBuffer, Rgb};
use glam::DVec2;

/// 通用CAD可视化器
pub struct UniversalVisualizer {
    width: u32,
    height: u32,
    margin: f64,
}

impl UniversalVisualizer {
    /// 创建新的可视化器
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            margin: 10.0,
        }
    }

    /// 可视化DXF文件（使用Python解析器和映射文件）
    pub fn visualize_dxf_file(&self, dxf_path: &str, output_path: &str, mapping_path: Option<&str>) -> Result<(), Box<dyn std::error::Error>> {
        // 使用Python解析器分析DXF文件
        let analysis_data = analyze_dxf_with_subprocess(dxf_path)?;

        // 计算边界
        let bounds = self.calculate_bounds_from_analysis(&analysis_data);

        // 创建图像
        let mut imgbuf = self.create_image();

        // 绘制实体
        if let Some(mapping_path) = mapping_path {
            self.draw_entities_from_analysis_with_mapping(&mut imgbuf, &analysis_data, &bounds, mapping_path)?;
        } else {
            self.draw_entities_from_analysis(&mut imgbuf, &analysis_data, &bounds);
        }

        // 保存图像
        imgbuf.save(output_path)?;

        Ok(())
    }

    /// 从分析数据计算边界
    fn calculate_bounds_from_analysis(&self, analysis_data: &DxfAnalysisData) -> Bounds {
        let mut all_points = Vec::new();

        // 添加线条端点
        for line in &analysis_data.lines {
            all_points.push(DVec2::new(line.start[0], line.start[1]));
            all_points.push(DVec2::new(line.end[0], line.end[1]));
        }

        // 添加圆形中心点
        for circle in &analysis_data.circles {
            all_points.push(DVec2::new(circle.center[0], circle.center[1]));
        }

        // 添加文本插入点
        for text in &analysis_data.texts {
            all_points.push(DVec2::new(text.insert[0], text.insert[1]));
        }

        // 添加多段线点
        for polyline in &analysis_data.polylines {
            for point in &polyline.points {
                all_points.push(DVec2::new(point[0], point[1]));
            }
        }

        // 添加圆弧中心点
        for arc in &analysis_data.arcs {
            all_points.push(DVec2::new(arc.center[0], arc.center[1]));
        }

        if all_points.is_empty() {
            return Bounds {
                min_x: -100.0,
                max_x: 100.0,
                min_y: -100.0,
                max_y: 100.0,
            };
        }

        let mut min_x = f64::MAX;
        let mut max_x = f64::MIN;
        let mut min_y = f64::MAX;
        let mut max_y = f64::MIN;

        for point in &all_points {
            min_x = min_x.min(point.x);
            max_x = max_x.max(point.x);
            min_y = min_y.min(point.y);
            max_y = max_y.max(point.y);
        }

        // 添加边距
        let range_x = max_x - min_x;
        let range_y = max_y - min_y;
        let margin_x = range_x * 0.1;
        let margin_y = range_y * 0.1;

        Bounds {
            min_x: min_x - margin_x,
            max_x: max_x + margin_x,
            min_y: min_y - margin_y,
            max_y: max_y + margin_y,
        }
    }

    /// 创建图像缓冲区
    fn create_image(&self) -> ImageBuffer<Rgb<u8>, Vec<u8>> {
        let mut imgbuf = ImageBuffer::new(self.width, self.height);

        // 设置背景为白色
        for x in 0..self.width {
            for y in 0..self.height {
                imgbuf.put_pixel(x, y, Rgb([255u8, 255u8, 255u8]));
            }
        }

        imgbuf
    }

    /// 从分析数据绘制实体
    fn draw_entities_from_analysis(&self, imgbuf: &mut ImageBuffer<Rgb<u8>, Vec<u8>>, analysis_data: &DxfAnalysisData, bounds: &Bounds) {
        // 计算缩放和平移参数
        let scale_x = (self.width as f64) / (bounds.max_x - bounds.min_x);
        let scale_y = (self.height as f64) / (bounds.max_y - bounds.min_y);
        let scale = scale_x.min(scale_y);

        // 计算居中偏移
        let actual_width = ((bounds.max_x - bounds.min_x) * scale) as u32;
        let actual_height = ((bounds.max_y - bounds.min_y) * scale) as u32;
        let offset_x = (self.width - actual_width) / 2;
        let offset_y = (self.height - actual_height) / 2;

        // 存储所有点用于凸包计算
        let mut all_points = Vec::new();
        let mut doors = Vec::new();
        let mut seats = Vec::new();
        let mut walls = Vec::new();

        // 识别门（基于图层名称）
        for line in &analysis_data.lines {
            if self.is_door_layer(&line.layer) {
                doors.push(DVec2::new(line.start[0], line.start[1]));
                doors.push(DVec2::new(line.end[0], line.end[1]));
                all_points.push(DVec2::new(line.start[0], line.start[1]));
                all_points.push(DVec2::new(line.end[0], line.end[1]));
            } else if Self::is_wall_layer(&line.layer) {
                walls.push((DVec2::new(line.start[0], line.start[1]), DVec2::new(line.end[0], line.end[1])));
                all_points.push(DVec2::new(line.start[0], line.start[1]));
                all_points.push(DVec2::new(line.end[0], line.end[1]));
            } else {
                all_points.push(DVec2::new(line.start[0], line.start[1]));
                all_points.push(DVec2::new(line.end[0], line.end[1]));
            }
        }

        // 识别特殊图层的圆形实体（如I-PUBL-DOOR可能包含座位）
        for circle in &analysis_data.circles {
            let position = DVec2::new(circle.center[0], circle.center[1]);

            // 检查是否为门图层
            if self.is_door_layer(&circle.layer) {
                // 对于门图层，根据半径大小判断：大圆形是门，小圆形可能是座位
                if circle.radius > 100.0 {
                    doors.push(position);
                } else {
                    // 小圆形在门图层可能实际上是座位或其他小设施
                    // 检查是否符合座位几何特征
                    if self.is_potential_seat(circle) {
                        seats.push(position);
                    }
                }
                all_points.push(position);
            }
            // 检查是否为座位图层
            else if self.is_seat_layer(&circle.layer) {
                seats.push(position);
                all_points.push(position);
            }
            // 检查是否为墙体图层
            else if Self::is_wall_layer(&circle.layer) {
                walls.push((position, position));
                all_points.push(position);
            }
            // 其他情况，根据几何特征判断
            else {
                if self.is_potential_seat(circle) {
                    seats.push(position);
                }
                all_points.push(position);
            }
        }

        // 绘制墙体（灰色）
        for (start, end) in &walls {
            let start_x = offset_x + (((start.x - bounds.min_x) * scale) as u32);
            let start_y = offset_y + actual_height - (((start.y - bounds.min_y) * scale) as u32);
            let end_x = offset_x + (((end.x - bounds.min_x) * scale) as u32);
            let end_y = offset_y + actual_height - (((end.y - bounds.min_y) * scale) as u32);

            self.draw_line(imgbuf, start_x, start_y, end_x, end_y, Rgb([128u8, 128u8, 128u8]));
        }

        // 绘制门（绿色）
        for pos in &doors {
            let x = offset_x + (((pos.x - bounds.min_x) * scale) as u32);
            let y = offset_y + actual_height - (((pos.y - bounds.min_y) * scale) as u32);
            self.draw_circle(imgbuf, x, y, 5, Rgb([0u8, 255u8, 0u8])); // 绿色
        }

        // 绘制座位（蓝色 "+" 符号）
        for pos in &seats {
            let x = offset_x + (((pos.x - bounds.min_x) * scale) as u32);
            let y = offset_y + actual_height - (((pos.y - bounds.min_y) * scale) as u32);
            self.draw_plus_sign(imgbuf, x, y, 5, Rgb([0u8, 0u8, 255u8])); // 蓝色 "+" 符号
        }

        // 计算并绘制凸包
        if !all_points.is_empty() {
            let convex_hull_points = convex_hull(&all_points);
            if !convex_hull_points.is_empty() {
                self.draw_convex_hull(imgbuf, &convex_hull_points, bounds, scale, offset_x, offset_y, Rgb([255u8, 0u8, 0u8])); // 红色
            }
        }
    }

    /// 绘制实体
    fn draw_entities(&self, imgbuf: &mut ImageBuffer<Rgb<u8>, Vec<u8>>, doc: &Document, bounds: &Bounds) {
        // 计算缩放和平移参数
        let scale_x = (self.width as f64) / (bounds.max_x - bounds.min_x);
        let scale_y = (self.height as f64) / (bounds.max_y - bounds.min_y);
        let scale = scale_x.min(scale_y);

        // 计算居中偏移
        let actual_width = ((bounds.max_x - bounds.min_x) * scale) as u32;
        let actual_height = ((bounds.max_y - bounds.min_y) * scale) as u32;
        let offset_x = (self.width - actual_width) / 2;
        let offset_y = (self.height - actual_height) / 2;

        // 存储所有点用于凸包计算
        let mut all_points = Vec::new();
        let mut doors = Vec::new();
        let mut seats = Vec::new();
        let mut walls = Vec::new();

        for (layer_name, layer) in doc.layers() {
            for entity in layer.entities().values() {
                // 识别门
                if self.is_door_layer(layer_name) {
                    if let Some(point) = entity.as_any().downcast_ref::<Point>() {
                        doors.push(*point.position());
                        all_points.push(*point.position());
                    } else if let Some(circle) = entity.as_any().downcast_ref::<Circle>() {
                        doors.push(*circle.center());
                        all_points.push(*circle.center());
                    }
                }
                // 识别座位
                else if self.is_seat_layer(layer_name) {
                    if let Some(point) = entity.as_any().downcast_ref::<Point>() {
                        seats.push(*point.position());
                        all_points.push(*point.position());
                    } else if let Some(circle) = entity.as_any().downcast_ref::<Circle>() {
                        seats.push(*circle.center());
                        all_points.push(*circle.center());
                    }
                }
                // 识别墙体
                else if Self::is_wall_layer(layer_name) {
                    if let Some(line) = entity.as_any().downcast_ref::<Line>() {
                        walls.push((*line.start(), *line.end()));
                        all_points.push(*line.start());
                        all_points.push(*line.end());
                    }
                }
            }
        }

        // 绘制墙体（灰色）
        for (start, end) in &walls {
            let start_x = offset_x + (((start.x - bounds.min_x) * scale) as u32);
            let start_y = offset_y + actual_height - (((start.y - bounds.min_y) * scale) as u32);
            let end_x = offset_x + (((end.x - bounds.min_x) * scale) as u32);
            let end_y = offset_y + actual_height - (((end.y - bounds.min_y) * scale) as u32);

            self.draw_line(imgbuf, start_x, start_y, end_x, end_y, Rgb([128u8, 128u8, 128u8]));
        }

        // 绘制门（绿色）
        for pos in &doors {
            let x = offset_x + (((pos.x - bounds.min_x) * scale) as u32);
            let y = offset_y + actual_height - (((pos.y - bounds.min_y) * scale) as u32);
            self.draw_circle(imgbuf, x, y, 5, Rgb([0u8, 255u8, 0u8])); // 绿色
        }

        // 绘制座位（蓝色 "+" 符号）
        for pos in &seats {
            let x = offset_x + (((pos.x - bounds.min_x) * scale) as u32);
            let y = offset_y + actual_height - (((pos.y - bounds.min_y) * scale) as u32);
            self.draw_plus_sign(imgbuf, x, y, 5, Rgb([0u8, 0u8, 255u8])); // 蓝色 "+" 符号
        }

        // 计算并绘制凸包
        if !all_points.is_empty() {
            let convex_hull_points = convex_hull(&all_points);
            if !convex_hull_points.is_empty() {
                self.draw_convex_hull(imgbuf, &convex_hull_points, bounds, scale, offset_x, offset_y, Rgb([255u8, 0u8, 0u8])); // 红色
            }
        }
    }

    /// 检查是否为门图层
    fn is_door_layer(&self, layer_name: &str) -> bool {
        let lower_name = layer_name.to_lowercase();
        lower_name.contains("door") || 
        lower_name.contains("gate") || 
        lower_name.contains("entrance") ||
        lower_name.contains("access")
    }

    /// 检查是否为座位图层
    fn is_seat_layer(&self, layer_name: &str) -> bool {
        let lower_name = layer_name.to_lowercase();
        lower_name.contains("furn") || 
        lower_name.contains("seat") || 
        lower_name.contains("chair") ||
        lower_name.contains("desk")
    }

    /// 检查是否为墙体图层
    fn is_wall_layer(layer_name: &str) -> bool {
        let lower_name = layer_name.to_lowercase();
        lower_name.contains("wall") ||
        lower_name.contains("struct") ||
        lower_name.contains("boundary") ||
        lower_name.contains("line")
    }

    /// 使用映射文件从分析数据绘制实体
    fn draw_entities_from_analysis_with_mapping(&self, imgbuf: &mut ImageBuffer<Rgb<u8>, Vec<u8>>, analysis_data: &DxfAnalysisData, bounds: &Bounds, mapping_path: &str) -> Result<(), Box<dyn std::error::Error>> {
        // 加载组件映射
        let mapping = ComponentMapping::load_from_file(mapping_path)?;

        // 计算缩放和平移参数
        let scale_x = (self.width as f64) / (bounds.max_x - bounds.min_x);
        let scale_y = (self.height as f64) / (bounds.max_y - bounds.min_y);
        let scale = scale_x.min(scale_y);

        // 计算居中偏移
        let actual_width = ((bounds.max_x - bounds.min_x) * scale) as u32;
        let actual_height = ((bounds.max_y - bounds.min_y) * scale) as u32;
        let offset_x = (self.width - actual_width) / 2;
        let offset_y = (self.height - actual_height) / 2;

        // 存储所有点用于凸包计算
        let mut all_points = Vec::new();
        let mut doors = Vec::new();
        let mut seats = Vec::new();
        let mut walls = Vec::new();
        let mut windows = Vec::new();
        let mut stairs = Vec::new();
        let mut furniture = Vec::new();
        let mut other_entities = Vec::new();

        // 遍历所有实体类型并根据映射文件分类
        for line in &analysis_data.lines {
            if let Some(component) = mapping.match_layer_to_component(&line.layer) {
                match component.international_code.as_str() {
                    "I-PUBL-DOOR-900" | "I-PRIV-DOOR" => {
                        // 门
                        doors.push(DVec2::new(line.start[0], line.start[1]));
                        doors.push(DVec2::new(line.end[0], line.end[1]));
                    },
                    "STR-WALL-BRICK-240-ACOUSTIC" | "STR-WALL-CONC-180-ACOUSTIC" | "STR-WALL-LIGHT-100-ACOUSTIC" => {
                        // 墙体
                        walls.push((DVec2::new(line.start[0], line.start[1]), DVec2::new(line.end[0], line.end[1])));
                    },
                    "I-PRIV-WINDOW-1200-LOW-E" | "I-PRIV-WINDOW" => {
                        // 窗户
                        windows.push(DVec2::new(line.start[0], line.start[1]));
                        windows.push(DVec2::new(line.end[0], line.end[1]));
                    },
                    "FURN-OFF-CHAIR-HUMAN-LEATHER" | "FURN-GENERAL" => {
                        // 家具
                        furniture.push(DVec2::new(line.start[0], line.start[1]));
                        furniture.push(DVec2::new(line.end[0], line.end[1]));
                    },
                    _ => {
                        // 其他实体
                        other_entities.push(DVec2::new(line.start[0], line.start[1]));
                        other_entities.push(DVec2::new(line.end[0], line.end[1]));
                    }
                }
            } else {
                // 如果没有映射，使用传统的关键词匹配
                if self.is_door_layer(&line.layer) {
                    doors.push(DVec2::new(line.start[0], line.start[1]));
                    doors.push(DVec2::new(line.end[0], line.end[1]));
                } else if Self::is_wall_layer(&line.layer) {
                    walls.push((DVec2::new(line.start[0], line.start[1]), DVec2::new(line.end[0], line.end[1])));
                } else {
                    other_entities.push(DVec2::new(line.start[0], line.start[1]));
                    other_entities.push(DVec2::new(line.end[0], line.end[1]));
                }
            }

            all_points.push(DVec2::new(line.start[0], line.start[1]));
            all_points.push(DVec2::new(line.end[0], line.end[1]));
        }

        // 处理圆形实体
        for circle in &analysis_data.circles {
            let position = DVec2::new(circle.center[0], circle.center[1]);

            if let Some(component) = mapping.match_layer_to_component(&circle.layer) {
                match component.international_code.as_str() {
                    "I-PUBL-DOOR-900" | "I-PRIV-DOOR" => {
                        // 门 - 根据半径判断
                        if circle.radius > 100.0 {
                            doors.push(position);
                        } else {
                            // 小圆形在门图层可能表示座位
                            seats.push(position);
                        }
                    },
                    "STR-WALL-BRICK-240-ACOUSTIC" | "STR-WALL-CONC-180-ACOUSTIC" | "STR-WALL-LIGHT-100-ACOUSTIC" => {
                        // 墙体
                        walls.push((position, position));
                    },
                    "I-PRIV-WINDOW-1200-LOW-E" | "I-PRIV-WINDOW" => {
                        // 窗户
                        windows.push(position);
                    },
                    "FURN-OFF-CHAIR-HUMAN-LEATHER" | "FURN-GENERAL" | "FURN-MOVABLE" => {
                        // 座位或家具
                        seats.push(position);
                    },
                    "STR-COLUMN-STEEL" | "STR-COLUMN-CONC" => {
                        // 柱子
                        other_entities.push(position);
                    },
                    _ => {
                        // 其他实体
                        other_entities.push(position);
                    }
                }
            } else {
                // 如果没有映射，使用传统的几何特征判断
                if self.is_door_layer(&circle.layer) {
                    if circle.radius > 100.0 {
                        doors.push(position);
                    } else {
                        seats.push(position);
                    }
                } else if self.is_seat_layer(&circle.layer) {
                    seats.push(position);
                } else if Self::is_wall_layer(&circle.layer) {
                    walls.push((position, position));
                } else if self.is_potential_seat(circle) {
                    seats.push(position);
                } else {
                    other_entities.push(position);
                }
            }

            all_points.push(position);
        }

        // 处理文本实体
        for text in &analysis_data.texts {
            let position = DVec2::new(text.insert[0], text.insert[1]);

            if let Some(component) = mapping.match_layer_to_component(&text.layer) {
                match component.international_code.as_str() {
                    "I-PUBL-DOOR-900" | "I-PRIV-DOOR" => {
                        doors.push(position);
                    },
                    "STR-WALL-BRICK-240-ACOUSTIC" | "STR-WALL-CONC-180-ACOUSTIC" | "STR-WALL-LIGHT-100-ACOUSTIC" => {
                        walls.push((position, position));
                    },
                    "I-PRIV-WINDOW-1200-LOW-E" | "I-PRIV-WINDOW" => {
                        windows.push(position);
                    },
                    "FURN-OFF-CHAIR-HUMAN-LEATHER" | "FURN-GENERAL" | "FURN-MOVABLE" => {
                        seats.push(position);
                    },
                    "STR-STAIR-CONC" => {
                        stairs.push(position);
                    },
                    _ => {
                        other_entities.push(position);
                    }
                }
            } else {
                // 如果没有映射，使用传统的关键词匹配
                if self.is_door_layer(&text.layer) {
                    doors.push(position);
                } else if self.is_seat_layer(&text.layer) {
                    seats.push(position);
                } else if Self::is_wall_layer(&text.layer) {
                    walls.push((position, position));
                } else {
                    other_entities.push(position);
                }
            }

            all_points.push(position);
        }

        // 处理多段线实体
        for polyline in &analysis_data.polylines {
            let position = if !polyline.points.is_empty() {
                DVec2::new(polyline.points[0][0], polyline.points[0][1])
            } else {
                continue; // 跳过空多段线
            };

            if let Some(component) = mapping.match_layer_to_component(&polyline.layer) {
                match component.international_code.as_str() {
                    "I-PUBL-DOOR-900" | "I-PRIV-DOOR" => {
                        doors.push(position);
                    },
                    "STR-WALL-BRICK-240-ACOUSTIC" | "STR-WALL-CONC-180-ACOUSTIC" | "STR-WALL-LIGHT-100-ACOUSTIC" => {
                        walls.push((position, position));
                    },
                    "I-PRIV-WINDOW-1200-LOW-E" | "I-PRIV-WINDOW" => {
                        windows.push(position);
                    },
                    "FURN-OFF-CHAIR-HUMAN-LEATHER" | "FURN-GENERAL" | "FURN-MOVABLE" => {
                        seats.push(position);
                    },
                    "STR-STAIR-CONC" => {
                        stairs.push(position);
                    },
                    _ => {
                        other_entities.push(position);
                    }
                }
            } else {
                // 如果没有映射，使用传统的关键词匹配
                if self.is_door_layer(&polyline.layer) {
                    doors.push(position);
                } else if self.is_seat_layer(&polyline.layer) {
                    seats.push(position);
                } else if Self::is_wall_layer(&polyline.layer) {
                    walls.push((position, position));
                } else {
                    other_entities.push(position);
                }
            }

            all_points.push(position);
        }

        // 处理弧形实体
        for arc in &analysis_data.arcs {
            let position = DVec2::new(arc.center[0], arc.center[1]);

            if let Some(component) = mapping.match_layer_to_component(&arc.layer) {
                match component.international_code.as_str() {
                    "I-PUBL-DOOR-900" | "I-PRIV-DOOR" => {
                        doors.push(position);
                    },
                    "STR-WALL-BRICK-240-ACOUSTIC" | "STR-WALL-CONC-180-ACOUSTIC" | "STR-WALL-LIGHT-100-ACOUSTIC" => {
                        walls.push((position, position));
                    },
                    "I-PRIV-WINDOW-1200-LOW-E" | "I-PRIV-WINDOW" => {
                        windows.push(position);
                    },
                    "FURN-OFF-CHAIR-HUMAN-LEATHER" | "FURN-GENERAL" | "FURN-MOVABLE" => {
                        seats.push(position);
                    },
                    _ => {
                        other_entities.push(position);
                    }
                }
            } else {
                // 如果没有映射，使用传统的关键词匹配
                if self.is_door_layer(&arc.layer) {
                    doors.push(position);
                } else if self.is_seat_layer(&arc.layer) {
                    seats.push(position);
                } else if Self::is_wall_layer(&arc.layer) {
                    walls.push((position, position));
                } else {
                    other_entities.push(position);
                }
            }

            all_points.push(position);
        }

        // 绘制墙体（灰色）
        for (start, end) in &walls {
            let start_x = offset_x + (((start.x - bounds.min_x) * scale) as u32);
            let start_y = offset_y + actual_height - (((start.y - bounds.min_y) * scale) as u32);
            let end_x = offset_x + (((end.x - bounds.min_x) * scale) as u32);
            let end_y = offset_y + actual_height - (((end.y - bounds.min_y) * scale) as u32);

            self.draw_line(imgbuf, start_x, start_y, end_x, end_y, Rgb([128u8, 128u8, 128u8]));
        }

        // 绘制门（绿色）
        for pos in &doors {
            let x = offset_x + (((pos.x - bounds.min_x) * scale) as u32);
            let y = offset_y + actual_height - (((pos.y - bounds.min_y) * scale) as u32);
            self.draw_circle(imgbuf, x, y, 5, Rgb([0u8, 255u8, 0u8])); // 绿色
        }

        // 绘制窗户（青色）
        for pos in &windows {
            let x = offset_x + (((pos.x - bounds.min_x) * scale) as u32);
            let y = offset_y + actual_height - (((pos.y - bounds.min_y) * scale) as u32);
            self.draw_circle(imgbuf, x, y, 4, Rgb([0u8, 255u8, 255u8])); // 青色
        }

        // 绘制楼梯（紫色）
        for pos in &stairs {
            let x = offset_x + (((pos.x - bounds.min_x) * scale) as u32);
            let y = offset_y + actual_height - (((pos.y - bounds.min_y) * scale) as u32);
            self.draw_circle(imgbuf, x, y, 6, Rgb([128u8, 0u8, 128u8])); // 紫色
        }

        // 绘制座位（蓝色 "+" 符号）
        for pos in &seats {
            let x = offset_x + (((pos.x - bounds.min_x) * scale) as u32);
            let y = offset_y + actual_height - (((pos.y - bounds.min_y) * scale) as u32);
            self.draw_plus_sign(imgbuf, x, y, 5, Rgb([0u8, 0u8, 255u8])); // 蓝色 "+" 符号
        }

        // 绘制家具（黄色）
        for pos in &furniture {
            let x = offset_x + (((pos.x - bounds.min_x) * scale) as u32);
            let y = offset_y + actual_height - (((pos.y - bounds.min_y) * scale) as u32);
            self.draw_circle(imgbuf, x, y, 3, Rgb([255u8, 255u8, 0u8])); // 黄色
        }

        // 绘制其他实体（黑色）
        for pos in &other_entities {
            let x = offset_x + (((pos.x - bounds.min_x) * scale) as u32);
            let y = offset_y + actual_height - (((pos.y - bounds.min_y) * scale) as u32);
            self.draw_circle(imgbuf, x, y, 2, Rgb([0u8, 0u8, 0u8])); // 黑色
        }

        // 计算并绘制凸包
        if !all_points.is_empty() {
            let convex_hull_points = convex_hull(&all_points);
            if !convex_hull_points.is_empty() {
                self.draw_convex_hull(imgbuf, &convex_hull_points, bounds, scale, offset_x, offset_y, Rgb([255u8, 0u8, 0u8])); // 红色
            }
        }

        Ok(())
    }

    /// 检查圆形是否可能是座位（基于半径大小）
    fn is_potential_seat(&self, circle: &crate::dxf_analysis::CircleEntity) -> bool {
        // 座位通常有特定的半径范围，例如10mm到100mm之间（考虑到单位可能是毫米）
        // 这样可以排除较大的圆形（如柱子、设备等）
        circle.radius >= 10.0 && circle.radius <= 100.0
    }

    /// 绘制线条
    fn draw_line(&self, imgbuf: &mut ImageBuffer<Rgb<u8>, Vec<u8>>, x0: u32, y0: u32, x1: u32, y1: u32, color: Rgb<u8>) {
        let width = imgbuf.width() as i32;
        let height = imgbuf.height() as i32;
        
        let mut x0 = x0 as i32;
        let mut y0 = y0 as i32;
        let x1 = x1 as i32;
        let y1 = y1 as i32;
        
        let dx = (x1 - x0).abs();
        let dy = (y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx - dy;

        loop {
            if x0 >= 0 && x0 < width && y0 >= 0 && y0 < height {
                imgbuf.put_pixel(x0 as u32, y0 as u32, color);
            }
            
            if x0 == x1 && y0 == y1 {
                break;
            }
            
            let e2 = 2 * err;
            if e2 > -dy {
                err -= dy;
                x0 += sx;
            }
            if e2 < dx {
                err += dx;
                y0 += sy;
            }
        }
    }

    /// 绘制圆
    fn draw_circle(&self, imgbuf: &mut ImageBuffer<Rgb<u8>, Vec<u8>>, cx: u32, cy: u32, radius: u32, color: Rgb<u8>) {
        let width = imgbuf.width();
        let height = imgbuf.height();
        
        for y in cy.saturating_sub(radius)..=(cy + radius) {
            for x in cx.saturating_sub(radius)..=(cx + radius) {
                if x < width && y < height {
                    let dist_sq = ((x as i32 - cx as i32).pow(2) + (y as i32 - cy as i32).pow(2)) as u32;
                    if dist_sq <= radius * radius {
                        imgbuf.put_pixel(x, y, color);
                    }
                }
            }
        }
    }

    /// 绘制凸包
    fn draw_convex_hull(&self, imgbuf: &mut ImageBuffer<Rgb<u8>, Vec<u8>>, hull: &[DVec2], bounds: &Bounds, scale: f64, offset_x: u32, offset_y: u32, color: Rgb<u8>) {
        if hull.len() < 2 {
            return;
        }

        for i in 0..hull.len() {
            let current = &hull[i];
            let next = &hull[(i + 1) % hull.len()]; // 闭合多边形

            let x0 = offset_x + (((current.x - bounds.min_x) * scale) as u32);
            let y0 = offset_y + ((bounds.max_y - bounds.min_y) * scale) as u32 - (((current.y - bounds.min_y) * scale) as u32);
            let x1 = offset_x + (((next.x - bounds.min_x) * scale) as u32);
            let y1 = offset_y + ((bounds.max_y - bounds.min_y) * scale) as u32 - (((next.y - bounds.min_y) * scale) as u32);

            self.draw_line(imgbuf, x0, y0, x1, y1, color);
        }
    }

    /// 绘制加号
    fn draw_plus_sign(&self, imgbuf: &mut ImageBuffer<Rgb<u8>, Vec<u8>>, cx: u32, cy: u32, size: u32, color: Rgb<u8>) {
        let width = imgbuf.width();
        let height = imgbuf.height();

        // 绘制水平线
        for x in (cx.saturating_sub(size))..=(cx + size) {
            if x < width && cy < height {
                imgbuf.put_pixel(x, cy, color);
            }
        }

        // 绘制垂直线
        for y in (cy.saturating_sub(size))..=(cy + size) {
            if cx < width && y < height {
                imgbuf.put_pixel(cx, y, color);
            }
        }
    }
}

/// 边界结构
struct Bounds {
    min_x: f64,
    max_x: f64,
    min_y: f64,
    max_y: f64,
}