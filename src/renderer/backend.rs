//! 渲染后端模块
//!
//! 提供多种渲染后端实现，包括软件渲染和EGUI

pub mod software;
pub mod egui_backend;

use glam::DVec2;
use std::fmt::Debug;

/// 渲染器特性
pub trait Renderer: Debug {
    /// 清除屏幕
    fn clear(&mut self, r: f32, g: f32, b: f32) -> Result<(), Box<dyn std::error::Error>>;

    /// 绘制点
    fn draw_point(&mut self, point: DVec2, color: (f32, f32, f32), size: f32) -> Result<(), Box<dyn std::error::Error>>;

    /// 绘制线段
    fn draw_line(&mut self, start: DVec2, end: DVec2, color: (f32, f32, f32), thickness: f32) -> Result<(), Box<dyn std::error::Error>>;

    /// 绘制多边形
    fn draw_polygon(&mut self, vertices: &[DVec2], color: (f32, f32, f32), fill: bool) -> Result<(), Box<dyn std::error::Error>>;

    /// 设置视口
    fn set_viewport(&mut self, width: u32, height: u32) -> Result<(), Box<dyn std::error::Error>>;

    /// 获取视口尺寸
    fn viewport_size(&self) -> (u32, u32);
}

/// 渲染后端类型
#[derive(Debug, Clone)]
pub enum BackendType {
    /// 软件渲染后端
    Software,
    /// EGUI渲染后端
    Egui,
}

/// 渲染后端工厂
pub struct BackendFactory;

impl BackendFactory {
    /// 创建指定类型的渲染后端
    pub fn create_backend(backend_type: BackendType, width: u32, height: u32) -> Result<Box<dyn Renderer>, Box<dyn std::error::Error>> {
        match backend_type {
            BackendType::Software => {
                let renderer = software::SoftwareRenderer::new(width, height)?;
                Ok(Box::new(renderer))
            },
            BackendType::Egui => {
                // EGUI后端通常不需要预设尺寸，因为它集成在UI中
                // 这里我们返回一个虚拟的渲染器，实际渲染在EGUI UI中完成
                let renderer = egui_backend::EguiRenderer::new();
                Ok(Box::new(VirtualEguiRenderer::new(renderer)))
            }
        }
    }
}

/// 虚拟EGUI渲染器（用于适配Renderer trait）
struct VirtualEguiRenderer {
    egui_renderer: egui_backend::EguiRenderer,
}

impl VirtualEguiRenderer {
    fn new(egui_renderer: egui_backend::EguiRenderer) -> Self {
        Self { egui_renderer }
    }
}

impl Debug for VirtualEguiRenderer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VirtualEguiRenderer").finish()
    }
}

impl Renderer for VirtualEguiRenderer {
    fn clear(&mut self, _r: f32, _g: f32, _b: f32) -> Result<(), Box<dyn std::error::Error>> {
        // EGUI渲染器不需要手动清除，由EGUI框架处理
        Ok(())
    }

    fn draw_point(&mut self, _point: DVec2, _color: (f32, f32, f32), _size: f32) -> Result<(), Box<dyn std::error::Error>> {
        // EGUI渲染器通过专门的UI方法渲染，不使用此接口
        Ok(())
    }

    fn draw_line(&mut self, _start: DVec2, _end: DVec2, _color: (f32, f32, f32), _thickness: f32) -> Result<(), Box<dyn std::error::Error>> {
        // EGUI渲染器通过专门的UI方法渲染，不使用此接口
        Ok(())
    }

    fn draw_polygon(&mut self, _vertices: &[DVec2], _color: (f32, f32, f32), _fill: bool) -> Result<(), Box<dyn std::error::Error>> {
        // EGUI渲染器通过专门的UI方法渲染，不使用此接口
        Ok(())
    }

    fn set_viewport(&mut self, _width: u32, _height: u32) -> Result<(), Box<dyn std::error::Error>> {
        // EGUI渲染器的视口由UI框架管理
        Ok(())
    }

    fn viewport_size(&self) -> (u32, u32) {
        // 返回默认尺寸
        (800, 600)
    }
}

// 为EGUI渲染器提供专门的UI渲染方法
#[cfg(feature = "gui")]
impl egui_backend::EguiRenderer {
    /// 在EGUI UI中渲染CAD文档
    pub fn ui(&mut self, ui: &mut egui::Ui, doc: &crate::core::document::Document) -> crate::utils::error::CadResult<()> {
        self.render_document(ui, doc)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_backend_factory() {
        // 测试软件渲染后端的创建
        let backend = BackendFactory::create_backend(BackendType::Software, 800, 600);
        assert!(backend.is_ok());
    }
}