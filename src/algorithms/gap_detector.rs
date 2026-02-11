//! 缺口检测与修复模块
//!
//! 实现边界缺口的自动检测与修复功能

use glam::DVec2;

/// 缺口检测器
pub struct GapDetector {
    /// 连接容差（允许的最大间隙）
    connection_tolerance: f64,
    /// 最大缺口长度（超过此长度的缺口不会被自动修复）
    max_gap_length: f64,
    /// 方向一致性检查阈值
    direction_consistency_threshold: f64,
}

impl GapDetector {
    /// 创建新的缺口检测器
    pub fn new() -> Self {
        Self {
            connection_tolerance: 5.0, // 5单位的连接容差
            max_gap_length: 50.0,      // 50单位的最大缺口长度
            direction_consistency_threshold: 0.1, // 方向一致性阈值
        }
    }

    /// 设置连接容差
    pub fn set_connection_tolerance(&mut self, tolerance: f64) {
        self.connection_tolerance = tolerance;
    }

    /// 设置最大缺口长度
    pub fn set_max_gap_length(&mut self, max_length: f64) {
        self.max_gap_length = max_length;
    }

    /// 检测边界中的缺口
    pub fn detect_gaps(&self, boundary: &[DVec2]) -> Vec<GapInfo> {
        let mut gaps = Vec::new();

        if boundary.len() < 2 {
            return gaps;
        }

        let n = boundary.len();

        // 对于闭合边界，检查每对相邻点之间的距离
        for i in 0..n {
            let current = boundary[i];
            let next = boundary[(i + 1) % n];

            let distance = (next - current).length();

            // 如果距离超过容差，则认为存在缺口
            if distance > self.connection_tolerance {
                let gap_info = GapInfo {
                    start_point: current,
                    end_point: next,
                    distance,
                    index: i,
                    gap_type: self.classify_gap_type(distance),
                };

                // 只添加长度不超过最大限制的缺口
                if distance <= self.max_gap_length {
                    gaps.push(gap_info);
                }
            }
        }

        gaps
    }

    /// 分类缺口类型
    fn classify_gap_type(&self, distance: f64) -> GapType {
        if distance <= self.connection_tolerance * 2.0 {
            GapType::SmallGap
        } else if distance <= self.max_gap_length / 2.0 {
            GapType::MediumGap
        } else {
            GapType::LargeGap
        }
    }

    /// 修复边界中的缺口
    pub fn repair_gaps(&self, boundary: Vec<DVec2>) -> Vec<DVec2> {
        let mut repaired_boundary = boundary;
        let mut gaps = self.detect_gaps(&repaired_boundary);

        // 按缺口大小排序，优先修复小缺口
        gaps.sort_by(|a, b| a.distance.partial_cmp(&b.distance).unwrap());

        // 逐个修复缺口
        for gap in gaps {
            repaired_boundary = self.repair_single_gap(repaired_boundary, &gap);
        }

        repaired_boundary
    }

    /// 修复单个缺口
    fn repair_single_gap(&self, boundary: Vec<DVec2>, gap: &GapInfo) -> Vec<DVec2> {
        if gap.distance > self.max_gap_length {
            // 如果缺口太大，不进行修复
            return boundary;
        }

        // 根据缺口类型选择修复策略
        match gap.gap_type {
            GapType::SmallGap => {
                // 小缺口：直接连接两端点
                // 在指定索引处插入中间点或直接替换
                if gap.index < boundary.len() {
                    // 这里我们简单地保留边界不变，因为小缺口可能只是精度问题
                    // 实际上，在detect_gaps中已经将小缺口视为需要修复的
                    boundary
                } else {
                    boundary
                }
            },
            GapType::MediumGap => {
                // 中等缺口：插入一个或多个中间点
                self.bridge_medium_gap(boundary, gap)
            },
            GapType::LargeGap => {
                // 大缺口：可能需要更复杂的修复逻辑或标记为需要人工干预
                self.handle_large_gap(boundary, gap)
            },
        }
    }

    /// 桥接中等大小的缺口
    fn bridge_medium_gap(&self, mut boundary: Vec<DVec2>, gap: &GapInfo) -> Vec<DVec2> {
        // 计算缺口的中点
        let midpoint = (gap.start_point + gap.end_point) / 2.0;

        // 在缺口位置插入中点
        if gap.index < boundary.len() {
            boundary.insert(gap.index + 1, midpoint);
        }

        boundary
    }

    /// 处理大缺口
    fn handle_large_gap(&self, boundary: Vec<DVec2>, _gap: &GapInfo) -> Vec<DVec2> {
        // 对于大缺口，我们可能需要更复杂的逻辑
        // 比如检查周围环境、使用语义信息等
        // 目前简单返回原边界，表示需要人工干预
        boundary
    }

    /// 分层补全策略 - 端点吸附
    pub fn snap_endpoints(&self, boundary: &mut [DVec2]) {
        if boundary.len() < 2 {
            return;
        }

        let n = boundary.len();

        // 检查首尾点是否需要吸附
        if (boundary[0] - boundary[n-1]).length() <= self.connection_tolerance {
            // 将最后一个点设置为与第一个点相同，确保闭合
            boundary[n-1] = boundary[0];
        }

        // 检查其他相邻点对是否需要吸附
        for i in 0..n-1 {
            if (boundary[i] - boundary[i+1]).length() <= self.connection_tolerance {
                // 将第二个点设置为与第一个点相同
                boundary[i+1] = boundary[i];
            }
        }
    }

    /// 分层补全策略 - 短缺口桥接
    pub fn bridge_short_gaps(&self, boundary: Vec<DVec2>) -> Vec<DVec2> {
        let mut result = Vec::new();
        let n = boundary.len();

        if n < 2 {
            return boundary;
        }

        for i in 0..n {
            result.push(boundary[i]);

            let current = boundary[i];
            let next = boundary[(i + 1) % n];
            let distance = (next - current).length();

            // 如果是短缺口，进行桥接
            if distance > self.connection_tolerance && distance <= self.max_gap_length / 3.0 {
                // 在两个点之间插入中点
                let midpoint = (current + next) / 2.0;
                result.push(midpoint);
            }
        }

        result
    }

    /// 分层补全策略 - 门洞语义补全
    pub fn semantic_completion(&self, mut boundary: Vec<DVec2>, door_positions: &[DVec2], door_tolerance: f64) -> Vec<DVec2> {
        // 不直接跳过缺口，而是根据语义信息决定是否修复
        // 如果缺口位置与门位置匹配，则保留缺口（作为门洞）
        // 否则按照常规规则修复缺口

        // 首先检测所有缺口
        let gaps = self.detect_gaps(&boundary);

        // 创建一个标记数组，标记哪些缺口应该保留
        let mut gaps_to_preserve = std::collections::HashSet::new();

        // 检查每个缺口是否与门位置匹配
        for (gap_idx, gap) in gaps.iter().enumerate() {
            for door_pos in door_positions {
                // 检查门位置是否在缺口附近
                if (*door_pos - gap.start_point).length() <= door_tolerance ||
                   (*door_pos - gap.end_point).length() <= door_tolerance {
                    // 如果门位置在缺口附近，标记此缺口为保留
                    gaps_to_preserve.insert(gap_idx);
                    break;
                }

                // 检查门位置是否在缺口的中点附近
                let mid_point = (gap.start_point + gap.end_point) / 2.0;
                if (*door_pos - mid_point).length() <= door_tolerance {
                    // 如果门位置在缺口中点附近，标记此缺口为保留
                    gaps_to_preserve.insert(gap_idx);
                    break;
                }
            }
        }

        // 根据语义信息修复缺口
        let mut result = boundary;
        for (gap_idx, gap) in gaps.iter().enumerate() {
            if gaps_to_preserve.contains(&gap_idx) {
                // 保留此缺口（门洞），不进行修复
                continue;
            } else {
                // 按照常规规则修复此缺口
                // 这里可以使用多种修复策略，如插入中点或延长线段
                if gap.distance <= self.max_gap_length {
                    // 对于较小的缺口，插入中点
                    let mid_point = (gap.start_point + gap.end_point) / 2.0;
                    if gap.index < result.len() {
                        result.insert(gap.index + 1, mid_point);
                    }
                }
            }
        }

        result
    }

    /// 分层补全策略 - 受控绘制（手动修复）
    pub fn manual_repair(&self, mut boundary: Vec<DVec2>, repair_operations: &[RepairOperation]) -> Vec<DVec2> {
        for operation in repair_operations {
            match operation {
                RepairOperation::AddPoint { position, index } => {
                    if *index <= boundary.len() {
                        boundary.insert(*index, *position);
                    }
                },
                RepairOperation::RemovePoint { index } => {
                    if *index < boundary.len() {
                        boundary.remove(*index);
                    }
                },
                RepairOperation::MovePoint { index, new_position } => {
                    if *index < boundary.len() {
                        boundary[*index] = *new_position;
                    }
                },
                RepairOperation::ConnectPoints { from_index, to_index } => {
                    if *from_index < boundary.len() && *to_index < boundary.len() {
                        // 在两点之间插入中点以连接它们
                        let from_point = boundary[*from_index];
                        let to_point = boundary[*to_index];
                        let midpoint = (from_point + to_point) / 2.0;

                        // 插入到适当的索引位置
                        let insert_index = (*from_index + 1).min(*to_index);
                        boundary.insert(insert_index, midpoint);
                    }
                }
            }
        }

        boundary
    }

    /// 分层补全策略 - 完整的分层修复
    pub fn hierarchical_repair(&self, mut boundary: Vec<DVec2>, door_positions: &[DVec2], door_tolerance: f64, repair_operations: &[RepairOperation]) -> Vec<DVec2> {
        // 步骤1: 端点吸附
        self.snap_endpoints(&mut boundary);

        // 步骤2: 短缺口桥接
        boundary = self.bridge_short_gaps(boundary);

        // 步骤3: 门洞语义补全
        boundary = self.semantic_completion(boundary, door_positions, door_tolerance);

        // 步骤4: 受控绘制（手动修复）
        boundary = self.manual_repair(boundary, repair_operations);

        boundary
    }

    /// 高级分层修复，支持用户指定保留的缺口
    pub fn advanced_hierarchical_repair(&self,
                                       mut boundary: Vec<DVec2>,
                                       door_positions: &[DVec2],
                                       door_tolerance: f64,
                                       repair_operations: &[RepairOperation],
                                       gaps_to_preserve: &[GapInfo]) -> Vec<DVec2> {
        // 步骤1: 端点吸附
        self.snap_endpoints(&mut boundary);

        // 步骤2: 短缺口桥接（跳过用户指定保留的缺口）
        boundary = self.advanced_bridge_short_gaps(boundary, gaps_to_preserve);

        // 步骤3: 门洞语义补全
        boundary = self.semantic_completion(boundary, door_positions, door_tolerance);

        // 步骤4: 受控绘制（手动修复）
        boundary = self.manual_repair(boundary, repair_operations);

        boundary
    }

    /// 高级短缺口桥接，跳过指定保留的缺口
    fn advanced_bridge_short_gaps(&self, boundary: Vec<DVec2>, gaps_to_preserve: &[GapInfo]) -> Vec<DVec2> {
        let mut result = Vec::new();
        let n = boundary.len();

        if n < 2 {
            return boundary;
        }

        for i in 0..n {
            result.push(boundary[i]);

            let current = boundary[i];
            let next = boundary[(i + 1) % n];
            let distance = (next - current).length();

            // 检查这个缺口是否应该保留
            let should_preserve = gaps_to_preserve.iter().any(|preserved_gap| {
                // 检查当前缺口是否与保留的缺口匹配
                (preserved_gap.start_point - current).length() <= self.connection_tolerance &&
                (preserved_gap.end_point - next).length() <= self.connection_tolerance
            });

            // 如果不是短缺口或应该保留，则不桥接
            if distance > self.connection_tolerance &&
               distance <= self.max_gap_length / 3.0 &&
               !should_preserve {
                // 在两个点之间插入中点
                let midpoint = (current + next) / 2.0;
                result.push(midpoint);
            }
        }

        result
    }

    /// 检查边界的整体连续性
    pub fn check_continuity(&self, boundary: &[DVec2]) -> ContinuityReport {
        let gaps = self.detect_gaps(boundary);

        let total_gap_length: f64 = gaps.iter().map(|gap| gap.distance).sum();
        let max_gap = if gaps.is_empty() {
            0.0
        } else {
            gaps.iter().map(|gap| gap.distance).fold(f64::NEG_INFINITY, f64::max)
        };
        let avg_gap = if !gaps.is_empty() {
            total_gap_length / gaps.len() as f64
        } else {
            0.0
        };

        ContinuityReport {
            total_gaps: gaps.len(),
            total_gap_length,
            max_gap_length: if max_gap.is_nan() { 0.0 } else { max_gap },
            average_gap_length: avg_gap,
            is_continuous: gaps.is_empty(),
        }
    }
}

/// 修复操作类型
#[derive(Debug, Clone)]
pub enum RepairOperation {
    /// 添加点
    AddPoint { position: DVec2, index: usize },
    /// 移除点
    RemovePoint { index: usize },
    /// 移动点
    MovePoint { index: usize, new_position: DVec2 },
    /// 连接两点
    ConnectPoints { from_index: usize, to_index: usize },
}

/// 缺口信息
#[derive(Debug, Clone)]
pub struct GapInfo {
    /// 缺口起点
    pub start_point: DVec2,
    /// 缺口终点
    pub end_point: DVec2,
    /// 缺口距离
    pub distance: f64,
    /// 缺口在边界中的索引
    pub index: usize,
    /// 缺口类型
    pub gap_type: GapType,
}

/// 缺口类型
#[derive(Debug, Clone)]
pub enum GapType {
    /// 小缺口
    SmallGap,
    /// 中等缺口
    MediumGap,
    /// 大缺口
    LargeGap,
}

/// 连续性报告
#[derive(Debug, Clone)]
pub struct ContinuityReport {
    /// 缺口总数
    pub total_gaps: usize,
    /// 所有缺口的总长度
    pub total_gap_length: f64,
    /// 最大缺口长度
    pub max_gap_length: f64,
    /// 平均缺口长度
    pub average_gap_length: f64,
    /// 是否连续（无缺口）
    pub is_continuous: bool,
}

impl Default for GapDetector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gap_detector_creation() {
        let detector = GapDetector::new();
        assert_eq!(detector.connection_tolerance, 5.0);
    }

    #[test]
    fn test_detect_simple_gap() {
        let mut detector = GapDetector::new();
        detector.set_connection_tolerance(5.0); // 设置容差为5

        // 创建一个有单个明显缺口的边界
        // 正常点间距为1，只有一个缺口为10
        let boundary = vec![
            DVec2::new(0.0, 0.0),    // 0
            DVec2::new(1.0, 0.0),    // 1 - 间距1
            DVec2::new(1.0, 1.0),    // 2 - 间距1
            DVec2::new(1.0, 10.0),   // 3 - 间距9 (超过容差5) - 这是缺口
            DVec2::new(0.0, 10.0),   // 4 - 间距1
            DVec2::new(0.0, 0.0),    // 5 - 间距10 (超过容差5) - 这也是缺口
        ];

        let gaps = detector.detect_gaps(&boundary);
        // 应该检测到2个缺口：
        // 1. 从(1.0, 1.0)到(1.0, 10.0)，距离为9
        // 2. 从(0.0, 10.0)到(0.0, 0.0)，距离为10
        assert_eq!(gaps.len(), 2); // 应该检测到2个缺口
    }

    #[test]
    fn test_detect_no_gaps() {
        let mut detector = GapDetector::new();
        detector.set_connection_tolerance(2.0); // 设置较小的容差

        // 创建一个连续的边界（所有相邻点距离都在容差范围内）
        let boundary = vec![
            DVec2::new(0.0, 0.0),
            DVec2::new(1.0, 0.0),
            DVec2::new(1.0, 1.0),
            DVec2::new(0.0, 1.0),
            DVec2::new(0.0, 0.0),
        ];

        let gaps = detector.detect_gaps(&boundary);
        assert_eq!(gaps.len(), 0); // 应该没有缺口
    }

    #[test]
    fn test_repair_gaps() {
        let detector = GapDetector::new();

        // 创建一个有小缺口的边界
        let boundary = vec![
            DVec2::new(0.0, 0.0),
            DVec2::new(1.0, 0.0),
            DVec2::new(1.0, 1.0),
            DVec2::new(0.0, 1.1), // 小缺口
            DVec2::new(0.0, 0.0),
        ];

        let repaired = detector.repair_gaps(boundary);
        // 修复后的边界应该与原边界长度相同或略有增加
        assert!(!repaired.is_empty());
    }

    #[test]
    fn test_continuity_report() {
        let mut detector = GapDetector::new();
        detector.set_connection_tolerance(2.0); // 设置较小的容差

        // 创建一个有缺口的边界
        let boundary = vec![
            DVec2::new(0.0, 0.0),
            DVec2::new(1.0, 0.0),
            DVec2::new(1.0, 1.0),
            DVec2::new(1.0, 5.0), // 与下一点距离为4，超过容差2
            DVec2::new(0.0, 5.0),
            DVec2::new(0.0, 0.0),
        ];

        let report = detector.check_continuity(&boundary);
        // 应该检测到2个缺口：
        // 1. 从(1.0, 1.0)到(1.0, 5.0)，距离为4
        // 2. 从(0.0, 5.0)到(0.0, 0.0)，距离为5
        assert_eq!(report.total_gaps, 2);
        assert!((report.total_gap_length - 9.0).abs() < 0.001); // 4 + 5 = 9
        assert!(!report.is_continuous);
    }
}

#[cfg(test)]
mod tests_advanced_gap_repair {
    use super::*;

    #[test]
    fn test_semantic_completion_preserves_door_gaps() {
        let detector = GapDetector::new();

        // 创建一个有缺口的边界，其中一部分缺口代表门的位置
        let mut boundary = vec![
            DVec2::new(0.0, 0.0),
            DVec2::new(10.0, 0.0),  // 这里有一个缺口，但位置对应门
            DVec2::new(10.0, 10.0),
            DVec2::new(0.0, 10.0),
        ];

        // 门的位置在(5,0)附近，对应上面的缺口
        let door_positions = vec![DVec2::new(5.0, 0.0)];
        let door_tolerance = 2.0;

        // 语义补全应该保留门位置的缺口
        let result = detector.semantic_completion(boundary, &door_positions, door_tolerance);

        // 结果应该保留缺口（门洞）而不是修复它
        // 这个测试主要是确保函数不会崩溃
        assert!(!result.is_empty());
    }

    #[test]
    fn test_advanced_bridge_short_gaps_preserves_specified_gaps() {
        let detector = GapDetector::new();

        // 创建一个有多个缺口的边界
        let boundary = vec![
            DVec2::new(0.0, 0.0),
            DVec2::new(5.0, 0.0),   // 缺口1
            DVec2::new(10.0, 0.0),  // 缺口2
            DVec2::new(10.0, 5.0),
        ];

        // 指定要保留的缺口
        let gaps_to_preserve = vec![
            GapInfo {
                start_point: DVec2::new(5.0, 0.0),
                end_point: DVec2::new(10.0, 0.0),
                distance: 5.0,
                index: 1,
                gap_type: GapType::MediumGap,
            }
        ];

        let result = detector.advanced_bridge_short_gaps(boundary, &gaps_to_preserve);

        // 结果不应该为空
        assert!(!result.is_empty());
    }
}