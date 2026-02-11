"""
专门用于凸包计算的DXF解析器
只提取用于凸包计算的实体（主要是外圈墙壁和柱子）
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


def is_wall_layer(layer_name: str) -> bool:
    """判断是否为墙体图层"""
    lower_name = layer_name.lower()
    return any(keyword in lower_name for keyword in [
        "wall", "struct", "boundary", "line", "墙体", "墙", "walls"
    ])


def is_column_layer(layer_name: str) -> bool:
    """判断是否为柱子图层"""
    lower_name = layer_name.lower()
    return any(keyword in lower_name for keyword in [
        "column", "colum", "柱", "钢柱", "混凝土柱", "pillar"
    ])


def is_likely_wall_entity(entity) -> bool:
    """根据实体特征判断是否可能是墙体"""
    # 对于LINE实体，长度较长的可能是墙体
    if entity.dxftype() == 'LINE':
        length = math.sqrt(
            (entity.dxf.end[0] - entity.dxf.start[0])**2 + 
            (entity.dxf.end[1] - entity.dxf.start[1])**2
        )
        # 假设长度大于50单位的线段可能是墙体
        return length > 50.0
    
    # 对于CIRCLE实体，较小半径的可能是柱子，较大半径的可能是墙体
    elif entity.dxftype() == 'CIRCLE':
        return entity.dxf.radius > 100.0  # 半径大于100的可能是墙体或大型结构
    
    # 对于ARC实体，长弧可能是墙体的一部分
    elif entity.dxftype() == 'ARC':
        angle_span = abs(entity.dxf.end_angle - entity.dxf.start_angle)
        return angle_span > 30.0  # 角度跨度大于30度的弧可能是墙体
    
    # 对于LWPOLYLINE和POLYLINE，较大的闭合图形可能是墙体
    elif entity.dxftype() in ('LWPOLYLINE', 'POLYLINE'):
        if hasattr(entity, 'closed') and entity.closed:
            # 计算大致面积来判断是否为墙体
            try:
                points = list(entity.vertices) if hasattr(entity, 'vertices') else list(entity)
                if len(points) >= 2:
                    # 简单估算面积
                    min_x = min(p[0] for p in points)
                    max_x = max(p[0] for p in points)
                    min_y = min(p[1] for p in points)
                    max_y = max(p[1] for p in points)
                    area = (max_x - min_x) * (max_y - min_y)
                    return area > 10000.0  # 面积大于10000的可能是墙体
            except:
                pass
    
    return False


def extract_convex_hull_points_from_entity(entity) -> List[Tuple[float, float]]:
    """从单个DXF实体中提取用于凸包计算的点"""
    points = []
    
    try:
        # 如果实体属于墙体或柱子图层，或者符合墙体/柱子的特征，则提取其几何点
        layer_name = getattr(entity.dxf, 'layer', '')
        
        if (is_wall_layer(layer_name) or 
            is_column_layer(layer_name) or 
            is_likely_wall_entity(entity)):
            
            if entity.dxftype() == 'POINT':
                points.append((float(entity.dxf.location[0]), float(entity.dxf.location[1])))
            
            elif entity.dxftype() == 'LINE':
                start = (float(entity.dxf.start[0]), float(entity.dxf.start[1]))
                end = (float(entity.dxf.end[0]), float(entity.dxf.end[1]))
                points.extend([start, end])
            
            elif entity.dxftype() == 'CIRCLE':
                center = (float(entity.dxf.center[0]), float(entity.dxf.center[1]))
                radius = float(entity.dxf.radius)
                
                # 如果是柱子（小半径圆），只添加中心点
                if is_column_layer(layer_name) or radius <= 100.0:
                    points.append(center)
                else:
                    # 如果是大圆（可能是墙体），添加圆周上的点
                    num_points = 16
                    for i in range(num_points):
                        angle = 2 * math.pi * i / num_points
                        x = center[0] + radius * math.cos(angle)
                        y = center[1] + radius * math.sin(angle)
                        points.append((x, y))
            
            elif entity.dxftype() == 'ARC':
                center = (float(entity.dxf.center[0]), float(entity.dxf.center[1]))
                radius = float(entity.dxf.radius)
                start_angle = math.radians(float(entity.dxf.start_angle))
                end_angle = math.radians(float(entity.dxf.end_angle))
                
                # 归一化角度
                if end_angle < start_angle:
                    end_angle += 2 * math.pi
                
                # 在弧上生成多个点
                num_points = 8
                for i in range(num_points + 1):
                    t = i / num_points
                    angle = start_angle + t * (end_angle - start_angle)
                    x = center[0] + radius * math.cos(angle)
                    y = center[1] + radius * math.sin(angle)
                    points.append((x, y))
            
            elif entity.dxftype() in ('LWPOLYLINE', 'POLYLINE'):
                if hasattr(entity, 'vertices'):
                    for vertex in entity.vertices:
                        points.append((float(vertex[0]), float(vertex[1])))
                else:
                    # 对于LWPOLYLINE，直接访问顶点
                    for point in entity:
                        if hasattr(point, '__getitem__') and len(point) >= 2:
                            x, y = point[0], point[1]
                            points.append((float(x), float(y)))
            
            elif entity.dxftype() == 'SPLINE':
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
            
            elif entity.dxftype() == 'ELLIPSE':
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
                    num_points = 16
                    for i in range(num_points + 1):
                        t = i / num_points
                        param = start_param + t * (end_param - start_param)
                        
                        x_ellipse = major_len * math.cos(param)
                        y_ellipse = minor_len * math.sin(param)
                        
                        # 旋转
                        x_rotated = x_ellipse * math.cos(angle) - y_ellipse * math.sin(angle)
                        y_rotated = x_ellipse * math.sin(angle) + y_ellipse * math.cos(angle)
                        
                        x_final = center[0] + x_rotated
                        y_final = center[1] + y_rotated
                        points.append((x_final, y_final))
            
            elif entity.dxftype() == 'INSERT':  # Block reference
                # 插入点 - 如果是柱子类的块引用
                insert_point = (float(entity.dxf.insert[0]), float(entity.dxf.insert[1]))
                points.append(insert_point)
        
        # 对于非墙体/柱子实体，仅当它们很大时才考虑（可能是房间边界）
        else:
            # 检查实体大小，如果足够大则也加入凸包计算
            bbox_min, bbox_max = get_entity_bbox(entity)
            if bbox_max and (bbox_max[0] - bbox_min[0]) * (bbox_max[1] - bbox_min[1]) > 5000:  # 面积大于5000
                # 添加边界框的角点
                points.extend([
                    (bbox_min[0], bbox_min[1]),
                    (bbox_max[0], bbox_min[1]),
                    (bbox_max[0], bbox_max[1]),
                    (bbox_min[0], bbox_max[1])
                ])
    
    except Exception as e:
        # 如果某个实体解析失败，跳过它
        pass
    
    return points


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
                return (0, 0), None
            x_coords = [p[0] for p in points]
            y_coords = [p[1] for p in points]
        elif entity.dxftype() == 'ARC':
            center_x, center_y = entity.dxf.center[0], entity.dxf.center[1]
            radius = entity.dxf.radius
            x_coords = [center_x - radius, center_x + radius]
            y_coords = [center_y - radius, center_y + radius]
        else:
            # 其他实体类型，暂时返回原点
            return (0, 0), (1, 1)
        
        if x_coords and y_coords:
            min_x, max_x = min(x_coords), max(x_coords)
            min_y, max_y = min(y_coords), max(y_coords)
            return (min_x, min_y), (max_x, max_y)
    except:
        pass
    
    return (0, 0), None


def extract_convex_hull_points(dxf_path: str) -> Dict[str, Any]:
    """从DXF文件中提取用于凸包计算的点"""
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
            if points:  # 只有当实体产生了点时才计入处理计数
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
            "error": "Usage: python convex_hull_dxf_extractor.py <dxf_file_path>"
        }))
        return
    
    dxf_path = sys.argv[1]
    result = extract_convex_hull_points(dxf_path)
    
    print(json.dumps(result))


if __name__ == "__main__":
    main()