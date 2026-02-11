use image::Rgb;

#[cfg(feature = "python-integration")]
use crate::dxf_analysis::{DxfAnalysisData, LineEntity, CircleEntity, PolylineEntity};

const BACKGROUND_COLOR: Rgb<u8> = Rgb([240, 240, 240]);
const LINE_COLOR: Rgb<u8> = Rgb([0, 0, 255]);      // 蓝色
const CIRCLE_COLOR: Rgb<u8> = Rgb([0, 128, 0]);    // 绿色
const CONVEX_HULL_COLOR: Rgb<u8> = Rgb([255, 0, 0]); // 红色
const POINT_COLOR: Rgb<u8> = Rgb([0, 0, 0]);       // 黑色
const DOOR_FRAME_COLOR: Rgb<u8> = Rgb([255, 165, 0]); // 橙色 - 用于门框

/// 图像生成器结构体
pub struct ImageGenerator {
    width: u32,
    height: u32,
}

impl ImageGenerator {
    /// 创建新的图像生成器
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    /// 从DXF分析数据生成图像
    #[cfg(feature = "python-integration")]
    pub fn generate_image_from_dxf_data(&self, dxf_data: &DxfAnalysisData, convex_hull: &[DVec2]) -> RgbImage {
        let mut img = ImageBuffer::new(self.width, self.height);

        // 设置背景色
        for pixel in img.pixels_mut() {
            *pixel = BACKGROUND_COLOR;
        }

        // 计算边界框以进行缩放和平移
        let bounds = self.calculate_bounds(dxf_data, convex_hull);

        // 检测门
        let doors = self.detect_doors(dxf_data);

        // 绘制DXF实体
        self.draw_dxf_entities(&mut img, dxf_data, &bounds);

        // 绘制门框
        self.draw_door_frames(&mut img, &doors, &bounds);

        // 绘制凸包
        self.draw_convex_hull(&mut img, convex_hull, &bounds);

        img
    }

    /// 计算所有实体的边界框
    #[cfg(feature = "python-integration")]
    fn calculate_bounds(&self, dxf_data: &DxfAnalysisData, convex_hull: &[DVec2]) -> Bounds {
        let mut min_x = f64::INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut max_y = f64::NEG_INFINITY;

        // 检查线条
        for line in &dxf_data.lines {
            min_x = min_x.min(line.start[0]).min(line.end[0]);
            min_y = min_y.min(line.start[1]).min(line.end[1]);
            max_x = max_x.max(line.start[0]).max(line.end[0]);
            max_y = max_y.max(line.start[1]).max(line.end[1]);
        }

        // 检查圆形
        for circle in &dxf_data.circles {
            let left = circle.center[0] - circle.radius;
            let right = circle.center[0] + circle.radius;
            let bottom = circle.center[1] - circle.radius;
            let top = circle.center[1] + circle.radius;

            min_x = min_x.min(left).min(right);
            min_y = min_y.min(bottom).min(top);
            max_x = max_x.max(left).max(right);
            max_y = max_y.max(bottom).max(top);
        }

        // 检查多段线
        for polyline in &dxf_data.polylines {
            for point in &polyline.points {
                min_x = min_x.min(point[0]);
                min_y = min_y.min(point[1]);
                max_x = max_x.max(point[0]);
                max_y = max_y.max(point[1]);
            }
        }

        // 检查凸包点
        for point in convex_hull {
            min_x = min_x.min(point.x);
            min_y = min_y.min(point.y);
            max_x = max_x.max(point.x);
            max_y = max_y.max(point.y);
        }

        // 如果没有找到任何点，设置默认边界
        if min_x == f64::INFINITY {
            min_x = 0.0;
            min_y = 0.0;
            max_x = 100.0;
            max_y = 100.0;
        }

        Bounds {
            min_x,
            min_y,
            max_x,
            max_y,
            scale_x: (self.width as f64 * 0.8) / (max_x - min_x),
            scale_y: (self.height as f64 * 0.8) / (max_y - min_y),
        }
    }

    /// 绘制DXF实体
    #[cfg(feature = "python-integration")]
    fn draw_dxf_entities(&self, img: &mut RgbImage, dxf_data: &DxfAnalysisData, bounds: &Bounds) {
        // 绘制线条
        for line in &dxf_data.lines {
            let start = self.transform_point([line.start[0], line.start[1]], bounds);
            let end = self.transform_point([line.end[0], line.end[1]], bounds);
            self.draw_line(img, start, end, LINE_COLOR);
        }

        // 绘制圆形
        for circle in &dxf_data.circles {
            let center = self.transform_point(circle.center, bounds);
            let radius_scaled = (circle.radius * (bounds.scale_x + bounds.scale_y) / 2.0).round() as i32;
            self.draw_circle(img, center, radius_scaled, CIRCLE_COLOR);
        }

        // 绘制多段线
        for polyline in &dxf_data.polylines {
            if polyline.points.len() < 2 {
                continue;
            }

            for i in 0..polyline.points.len() - 1 {
                let start = self.transform_point(polyline.points[i], bounds);
                let end = self.transform_point(polyline.points[i + 1], bounds);
                self.draw_line(img, start, end, LINE_COLOR);
            }
        }
    }

    /// 绘制凸包
    #[cfg(feature = "python-integration")]
    fn draw_convex_hull(&self, img: &mut RgbImage, convex_hull: &[DVec2], bounds: &Bounds) {
        if convex_hull.is_empty() {
            return;
        }

        // 绘制凸包边
        for i in 0..convex_hull.len() {
            let current = self.transform_point([convex_hull[i].x, convex_hull[i].y], bounds);
            let next = self.transform_point([
                convex_hull[(i + 1) % convex_hull.len()].x,
                convex_hull[(i + 1) % convex_hull.len()].y
            ], bounds);
            self.draw_line(img, current, next, CONVEX_HULL_COLOR);
        }

        // 绘制凸包顶点
        for point in convex_hull {
            let transformed = self.transform_point([point.x, point.y], bounds);
            self.draw_point(img, transformed, POINT_COLOR);
        }
    }

    /// 变换点坐标到图像空间
    #[cfg(feature = "python-integration")]
    fn transform_point(&self, point: [f64; 2], bounds: &Bounds) -> (i32, i32) {
        // 计算边界范围
        let range_x = bounds.max_x - bounds.min_x;
        let range_y = bounds.max_y - bounds.min_y;

        // 避免除零错误
        let scale_x = if range_x != 0.0 { bounds.scale_x } else { 1.0 };
        let scale_y = if range_y != 0.0 { bounds.scale_y } else { 1.0 };

        // 计算居中偏移量
        let offset_x = (self.width as f64 * 0.1).min(50.0); // 至少留出50像素边距
        let offset_y = (self.height as f64 * 0.1).min(50.0);

        let x = ((point[0] - bounds.min_x) * scale_x + offset_x) as i32;
        let y = ((bounds.max_y - point[1]) * scale_y + offset_y) as i32; // Y轴翻转

        // 确保点在图像范围内
        let x = x.max(0).min(self.width as i32 - 1);
        let y = y.max(0).min(self.height as i32 - 1);

        (x, y)
    }

    /// 绘制直线
    #[cfg(feature = "python-integration")]
    fn draw_line(&self, img: &mut RgbImage, start: (i32, i32), end: (i32, i32), color: Rgb<u8>) {
        let (x0, y0) = start;
        let (x1, y1) = end;

        let dx = (x1 - x0).abs();
        let dy = (y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx - dy;

        let mut x = x0;
        let mut y = y0;

        loop {
            if x >= 0 && x < self.width as i32 && y >= 0 && y < self.height as i32 {
                img.put_pixel(x as u32, y as u32, color);
            }

            if x == x1 && y == y1 {
                break;
            }

            let e2 = 2 * err;
            if e2 > -dy {
                err -= dy;
                x += sx;
            }
            if e2 < dx {
                err += dx;
                y += sy;
            }
        }
    }

    /// 绘制圆形
    #[cfg(feature = "python-integration")]
    fn draw_circle(&self, img: &mut RgbImage, center: (i32, i32), radius: i32, color: Rgb<u8>) {
        let (cx, cy) = center;
        let radius_sq = (radius * radius) as f64;

        for y in (cy - radius)..=(cy + radius) {
            for x in (cx - radius)..=(cx + radius) {
                let dx = x - cx;
                let dy = y - cy;
                let dist_sq = (dx * dx + dy * dy) as f64;

                if dist_sq <= radius_sq && dist_sq >= (radius - 1) as f64 * (radius - 1) as f64 {
                    if x >= 0 && x < self.width as i32 && y >= 0 && y < self.height as i32 {
                        img.put_pixel(x as u32, y as u32, color);
                    }
                }
            }
        }
    }

    /// 绘制点
    #[cfg(feature = "python-integration")]
    fn draw_point(&self, img: &mut RgbImage, point: (i32, i32), color: Rgb<u8>) {
        let (x, y) = point;

        // 绘制一个3x3的小方块来表示点
        for dy in -1..=1 {
            for dx in -1..=1 {
                let px = x + dx;
                let py = y + dy;

                if px >= 0 && px < self.width as i32 && py >= 0 && py < self.height as i32 {
                    img.put_pixel(px as u32, py as u32, color);
                }
            }
        }
    }

    /// 检测门
    #[cfg(feature = "python-integration")]
    pub fn detect_doors(&self, dxf_data: &DxfAnalysisData) -> Vec<DoorInfo> {
        let detector = DoorDetector::new();
        let mut doors = Vec::new();

        // 检测线条类型的门
        for line in &dxf_data.lines {
            let dx = line.end[0] - line.start[0];
            let dy = line.end[1] - line.start[1];
            let length = (dx * dx + dy * dy).sqrt();

            // 使用置信度评分系统
            let confidence = detector.calculate_confidence_score(length, 2000.0, &line.layer, "LINE");

            if confidence >= 0.5 { // 使用置信度阈值
                let center_x = (line.start[0] + line.end[0]) / 2.0;
                let center_y = (line.start[1] + line.end[1]) / 2.0;

                let match_rule = if detector.is_door_layer(&line.layer) {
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
        for circle in &dxf_data.circles {
            let diameter = circle.radius * 2.0;
            let confidence = detector.calculate_confidence_score(diameter, diameter, &circle.layer, "CIRCLE");

            if confidence >= 0.5 { // 使用置信度阈值
                let match_rule = if detector.is_door_layer(&circle.layer) {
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
        for polyline in &dxf_data.polylines {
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
            let center_x = (min_x + max_x) / 2.0;
            let center_y = (min_y + max_y) / 2.0;

            // 使用置信度评分系统
            let confidence = detector.calculate_confidence_score(width, height, &polyline.layer, "LWPOLYLINE");

            // 额外检查：排除过大的矩形（可能是房间或区域标记）
            if confidence >= 0.5 && width <= 4000.0 && height <= 4000.0 {
                let match_rule = if detector.is_door_layer(&polyline.layer) {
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

        doors
    }

    /// 绘制门框
    #[cfg(feature = "python-integration")]
    fn draw_door_frames(&self, img: &mut RgbImage, doors: &[DoorInfo], bounds: &Bounds) {
        for door in doors {
            // 计算门框的四个角点
            let half_width = door.width / 2.0;
            let half_height = door.height / 2.0;

            let top_left = self.transform_point([door.x - half_width, door.y + half_height], bounds);
            let top_right = self.transform_point([door.x + half_width, door.y + half_height], bounds);
            let bottom_right = self.transform_point([door.x + half_width, door.y - half_height], bounds);
            let bottom_left = self.transform_point([door.x - half_width, door.y - half_height], bounds);

            // 绘制矩形门框
            self.draw_line(img, top_left, top_right, DOOR_FRAME_COLOR);
            self.draw_line(img, top_right, bottom_right, DOOR_FRAME_COLOR);
            self.draw_line(img, bottom_right, bottom_left, DOOR_FRAME_COLOR);
            self.draw_line(img, bottom_left, top_left, DOOR_FRAME_COLOR);
        }
    }
}

/// 边界框结构体
#[cfg(feature = "python-integration")]
struct Bounds {
    min_x: f64,
    min_y: f64,
    max_x: f64,
    max_y: f64,
    scale_x: f64,
    scale_y: f64,
}