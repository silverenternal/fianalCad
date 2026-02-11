//! Renderer module for CAD drawings
//!
//! Handles visualization and rendering of CAD entities

use glam::DVec2;
use crate::Document;
use crate::utils::CadResult;

pub mod canvas;
pub mod style;
pub mod backend;
pub mod egui_renderer;  // 使用EGUI渲染器
pub mod enterprise_renderer;
pub mod vertex;

pub use egui_renderer::EguiRenderer;

/// 渲染器通用接口（解耦不同渲染后端）
pub trait Renderer: Send + Sync {
    /// 初始化渲染器
    fn init(&mut self) -> CadResult<()>;

    /// 渲染CAD文档
    fn render(&mut self, doc: &Document) -> CadResult<()>;

    /// 设置视图变换（平移、缩放）
    fn set_view_transform(&mut self, pan: DVec2, zoom: f64);

    /// 获取窗口尺寸
    fn window_size(&self) -> (u32, u32);
}