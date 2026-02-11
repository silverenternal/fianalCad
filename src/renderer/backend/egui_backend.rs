//! EGUI渲染后端实现
//!
//! 提供基于EGUI的2D CAD实体渲染功能

#[cfg(feature = "gui")]
use egui::{Color32, Painter, Pos2, Stroke, Vec2};
use glam::DVec2;

use crate::core::entities::{Entity, Point, Line, Circle};
use crate::core::document::Document;
use crate::utils::error::CadResult;
use crate::core::extended_entity::BoundingBox; // 使用正确的BoundingBox类型

/// EGUI渲染器
#[cfg(feature = "gui")]
pub struct EguiRenderer {
    /// 视图变换参数
    pan: DVec2,
    zoom: f64,
    /// 显示选项
    options: RenderOptions,
}

/// EGUI渲染器（当GUI特性未启用时的空实现）
#[cfg(not(feature = "gui"))]
pub struct EguiRenderer {
    /// 视图变换参数
    pan: DVec2,
    zoom: f64,
    /// 显示选项
    options: RenderOptions,
}

/// 渲染选项
#[derive(Debug, Clone)]
pub struct RenderOptions {
    pub show_grid: bool,
    pub show_axes: bool,
    pub show_boundaries: bool,
    pub show_entities: bool,
    pub grid_spacing: f64,
    pub point_size: f32,
    pub line_width: f32,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            show_grid: true,
            show_axes: true,
            show_boundaries: true,
            show_entities: true,
            grid_spacing: 10.0,
            point_size: 3.0,
            line_width: 1.0,
        }
    }
}

impl EguiRenderer {
    /// 创建新的EGUI渲染器
    pub fn new() -> Self {
        Self {
            pan: DVec2::ZERO,
            zoom: 1.0,
            options: RenderOptions::default(),
        }
    }

    /// 渲染CAD文档
    #[cfg(feature = "gui")]
    pub fn render_document(&mut self, ui: &mut egui::Ui, doc: &Document) -> CadResult<()> {
        let (response, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::click_and_drag());

        // 应用视图变换
        let transform = self.get_transform_matrix(ui);

        // 绘制网格
        if self.options.show_grid {
            self.draw_grid(&painter, &transform, ui.available_size());
        }

        // 绘制坐标轴
        if self.options.show_axes {
            self.draw_axes(&painter, &transform, ui.available_size());
        }

        // 绘制CAD实体
        if self.options.show_entities {
            self.draw_entities(&painter, &transform, doc);
        }

        // 处理交互
        self.handle_interaction(&response);

        Ok(())
    }

    /// 渲染CAD文档（当GUI特性未启用时的空实现）
    #[cfg(not(feature = "gui"))]
    pub fn render_document(&mut self, _ui: &mut (), _doc: &Document) -> CadResult<()> {
        // 当GUI特性未启用时，这是一个空操作
        println!("EGUI渲染器未启用（GUI特性未激活）");
        Ok(())
    }

    /// 获取变换矩阵
    #[cfg(feature = "gui")]
    fn get_transform_matrix(&self, ui: &egui::Ui) -> AffineTransform {
        let rect = ui.available_rect_before_wrap();
        let center = rect.center();

        AffineTransform {
            offset: [center.x as f64, center.y as f64],
            scale: self.zoom,
            pan: [self.pan.x, self.pan.y],
        }
    }

    /// 绘制网格
    #[cfg(feature = "gui")]
    fn draw_grid(&self, painter: &Painter, transform: &AffineTransform, size: egui::Vec2) {
        let spacing = self.options.grid_spacing * self.zoom;
        if spacing < 5.0 { return; } // 避免过于密集的网格

        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
        let center = [
            (rect.left() + rect.right()) / 2.0,
            (rect.top() + rect.bottom()) / 2.0,
        ];

        let start_x = ((center[0] as f64 - self.pan.x * self.zoom) / spacing).floor() as i32;
        let end_x = ((center[0] as f64 + self.pan.x * self.zoom + size.x as f64) / spacing).ceil() as i32;
        let start_y = ((center[1] as f64 - self.pan.y * self.zoom) / spacing).floor() as i32;
        let end_y = ((center[1] as f64 + self.pan.y * self.zoom + size.y as f64) / spacing).ceil() as i32;

        let stroke = Stroke::new(0.5, Color32::from_gray(200));

        // 垂直线
        for x in start_x..=end_x {
            let world_x = x as f64 * self.options.grid_spacing;
            let screen_x = center[0] + ((world_x + self.pan.x) * self.zoom) as f32;

            let p1 = egui::Pos2::new(screen_x, rect.top());
            let p2 = egui::Pos2::new(screen_x, rect.bottom());

            painter.line_segment([p1, p2], stroke);
        }

        // 水平线
        for y in start_y..=end_y {
            let world_y = y as f64 * self.options.grid_spacing;
            let screen_y = center[1] + ((world_y + self.pan.y) * self.zoom) as f32;

            let p1 = egui::Pos2::new(rect.left(), screen_y);
            let p2 = egui::Pos2::new(rect.right(), screen_y);

            painter.line_segment([p1, p2], stroke);
        }
    }

    /// 绘制坐标轴
    #[cfg(feature = "gui")]
    fn draw_axes(&self, painter: &Painter, transform: &AffineTransform, size: egui::Vec2) {
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
        let center_x = (rect.left() as f64 + (0.0 + self.pan.x) * self.zoom) as f32;
        let center_y = (rect.top() as f64 + (0.0 + self.pan.y) * self.zoom) as f32;

        // X轴（红色）
        let x_axis_stroke = Stroke::new(1.0, Color32::RED);
        let p1 = egui::Pos2::new(rect.left(), center_y);
        let p2 = egui::Pos2::new(rect.right(), center_y);
        painter.line_segment([p1, p2], x_axis_stroke);

        // Y轴（绿色）
        let y_axis_stroke = Stroke::new(1.0, Color32::GREEN);
        let p1 = egui::Pos2::new(center_x, rect.top());
        let p2 = egui::Pos2::new(center_x, rect.bottom());
        painter.line_segment([p1, p2], y_axis_stroke);
    }

    /// 绘制CAD实体
    #[cfg(feature = "gui")]
    fn draw_entities(&self, painter: &Painter, transform: &AffineTransform, doc: &Document) {
        for layer in doc.layers().values() {
            if !layer.is_visible() { continue; }

            for entity in layer.entities().values() {
                self.draw_single_entity(painter, transform, entity.as_ref());
            }
        }
    }

    /// 绘制单个实体
    #[cfg(feature = "gui")]
    fn draw_single_entity(&self, painter: &Painter, transform: &AffineTransform, entity: &dyn Entity) {
        // 尝试转换为具体实体类型并绘制
        if let Some(point) = entity.as_any().downcast_ref::<Point>() {
            self.draw_point(painter, transform, point);
        } else if let Some(line) = entity.as_any().downcast_ref::<Line>() {
            self.draw_line(painter, transform, line);
        } else if let Some(circle) = entity.as_any().downcast_ref::<Circle>() {
            self.draw_circle(painter, transform, circle);
        }
        // 可以扩展更多实体类型
    }

    /// 绘制点
    #[cfg(feature = "gui")]
    fn draw_point(&self, painter: &Painter, transform: &AffineTransform, point: &Point) {
        let pos = transform.transform_point(*point.position());
        let pos2 = Pos2::new(pos[0] as f32, pos[1] as f32);

        painter.circle_filled(pos2, self.options.point_size, Color32::BLUE);
    }

    /// 绘制线
    #[cfg(feature = "gui")]
    fn draw_line(&self, painter: &Painter, transform: &AffineTransform, line: &Line) {
        let start = transform.transform_point(*line.start());
        let end = transform.transform_point(*line.end());

        let start_pos = Pos2::new(start[0] as f32, start[1] as f32);
        let end_pos = Pos2::new(end[0] as f32, end[1] as f32);

        let stroke = Stroke::new(self.options.line_width, Color32::BLACK);
        painter.line_segment([start_pos, end_pos], stroke);
    }

    /// 绘制圆
    #[cfg(feature = "gui")]
    fn draw_circle(&self, painter: &Painter, transform: &AffineTransform, circle: &Circle) {
        let center = transform.transform_point(*circle.center());
        let center_pos = Pos2::new(center[0] as f32, center[1] as f32);

        // 计算半径（考虑缩放）
        let radius = (circle.radius() * self.zoom) as f32;

        let stroke = Stroke::new(self.options.line_width, Color32::BLACK);
        painter.circle_stroke(center_pos, radius, stroke);
    }

    /// 处理交互
    #[cfg(feature = "gui")]
    fn handle_interaction(&mut self, response: &egui::Response) {
        // 平移
        if response.dragged_by(egui::PointerButton::Primary) {
            let delta = response.drag_delta();
            self.pan.x -= delta.x as f64 / self.zoom;
            self.pan.y -= delta.y as f64 / self.zoom;
        }

        // 缩放（通过滚轮）
        if response.hovered() {
            let zoom_delta = response.ctx.input(|i| i.smooth_scroll_delta.y * 0.01);
            if zoom_delta != 0.0 {
                let factor = (zoom_delta as f64 * 0.03).exp(); // Reduced from 0.1 to 0.03 for less sensitivity
                self.zoom *= factor;
                self.zoom = self.zoom.max(0.01).min(1000.0); // 限制缩放范围
            }
        }
    }

    /// 设置视图变换
    pub fn set_view_transform(&mut self, pan: DVec2, zoom: f64) {
        self.pan = pan;
        self.zoom = zoom.max(0.01).min(1000.0);
    }

    /// 获取视图变换
    pub fn get_view_transform(&self) -> (DVec2, f64) {
        (self.pan, self.zoom)
    }

    /// 重置视图
    pub fn reset_view(&mut self) {
        self.pan = DVec2::ZERO;
        self.zoom = 1.0;
    }

    /// 适应视图到内容
    pub fn fit_to_content(&mut self, doc: &Document) {
        // 计算文档边界框
        let bbox = self.calculate_bbox(doc);
        if let Some(bbox) = bbox {
            // 计算合适的缩放和平移
            let width = bbox.max.x - bbox.min.x;
            let height = bbox.max.y - bbox.min.y;

            if width > 0.0 && height > 0.0 {
                // 计算缩放因子（预留一定边距）
                let margin_factor = 0.8;
                let target_width = width / margin_factor;
                let target_height = height / margin_factor;

                // 假设视口大小为800x600（实际应该从UI获取）
                let viewport_width = 800.0;
                let viewport_height = 600.0;

                let zoom_x = viewport_width / target_width;
                let zoom_y = viewport_height / target_height;
                self.zoom = zoom_x.min(zoom_y); // 使用f64的min方法

                // 计算中心点
                let center_x = (bbox.min.x + bbox.max.x) / 2.0;
                let center_y = (bbox.min.y + bbox.max.y) / 2.0;
                self.pan = DVec2::new(-center_x, -center_y);
            }
        }
    }

    /// 计算文档边界框
    fn calculate_bbox(&self, doc: &Document) -> Option<BoundingBox> {
        let mut min_x = f64::INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut max_y = f64::NEG_INFINITY;

        let mut has_content = false;

        for layer in doc.layers().values() {
            if !layer.is_visible() { continue; }

            for entity in layer.entities().values() {
                if let Some(point) = entity.as_any().downcast_ref::<Point>() {
                    let pos = point.position();
                    min_x = min_x.min(pos.x);
                    min_y = min_y.min(pos.y);
                    max_x = max_x.max(pos.x);
                    max_y = max_y.max(pos.y);
                    has_content = true;
                } else if let Some(line) = entity.as_any().downcast_ref::<Line>() {
                    let start = line.start();
                    let end = line.end();
                    min_x = min_x.min(start.x).min(end.x);
                    min_y = min_y.min(start.y).min(end.y);
                    max_x = max_x.max(start.x).max(end.x);
                    max_y = max_y.max(start.y).max(end.y);
                    has_content = true;
                } else if let Some(circle) = entity.as_any().downcast_ref::<Circle>() {
                    let center = circle.center();
                    let radius = circle.radius();
                    min_x = min_x.min(center.x - radius);
                    min_y = min_y.min(center.y - radius);
                    max_x = max_x.max(center.x + radius);
                    max_y = max_y.max(center.y + radius);
                    has_content = true;
                }
            }
        }

        if has_content {
            Some(BoundingBox {
                min: DVec2::new(min_x, min_y),
                max: DVec2::new(max_x, max_y),
            })
        } else {
            None
        }
    }
}

/// 仿射变换矩阵
struct AffineTransform {
    offset: [f64; 2],  // 屏幕中心偏移
    scale: f64,        // 缩放因子
    pan: [f64; 2],     // 平移量
}

impl AffineTransform {
    /// 将CAD坐标转换为屏幕坐标
    #[cfg(feature = "gui")]
    fn transform_point(&self, point: DVec2) -> [f64; 2] {
        [
            self.offset[0] + (point.x + self.pan[0]) * self.scale,
            self.offset[1] + (point.y + self.pan[1]) * self.scale,
        ]
    }

    /// 将屏幕坐标转换为CAD坐标
    #[cfg(feature = "gui")]
    #[allow(dead_code)]
    fn inverse_transform_point(&self, screen_pos: [f64; 2]) -> DVec2 {
        DVec2::new(
            (screen_pos[0] - self.offset[0]) / self.scale - self.pan[0],
            (screen_pos[1] - self.offset[1]) / self.scale - self.pan[1],
        )
    }
}