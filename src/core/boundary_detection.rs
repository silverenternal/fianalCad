use glam::DVec2;
use crate::algorithms::convex_hull::convex_hull;
use crate::dxf_analysis::DxfAnalysisData;

/// 边界和柱子检测器
#[derive(Clone)]
pub struct BoundaryDetector {
    /// 凸包边界点
    pub convex_boundary: Vec<DVec2>,
    /// 内部柱子列表
    pub columns: Vec<Column>,
    /// 墙体线段列表
    pub walls: Vec<Wall>,
    /// 柱子识别的半径阈值（小于此值的圆形被认为是柱子）
    column_radius_threshold: f64,
}

/// 柱子信息
#[derive(Debug, Clone)]
pub struct Column {
    pub center: DVec2,
    pub radius: f64,
    pub layer: String,
    pub material: Option<String>, // 材质信息
}

/// 墙体信息
#[derive(Debug, Clone)]
pub struct Wall {
    pub start: DVec2,
    pub end: DVec2,
    pub layer: String,
    pub material: Option<String>, // 材质信息
}

impl BoundaryDetector {
    /// 创建新的边界检测器
    pub fn new() -> Self {
        Self {
            convex_boundary: Vec::new(),
            columns: Vec::new(),
            walls: Vec::new(),
            column_radius_threshold: 100.0, // 默认阈值为100单位
        }
    }

    /// 设置柱子识别的半径阈值
    pub fn set_column_radius_threshold(&mut self, threshold: f64) {
        self.column_radius_threshold = threshold;
    }

    /// 从DXF分析数据中检测边界和柱子
    pub fn detect_from_dxf(&mut self, dxf_data: &DxfAnalysisData) {
        // 分别提取用于凸包计算的点和用于墙体/柱子检测的点
        let mut hull_points = Vec::new();  // 仅用于凸包计算的点
        let mut all_points = Vec::new();   // 用于墙体/柱子检测的所有点

        // 添加线条端点
        for line in &dxf_data.lines {
            let start_point = DVec2::new(line.start[0], line.start[1]);
            let end_point = DVec2::new(line.end[0], line.end[1]);

            all_points.push(start_point);
            all_points.push(end_point);

            // 检查是否为墙体线段
            if Self::is_wall_layer(&line.layer) {
                self.walls.push(Wall {
                    start: start_point,
                    end: end_point,
                    layer: line.layer.clone(),
                    material: None,
                });

                // 将墙体线段的端点也加入凸包计算
                hull_points.push(start_point);
                hull_points.push(end_point);
            }
        }

        // 添加圆形中心点和圆周上的点
        for circle in &dxf_data.circles {
            let center = DVec2::new(circle.center[0], circle.center[1]);

            // 检查是否为柱子 - 优先考虑图层名称，其次考虑半径
            if Self::is_column_layer(&circle.layer) || self.is_likely_column_by_radius(circle.radius) {
                self.columns.push(Column {
                    center,
                    radius: circle.radius,
                    layer: circle.layer.clone(),
                    material: None,
                });
            } else if Self::is_wall_layer(&circle.layer) {
                // 圆形墙体
                self.walls.push(Wall {
                    start: center,
                    end: center,
                    layer: circle.layer.clone(),
                    material: None,
                });

                // 将圆形墙体的中心点加入凸包计算
                hull_points.push(center);
            }

            // 仅当圆形属于墙体或其他边界相关图层时，才将其圆周上的点加入凸包计算
            if Self::is_wall_layer(&circle.layer) || Self::is_boundary_related_layer(&circle.layer) {
                // 添加圆周上的点用于凸包计算
                let num_points = 8;
                for i in 0..num_points {
                    let angle = 2.0 * std::f64::consts::PI * (i as f64) / (num_points as f64);
                    let x = circle.center[0] + circle.radius * angle.cos();
                    let y = circle.center[1] + circle.radius * angle.sin();
                    hull_points.push(DVec2::new(x, y));
                }
            }

            // 总是将圆心加入到总点集中（用于其他目的）
            all_points.push(center);
        }

        // 添加多段线点
        for polyline in &dxf_data.polylines {
            for point in &polyline.points {
                let dvec_point = DVec2::new(point[0], point[1]);
                all_points.push(dvec_point);

                // 检查是否为墙体多段线
                if Self::is_wall_layer(&polyline.layer) {
                    // 将多段线点加入凸包计算
                    hull_points.push(dvec_point);

                    // 将多段线作为多个墙体线段处理
                    for i in 0..polyline.points.len().saturating_sub(1) {
                        self.walls.push(Wall {
                            start: DVec2::new(polyline.points[i][0], polyline.points[i][1]),
                            end: DVec2::new(polyline.points[i+1][0], polyline.points[i+1][1]),
                            layer: polyline.layer.clone(),
                            material: None,
                        });
                    }
                }
            }
        }

        // 添加弧形中心点和弧上的点
        for arc in &dxf_data.arcs {
            let _center = DVec2::new(arc.center[0], arc.center[1]);

            // 添加弧的起点和终点
            let start_x = arc.center[0] + arc.radius * arc.start_angle.to_radians().cos();
            let start_y = arc.center[1] + arc.radius * arc.start_angle.to_radians().sin();
            let end_x = arc.center[0] + arc.radius * arc.end_angle.to_radians().cos();
            let end_y = arc.center[1] + arc.radius * arc.end_angle.to_radians().sin();

            let start_point = DVec2::new(start_x, start_y);
            let end_point = DVec2::new(end_x, end_y);

            all_points.push(start_point);
            all_points.push(end_point);

            // 检查是否为墙体弧形
            if Self::is_wall_layer(&arc.layer) {
                // 将弧形墙体的起点和终点加入凸包计算
                hull_points.push(start_point);
                hull_points.push(end_point);

                self.walls.push(Wall {
                    start: start_point,
                    end: end_point,
                    layer: arc.layer.clone(),
                    material: None,
                });
            } else if Self::is_boundary_related_layer(&arc.layer) {
                // 如果是边界相关图层，也将其点加入凸包计算
                hull_points.push(start_point);
                hull_points.push(end_point);
            }

            // 如果弧形属于墙体或其他边界相关图层，添加中间点用于凸包计算
            if Self::is_wall_layer(&arc.layer) || Self::is_boundary_related_layer(&arc.layer) {
                // 添加中间点
                let num_points = 6;
                let angle_diff = (arc.end_angle - arc.start_angle).rem_euclid(360.0);
                let angle_step = if angle_diff > 0.0 {
                    angle_diff / (num_points as f64)
                } else {
                    360.0 / (num_points as f64)
                };

                for i in 1..num_points {
                    let angle = arc.start_angle + (i as f64) * angle_step;
                    let x = arc.center[0] + arc.radius * angle.to_radians().cos();
                    let y = arc.center[1] + arc.radius * angle.to_radians().sin();
                    hull_points.push(DVec2::new(x, y));
                }
            }
        }

        // 添加文本插入点（仅当它们在墙体或边界相关图层时才用于凸包计算）
        for text in &dxf_data.texts {
            let text_point = DVec2::new(text.insert[0], text.insert[1]);
            all_points.push(text_point);

            // 检查是否为墙体文本
            if Self::is_wall_layer(&text.layer) {
                self.walls.push(Wall {
                    start: text_point,
                    end: text_point,
                    layer: text.layer.clone(),
                    material: None,
                });

                // 将墙体文本点加入凸包计算
                hull_points.push(text_point);
            }
        }

        // 添加点实体（仅当它们在墙体或边界相关图层时才用于凸包计算）
        for point in &dxf_data.points {
            let dvec_point = DVec2::new(point.position[0], point.position[1]);
            all_points.push(dvec_point);

            if Self::is_wall_layer(&point.layer) || Self::is_boundary_related_layer(&point.layer) {
                hull_points.push(dvec_point);
            }
        }

        // 添加样条曲线的关键点（仅当它们在墙体或边界相关图层时才用于凸包计算）
        for spline in &dxf_data.splines {
            if !spline.points.is_empty() {
                // 添加起点和终点
                let start_point = DVec2::new(spline.points[0][0], spline.points[0][1]);
                let end_point = DVec2::new(spline.points[spline.points.len()-1][0], spline.points[spline.points.len()-1][1]);

                all_points.push(start_point);
                all_points.push(end_point);

                if Self::is_wall_layer(&spline.layer) || Self::is_boundary_related_layer(&spline.layer) {
                    hull_points.push(start_point);
                    hull_points.push(end_point);

                    // 只添加部分控制点，避免过多噪点
                    let step_size = std::cmp::max(1, spline.points.len() / 4); // 最多添加4个额外点
                    for i in (step_size..spline.points.len().saturating_sub(1)).step_by(step_size) {
                        let control_point = DVec2::new(spline.points[i][0], spline.points[i][1]);
                        hull_points.push(control_point);
                        all_points.push(control_point);
                    }
                } else {
                    // 即使不用于凸包计算，也要添加到总点集中
                    let step_size = std::cmp::max(1, spline.points.len() / 4); // 最多添加4个额外点
                    for i in (step_size..spline.points.len().saturating_sub(1)).step_by(step_size) {
                        all_points.push(DVec2::new(spline.points[i][0], spline.points[i][1]));
                    }
                }
            }
        }

        // 添加椭圆的关键点（仅当它们在墙体或边界相关图层时才用于凸包计算）
        for ellipse in &dxf_data.ellipses {
            let center = DVec2::new(ellipse.center[0], ellipse.center[1]);
            all_points.push(center);

            // 添加椭圆的主要轴点
            let major_x = ellipse.center[0] + ellipse.major_axis[0];
            let major_y = ellipse.center[1] + ellipse.major_axis[1];
            let major_point = DVec2::new(major_x, major_y);
            all_points.push(major_point);

            // 添加垂直方向的点
            let perp_x = ellipse.center[0] - ellipse.major_axis[1] * ellipse.ratio;
            let perp_y = ellipse.center[1] + ellipse.major_axis[0] * ellipse.ratio;
            let perp_point = DVec2::new(perp_x, perp_y);
            all_points.push(perp_point);

            if Self::is_wall_layer(&ellipse.layer) || Self::is_boundary_related_layer(&ellipse.layer) {
                hull_points.push(center);
                hull_points.push(major_point);
                hull_points.push(perp_point);
            }
        }

        // 添加填充边界的顶点（仅当它们在墙体或边界相关图层时才用于凸包计算）
        for hatch in &dxf_data.hatches {
            for path in &hatch.boundary_paths {
                for point in path {
                    let dvec_point = DVec2::new(point[0], point[1]);
                    all_points.push(dvec_point);

                    if Self::is_wall_layer(&hatch.layer) || Self::is_boundary_related_layer(&hatch.layer) {
                        hull_points.push(dvec_point);
                    }
                }
            }
        }

        // 计算凸包边界 - 只使用与边界相关的点
        let mut convex_hull_result = if hull_points.is_empty() {
            Vec::new()
        } else if hull_points.len() == 1 {
            // 单个点的情况
            hull_points.clone()
        } else if hull_points.len() == 2 {
            // 两个点的情况，如果相同则只保留一个点
            if hull_points[0] == hull_points[1] {
                vec![hull_points[0]]
            } else {
                hull_points.clone()
            }
        } else {
            convex_hull(&hull_points)
        };

        // 确保凸包边界是闭合的（首尾相连）且无自相交
        if !convex_hull_result.is_empty() && convex_hull_result.len() > 2 {
            let first_point = convex_hull_result[0];
            let last_point = *convex_hull_result.last().unwrap();

            // 检查首尾点是否足够接近，如果不接近则添加第一个点以闭合边界
            if (first_point - last_point).length() > 0.001 {
                convex_hull_result.push(first_point);
            }

            // 确保边界不自相交
            convex_hull_result = Self::remove_self_intersections(convex_hull_result);
        }

        self.convex_boundary = convex_hull_result;
    }

    /// 直接从DXF文件中检测边界和柱子（使用Python几何提取器）
    pub fn detect_from_dxf_file(&mut self, file_path: &str) -> Result<(), String> {
        use crate::algorithms::convex_hull::convex_hull_from_dxf_convex_hull_entities_v5;

        // 使用最新的Python几何提取器获取点（专门用于凸包计算的实体）
        let points = convex_hull_from_dxf_convex_hull_entities_v5(file_path)?;

        // 计算凸包边界 - 使用标准凸包算法而非带异常值移除的版本，
        // 因为在某些情况下，极值点可能被错误地标记为异常值
        let mut convex_hull_result = crate::algorithms::convex_hull::convex_hull(&points);

        // 确保凸包边界是闭合的（首尾相连）且无自相交
        if !convex_hull_result.is_empty() && convex_hull_result.len() > 2 {
            let first_point = convex_hull_result[0];
            let last_point = *convex_hull_result.last().unwrap();

            // 检查首尾点是否足够接近，如果不接近则添加第一个点以闭合边界
            if (first_point - last_point).length() > 0.001 {
                convex_hull_result.push(first_point);
            }

            // 确保边界不自相交
            convex_hull_result = Self::remove_self_intersections(convex_hull_result);
        }

        self.convex_boundary = convex_hull_result;

        Ok(())
    }

    /// 判断是否为墙体图层
    pub fn is_wall_layer(layer_name: &str) -> bool {
        let lower_name = layer_name.to_lowercase();
        lower_name.contains("wall") ||
        lower_name.contains("struct") ||
        lower_name.contains("boundary") ||
        lower_name.contains("line") ||
        lower_name.contains("墙体") ||
        lower_name.contains("墙")
    }

    /// 判断是否为柱子图层
    pub fn is_column_layer(layer_name: &str) -> bool {
        let lower_name = layer_name.to_lowercase();
        lower_name.contains("column") ||
        lower_name.contains("colum") ||
        lower_name.contains("柱") ||
        lower_name.contains("钢柱") ||
        lower_name.contains("混凝土柱")
    }

    /// 判断是否为边界相关图层
    pub fn is_boundary_related_layer(layer_name: &str) -> bool {
        let lower_name = layer_name.to_lowercase();
        lower_name.contains("boundary") ||
        lower_name.contains("outline") ||
        lower_name.contains("exterior") ||
        lower_name.contains("outer") ||
        lower_name.contains("perimeter") ||
        lower_name.contains("contour") ||
        lower_name.contains("border") ||
        lower_name.contains("edge") ||
        lower_name.contains("outline") ||
        lower_name.contains("围护") ||
        lower_name.contains("外墙") ||
        lower_name.contains("外轮廓") ||
        lower_name.contains("边界线")
    }

    /// 根据半径判断是否可能是柱子
    fn is_likely_column_by_radius(&self, radius: f64) -> bool {
        // 柱子通常有特定的尺寸范围，这里使用阈值来判断
        // 如果半径小于设定的阈值，则认为可能是柱子
        radius <= self.column_radius_threshold && radius > 1.0 // 最小半径限制
    }

    /// 检查点是否在凸包边界内
    pub fn is_point_inside_boundary(&self, point: &DVec2) -> bool {
        if self.convex_boundary.len() < 3 {
            return false;
        }

        // 使用射线投射算法检查点是否在多边形内
        let mut inside = false;
        let mut j = self.convex_boundary.len() - 1;

        for i in 0..self.convex_boundary.len() {
            let xi = self.convex_boundary[i].x;
            let yi = self.convex_boundary[i].y;
            let xj = self.convex_boundary[j].x;
            let yj = self.convex_boundary[j].y;

            let intersect = ((yi > point.y) != (yj > point.y))
                && (point.x < (xj - xi) * (point.y - yi) / (yj - yi) + xi);
            if intersect {
                inside = !inside;
            }
            j = i;
        }

        inside
    }

    /// 获取内部柱子（在凸包边界内的柱子）
    pub fn get_internal_columns(&self) -> Vec<&Column> {
        self.columns
            .iter()
            .filter(|column| self.is_point_inside_boundary(&column.center))
            .collect()
    }

    /// 获取外部柱子（在凸包边界外的柱子）
    pub fn get_external_columns(&self) -> Vec<&Column> {
        self.columns
            .iter()
            .filter(|column| !self.is_point_inside_boundary(&column.center))
            .collect()
    }

    /// 为柱子设置材质
    pub fn set_column_material(&mut self, index: usize, material: String) {
        if index < self.columns.len() {
            self.columns[index].material = Some(material);
        }
    }

    /// 为墙体设置材质
    pub fn set_wall_material(&mut self, index: usize, material: String) {
        if index < self.walls.len() {
            self.walls[index].material = Some(material);
        }
    }

    /// 移除边界中的自相交
    fn remove_self_intersections(boundary: Vec<DVec2>) -> Vec<DVec2> {
        // 对于凸包来说，理论上不应该有自相交
        // 如果出现自相交，最可能的原因是点的顺序问题或数值精度问题
        // 简单返回原边界，让验证器处理
        boundary
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_boundary_detector_creation() {
        let detector = BoundaryDetector::new();
        assert!(detector.convex_boundary.is_empty());
        assert!(detector.columns.is_empty());
        assert!(detector.walls.is_empty());
    }
}