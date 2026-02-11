//! 扩展实体trait以提供额外的方法

use glam::DVec2;
use crate::core::entities::Entity;

/// 扩展实体trait
pub trait ExtendedEntity: Entity {
    /// 计算实体的面积（如果适用）
    fn area(&self) -> Option<f64> {
        None
    }

    /// 计算实体的长度（如果适用）
    fn length(&self) -> Option<f64> {
        None
    }

    /// 获取实体的边界框
    fn bounding_box(&self) -> BoundingBox {
        // 默认实现：返回一个很小的边界框
        BoundingBox {
            min: DVec2::new(0.0, 0.0),
            max: DVec2::new(0.0, 0.0),
        }
    }

    /// 获取实体的中心点（如果适用）
    fn center(&self) -> Option<DVec2> {
        None
    }

    /// 获取实体的类型名称
    fn entity_type(&self) -> String {
        "Unknown".to_string()
    }
}


/// 边界框结构
#[derive(Debug, Clone)]
pub struct BoundingBox {
    pub min: DVec2,
    pub max: DVec2,
}

// 为Point实现ExtendedEntity
impl ExtendedEntity for crate::Point {
    fn bounding_box(&self) -> BoundingBox {
        BoundingBox {
            min: *self.position(),
            max: *self.position(),
        }
    }

    fn center(&self) -> Option<DVec2> {
        Some(*self.position())
    }

    fn entity_type(&self) -> String {
        "Point".to_string()
    }
}

// 为Line实现ExtendedEntity
impl ExtendedEntity for crate::Line {
    fn length(&self) -> Option<f64> {
        let dx = self.end().x - self.start().x;
        let dy = self.end().y - self.start().y;
        Some((dx * dx + dy * dy).sqrt())
    }

    fn bounding_box(&self) -> BoundingBox {
        let min_x = self.start().x.min(self.end().x);
        let min_y = self.start().y.min(self.end().y);
        let max_x = self.start().x.max(self.end().x);
        let max_y = self.start().y.max(self.end().y);

        BoundingBox {
            min: DVec2::new(min_x, min_y),
            max: DVec2::new(max_x, max_y),
        }
    }

    fn center(&self) -> Option<DVec2> {
        Some(DVec2::new(
            (self.start().x + self.end().x) / 2.0,
            (self.start().y + self.end().y) / 2.0,
        ))
    }

    fn entity_type(&self) -> String {
        "Line".to_string()
    }
}

// 为Circle实现ExtendedEntity
impl ExtendedEntity for crate::Circle {
    fn area(&self) -> Option<f64> {
        Some(std::f64::consts::PI * self.radius() * self.radius())
    }

    fn bounding_box(&self) -> BoundingBox {
        let r = self.radius();
        BoundingBox {
            min: DVec2::new(self.center().x - r, self.center().y - r),
            max: DVec2::new(self.center().x + r, self.center().y + r),
        }
    }

    fn center(&self) -> Option<DVec2> {
        Some(DVec2::new(self.center().x, self.center().y))
    }

    fn entity_type(&self) -> String {
        "Circle".to_string()
    }
}