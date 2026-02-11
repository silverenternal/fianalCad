"""
快速DXF几何点提取脚本
用于从DXF文件中快速提取几何点，供凸包算法使用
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


def extract_points_from_entity(entity) -> List[Tuple[float, float]]:
    """从单个DXF实体中提取几何点"""
    points = []
    
    try:
        if entity.dxftype() == 'POINT':
            points.append((float(entity.dxf.location[0]), float(entity.dxf.location[1])))
        
        elif entity.dxftype() == 'LINE':
            start = (float(entity.dxf.start[0]), float(entity.dxf.start[1]))
            end = (float(entity.dxf.end[0]), float(entity.dxf.end[1]))
            points.extend([start, end])
        
        elif entity.dxftype() == 'CIRCLE':
            center = (float(entity.dxf.center[0]), float(entity.dxf.center[1]))
            radius = float(entity.dxf.radius)
            
            # 在圆周上生成多个点以近似圆形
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
            num_points = 16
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
                    if hasattr(point, 'dxf'):
                        x, y, *_ = point
                        points.append((float(x), float(y)))
        
        elif entity.dxftype() == 'SPLINE':
            # 获取样条曲线上的点
            try:
                # 使用fit_points或control_points
                if hasattr(entity, 'fit_points') and entity.fit_points:
                    for pt in entity.fit_points:
                        points.append((float(pt[0]), float(pt[1])))
                elif hasattr(entity, 'control_points'):
                    for pt in entity.control_points:
                        points.append((float(pt[0]), float(pt[1])))
            except Exception:
                # 如果无法直接获取点，则跳过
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
                num_points = 32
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
        
        elif entity.dxftype() == 'HATCH':
            # 从填充边界提取点
            for path in entity.paths:
                if path.type == 1:  # PolylinePath
                    for vertex in path.vertices:
                        points.append((float(vertex[0]), float(vertex[1])))
                elif path.type == 2:  # LinePath
                    points.append((float(path.start[0]), float(path.start[1])))
                    points.append((float(path.end[0]), float(path.end[1])))
        
        elif entity.dxftype() == 'INSERT':  # Block reference
            # 插入点
            insert_point = (float(entity.dxf.insert[0]), float(entity.dxf.insert[1]))
            points.append(insert_point)
        
        elif entity.dxftype() == 'SOLID':
            # 实体填充的角点
            points.append((float(entity.dxf.vtx0[0]), float(entity.dxf.vtx0[1])))
            points.append((float(entity.dxf.vtx1[0]), float(entity.dxf.vtx1[1])))
            points.append((float(entity.dxf.vtx2[0]), float(entity.dxf.vtx2[1])))
            if hasattr(entity.dxf, 'vtx3'):  # 可能是四边形
                points.append((float(entity.dxf.vtx3[0]), float(entity.dxf.vtx3[1])))
        
        elif entity.dxftype() == 'TEXT':
            # 文本插入点
            insert_point = (float(entity.dxf.insert[0]), float(entity.dxf.insert[1]))
            points.append(insert_point)
        
        elif entity.dxftype() == 'MTEXT':
            # 多行文本插入点
            insert_point = (float(entity.dxf.insert[0]), float(entity.dxf.insert[1]))
            points.append(insert_point)
        
    except Exception as e:
        # 如果某个实体解析失败，跳过它
        pass
    
    return points


def extract_geometry_points(dxf_path: str) -> Dict[str, Any]:
    """从DXF文件中提取所有几何点"""
    try:
        doc = ezdxf.readfile(dxf_path)
        msp = doc.modelspace()
        
        all_points = []
        entity_counts = {}
        
        for entity in msp:
            entity_type = entity.dxftype()
            entity_counts[entity_type] = entity_counts.get(entity_type, 0) + 1
            
            points = extract_points_from_entity(entity)
            all_points.extend(points)
        
        return {
            "success": True,
            "points": all_points,
            "entity_counts": entity_counts,
            "total_points": len(all_points),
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
            "error": "Usage: python dxf_geometry_extractor.py <dxf_file_path>"
        }))
        return
    
    dxf_path = sys.argv[1]
    result = extract_geometry_points(dxf_path)
    
    print(json.dumps(result))


if __name__ == "__main__":
    main()