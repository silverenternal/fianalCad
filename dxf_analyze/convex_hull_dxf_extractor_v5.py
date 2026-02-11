"""
专门用于凸包计算的DXF解析器 - V5版（最宽松版本）
提取所有实体的点，不过滤任何内容，用于获得最完整的边界
"""

import sys
import json
import math
from typing import List, Dict, Any, Tuple

try:
    import ezdxf
except ImportError:
    print(json.dumps({
        "success": False,
        "error": "ezdxf library not found. Please install it using 'pip install ezdxf'."
    }))
    sys.exit(1)


def get_entity_bbox(entity) -> Tuple[Tuple[float, float], Tuple[float, float]]:
    """获取实体的边界框"""
    try:
        if entity.dxftype() == 'LINE':
            x_coords = [entity.dxf.start[0], entity.dxf.end[0]]
            y_coords = [entity.dxf.start[1], entity.dxf.end[1]]
        elif entity.dxftype() == 'CIRCLE':
            center_x, center_y = entity.dxf.center[0], entity.dxf.center[1]
            radius = entity.dxf.radius
            x_coords = [center_x - radius, center_x + radius]
            y_coords = [center_y - radius, center_y + radius]
        elif entity.dxftype() in ('LWPOLYLINE', 'POLYLINE'):
            if hasattr(entity, 'vertices'):
                points = [(v[0], v[1]) for v in entity.vertices]
            else:
                points = [(p[0], p[1]) for p in entity if hasattr(p, '__getitem__') and len(p) >= 2]
            if not points:
                return (0, 0), (0, 0)
            x_coords = [p[0] for p in points]
            y_coords = [p[1] for p in points]
        elif entity.dxftype() == 'ARC':
            center_x, center_y = entity.dxf.center[0], entity.dxf.center[1]
            radius = entity.dxf.radius
            x_coords = [center_x - radius, center_x + radius]
            y_coords = [center_y - radius, center_y + radius]
        elif entity.dxftype() == 'POINT':
            x_coords = [entity.dxf.location[0]]
            y_coords = [entity.dxf.location[1]]
        elif entity.dxftype() == 'INSERT':
            x_coords = [entity.dxf.insert[0]]
            y_coords = [entity.dxf.insert[1]]
        elif entity.dxftype() == 'SPLINE':
            if hasattr(entity, 'fit_points') and entity.fit_points:
                x_coords = [pt[0] for pt in entity.fit_points]
                y_coords = [pt[1] for pt in entity.fit_points]
            elif hasattr(entity, 'control_points'):
                x_coords = [pt[0] for pt in entity.control_points]
                y_coords = [pt[1] for pt in entity.control_points]
            else:
                return (0, 0), (0, 0)
        elif entity.dxftype() == 'ELLIPSE':
            center_x, center_y = entity.dxf.center[0], entity.dxf.center[1]
            major_x = abs(entity.dxf.major_axis[0])
            major_y = abs(entity.dxf.major_axis[1])
            radius = math.sqrt(major_x**2 + major_y**2)
            x_coords = [center_x - radius, center_x + radius]
            y_coords = [center_y - radius, center_y + radius]
        elif entity.dxftype() == 'HATCH':
            # 对于填充，我们需要获取边界路径
            if hasattr(entity, 'paths') and entity.paths:
                all_x, all_y = [], []
                for path in entity.paths:
                    if hasattr(path, 'vertices'):
                        for vertex in path.vertices:
                            all_x.append(vertex[0])
                            all_y.append(vertex[1])
                if all_x and all_y:
                    x_coords, y_coords = all_x, all_y
                else:
                    return (0, 0), (0, 0)
            else:
                return (0, 0), (0, 0)
        else:
            # 其他实体类型，暂时返回原点
            return (0, 0), (0, 0)

        if x_coords and y_coords:
            min_x, max_x = min(x_coords), max(x_coords)
            min_y, max_y = min(y_coords), max(y_coords)
            return (min_x, min_y), (max_x, max_y)
    except:
        pass

    return (0, 0), (0, 0)


def extract_convex_hull_points_from_entity(entity) -> List[Tuple[float, float]]:
    """从单个DXF实体中提取用于凸包计算的点 - V5版（最宽松）"""
    points = []

    try:
        entity_type = entity.dxftype()

        if entity_type == 'POINT':
            points.append((float(entity.dxf.location[0]), float(entity.dxf.location[1])))

        elif entity_type == 'LINE':
            start = (float(entity.dxf.start[0]), float(entity.dxf.start[1]))
            end = (float(entity.dxf.end[0]), float(entity.dxf.end[1]))
            points.extend([start, end])

        elif entity_type == 'CIRCLE':
            center = (float(entity.dxf.center[0]), float(entity.dxf.center[1]))
            radius = float(entity.dxf.radius)

            # 添加圆心
            points.append(center)
            
            # 添加圆周上的点
            num_points = max(8, int(radius / 20))  # 根据半径调整点数
            num_points = min(num_points, 32)  # 限制最大点数
            for i in range(num_points):
                angle = 2 * math.pi * i / num_points
                x = center[0] + radius * math.cos(angle)
                y = center[1] + radius * math.sin(angle)
                points.append((x, y))

        elif entity_type == 'ARC':
            center = (float(entity.dxf.center[0]), float(entity.dxf.center[1]))
            radius = float(entity.dxf.radius)
            start_angle = math.radians(float(entity.dxf.start_angle))
            end_angle = math.radians(float(entity.dxf.end_angle))

            # 归一化角度
            if end_angle < start_angle:
                end_angle += 2 * math.pi

            # 在弧上生成多个点
            angle_span = abs(end_angle - start_angle)
            num_points = max(4, int(angle_span * radius / 50))  # 根据弧长调整点数
            num_points = min(num_points, 16)  # 限制最大点数
            for i in range(num_points + 1):
                t = i / num_points if num_points > 0 else 0
                angle = start_angle + t * (end_angle - start_angle)
                x = center[0] + radius * math.cos(angle)
                y = center[1] + radius * math.sin(angle)
                points.append((x, y))

        elif entity_type in ('LWPOLYLINE', 'POLYLINE'):
            if hasattr(entity, 'vertices'):
                for vertex in entity.vertices:
                    points.append((float(vertex[0]), float(vertex[1])))
            else:
                # 对于LWPOLYLINE，直接访问顶点
                for point in entity:
                    if hasattr(point, '__getitem__') and len(point) >= 2:
                        x, y = point[0], point[1]
                        points.append((float(x), float(y)))

        elif entity_type == 'SPLINE':
            # 对于样条曲线，获取拟合点或控制点
            try:
                if hasattr(entity, 'fit_points') and entity.fit_points:
                    for pt in entity.fit_points:
                        points.append((float(pt[0]), float(pt[1])))
                elif hasattr(entity, 'control_points'):
                    for pt in entity.control_points:
                        points.append((float(pt[0]), float(pt[1])))
            except:
                # 如果无法获取点，则跳过
                pass

        elif entity_type == 'ELLIPSE':
            center = (float(entity.dxf.center[0]), float(entity.dxf.center[1]))
            # 主轴向量
            major_axis = (float(entity.dxf.major_axis[0]), float(entity.dxf.major_axis[1]))
            ratio = float(entity.dxf.ratio)
            start_param = float(entity.dxf.start_param) if hasattr(entity.dxf, 'start_param') else 0
            end_param = float(entity.dxf.end_param) if hasattr(entity.dxf, 'end_param') else 2 * math.pi

            # 计算椭圆参数
            major_len = math.sqrt(major_axis[0]**2 + major_axis[1]**2)
            if major_len > 0:
                angle = math.atan2(major_axis[1], major_axis[0])
                minor_len = major_len * ratio

                # 归一化参数范围
                if end_param < start_param:
                    end_param += 2 * math.pi

                # 在椭圆上生成点
                num_points = max(8, int((abs(end_param - start_param) * (major_len + minor_len)) / 100))
                num_points = min(num_points, 32)  # 限制最大点数
                for i in range(num_points + 1):
                    t = i / num_points if num_points > 0 else 0
                    param = start_param + t * (end_param - start_param)

                    x_ellipse = major_len * math.cos(param)
                    y_ellipse = minor_len * math.sin(param)

                    # 旋转
                    x_rotated = x_ellipse * math.cos(angle) - y_ellipse * math.sin(angle)
                    y_rotated = x_ellipse * math.sin(angle) + y_ellipse * math.cos(angle)

                    x_final = center[0] + x_rotated
                    y_final = center[1] + y_rotated
                    points.append((x_final, y_final))

        elif entity_type == 'INSERT':  # Block reference
            # 插入点
            insert_point = (float(entity.dxf.insert[0]), float(entity.dxf.insert[1]))
            points.append(insert_point)

        elif entity_type == 'HATCH':  # 填充
            # 从填充边界提取点
            if hasattr(entity, 'paths'):
                for path in entity.paths:
                    if hasattr(path, 'vertices'):
                        for vertex in path.vertices:
                            points.append((float(vertex[0]), float(vertex[1])))

        # 添加文本插入点（即使它们可能不是边界点）
        elif entity_type == 'TEXT':
            insert_point = (float(entity.dxf.insert[0]), float(entity.dxf.insert[1]))
            points.append(insert_point)
        elif entity_type == 'MTEXT':
            insert_point = (float(entity.dxf.insert[0]), float(entity.dxf.insert[1]))
            points.append(insert_point)

    except Exception as e:
        # 如果某个实体解析失败，跳过它
        pass

    return points


def extract_convex_hull_points(dxf_path: str) -> Dict[str, Any]:
    """从DXF文件中提取用于凸包计算的点 - V5版（最宽松）"""
    try:
        doc = ezdxf.readfile(dxf_path)
        msp = doc.modelspace()

        all_points = []
        entity_counts = {}
        processed_entities = 0

        for entity in msp:
            entity_type = entity.dxftype()
            entity_counts[entity_type] = entity_counts.get(entity_type, 0) + 1

            points = extract_convex_hull_points_from_entity(entity)
            if points:  # 添加所有实体的点，不做任何过滤
                all_points.extend(points)
                processed_entities += 1

        return {
            "success": True,
            "points": all_points,
            "entity_counts": entity_counts,
            "total_points": len(all_points),
            "processed_entities": processed_entities,
            "total_entities": sum(entity_counts.values())
        }

    except Exception as e:
        return {
            "success": False,
            "error": f"Error reading DXF file: {str(e)}"
        }


def main():
    if len(sys.argv) < 2:
        print(json.dumps({
            "success": False,
            "error": "Usage: python convex_hull_dxf_extractor_v5.py <dxf_file_path>"
        }))
        return

    dxf_path = sys.argv[1]
    result = extract_convex_hull_points(dxf_path)

    print(json.dumps(result))


if __name__ == "__main__":
    main()