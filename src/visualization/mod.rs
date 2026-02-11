//! 可视化模块，用于生成DXF文件和凸包的图像表示

pub mod image_generator;
pub mod door_detector;
pub mod universal_visualizer;
#[cfg(feature = "gui")]
pub mod interactive_visualizer;
#[cfg(feature = "gui")]
pub mod gui_app;
#[cfg(feature = "gui")]
pub mod boundary_generation_ui;