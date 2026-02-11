use std::io::{self, Write};
use crate::core::boundary_detection::BoundaryDetector;

/// 交互式材质分配器
pub struct InteractiveMaterialAssigner {
    detector: BoundaryDetector,
}

impl InteractiveMaterialAssigner {
    /// 创建新的交互式材质分配器
    pub fn new(detector: BoundaryDetector) -> Self {
        Self { detector }
    }

    /// 启动交互式材质分配流程
    pub fn start_interactive_assignment(&mut self) {
        println!("=== CAD 边界和材质识别系统 ===");
        println!("检测到 {} 个墙体元素", self.detector.walls.len());
        println!("检测到 {} 个柱子元素", self.detector.columns.len());
        println!("凸包边界点数: {}", self.detector.convex_boundary.len());

        loop {
            self.show_menu();
            let choice = self.get_user_input("请选择操作: ");

            match choice.trim() {
                "1" => self.assign_wall_materials(),
                "2" => self.assign_column_materials(),
                "3" => self.list_elements(),
                "4" => {
                    println!("退出材质分配系统。");
                    break;
                }
                _ => println!("无效选择，请重新输入。"),
            }
        }
    }

    /// 显示菜单
    fn show_menu(&self) {
        println!("\n--- 主菜单 ---");
        println!("1. 分配墙体材质");
        println!("2. 分配柱子材质");
        println!("3. 查看当前元素");
        println!("4. 退出");
    }

    /// 分配墙体材质
    fn assign_wall_materials(&mut self) {
        if self.detector.walls.is_empty() {
            println!("没有检测到墙体元素。");
            return;
        }

        println!("\n--- 分配墙体材质 ---");
        for (i, wall) in self.detector.walls.iter().enumerate() {
            let material_info = wall.material.as_deref()
                .unwrap_or("未分配");
            println!("{}. 墙体图层: {}, 起点: ({:.2}, {:.2}), 终点: ({:.2}, {:.2}), 材质: {}",
                     i, wall.layer, wall.start.x, wall.start.y, wall.end.x, wall.end.y, material_info);
        }

        let wall_index = self.get_user_input("请输入要分配材质的墙体索引 (或输入 'back' 返回): ");
        if wall_index.trim().eq_ignore_ascii_case("back") {
            return;
        }

        match wall_index.trim().parse::<usize>() {
            Ok(index) if index < self.detector.walls.len() => {
                let material = self.get_user_input(&format!(
                    "请输入墙体 '{}' 的材质 (当前: {}): ",
                    self.detector.walls[index].layer,
                    self.detector.walls[index].material.as_ref().unwrap_or(&"未分配".to_string())
                ));
                
                self.detector.set_wall_material(index, material.trim().to_string());
                println!("墙体材质已更新！");
            }
            _ => println!("无效的索引。"),
        }
    }

    /// 分配柱子材质
    fn assign_column_materials(&mut self) {
        if self.detector.columns.is_empty() {
            println!("没有检测到柱子元素。");
            return;
        }

        println!("\n--- 分配柱子材质 ---");
        for (i, column) in self.detector.columns.iter().enumerate() {
            let material_info = column.material.as_deref()
                .unwrap_or("未分配");
            println!("{}. 柱子图层: {}, 中心: ({:.2}, {:.2}), 半径: {:.2}, 材质: {}",
                     i, column.layer, column.center.x, column.center.y, column.radius, material_info);
        }

        let column_index = self.get_user_input("请输入要分配材质的柱子索引 (或输入 'back' 返回): ");
        if column_index.trim().eq_ignore_ascii_case("back") {
            return;
        }

        match column_index.trim().parse::<usize>() {
            Ok(index) if index < self.detector.columns.len() => {
                let material = self.get_user_input(&format!(
                    "请输入柱子 '{}' 的材质 (当前: {}): ",
                    self.detector.columns[index].layer,
                    self.detector.columns[index].material.as_ref().unwrap_or(&"未分配".to_string())
                ));
                
                self.detector.set_column_material(index, material.trim().to_string());
                println!("柱子材质已更新！");
            }
            _ => println!("无效的索引。"),
        }
    }

    /// 列出所有元素
    fn list_elements(&self) {
        println!("\n--- 当前元素列表 ---");

        println!("\n墙体元素:");
        for (i, wall) in self.detector.walls.iter().enumerate() {
            let material_info = wall.material.as_deref()
                .unwrap_or("未分配");
            println!("  {}. 图层: {}, 材质: {}", i, wall.layer, material_info);
        }

        println!("\n柱子元素:");
        for (i, column) in self.detector.columns.iter().enumerate() {
            let material_info = column.material.as_deref()
                .unwrap_or("未分配");
            println!("  {}. 图层: {}, 材质: {}", i, column.layer, material_info);
        }
    }

    /// 获取用户输入
    fn get_user_input(&self, prompt: &str) -> String {
        print!("{}", prompt);
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("读取输入失败");
        input
    }

    /// 获取修改后的检测器
    pub fn get_detector(self) -> BoundaryDetector {
        self.detector
    }
}

#[cfg(feature = "gui")]
mod gui {
    use crate::core::boundary_detection::BoundaryDetector;
    
    /// GUI版本的材质分配器 (需要启用gui特性)
    pub struct GuiMaterialAssigner {
        detector: BoundaryDetector,
    }
    
    impl GuiMaterialAssigner {
        pub fn new(detector: BoundaryDetector) -> Self {
            Self { detector }
        }
        
        pub fn start_gui(&mut self) {
            // 这里可以集成图形界面库，如egui或tauri
            println!("GUI材质分配器正在开发中...");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::boundary_detection::{Column, Wall};
    use glam::DVec2;

    #[test]
    fn test_interactive_material_assigner_creation() {
        let mut detector = BoundaryDetector::new();
        // 添加一些测试数据
        detector.columns.push(Column {
            center: DVec2::new(0.0, 0.0),
            radius: 10.0,
            layer: "COLUMN".to_string(),
            material: None,
        });
        
        let assigner = InteractiveMaterialAssigner::new(detector);
        assert_eq!(assigner.get_detector().columns.len(), 1);
    }
}