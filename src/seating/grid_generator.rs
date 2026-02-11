//! 简化版座位点阵生成器 - 用于可视化功能

use glam::DVec2;

/// 座位信息结构
#[derive(Debug, Clone)]
pub struct SimpleSeatInfo {
    pub id: String,
    pub position: DVec2,
    pub radius: f64,
}

/// 简化版座位识别器
pub struct SimpleSeatingRecognizer;

impl SimpleSeatingRecognizer {
    /// 为座位生成点阵
    pub fn generate_seating_grid(seats: &[SimpleSeatInfo], grid_spacing: f64) -> Vec<DVec2> {
        let mut grid_points = Vec::new();

        for seat in seats {
            // 为每个座位生成3x3的点阵
            for i in -1..=1 {
                for j in -1..=1 {
                    let offset_x = i as f64 * grid_spacing;
                    let offset_y = j as f64 * grid_spacing;
                    let grid_point = DVec2::new(
                        seat.position.x + offset_x,
                        seat.position.y + offset_y,
                    );
                    grid_points.push(grid_point);
                }
            }
        }

        grid_points
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_seating_grid() {
        let seats = vec![
            SimpleSeatInfo {
                id: "seat1".to_string(),
                position: DVec2::new(0.0, 0.0),
                radius: 0.3,
            }
        ];
        
        let grid_points = SimpleSeatingRecognizer::generate_seating_grid(&seats, 0.2);
        
        assert_eq!(grid_points.len(), 9); // 3x3网格
        assert!(grid_points.contains(&DVec2::new(0.0, 0.0))); // 中心点
        assert!(grid_points.contains(&DVec2::new(0.2, 0.0))); // 右侧点
        assert!(grid_points.contains(&DVec2::new(-0.2, 0.0))); // 左侧点
    }
}