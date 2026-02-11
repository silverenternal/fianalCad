//! 简化渲染系统演示程序
//! 测试我们新添加的渲染后端功能

use final_cad_lib::renderer::backend::{BackendFactory, BackendType};
use glam::DVec2;

fn main() {
    println!("=== 简化渲染系统功能演示 ===\n");
    
    // 测试软件渲染后端
    println!("1. 创建软件渲染器...");
    match BackendFactory::create_backend(BackendType::Software, 800, 600) {
        Ok(mut renderer) => {
            println!("   ✓ 软件渲染器创建成功");
            
            // 测试清除屏幕
            if let Err(e) = renderer.clear(0.2, 0.3, 0.4) {
                println!("   ✗ 清除屏幕失败: {}", e);
            } else {
                println!("   ✓ 清除屏幕操作成功");
            }
            
            // 测试绘制点
            let point = DVec2::new(100.0, 100.0);
            if let Err(e) = renderer.draw_point(point, (1.0, 0.0, 0.0), 5.0) {
                println!("   ✗ 绘制点失败: {}", e);
            } else {
                println!("   ✓ 绘制点操作成功");
            }
            
            // 测试绘制线段
            let start = DVec2::new(50.0, 50.0);
            let end = DVec2::new(150.0, 150.0);
            if let Err(e) = renderer.draw_line(start, end, (0.0, 1.0, 0.0), 2.0) {
                println!("   ✗ 绘制线段失败: {}", e);
            } else {
                println!("   ✓ 绘制线段操作成功");
            }
            
            // 测试绘制多边形
            let vertices = vec![
                DVec2::new(200.0, 100.0),
                DVec2::new(250.0, 150.0),
                DVec2::new(200.0, 200.0),
                DVec2::new(150.0, 150.0),
            ];
            if let Err(e) = renderer.draw_polygon(&vertices, (0.0, 0.0, 1.0), false) {
                println!("   ✗ 绘制多边形失败: {}", e);
            } else {
                println!("   ✓ 绘制多边形操作成功");
            }
            
            // 测试设置视口
            if let Err(e) = renderer.set_viewport(1024, 768) {
                println!("   ✗ 设置视口失败: {}", e);
            } else {
                println!("   ✓ 设置视口操作成功");
                let (w, h) = renderer.viewport_size();
                println!("   ✓ 当前视口尺寸: {}x{}", w, h);
            }
            
            println!("   ✓ 软件渲染器功能测试完成\n");
        }
        Err(e) => {
            println!("   ✗ 软件渲染器创建失败: {}", e);
        }
    }
    
    // 测试EGUI渲染后端（如果可用）
    println!("2. 创建EGUI渲染器...");
    match BackendFactory::create_backend(BackendType::Egui, 800, 600) {
        Ok(mut renderer) => {
            println!("   ✓ EGUI渲染器创建成功");

            // 测试清除屏幕
            if let Err(e) = renderer.clear(0.1, 0.2, 0.3) {
                println!("   ⚠ EGUI清除屏幕失败: {}", e);
            } else {
                println!("   ✓ EGUI清除屏幕操作成功");
            }

            // 测试绘制点
            let point = DVec2::new(200.0, 200.0);
            if let Err(e) = renderer.draw_point(point, (1.0, 1.0, 0.0), 3.0) {
                println!("   ⚠ EGUI绘制点失败: {}", e);
            } else {
                println!("   ✓ EGUI绘制点操作成功");
            }

            // 测试绘制线段
            let start = DVec2::new(100.0, 100.0);
            let end = DVec2::new(300.0, 300.0);
            if let Err(e) = renderer.draw_line(start, end, (1.0, 0.0, 1.0), 1.5) {
                println!("   ⚠ EGUI绘制线段失败: {}", e);
            } else {
                println!("   ✓ EGUI绘制线段操作成功");
            }

            // 测试设置视口
            if let Err(e) = renderer.set_viewport(1280, 1024) {
                println!("   ⚠ EGUI设置视口失败: {}", e);
            } else {
                println!("   ✓ EGUI设置视口操作成功");
                let (w, h) = renderer.viewport_size();
                println!("   ✓ 当前EGUI视口尺寸: {}x{}", w, h);
            }

            println!("   ✓ EGUI渲染器功能测试完成（可能因环境而异）\n");
        }
        Err(e) => {
            println!("   ⚠ EGUI渲染器创建失败（这在某些环境中是正常的）: {}", e);
            println!("   ⚠ EGUI后端需要有效的GUI上下文，通常在桌面应用中使用\n");
        }
    }
    
    println!("=== 渲染系统功能演示完成 ===");
    println!("\n渲染系统特性:");
    println!("  - 支持多种渲染后端（软件渲染和EGUI）");
    println!("  - 统一的渲染接口");
    println!("  - 支持点、线、多边形绘制");
    println!("  - 可动态调整视口尺寸");
    println!("  - 跨平台兼容性");
}