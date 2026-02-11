//! 软件渲染后端实现
//!
//! 提供基于CPU的2D图形渲染功能

use glam::DVec2;

// 导入Renderer trait和CadResult
use super::Renderer;

/// 颜色结构
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub fn black() -> Self {
        Self::new(0, 0, 0, 255)
    }

    pub fn white() -> Self {
        Self::new(255, 255, 255, 255)
    }

    pub fn red() -> Self {
        Self::new(255, 0, 0, 255)
    }

    pub fn green() -> Self {
        Self::new(0, 255, 0, 255)
    }

    pub fn blue() -> Self {
        Self::new(0, 0, 255, 255)
    }
}

/// 软件渲染器
#[derive(Debug)]
pub struct SoftwareRenderer {
    /// 像素缓冲区 (RGBA)
    pixels: Vec<u32>,
    /// 渲染缓冲区宽度
    width: u32,
    /// 渲染缓冲区高度
    height: u32,
    /// 背景色
    background_color: Color,
}

impl SoftwareRenderer {
    /// 创建新的软件渲染器
    pub fn new(width: u32, height: u32) -> Result<Self, Box<dyn std::error::Error>> {
        let pixel_count = (width * height) as usize;
        let pixels = vec![0; pixel_count]; // 初始化为黑色

        Ok(Self {
            pixels,
            width,
            height,
            background_color: Color::black(),
        })
    }

    /// 获取像素缓冲区
    pub fn pixels(&self) -> &[u32] {
        &self.pixels
    }

    /// 获取像素缓冲区的可变引用
    pub fn pixels_mut(&mut self) -> &mut [u32] {
        &mut self.pixels
    }

    /// 获取渲染器尺寸
    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// 设置背景色
    pub fn set_background_color(&mut self, color: Color) {
        self.background_color = color;
    }

    /// 清除屏幕
    pub fn clear(&mut self) {
        let bg_pixel = self.color_to_u32(self.background_color);
        for pixel in &mut self.pixels {
            *pixel = bg_pixel;
        }
    }

    /// 将颜色转换为u32 (RGBA格式)
    fn color_to_u32(&self, color: Color) -> u32 {
        ((color.r as u32) << 24) |
        ((color.g as u32) << 16) |
        ((color.b as u32) << 8) |
        (color.a as u32)
    }

    /// 将u32转换为颜色
    fn u32_to_color(&self, pixel: u32) -> Color {
        Color {
            r: ((pixel >> 24) & 0xFF) as u8,
            g: ((pixel >> 16) & 0xFF) as u8,
            b: ((pixel >> 8) & 0xFF) as u8,
            a: (pixel & 0xFF) as u8,
        }
    }

    /// 在指定位置绘制像素
    fn draw_pixel(&mut self, x: i32, y: i32, color: Color) {
        if x >= 0 && x < self.width as i32 && y >= 0 && y < self.height as i32 {
            let idx = (y * self.width as i32 + x) as usize;
            self.pixels[idx] = self.color_to_u32(color);
        }
    }

    /// 绘制点
    pub fn draw_point(&mut self, point: DVec2, color: Color, size: f32) {
        let x = point.x.round() as i32;
        let y = point.y.round() as i32;

        if size <= 1.0 {
            // 绘制单个像素点
            self.draw_pixel(x, y, color);
        } else {
            // 绘制具有一定大小的点（实心圆）
            let radius = (size / 2.0).round() as i32;
            for dy in -radius..=radius {
                for dx in -radius..=radius {
                    if dx * dx + dy * dy <= radius * radius {
                        self.draw_pixel(x + dx, y + dy, color);
                    }
                }
            }
        }
    }

    /// 使用Bresenham算法绘制线段
    pub fn draw_line(&mut self, start: DVec2, end: DVec2, color: Color, thickness: f32) {
        let x0 = start.x.round() as i32;
        let y0 = start.y.round() as i32;
        let x1 = end.x.round() as i32;
        let y1 = end.y.round() as i32;

        let dx = (x1 - x0).abs();
        let dy = (y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx - dy;

        let mut x = x0;
        let mut y = y0;

        if thickness <= 1.0 {
            // 绘制细线
            loop {
                self.draw_pixel(x, y, color);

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
        } else {
            // 绘制粗线
            let radius = (thickness / 2.0).round() as i32;
            loop {
                // 在线上的每一点周围绘制一个圆
                for dy in -radius..=radius {
                    for dx in -radius..=radius {
                        if dx * dx + dy * dy <= radius * radius {
                            self.draw_pixel(x + dx, y + dy, color);
                        }
                    }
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
    }

    /// 使用扫描线填充算法绘制填充多边形
    pub fn draw_filled_polygon(&mut self, vertices: &[DVec2], color: Color) {
        if vertices.len() < 3 {
            return; // 至少需要3个顶点才能构成多边形
        }

        // 转换为整数坐标
        let int_vertices: Vec<(i32, i32)> = vertices
            .iter()
            .map(|v| (v.x.round() as i32, v.y.round() as i32))
            .collect();

        // 计算包围盒
        let min_y = int_vertices.iter().map(|(_, y)| *y).min().unwrap_or(0);
        let max_y = int_vertices.iter().map(|(_, y)| *y).max().unwrap_or(0);
        let min_x = int_vertices.iter().map(|(x, _)| *x).min().unwrap_or(0);
        let max_x = int_vertices.iter().map(|(x, _)| *x).max().unwrap_or(0);

        // 扫描每一行
        for y in min_y..=max_y {
            let mut intersections = Vec::new();

            // 找到与当前扫描线相交的边
            for i in 0..int_vertices.len() {
                let current = int_vertices[i];
                let next = int_vertices[(i + 1) % int_vertices.len()];

                // 检查边是否与扫描线相交
                if (current.1 <= y && next.1 > y) || (next.1 <= y && current.1 > y) {
                    // 计算交点
                    if next.1 != current.1 {
                        let x = current.0 + ((y - current.1) as f64 * (next.0 - current.0) as f64 / (next.1 - current.1) as f64) as i32;
                        intersections.push(x);
                    }
                }
            }

            // 排序交点
            intersections.sort();

            // 填充相邻交点之间的区域
            for i in (0..intersections.len()).step_by(2) {
                if i + 1 < intersections.len() {
                    let start_x = intersections[i].max(min_x);
                    let end_x = intersections[i + 1].min(max_x);

                    for x in start_x..=end_x {
                        self.draw_pixel(x, y, color);
                    }
                }
            }
        }
    }

    /// 绘制多边形轮廓
    pub fn draw_polygon_outline(&mut self, vertices: &[DVec2], color: Color, thickness: f32) {
        if vertices.len() < 2 {
            return;
        }

        // 绘制连接各顶点的线段
        for i in 0..vertices.len() {
            let start = vertices[i];
            let end = vertices[(i + 1) % vertices.len()]; // 闭合多边形
            self.draw_line(start, end, color, thickness);
        }
    }

    /// 绘制多边形（可以选择填充或仅轮廓）
    pub fn draw_polygon(&mut self, vertices: &[DVec2], color: Color, fill: bool, thickness: f32) {
        if fill {
            self.draw_filled_polygon(vertices, color);
        } else {
            self.draw_polygon_outline(vertices, color, thickness);
        }
    }

    /// 绘制矩形
    pub fn draw_rectangle(&mut self, top_left: DVec2, bottom_right: DVec2, color: Color, fill: bool, thickness: f32) {
        let vertices = vec![
            top_left,
            DVec2::new(bottom_right.x, top_left.y),
            bottom_right,
            DVec2::new(top_left.x, bottom_right.y),
        ];

        self.draw_polygon(&vertices, color, fill, thickness);
    }

    /// 绘制圆
    pub fn draw_circle(&mut self, center: DVec2, radius: f32, color: Color, fill: bool, _thickness: f32) {
        let radius_i = radius.round() as i32;
        let center_x = center.x.round() as i32;
        let center_y = center.y.round() as i32;

        if fill {
            // 填充圆
            for y in (center_y - radius_i)..=(center_y + radius_i) {
                for x in (center_x - radius_i)..=(center_x + radius_i) {
                    let dx = x - center_x;
                    let dy = y - center_y;
                    if dx * dx + dy * dy <= radius_i * radius_i {
                        self.draw_pixel(x, y, color);
                    }
                }
            }
        } else {
            // 绘制圆轮廓（使用中点圆算法）
            let mut x = 0;
            let mut y = radius_i;
            let mut d = 3 - 2 * radius_i;

            while x <= y {
                // 绘制8个对称点
                self.draw_pixel(center_x + x, center_y + y, color);
                self.draw_pixel(center_x - x, center_y + y, color);
                self.draw_pixel(center_x + x, center_y - y, color);
                self.draw_pixel(center_x - x, center_y - y, color);
                self.draw_pixel(center_x + y, center_y + x, color);
                self.draw_pixel(center_x - y, center_y + x, color);
                self.draw_pixel(center_x + y, center_y - x, color);
                self.draw_pixel(center_x - y, center_y - x, color);

                if d < 0 {
                    d = d + 4 * x + 6;
                } else {
                    d = d + 4 * (x - y) + 10;
                    y -= 1;
                }
                x += 1;
            }
        }
    }

    /// 设置视口尺寸
    pub fn set_viewport(&mut self, width: u32, height: u32) -> Result<(), Box<dyn std::error::Error>> {
        if width == 0 || height == 0 {
            return Err("视口尺寸不能为零".into());
        }

        self.width = width;
        self.height = height;
        self.pixels.resize((width * height) as usize, 0);
        Ok(())
    }

    /// 保存渲染结果到图像文件（需要额外的图像处理库）
    #[cfg(feature = "image")]
    pub fn save_image<P: AsRef<std::path::Path>>(&self, path: P) -> Result<(), Box<dyn std::error::Error>> {
        use image::{ImageBuffer, RgbaImage, Rgba};

        let mut imgbuf = ImageBuffer::new(self.width, self.height);

        for (x, y, pixel) in imgbuf.enumerate_pixels_mut() {
            let idx = (y * self.width + x) as usize;
            if idx < self.pixels.len() {
                let color = self.u32_to_color(self.pixels[idx]);
                *pixel = Rgba([color.r, color.g, color.b, color.a]);
            }
        }

        imgbuf.save(path)?;
        Ok(())
    }
}

// 为SoftwareRenderer实现Renderer trait
impl Renderer for SoftwareRenderer {
    fn clear(&mut self, r: f32, g: f32, b: f32) -> Result<(), Box<dyn std::error::Error>> {
        let color = Color::new((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8, 255);
        self.background_color = color;
        self.clear();
        Ok(())
    }

    fn draw_point(&mut self, point: DVec2, color: (f32, f32, f32), size: f32) -> Result<(), Box<dyn std::error::Error>> {
        let color_struct = Color::new((color.0 * 255.0) as u8, (color.1 * 255.0) as u8, (color.2 * 255.0) as u8, 255);
        self.draw_point(point, color_struct, size);
        Ok(())
    }

    fn draw_line(&mut self, start: DVec2, end: DVec2, color: (f32, f32, f32), thickness: f32) -> Result<(), Box<dyn std::error::Error>> {
        let color_struct = Color::new((color.0 * 255.0) as u8, (color.1 * 255.0) as u8, (color.2 * 255.0) as u8, 255);
        self.draw_line(start, end, color_struct, thickness);
        Ok(())
    }

    fn draw_polygon(&mut self, vertices: &[DVec2], color: (f32, f32, f32), fill: bool) -> Result<(), Box<dyn std::error::Error>> {
        let color_struct = Color::new((color.0 * 255.0) as u8, (color.1 * 255.0) as u8, (color.2 * 255.0) as u8, 255);
        self.draw_polygon(vertices, color_struct, fill, 1.0); // 默认粗细为1.0
        Ok(())
    }

    fn set_viewport(&mut self, width: u32, height: u32) -> Result<(), Box<dyn std::error::Error>> {
        self.set_viewport(width, height)?;
        Ok(())
    }

    fn viewport_size(&self) -> (u32, u32) {
        self.size()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_software_renderer_creation() {
        let renderer = SoftwareRenderer::new(800, 600).unwrap();
        assert_eq!(renderer.size(), (800, 600));
        assert_eq!(renderer.pixels().len(), 800 * 600);
    }

    #[test]
    fn test_color_conversion() {
        let renderer = SoftwareRenderer::new(100, 100).unwrap();
        let color = Color::new(255, 128, 64, 200);
        let pixel = renderer.color_to_u32(color);
        let converted_back = renderer.u32_to_color(pixel);
        assert_eq!(color, converted_back);
    }

    #[test]
    fn test_draw_point() {
        let mut renderer = SoftwareRenderer::new(100, 100).unwrap();
        let point = DVec2::new(50.0, 50.0);
        let color = Color::red();
        renderer.draw_point(point, color, 1.0);

        // 检查点是否被正确绘制
        let idx = (50 * 100 + 50) as usize;
        assert_ne!(renderer.pixels()[idx], 0); // 不再是初始的黑色
    }

    #[test]
    fn test_set_viewport() {
        let mut renderer = SoftwareRenderer::new(100, 100).unwrap();
        assert_eq!(renderer.size(), (100, 100));

        renderer.set_viewport(200, 150).unwrap();
        assert_eq!(renderer.size(), (200, 150));
        assert_eq!(renderer.pixels().len(), 200 * 150);
    }
}