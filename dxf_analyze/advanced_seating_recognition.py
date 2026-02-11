"""
高级椅子/座位识别引擎
基于多特征权重投票+阵列特征过滤的完全自动化识别方案
"""
import ezdxf
import numpy as np
from sklearn.cluster import DBSCAN
from scipy.optimize import curve_fit
from scipy.stats import norm
import json
import os
from typing import Dict, List, Tuple, Any, Optional


class AdvancedSeatingRecognizer:
    """高级座位识别器"""
    
    def __init__(self):
        # ===================== 核心配置（阵列特征量化） =====================
        # 椅子基础特征
        self.CHAIR_RADIUS_RANGE = (8, 15)
        self.CHAIR_LINE_COUNT = (3, 5)
        self.CHAIR_SCORE_THRESHOLD = 40

        # 阵列特征阈值
        self.ARRAY_MIN_COUNT = 3          # 阵列最小数量
        self.ARRAY_SPACING_STD = 50.0     # 间距标准差阈值（等间距）- 提高容错性
        self.ARC_RADIUS_STD = 50.0        # 弧形阵列半径标准差 - 提高容错性
        self.ARC_ANGLE_STEP = 10.0        # 弧形阵列角度差阈值 - 提高容错性
        self.LINE_FIT_RESIDUAL = 50.0     # 线性阵列拟合残差 - 提高容错性

        # 特征权重
        self.WEIGHTS = {
            "layer": 30, "block": 25, "entity": 20, "size": 15, "position": 10
        }
        self.LAYER_KEYWORDS = ["FURN", "CHAIR", "家具", "座位", "椅", "活动家具", "FURNITURE"]
        self.BLOCK_KEYWORDS = ["CHAIR", "SEAT", "座位", "椅", "FURN", "家具"]

    def calculate_chair_score(self, entity, modelspace, entity_positions):
        """计算单个图元的椅子得分"""
        score = 0
        layer_name = entity.dxf.layer
        entity_type = entity.dxftype()
        pos = None

        # 1. 图层特征得分
        if any(kw in layer_name.upper() for kw in self.LAYER_KEYWORDS):
            score += self.WEIGHTS["layer"]

        # 2. 块特征得分
        if entity_type == "INSERT":
            block_name = entity.dxf.name
            # 检查块名是否包含椅子关键词
            if any(kw in block_name.upper() for kw in self.BLOCK_KEYWORDS):
                score += self.WEIGHTS["block"]
            # 检查图层是否包含椅子关键词
            if any(kw in layer_name.upper() for kw in self.LAYER_KEYWORDS):
                score += self.WEIGHTS["layer"]
            # 检查是否在家具图层
            furniture_layer_keywords = ["FURN", "FURNITURE", "CHAIR", "SEAT", "家具", "座椅", "椅子", "MOVING", "MOVE", "LOOSE"]
            if any(kw in layer_name.upper() for kw in furniture_layer_keywords):
                score += 15  # 给予较高的分数
            pos = (entity.dxf.insert.x, entity.dxf.insert.y)

        # 3. 实体组合特征得分（CIRCLE+LINE）
        if entity_type == "CIRCLE":
            radius = entity.dxf.radius
            center = (entity.dxf.center.x, entity.dxf.center.y)
            pos = center
            
            # 统计周围LINE数量
            nearby_lines = 0
            for e in modelspace:
                if e.dxftype() == "LINE":
                    start = (e.dxf.start.x, e.dxf.start.y)
                    dist = np.sqrt((start[0]-center[0])**2 + (start[1]-center[1])**2)
                    if dist < 50:  # 线条在圆形附近
                        nearby_lines += 1
            if self.CHAIR_LINE_COUNT[0] <= nearby_lines <= self.CHAIR_LINE_COUNT[1]:
                score += self.WEIGHTS["entity"]

            # 4. 尺寸特征得分
            if self.CHAIR_RADIUS_RANGE[0] <= radius <= self.CHAIR_RADIUS_RANGE[1]:
                score += self.WEIGHTS["size"]

        # 5. 位置特征得分（批量分布）
        if pos and pos in entity_positions:
            same_pos_count = entity_positions.count(pos)
            if same_pos_count >= self.ARRAY_MIN_COUNT:
                score += self.WEIGHTS["position"]

        return score, pos

    def detect_rect_array(self, positions: List[Tuple[float, float]]) -> Tuple[bool, List[Tuple[float, float]]]:
        """检测矩形阵列：X/Y轴等间距，行数/列数≥2"""
        if len(positions) < self.ARRAY_MIN_COUNT:
            return False, []
        
        xs = [p[0] for p in positions]
        ys = [p[1] for p in positions]
        
        # 计算X/Y轴唯一间距（去重后）
        unique_x = sorted(list(set(np.round(xs, 1))))
        unique_y = sorted(list(set(np.round(ys, 1))))
        
        # 检查X/Y轴间距是否等距
        if len(unique_x) > 1:
            x_spacings = np.diff(unique_x)
            x_is_uniform = np.std(x_spacings) <= self.ARRAY_SPACING_STD if len(x_spacings) >= 1 else True
        else:
            x_is_uniform = True
            
        if len(unique_y) > 1:
            y_spacings = np.diff(unique_y)
            y_is_uniform = np.std(y_spacings) <= self.ARRAY_SPACING_STD if len(y_spacings) >= 1 else True
        else:
            y_is_uniform = True
        
        # 满足：至少2行2列 + 等间距
        if len(unique_x) >= 2 and len(unique_y) >= 2 and x_is_uniform and y_is_uniform:
            return True, positions
        return False, []

    def detect_arc_array(self, positions: List[Tuple[float, float]]) -> Tuple[bool, List[Tuple[float, float]]]:
        """检测弧形阵列：同圆心、等角度"""
        if len(positions) < self.ARRAY_MIN_COUNT:
            return False, []
            
        xs = np.array([p[0] for p in positions])
        ys = np.array([p[1] for p in positions])
        
        # 拟合圆心（取所有点的几何中心为初始圆心）
        center_x = np.mean(xs)
        center_y = np.mean(ys)
        
        # 计算每个点到圆心的半径
        radii = np.sqrt((xs - center_x)**2 + (ys - center_y)**2)
        if np.std(radii) > self.ARC_RADIUS_STD:
            return False, []
        
        # 计算每个点的角度
        angles = np.arctan2(ys - center_y, xs - center_x) * 180 / np.pi
        angles = np.sort(angles)
        angle_steps = np.diff(angles)
        
        # 检查角度是否等距
        if len(angle_steps) > 0:
            # 处理跨越-180/180度边界的情况
            adjusted_angle_steps = []
            for step in angle_steps:
                if step > 180:
                    adjusted_angle_steps.append(step - 360)
                elif step < -180:
                    adjusted_angle_steps.append(step + 360)
                else:
                    adjusted_angle_steps.append(step)

            # 计算调整后角度间隔的标准差
            if len(adjusted_angle_steps) > 0 and np.std(np.abs(adjusted_angle_steps)) <= self.ARC_ANGLE_STEP:
                return True, positions

            # 如果上面的检查失败，尝试更宽松的检查
            # 检查是否大部分点的角度间隔相近
            mean_angle_step = np.mean(np.abs(adjusted_angle_steps))
            # 检查大部分点的角度间隔是否在合理范围内
            tolerance = self.ARC_ANGLE_STEP * 2  # 宽松一点
            close_intervals = [step for step in adjusted_angle_steps if abs(abs(step) - mean_angle_step) <= tolerance]
            if len(close_intervals) >= len(adjusted_angle_steps) * 0.6:  # 至少60%的间隔相似
                return True, positions

        return False, []

    def detect_line_array(self, positions: List[Tuple[float, float]]) -> Tuple[bool, List[Tuple[float, float]]]:
        """检测线性阵列：共线+等间距"""
        if len(positions) < self.ARRAY_MIN_COUNT:
            return False, []
            
        xs = np.array([p[0] for p in positions])
        ys = np.array([p[1] for p in positions])
        
        # 线性拟合
        if len(xs) > 1:
            coeffs = np.polyfit(xs, ys, 1)
            y_fit = np.polyval(coeffs, xs)
            residuals = np.abs(ys - y_fit)
            if np.max(residuals) > self.LINE_FIT_RESIDUAL:
                return False, []
        
        # 检查间距是否等距
        if len(xs) > 1:
            distances = np.sqrt(np.diff(xs)**2 + np.diff(ys)**2)
            if len(distances) > 0 and np.std(distances) <= self.ARRAY_SPACING_STD:
                return True, positions
        return False, []

    def filter_discrete_chairs(self, candidate_chairs: List[Dict]) -> List[Dict]:
        """核心：过滤离散椅子，保留阵列分布的椅子"""
        # 提取候选椅子的坐标
        positions = [c["pos"] for c in candidate_chairs if c["pos"] is not None]
        if len(positions) == 0:
            return []

        # 依次检测三种阵列类型
        is_rect, rect_pos = self.detect_rect_array(positions)
        is_arc, arc_pos = self.detect_arc_array(positions)
        is_line, line_pos = self.detect_line_array(positions)

        # 收集所有阵列内的坐标
        array_positions = []
        if is_rect:
            array_positions.extend(rect_pos)
        if is_arc:
            array_positions.extend(arc_pos)
        if is_line:
            array_positions.extend(line_pos)

        # 如果没有检测到任何阵列，但椅子在家具图层上，仍然保留一部分
        if len(array_positions) == 0:
            # 按照得分排序，保留得分最高的部分椅子
            sorted_chairs = sorted(candidate_chairs, key=lambda x: x.get("score", 0), reverse=True)
            # 保留前70%的椅子，或者至少保留50把椅子
            num_to_keep = max(int(len(sorted_chairs) * 0.7), min(50, len(sorted_chairs)))
            return sorted_chairs[:num_to_keep]

        # 只保留阵列内的椅子
        valid_chairs = []
        for chair in candidate_chairs:
            if chair["pos"] in array_positions:
                valid_chairs.append(chair)
        return valid_chairs

    def spatial_cluster(self, positions: List[Tuple[float, float]], eps: float = 200.0, min_samples: int = 5) -> List[Tuple[float, float]]:
        """DBSCAN聚类，兜底孤立图元"""
        if len(positions) < min_samples:
            return positions
        X = np.array(positions)
        if len(X) == 0:
            return positions
            
        db = DBSCAN(eps=eps, min_samples=min_samples).fit(X)
        labels = db.labels_
        
        # 返回聚类标签不为-1（噪声点）的点
        clustered_positions = []
        for i, label in enumerate(labels):
            if label != -1:  # 不是噪声点
                clustered_positions.append(positions[i])
        return clustered_positions

    def identify_chairs_with_exclusion_rules(self, candidate_chairs: List[Dict], modelspace) -> List[Dict]:
        """应用反向排除规则以降低误判"""
        filtered_chairs = []

        # 构建实体索引以便快速查找附近的实体
        entity_proximity_map = {}
        for entity in modelspace:
            if entity.dxftype() in ["CIRCLE", "INSERT", "POLYLINE", "LINE", "ARC", "POINT", "TEXT", "MTEXT"]:
                if entity.dxftype() == "CIRCLE":
                    pos = (entity.dxf.center.x, entity.dxf.center.y)
                elif entity.dxftype() == "INSERT":
                    pos = (entity.dxf.insert.x, entity.dxf.insert.y)
                elif entity.dxftype() == "POLYLINE":
                    if hasattr(entity, 'vertices') and len(entity.vertices) > 0:
                        pos = (entity.vertices[0].x, entity.vertices[0].y)
                    else:
                        pos = (entity.dxf.center.x if hasattr(entity.dxf, 'center') else 0,
                               entity.dxf.center.y if hasattr(entity.dxf, 'center') else 0)
                elif entity.dxftype() == "LINE":
                    mid_x = (entity.dxf.start.x + entity.dxf.end.x) / 2
                    mid_y = (entity.dxf.start.y + entity.dxf.end.y) / 2
                    pos = (mid_x, mid_y)
                elif entity.dxftype() == "ARC":
                    pos = (entity.dxf.center.x, entity.dxf.center.y)
                elif entity.dxftype() == "POINT":
                    pos = (entity.dxf.location.x, entity.dxf.location.y)
                elif entity.dxftype() in ["TEXT", "MTEXT"]:
                    pos = (entity.dxf.insert.x, entity.dxf.insert.y) if hasattr(entity.dxf, 'insert') else (0, 0)
                else:
                    continue

                entity_proximity_map[pos] = entity

        for chair in candidate_chairs:
            pos = chair["pos"]
            layer = chair["layer"]
            entity_type = chair.get("entity_type", "")
            score = chair.get("score", 0)

            # 排除规则1：图层包含设备相关关键词
            exclude_layer_keywords = ["EQUIPMENT", "DEVICE", "ELEC", "MECH", "PIPE", "DUCT", "HVAC", "PLUMB", "FIRE"]
            if any(keyword in layer.upper() for keyword in exclude_layer_keywords):
                continue

            # 排除规则2：根据实体类型和上下文排除
            # 如果是圆形且在设备图层上，可能是管道或其他设备
            if entity_type == "CIRCLE" and any(keyword in layer.upper() for keyword in ["ELEC", "MECH", "PIPE", "DUCT", "HVAC", "PLUMB"]):
                continue

            # 排除规则3：检查附近是否有文字标注，如果是设备相关的文字，则排除
            nearby_text_entities = []
            for text_pos, entity in entity_proximity_map.items():
                if entity.dxftype() in ["TEXT", "MTEXT"]:
                    distance = np.sqrt((pos[0] - text_pos[0])**2 + (pos[1] - text_pos[1])**2)
                    if distance < 50:  # 在50mm范围内
                        nearby_text_entities.append(entity)

            # 检查附近文字是否包含设备关键词
            has_device_text = any(
                any(device_kw in getattr(ent, 'dxf', {}).get('text', '').upper()
                    for device_kw in ["EQPT", "DEVICE", "VALVE", "SWITCH", "PANEL", "METER"])
                for ent in nearby_text_entities
            )

            if has_device_text:
                continue

            # 排除规则4：高密度区域的孤立点（可能是标注点而非椅子）
            # 计算当前位置周围的实体密度
            nearby_entities_count = 0
            for other_pos in entity_proximity_map.keys():
                distance = np.sqrt((pos[0] - other_pos[0])**2 + (pos[1] - other_pos[1])**2)
                if distance < 100 and distance > 0:  # 100mm范围内的其他实体
                    nearby_entities_count += 1

            # 如果在高密度区域但得分较低，可能是标注点而非椅子
            if nearby_entities_count > 10 and score < self.CHAIR_SCORE_THRESHOLD + 10:
                continue

            # 排除规则5：特殊形状排除
            # 如果是LINE类型的实体，检查其长度是否符合椅子特征
            if entity_type == "LINE":
                # 获取对应的实体以检查详细信息
                for entity in modelspace:
                    if entity.dxftype() == "LINE":
                        line_start = (entity.dxf.start.x, entity.dxf.start.y)
                        line_end = (entity.dxf.end.x, entity.dxf.end.y)
                        if (abs(line_start[0] - pos[0]) < 1 and abs(line_start[1] - pos[1]) < 1) or \
                           (abs(line_end[0] - pos[0]) < 1 and abs(line_end[1] - pos[1]) < 1):
                            length = np.sqrt((line_end[0] - line_start[0])**2 + (line_end[1] - line_start[1])**2)
                            # 如果线段太长，可能不是椅子
                            if length > 100:  # 100mm以上可能不是椅子
                                continue

            # 如果通过了所有排除规则，则保留
            filtered_chairs.append(chair)

        return filtered_chairs

    def auto_identify_chairs(self, dxf_path: str) -> Dict[str, Any]:
        """最终版：多特征识别 + 阵列过滤 + 反向排除规则 + 无人工"""
        try:
            doc = ezdxf.readfile(dxf_path)
            modelspace = doc.modelspace()

            # 步骤1：提取所有图元位置
            entity_positions = []
            for entity in modelspace:
                if entity.dxftype() in ["CIRCLE", "INSERT", "POLYLINE", "LINE", "ARC", "POINT"]:
                    if entity.dxftype() == "CIRCLE":
                        pos = (entity.dxf.center.x, entity.dxf.center.y)
                    elif entity.dxftype() == "INSERT":
                        pos = (entity.dxf.insert.x, entity.dxf.insert.y)
                    elif entity.dxftype() == "POLYLINE":
                        if hasattr(entity, 'vertices') and len(entity.vertices) > 0:
                            pos = (entity.vertices[0].x, entity.vertices[0].y)
                        else:
                            pos = (entity.dxf.center.x if hasattr(entity.dxf, 'center') else 0, 
                                   entity.dxf.center.y if hasattr(entity.dxf, 'center') else 0)
                    elif entity.dxftype() == "LINE":
                        # 使用线段中点
                        mid_x = (entity.dxf.start.x + entity.dxf.end.x) / 2
                        mid_y = (entity.dxf.start.y + entity.dxf.end.y) / 2
                        pos = (mid_x, mid_y)
                    elif entity.dxftype() == "ARC":
                        pos = (entity.dxf.center.x, entity.dxf.center.y)
                    elif entity.dxftype() == "POINT":
                        pos = (entity.dxf.location.x, entity.dxf.location.y)
                    else:
                        continue
                    entity_positions.append(pos)

            # 步骤2：多特征加权识别候选椅子
            candidate_chairs = []
            for entity in modelspace:
                if entity.dxftype() in ["CIRCLE", "INSERT", "POLYLINE", "LINE", "ARC", "POINT"]:
                    score, pos = self.calculate_chair_score(entity, modelspace, entity_positions)
                    if score >= self.CHAIR_SCORE_THRESHOLD:
                        candidate_chairs.append({
                            "pos": pos, 
                            "score": score, 
                            "layer": entity.dxf.layer,
                            "entity_type": entity.dxftype(),
                            "details": {
                                "radius": entity.dxf.radius if hasattr(entity.dxf, 'radius') else None,
                                "insert": (entity.dxf.insert.x, entity.dxf.insert.y) if hasattr(entity.dxf, 'insert') else None
                            }
                        })

            # 步骤3：应用反向排除规则
            candidate_chairs = self.identify_chairs_with_exclusion_rules(candidate_chairs, modelspace)

            # 步骤4：阵列过滤（核心优化：剔除离散误判）
            valid_chairs = self.filter_discrete_chairs(candidate_chairs)

            # 步骤5：空间聚类兜底（补充接近阈值的阵列图元）
            cluster_positions = self.spatial_cluster(entity_positions)
            for pos in cluster_positions:
                if not any([c["pos"] == pos for c in valid_chairs]):
                    # 聚类核心点直接判定为椅子（如果它们之前在候选列表中）
                    for candidate in candidate_chairs:
                        if candidate["pos"] == pos:
                            valid_chairs.append(candidate)
                            break

            # 步骤6：去重
            unique_chairs = []
            seen_pos = set()
            for chair in valid_chairs:
                pos_tuple = (round(chair["pos"][0], 1), round(chair["pos"][1], 1)) if chair["pos"] else None
                if pos_tuple and pos_tuple not in seen_pos:
                    seen_pos.add(pos_tuple)
                    unique_chairs.append(chair)

            return {
                "total_valid_chairs": len(unique_chairs),
                "initial_candidates": len(candidate_chairs),
                "filtered_discrete_count": len(candidate_chairs) - len([c for c in candidate_chairs if c in valid_chairs]),
                "chairs": unique_chairs,
                "filter_note": "已应用阵列特征过滤和反向排除规则",
                "config": {
                    "threshold": self.CHAIR_SCORE_THRESHOLD,
                    "array_min_count": self.ARRAY_MIN_COUNT,
                    "array_spacing_std": self.ARRAY_SPACING_STD
                }
            }
        except Exception as e:
            return {
                "error": str(e),
                "total_valid_chairs": 0,
                "chairs": []
            }


def main():
    """主函数，用于测试"""
    import sys
    
    if len(sys.argv) < 2:
        print("用法: python advanced_seating_recognition.py <dxf_file_path>")
        return
        
    dxf_path = sys.argv[1]
    recognizer = AdvancedSeatingRecognizer()
    result = recognizer.auto_identify_chairs(dxf_path)
    
    if "error" in result:
        print(f"错误: {result['error']}")
        return
        
    print(f"最终识别到有效椅子数量：{result['total_valid_chairs']}")
    print(f"初始候选数量：{result['initial_candidates']}")
    print(f"剔除的离散误判数量：{result['filtered_discrete_count']}")
    print(f"配置参数: {result['config']}")
    
    for idx, chair in enumerate(result["chairs"]):
        print(f"椅子{idx+1}: 位置={chair['pos']}, 图层={chair['layer']}, "
              f"实体类型={chair['entity_type']}, 得分={chair['score']}")


if __name__ == "__main__":
    main()