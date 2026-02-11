#!/usr/bin/env python3
"""
测试INSERT实体处理的脚本
"""

import sys
import os

# 添加项目路径
script_dir = os.path.dirname(os.path.abspath(__file__))
dxf_analyze_dir = os.path.join(script_dir, 'dxf_analyze')
sys.path.insert(0, dxf_analyze_dir)

import dxf_analysis

def test_dxf_file():
    dxf_file_path = r'dxfs\报告厅3.dxf'
    
    print(f"正在分析文件: {dxf_file_path}")
    
    # 提取几何信息
    result = dxf_analysis.extract_geometric_info(dxf_file_path)
    
    if result["success"]:
        data = result["data"]
        stats = data["statistics"]
        
        print("\n解析结果统计:")
        print(f"线条数量: {stats['total_lines']}")
        print(f"圆形数量: {stats['total_circles']}")
        print(f"文本数量: {stats['total_texts']}")
        print(f"多段线数量: {stats['total_polylines']}")
        print(f"圆弧数量: {stats['total_arcs']}")
        print(f"总实体数量: {stats['total_entities']}")
        
        print(f"\n元数据:")
        print(f"DXF版本: {data['metadata']['dxf_version']}")
        print(f"单位: {data['metadata']['units']}")
        
        # 检查各种实体是否存在
        print(f"\n各实体类型详情:")
        print(f"Lines: {len(data.get('lines', []))}")
        print(f"Circles: {len(data.get('circles', []))}")
        print(f"Texts: {len(data.get('texts', []))}")
        print(f"Polylines: {len(data.get('polylines', []))}")
        print(f"Arcs: {len(data.get('arcs', []))}")
        print(f"Points: {len(data.get('points', []))}")
        print(f"Splines: {len(data.get('splines', []))}")
        print(f"Ellipses: {len(data.get('ellipses', []))}")
        print(f"Hatches: {len(data.get('hatches', []))}")
        
    else:
        print(f"解析失败: {result['error']}")

if __name__ == "__main__":
    test_dxf_file()