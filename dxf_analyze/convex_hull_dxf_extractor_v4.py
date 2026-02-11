"""
专门用于凸包计算的DXF解析器 - V4
只提取用于凸包计算的实体（主要是外圈墙壁和柱子）
改进版：更好地平衡噪声过滤和重要信息保留，通过多层次的过滤策略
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


def is_exterior_wall_layer(layer_name: str) -> bool:
    """判断是否为外墙体图层"""
    lower_name = layer_name.lower()
    exterior_keywords = [
        "exterior", "outside", "outer", "外墙", "外墙体", "ext", "out", "perimeter", "boundary", "outline"
    ]
    wall_keywords = [
        "wall", "struct", "line", "墙体", "墙", "walls", "structural", "structure"
    ]
    # 必须包含外墙相关关键词
    has_exterior = any(keyword in lower_name for keyword in exterior_keywords)
    has_wall = any(keyword in lower_name for keyword in wall_keywords)
    return has_exterior or has_wall


def is_interior_wall_layer(layer_name: str) -> bool:
    """判断是否为内墙体图层"""
    lower_name = layer_name.lower()
    interior_keywords = [
        "interior", "inside", "inner", "内墙", "内墙体", "int", "in", "partition", "part"
    ]
    wall_keywords = [
        "wall", "partition", "隔墙", "partition"
    ]
    has_interior = any(keyword in lower_name for keyword in interior_keywords)
    has_wall = any(keyword in lower_name for keyword in wall_keywords)
    return has_interior and has_wall


def is_wall_layer(layer_name: str) -> bool:
    """判断是否为墙体图层（包括内外墙）"""
    lower_name = layer_name.lower()
    wall_keywords = [
        "wall", "struct", "boundary", "line", "墙体", "墙", "walls", 
        "exterior", "interior", "partition", "structural", "structure",
        "outer", "inner", "ext", "int", "perimeter", "outline"
    ]
    return any(keyword in lower_name for keyword in wall_keywords)


def is_column_layer(layer_name: str) -> bool:
    """判断是否为柱子图层"""
    lower_name = layer_name.lower()
    column_keywords = [
        "column", "colum", "柱", "钢柱", "混凝土柱", "pillar", 
        "pier", "post", "structural_column", "col_", "pillar"
    ]
    return any(keyword in lower_name for keyword in column_keywords)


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


def calculate_entity_size(entity) -> float:
    """计算实体的大小（面积或长度）"""
    try:
        if entity.dxftype() == 'LINE':
            length = math.sqrt(
                (entity.dxf.end[0] - entity.dxf.start[0])**2 + 
                (entity.dxf.end[1] - entity.dxf.start[1])**2
            )
            return length
        elif entity.dxftype() == 'CIRCLE':
            # 返回周长作为大小指标
            return 2 * math.pi * entity.dxf.radius
        elif entity.dxftype() in ('LWPOLYLINE', 'POLYLINE'):
            if hasattr(entity, 'vertices'):
                points = [(v[0], v[1]) for v in entity.vertices]
            else:
                points = [(p[0], p[1]) for p in entity if hasattr(p, '__getitem__') and len(p) >= 2]
            
            if len(points) < 2:
                return 0
            
            if getattr(entity, 'closed', False) and len(points) >= 3:
                # 计算多边形面积
                area = 0
                n = len(points)
                for i in range(n):
                    j = (i + 1) % n
                    area += points[i][0] * points[j][1]
                    area -= points[j][0] * points[i][1]
                return abs(area) / 2
            else:
                # 计算折线长度
                total_length = 0
                for i in range(len(points)-1):
                    dx = points[i+1][0] - points[i][0]
                    dy = points[i+1][1] - points[i][1]
                    total_length += math.sqrt(dx*dx + dy*dy)
                return total_length
        elif entity.dxftype() == 'ARC':
            radius = entity.dxf.radius
            angle_span = abs(entity.dxf.end_angle - entity.dxf.start_angle) % 360
            # 弧长
            return (angle_span / 360.0) * 2 * math.pi * radius
        elif entity.dxftype() == 'HATCH':
            # 对于填充，计算边界面积
            if hasattr(entity, 'paths'):
                total_area = 0
                for path in entity.paths:
                    if hasattr(path, 'vertices') and len(path.vertices) >= 3:
                        area = 0
                        n = len(path.vertices)
                        for i in range(n):
                            j = (i + 1) % n
                            area += path.vertices[i][0] * path.vertices[j][1]
                            area -= path.vertices[j][0] * path.vertices[i][1]
                        total_area += abs(area) / 2
                return total_area
        elif entity.dxftype() == 'SPLINE':
            if hasattr(entity, 'fit_points') and len(entity.fit_points) > 1:
                # 计算样条曲线的近似长度
                points = entity.fit_points
                total_length = 0
                for i in range(len(points)-1):
                    dx = points[i+1][0] - points[i][0]
                    dy = points[i+1][1] - points[i][1]
                    total_length += math.sqrt(dx*dx + dy*dy)
                return total_length
    except:
        pass
    
    return 0


def get_document_bbox(msp):
    """获取整个模型空间的边界框"""
    all_x, all_y = [], []
    
    for entity in msp:
        try:
            bbox_min, bbox_max = get_entity_bbox(entity)
            if bbox_max:
                all_x.extend([bbox_min[0], bbox_max[0]])
                all_y.extend([bbox_min[1], bbox_max[1]])
        except:
            continue
    
    if all_x and all_y:
        return (min(all_x), min(all_y)), (max(all_x), max(all_y))
    else:
        return (0, 0), (1000, 1000)  # 默认边界


def is_exterior_entity(msp, entity, doc_bbox) -> bool:
    """判断实体是否在外圈附近 - 通过位置判断"""
    try:
        bbox_min, bbox_max = get_entity_bbox(entity)
        if not bbox_max:
            return False

        # 获取文档的整体边界
        doc_min_x, doc_min_y = doc_bbox[0]
        doc_max_x, doc_max_y = doc_bbox[1]

        # 计算文档的边界缓冲区（增加到10%的尺寸，以捕获更多边界实体）
        doc_width = doc_max_x - doc_min_x
        doc_height = doc_max_y - doc_min_y
        buffer_x = doc_width * 0.10  # 增加缓冲区到10%
        buffer_y = doc_height * 0.10

        # 检查实体边界框是否接近文档边界
        is_near_left = abs(bbox_min[0] - doc_min_x) < buffer_x
        is_near_right = abs(bbox_max[0] - doc_max_x) < buffer_x
        is_near_bottom = abs(bbox_min[1] - doc_min_y) < buffer_y
        is_near_top = abs(bbox_max[1] - doc_max_y) < buffer_y

        # 如果实体接近任意外边界，则认为是外圈实体
        return is_near_left or is_near_right or is_near_bottom or is_near_top

    except:
        return False


def is_likely_exterior_wall_entity(entity) -> bool:
    """根据实体特征判断是否可能是外墙体 - 更智能的判断"""
    size = calculate_entity_size(entity)

    if entity.dxftype() == 'LINE':
        # 线段长度大于一定阈值才认为是墙体
        return size > 20.0  # 进一步降低阈值以捕获更多实体

    elif entity.dxftype() == 'CIRCLE':
        # 圆形一般不是墙体，除非是特殊结构
        radius = entity.dxf.radius
        return 200.0 < radius < 5000.0  # 降低最小半径阈值

    elif entity.dxftype() == 'ARC':
        # 弧的长度和半径都要在合理范围内
        radius = entity.dxf.radius
        return size > 15.0 and 15.0 < radius < 1000.0  # 进一步降低阈值

    elif entity.dxftype() in ('LWPOLYLINE', 'POLYLINE'):
        is_closed = getattr(entity, 'closed', False)
        if is_closed:
            # 闭合多段线，面积要在合理范围内
            return 1000.0 < size < 5000000.0  # 进一步降低最小面积阈值
        else:
            # 开放多段线，长度要大于一定值
            return size > 50.0  # 进一步降低阈值

    elif entity.dxftype() == 'HATCH':
        # 填充区域，面积要在合理范围内
        return 200.0 < size < 10000000.0  # 进一步降低最小面积阈值

    elif entity.dxftype() == 'SPLINE':
        # 样条曲线长度要在合理范围内
        return 50.0 < size < 10000.0  # 进一步降低最小长度阈值

    return False


def is_noise_entity(entity) -> bool:
    """判断实体是否为噪声（太小的实体）"""
    size = calculate_entity_size(entity)

    # 定义各类实体的最小尺寸阈值
    if entity.dxftype() == 'LINE':
        return size < 5.0  # 降低线段最小长度阈值
    elif entity.dxftype() == 'CIRCLE':
        return entity.dxf.radius < 2.0  # 降低圆半径最小阈值
    elif entity.dxftype() in ('LWPOLYLINE', 'POLYLINE'):
        is_closed = getattr(entity, 'closed', False)
        if is_closed:
            return size < 50.0  # 降低闭合多段线最小面积阈值
        else:
            return size < 10.0  # 降低开放多段线最小长度阈值
    elif entity.dxftype() == 'ARC':
        return size < 5.0  # 降低弧长最小阈值
    elif entity.dxftype() == 'SPLINE':
        return size < 20.0  # 降低样条曲线最小长度阈值
    elif entity.dxftype() == 'HATCH':
        return size < 50.0  # 降低填充最小面积阈值

    return False


def extract_convex_hull_points_from_entity(msp, entity, doc_bbox) -> List[Tuple[float, float]]:
    """从单个DXF实体中提取用于凸包计算的点 - V4版"""
    points = []

    try:
        # 获取实体的基本信息
        layer_name = getattr(entity.dxf, 'layer', '')
        entity_type = entity.dxftype()

        # 检查是否明确属于墙体或柱子图层
        is_exterior_wall_by_layer = is_exterior_wall_layer(layer_name)
        is_interior_wall_by_layer = is_interior_wall_layer(layer_name)
        is_wall_by_layer = is_wall_layer(layer_name)
        is_column_by_layer = is_column_layer(layer_name)
        
        # 检查是否根据实体特征判断为墙体或柱子
        is_exterior_by_feature = is_likely_exterior_wall_entity(entity)
        is_exterior_by_position = is_exterior_entity(msp, entity, doc_bbox)
        is_noise = is_noise_entity(entity)
        
        # 综合判断：如果在明确的墙/柱图层，或者符合墙/柱特征，或者在外圈位置，则提取点
        should_extract = (
            is_exterior_wall_by_layer or 
            is_wall_by_layer or
            is_column_by_layer or 
            is_exterior_by_feature or
            is_exterior_by_position
        )

        # 排除明确的内墙（除非它们也在外圈位置）
        if is_interior_wall_by_layer and not is_exterior_by_position:
            should_extract = False

        # 排除噪声实体
        if is_noise and not is_exterior_by_position:
            should_extract = False

        if should_extract:
            if entity_type == 'POINT':
                points.append((float(entity.dxf.location[0]), float(entity.dxf.location[1])))

            elif entity_type == 'LINE':
                start = (float(entity.dxf.start[0]), float(entity.dxf.start[1]))
                end = (float(entity.dxf.end[0]), float(entity.dxf.end[1]))
                points.extend([start, end])

            elif entity_type == 'CIRCLE':
                center = (float(entity.dxf.center[0]), float(entity.dxf.center[1]))
                radius = float(entity.dxf.radius)

                # 如果是柱子（小半径圆），只添加中心点
                if is_column_by_layer or radius <= 150.0:
                    points.append(center)
                else:
                    # 如果是大圆（可能是墙体），添加圆周上的点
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
                # 插入点 - 如果是柱子类的块引用
                insert_point = (float(entity.dxf.insert[0]), float(entity.dxf.insert[1]))
                points.append(insert_point)

            elif entity_type == 'HATCH':  # 填充
                # 从填充边界提取点
                if hasattr(entity, 'paths'):
                    for path in entity.paths:
                        if hasattr(path, 'vertices'):
                            for vertex in path.vertices:
                                points.append((float(vertex[0]), float(vertex[1])))

    except Exception as e:
        # 如果某个实体解析失败，跳过它
        pass

    return points


def extract_convex_hull_points(dxf_path: str) -> Dict[str, Any]:
    """从DXF文件中提取用于凸包计算的点 - V4版"""
    try:
        doc = ezdxf.readfile(dxf_path)
        msp = doc.modelspace()

        # 获取文档整体边界
        doc_bbox = get_document_bbox(msp)

        all_points = []
        entity_counts = {}
        processed_entities = 0
        exterior_entities = 0
        wall_entities = 0
        column_entities = 0
        noise_entities_filtered = 0

        for entity in msp:
            entity_type = entity.dxftype()
            entity_counts[entity_type] = entity_counts.get(entity_type, 0) + 1

            # 获取实体所在图层
            layer_name = getattr(entity.dxf, 'layer', '未命名图层')
            
            # 检查是否为外墙或柱子实体
            is_exterior_wall_by_layer = is_exterior_wall_layer(layer_name)
            is_wall_by_layer = is_wall_layer(layer_name)
            is_column_by_layer = is_column_layer(layer_name)
            is_exterior_by_feature = is_likely_exterior_wall_entity(entity)
            is_exterior_by_position = is_exterior_entity(msp, entity, doc_bbox)
            is_noise = is_noise_entity(entity)
            
            # 统计实体类型
            if is_exterior_by_position or is_exterior_by_feature or is_exterior_wall_by_layer:
                exterior_entities += 1
            if is_wall_by_layer:
                wall_entities += 1
            if is_column_by_layer:
                column_entities += 1
            if is_noise:
                noise_entities_filtered += 1

            points = extract_convex_hull_points_from_entity(msp, entity, doc_bbox)
            if points:  # 只有当实体产生了点时才计入处理计数
                all_points.extend(points)
                processed_entities += 1

        return {
            "success": True,
            "points": all_points,
            "entity_counts": entity_counts,
            "total_points": len(all_points),
            "processed_entities": processed_entities,
            "exterior_entities": exterior_entities,
            "wall_entities": wall_entities,
            "column_entities": column_entities,
            "noise_entities_filtered": noise_entities_filtered,
            "total_entities": sum(entity_counts.values()),
            "document_bbox": [list(doc_bbox[0]), list(doc_bbox[1])]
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
            "error": "Usage: python convex_hull_dxf_extractor_v4.py <dxf_file_path>"
        }))
        return

    dxf_path = sys.argv[1]
    result = extract_convex_hull_points(dxf_path)

    print(json.dumps(result))


if __name__ == "__main__":
    main()