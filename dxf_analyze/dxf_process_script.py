#!/usr/bin/env python3
"""
图纸分析脚本，用于从DXF/PDF/DWG文件中提取几何信息并输出JSON格式
"""

import sys
import json
import os
import argparse
import math

# 添加项目路径
script_dir = os.path.dirname(os.path.abspath(__file__))
project_dir = os.path.join(script_dir, '..')
dxf_analyze_dir = os.path.join(project_dir, 'dxf_analyze')

sys.path.insert(0, project_dir)
sys.path.insert(0, dxf_analyze_dir)

def discretize_arc_to_polyline(center_x, center_y, radius, start_angle_deg, end_angle_deg, tolerance=0.1):
    """
    将圆弧离散化为多段线

    Args:
        center_x, center_y: 圆弧中心坐标
        radius: 半径
        start_angle_deg: 起始角度（度）
        end_angle_deg: 结束角度（度）
        tolerance: 离散化容差

    Returns:
        点列表
    """
    import math

    # 将角度转换为弧度
    start_rad = math.radians(start_angle_deg)
    end_rad = math.radians(end_angle_deg)

    # 确保结束角度大于起始角度
    if end_rad < start_rad:
        end_rad += 2 * math.pi

    # 计算弦长对应的中心角
    # 使用容差来确定需要多少个点
    angle_step = 2 * math.acos(1 - tolerance / radius) if radius > tolerance else math.pi / 18  # 默认每10度一个点

    points = []
    current_angle = start_rad

    while current_angle <= end_rad:
        x = center_x + radius * math.cos(current_angle)
        y = center_y + radius * math.sin(current_angle)
        points.append([x, y])
        current_angle += angle_step

        # 确保最后一个点是结束点
        if current_angle > end_rad:
            x = center_x + radius * math.cos(end_rad)
            y = center_y + radius * math.sin(end_rad)
            points.append([x, y])

    return points

def discretize_spline_to_polyline(spline, tolerance=0.1):
    """
    将样条曲线离散化为多段线
    """
    try:
        flattened_spline = spline.flattening(tolerance)
        points = [[p[0], p[1]] for p in flattened_spline]
        return points
    except Exception:
        # 如果无法离散化，则使用较少的点
        try:
            points = []
            num_points = max(int(spline.dxf.degree * 10), 10)  # 基于样条度数估算点数
            for i in range(num_points + 1):
                t = i / num_points
                point = spline.point(t)
                points.append([float(point[0]), float(point[1])])
            return points
        except:
            return []

def main():
    parser = argparse.ArgumentParser(description='图纸 Analysis Tool')
    parser.add_argument('input_file', help='Input DXF/PDF/DWG file path')
    parser.add_argument('--operation', choices=['analyze', 'validate', 'summary'],
                       default='analyze', help='Operation to perform')
    parser.add_argument('--tolerance', type=float, default=0.1,
                       help='Tolerance for discretizing curves (default: 0.1)')
    parser.add_argument('--filter-layers', nargs='+', default=[],
                       help='Only process specified layers')

    args = parser.parse_args()

    try:
        # 根据文件扩展名导入相应的分析模块
        file_ext = os.path.splitext(args.input_file)[1].lower()

        if file_ext == '.dxf':
            import dxf_analysis
            result = dxf_analysis.extract_geometric_info(args.input_file)
        elif file_ext == '.pdf':
            import pdf_analysis
            result = pdf_analysis.extract_geometric_info(args.input_file)
        elif file_ext == '.dwg':
            import dwg_analysis
            result = dwg_analysis.extract_geometric_info(args.input_file)
        else:
            raise ValueError(f"Unsupported file format: {file_ext}. Supported formats: DXF, PDF, DWG")

        # 如果操作是analyze且结果成功，可能需要进一步处理
        if args.operation == 'analyze' and result.get("success"):
            data = result.get("data", {})

            # 如果指定了图层过滤器，则只保留指定图层的实体
            if args.filter_layers:
                filtered_lines = [line for line in data.get("lines", []) if line.get("layer") in args.filter_layers]
                filtered_circles = [circle for circle in data.get("circles", []) if circle.get("layer") in args.filter_layers]
                filtered_texts = [text for text in data.get("texts", []) if text.get("layer") in args.filter_layers]
                filtered_polylines = [polyline for polyline in data.get("polylines", []) if polyline.get("layer") in args.filter_layers]
                filtered_arcs = [arc for arc in data.get("arcs", []) if arc.get("layer") in args.filter_layers]

                data["lines"] = filtered_lines
                data["circles"] = filtered_circles
                data["texts"] = filtered_texts
                data["polylines"] = filtered_polylines
                data["arcs"] = filtered_arcs

                # 更新统计数据
                stats = data["statistics"]
                stats["total_lines"] = len(filtered_lines)
                stats["total_circles"] = len(filtered_circles)
                stats["total_texts"] = len(filtered_texts)
                stats["total_polylines"] = len(filtered_polylines)
                stats["total_arcs"] = len(filtered_arcs)
                stats["total_entities"] = sum([
                    stats["total_lines"],
                    stats["total_circles"],
                    stats["total_texts"],
                    stats["total_polylines"],
                    stats["total_arcs"]
                ])

            # 根据容差设置离散化曲线
            if hasattr(args, 'tolerance') and args.tolerance != 0.1:
                # 这里可以添加根据容差重新处理几何实体的逻辑
                pass

            result["data"] = data

        elif args.operation == 'validate':
            if file_ext == '.dxf':
                import dxf_analysis
                result = dxf_analysis.validate_dxf_file(args.input_file)
            elif file_ext == '.pdf':
                import pdf_analysis
                result = pdf_analysis.validate_file(args.input_file)
            elif file_ext == '.dwg':
                import dwg_analysis
                result = dwg_analysis.validate_file(args.input_file)
        elif args.operation == 'summary':
            if file_ext == '.dxf':
                import dxf_analysis
                result = dxf_analysis.get_dxf_summary(args.input_file)
            elif file_ext == '.pdf':
                import pdf_analysis
                result = pdf_analysis.get_file_summary(args.input_file)
            elif file_ext == '.dwg':
                import dwg_analysis
                result = dwg_analysis.get_file_summary(args.input_file)

        # 输出JSON结果
        print(json.dumps(result, ensure_ascii=False, indent=2))

    except Exception as e:
        # 确保即使在sys不可用的情况下也能输出错误
        try:
            import traceback
            error_result = {
                "success": False,
                "error": str(e),
                "traceback": traceback.format_exc()
            }
        except:
            # 如果traceback也不可用，至少输出基本错误信息
            error_result = {
                "success": False,
                "error": str(e),
                "traceback": "Could not format traceback"
            }
        print(json.dumps(error_result, ensure_ascii=False, indent=2))
        # 尝试退出，如果sys不可用则跳过
        try:
            sys.exit(1)
        except:
            pass  # 如果sys.exit不可用，简单地继续执行

if __name__ == "__main__":
    main()