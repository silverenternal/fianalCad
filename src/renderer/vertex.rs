/// 2D顶点数据
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Vertex {
    pub position: [f32; 2], // 顶点坐标
    pub color: [f32; 4], // RGBA颜色
}

impl Vertex {
    /// 创建顶点
    pub fn new(position: [f32; 2], color: [f32; 4]) -> Self {
        Self { position, color }
    }
}