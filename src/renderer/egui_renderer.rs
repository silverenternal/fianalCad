//! EGUI渲染器实现
//!
//! 提供基于EGUI的CAD实体渲染功能

use glam::DVec2;
use crate::Document;
use crate::utils::CadResult;
use crate::renderer::Renderer;

#[cfg(feature = "gui")]
use egui;

/// EGUI渲染器包装器
pub struct EguiRenderer {
    inner: crate::renderer::backend::egui_backend::EguiRenderer,
}

impl EguiRenderer {
    /// 创建新的EGUI渲染器
    pub fn new() -> Self {
        Self {
            inner: crate::renderer::backend::egui_backend::EguiRenderer::new(),
        }
    }

    /// 在EGUI UI中渲染CAD文档
    #[cfg(feature = "gui")]
    pub fn ui(&mut self, ui: &mut egui::Ui, doc: &Document) -> CadResult<()> {
        self.inner.render_document(ui, doc)
    }

    /// 在EGUI UI中渲染CAD文档（当GUI特性未启用时的空实现）
    #[cfg(not(feature = "gui"))]
    pub fn ui(&mut self, _ui: &mut (), doc: &Document) -> CadResult<()> {
        self.inner.render_document(_ui, doc)
    }

    /// 设置视图变换
    pub fn set_view_transform(&mut self, pan: DVec2, zoom: f64) {
        self.inner.set_view_transform(pan, zoom);
    }

    /// 重置视图
    pub fn reset_view(&mut self) {
        self.inner.reset_view();
    }

    /// 适应视图到内容
    pub fn fit_to_content(&mut self, doc: &Document) {
        self.inner.fit_to_content(doc);
    }
}

impl Renderer for EguiRenderer {
    fn init(&mut self) -> CadResult<()> {
        // EGUI渲染器无需特殊初始化
        Ok(())
    }

    fn render(&mut self, _doc: &Document) -> CadResult<()> {
        // EGUI渲染器通过UI方法渲染，不使用此接口
        // 实际渲染在ui()方法中完成
        Ok(())
    }

    fn set_view_transform(&mut self, pan: DVec2, zoom: f64) {
        self.inner.set_view_transform(pan, zoom);
    }

    fn window_size(&self) -> (u32, u32) {
        // EGUI渲染器的尺寸由UI框架决定
        (800, 600) // 返回默认尺寸
    }
}