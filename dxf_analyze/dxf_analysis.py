"""
DXF分析模块，专为PyO3集成设计
提供从Rust代码调用的接口
"""

import os
import sys
import math
import ezdxf
import traceback
from typing import Dict, Any, Union


def extract_geometric_info(dxf_file_path: str, tolerance: float = 0.1) -> Dict[str, Any]:
    """
    提取 DXF 文件中的几何信息

    Args:
        dxf_file_path: DXF文件路径
        tolerance: 曲线离散化的容差值

    Returns:
        包含几何信息的字典
    """
    try:
        # 读取 DXF 文件
        doc = ezdxf.readfile(dxf_file_path)
        msp = doc.modelspace()

        # 提取元数据
        metadata = {
            "dxf_version": doc.dxfversion,
            "units": str(doc.units),
            "filename": os.path.basename(dxf_file_path)
        }

        # 提取实体
        lines, circles, texts, polylines, arcs = [], [], [], [], []

        for entity in msp:
            try:
                if entity.dxftype() == "LINE":
                    lines.append({
                        "start": list(entity.dxf.start)[:2],  # 只取 x, y 坐标
                        "end": list(entity.dxf.end)[:2],
                        "layer": entity.dxf.layer
                    })
                elif entity.dxftype() == "CIRCLE":
                    circles.append({
                        "center": list(entity.dxf.center)[:2],
                        "radius": float(entity.dxf.radius),
                        "layer": entity.dxf.layer
                    })
                elif entity.dxftype() == "TEXT":
                    texts.append({
                        "content": entity.dxf.text,
                        "insert": list(entity.dxf.insert)[:2],
                        "layer": entity.dxf.layer
                    })
                elif entity.dxftype() == "MTEXT":
                    texts.append({
                        "content": entity.text,
                        "insert": list(entity.dxf.insert)[:2],
                        "layer": entity.dxf.layer
                    })
                elif entity.dxftype() == "POLYLINE" or entity.dxftype() == "LWPOLYLINE":
                    points = [[p[0], p[1]] for p in entity.get_points()]
                    polylines.append({"points": points, "layer": entity.dxf.layer})
                elif entity.dxftype() == "ARC":
                    arcs.append({
                        "center": list(entity.dxf.center)[:2],
                        "radius": float(entity.dxf.radius),
                        "start_angle": float(entity.dxf.start_angle),
                        "end_angle": float(entity.dxf.end_angle),
                        "layer": entity.dxf.layer
                    })
                # 添加对SPLINE的支持
                elif entity.dxftype() == "SPLINE":
                    # 将样条曲线离散化为多段线
                    try:
                        flattened_spline = entity.flattening(tolerance)  # 使用传入的容差进行离散化
                        points = [[p[0], p[1]] for p in flattened_spline]
                        if len(points) > 1:
                            polylines.append({"points": points, "layer": entity.dxf.layer})
                    except Exception as spline_error:
                        print(f"处理SPLINE实体时出错: {str(spline_error)}", file=sys.stderr)
                        continue
                # 添加对ELLIPSE的支持
                elif entity.dxftype() == "ELLIPSE":
                    try:
                        # 将椭圆离散化为多段线
                        # 使用固定数量的点来近似椭圆
                        num_points = max(int(360 * tolerance), 24)  # 最少24个点以保证形状
                        points = []
                        for i in range(num_points):
                            # 计算椭圆上的点
                            angle = 2 * math.pi * i / num_points
                            # 使用椭圆参数方程计算点
                            center_x = entity.dxf.center[0]
                            center_y = entity.dxf.center[1]
                            # 获取椭圆的主轴和比率
                            major_axis_x = entity.dxf.major_axis[0]
                            major_axis_y = entity.dxf.major_axis[1]
                            ratio = entity.dxf.ratio

                            # 计算椭圆上的点
                            rx = math.sqrt(major_axis_x**2 + major_axis_y**2)
                            ry = rx * ratio
                            rot_angle = math.atan2(major_axis_y, major_axis_x)

                            x = center_x + rx * math.cos(angle) * math.cos(rot_angle) - ry * math.sin(angle) * math.sin(rot_angle)
                            y = center_y + rx * math.cos(angle) * math.sin(rot_angle) + ry * math.sin(angle) * math.cos(rot_angle)

                            points.append([x, y])

                        if len(points) > 1:
                            polylines.append({"points": points, "layer": entity.dxf.layer})
                    except Exception as ellipse_error:
                        print(f"处理ELLIPSE实体时出错: {str(ellipse_error)}", file=sys.stderr)
                        continue
                # 添加对POINT的支持
                elif entity.dxftype() == "POINT":
                    points = [[entity.dxf.location[0], entity.dxf.location[1]]]
                    polylines.append({"points": points, "layer": entity.dxf.layer})
                # 添加对INSERT的支持（块引用展开）
                elif entity.dxftype() == "INSERT":
                    # INSERT是块引用，暂时记录其位置信息，因为块展开比较复杂
                    # 为了可视化目的，我们可以将INSERT的位置作为一个点来表示
                    try:
                        # 获取插入点
                        insert_point = entity.dxf.insert
                        # 创建一个点来表示INSERT的位置
                        points = [[insert_point[0], insert_point[1]]]
                        polylines.append({"points": points, "layer": entity.dxf.layer})
                    except Exception as insert_error:
                        print(f"处理INSERT实体时出错: {str(insert_error)}", file=sys.stderr)
                        continue
                # 添加对HATCH的支持（提取边界）
                elif entity.dxftype() == "HATCH":
                    # 提取填充的边界作为多段线
                    try:
                        paths = entity.paths
                        for path in paths:
                            if hasattr(path, 'type') and path.type == 0:  # 直线路径
                                path_points = []
                                for edge in path.edges:
                                    if hasattr(edge, 'vertices'):
                                        path_points.extend([[v[0], v[1]] for v in edge.vertices])
                                if len(path_points) > 1:
                                    polylines.append({"points": path_points, "layer": entity.dxf.layer})
                            elif hasattr(path, 'type') and path.type == 1:  # 样条路径
                                # 将样条路径离散化
                                if hasattr(path, 'flattening'):
                                    flattened_path = path.flattening(tolerance)
                                    path_points = [[p[0], p[1]] for p in flattened_path]
                                    if len(path_points) > 1:
                                        polylines.append({"points": path_points, "layer": entity.dxf.layer})
                                else:
                                    # 如果没有flattening方法，跳过此路径
                                    continue
                    except Exception as hatch_error:
                        print(f"处理HATCH实体时出错: {str(hatch_error)}", file=sys.stderr)
                        continue
            except Exception as e:
                # 记录单个实体的错误，但继续处理其他实体
                print(f"处理实体时出错: {str(e)}", file=sys.stderr)
                continue

        # 汇总提取的信息
        extracted_data = {
            "metadata": metadata,
            "lines": lines,
            "circles": circles,
            "texts": texts,
            "polylines": polylines,
            "arcs": arcs,
            "statistics": {
                "total_lines": len(lines),
                "total_circles": len(circles),
                "total_texts": len(texts),
                "total_polylines": len(polylines),
                "total_arcs": len(arcs),
                "total_entities": len(lines) + len(circles) + len(texts) + len(polylines) + len(arcs)
            }
        }

        return {"success": True, "data": extracted_data}

    except Exception as e:
        return {"success": False, "error": str(e), "traceback": traceback.format_exc()}


def get_supported_entity_types() -> list:
    """
    返回支持的实体类型列表

    Returns:
        支持的实体类型列表
    """
    return ["LINE", "CIRCLE", "TEXT", "MTEXT", "POLYLINE", "LWPOLYLINE", "ARC", "SPLINE", "ELLIPSE", "POINT", "HATCH", "INSERT"]


def validate_dxf_file(dxf_file_path: str) -> Dict[str, Any]:
    """
    验证DXF文件是否有效
    
    Args:
        dxf_file_path: DXF文件路径
        
    Returns:
        验证结果
    """
    try:
        if not os.path.exists(dxf_file_path):
            return {"valid": False, "error": f"文件不存在: {dxf_file_path}"}
        
        if not dxf_file_path.lower().endswith('.dxf'):
            return {"valid": False, "error": "文件不是DXF格式"}
        
        # 尝试读取文件以验证其有效性
        doc = ezdxf.readfile(dxf_file_path)
        
        return {"valid": True, "info": {
            "dxf_version": doc.dxfversion,
            "units": str(doc.units),
            "filepath": dxf_file_path
        }}
    
    except Exception as e:
        return {"valid": False, "error": str(e)}


def get_dxf_summary(dxf_file_path: str) -> Dict[str, Any]:
    """
    获取DXF文件的摘要信息

    Args:
        dxf_file_path: DXF文件路径

    Returns:
        DXF文件摘要
    """
    result = extract_geometric_info(dxf_file_path)

    if result["success"]:
        data = result["data"]
        return {
            "success": True,
            "summary": {
                "filename": data["metadata"]["filename"],
                "version": data["metadata"]["dxf_version"],
                "units": data["metadata"]["units"],
                "entity_counts": {
                    "lines": data["statistics"]["total_lines"],
                    "circles": data["statistics"]["total_circles"],
                    "texts": data["statistics"]["total_texts"],
                    "polylines": data["statistics"]["total_polylines"],
                    "arcs": data["statistics"]["total_arcs"]
                },
                "total_entities": data["statistics"]["total_entities"]
            }
        }
    else:
        return result


# 为了PyO3兼容性的额外函数
def analyze_dxf_from_bytes(dxf_content: bytes, temp_dir: str = "/tmp") -> Dict[str, Any]:
    """
    从字节内容分析DXF文件

    Args:
        dxf_content: DXF文件的字节内容
        temp_dir: 临时目录路径

    Returns:
        分析结果
    """
    import tempfile

    try:
        # 创建临时文件
        with tempfile.NamedTemporaryFile(mode='wb', suffix='.dxf', delete=False, dir=temp_dir) as tmp_file:
            tmp_file.write(dxf_content)
            temp_path = tmp_file.name

        # 分析临时文件
        result = extract_geometric_info(temp_path)

        # 删除临时文件
        os.unlink(temp_path)

        return result

    except Exception as e:
        return {"success": False, "error": str(e), "traceback": traceback.format_exc()}


if __name__ == "__main__":
    # 示例用法
    import sys
    if len(sys.argv) > 1:
        result = extract_geometric_info(sys.argv[1])
        print(result)
    else:
        print("请提供DXF文件路径作为参数")