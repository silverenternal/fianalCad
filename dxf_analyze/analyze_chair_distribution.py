#!/usr/bin/env python
"""
分析报告厅椅子的分布模式
"""

import ezdxf
import numpy as np
from sklearn.cluster import DBSCAN
from collections import Counter

def analyze_chair_distribution():
    """分析椅子的分布模式"""
    print("=== 报告厅椅子分布分析 ===")
    
    doc = ezdxf.readfile("../dxfs/报告厅3.dxf")
    modelspace = doc.modelspace()
    
    # 收集所有可能的椅子实体（INSERT类型，在家具相关图层）
    chairs = []
    for entity in modelspace:
        if entity.dxftype() == "INSERT":
            layer = entity.dxf.layer
            # 检查是否在家具相关图层
            if any(keyword in layer.upper() for keyword in ["FURN", "FURNITURE", "CHAIR", "SEAT", "家具", "座椅", "MOVING", "MOVE", "LOOSE"]):
                pos = (entity.dxf.insert.x, entity.dxf.insert.y)
                chairs.append({
                    "pos": pos,
                    "layer": layer,
                    "entity": entity
                })
    
    print(f"找到 {len(chairs)} 个潜在椅子实体")
    
    if len(chairs) == 0:
        print("未找到任何椅子实体")
        return
    
    # 提取坐标
    positions = [chair["pos"] for chair in chairs]
    xs = [pos[0] for pos in positions]
    ys = [pos[1] for pos in positions]
    
    print(f"X坐标范围: {min(xs):.2f} ~ {max(xs):.2f}")
    print(f"Y坐标范围: {min(ys):.2f} ~ {max(ys):.2f}")
    
    # 分析X坐标分布（检查行数）
    unique_xs = sorted(list(set(np.round(xs, 1))))
    print(f"X方向独特坐标数（可能的行数）: {len(unique_xs)}")
    
    # 分析Y坐标分布（检查列数）
    unique_ys = sorted(list(set(np.round(ys, 1))))
    print(f"Y方向独特坐标数（可能的列数）: {len(unique_ys)}")
    
    # 计算相邻坐标的间距分布
    if len(unique_xs) > 1:
        x_spacings = np.diff(unique_xs)
        print(f"X方向间距统计: 平均={np.mean(x_spacings):.2f}, 标准差={np.std(x_spacings):.2f}")
        print(f"X方向间距值: {x_spacings[:10]}...")  # 显示前10个值
    
    if len(unique_ys) > 1:
        y_spacings = np.diff(unique_ys)
        print(f"Y方向间距统计: 平均={np.mean(y_spacings):.2f}, 标准差={np.std(y_spacings):.2f}")
        print(f"Y方向间距值: {y_spacings[:10]}...")  # 显示前10个值
    
    # 使用DBSCAN聚类分析分布模式
    if len(positions) > 1:
        X = np.array(positions)
        # 使用较大的eps值来发现更大的聚类
        clustering = DBSCAN(eps=200, min_samples=3).fit(X)
        labels = clustering.labels_
        
        n_clusters = len(set(labels)) - (1 if -1 in labels else 0)
        n_noise = list(labels).count(-1)
        
        print(f"DBSCAN聚类结果: {n_clusters} 个聚类, {n_noise} 个噪声点")
        
        # 分析每个聚类的大小
        cluster_sizes = Counter(labels)
        print("各聚类大小分布:")
        for label, size in sorted(cluster_sizes.items()):
            if label == -1:
                print(f"  噪声点: {size} 个")
            else:
                print(f"  聚类 {label}: {size} 个点")
    
    # 检查是否为弧形分布（扇形排列）
    if len(positions) > 10:
        # 尝试拟合圆弧
        print("\n分析弧形分布...")
        # 计算质心
        centroid_x = np.mean(xs)
        centroid_y = np.mean(ys)
        print(f"质心: ({centroid_x:.2f}, {centroid_y:.2f})")
        
        # 计算每个点到质心的距离
        distances = [np.sqrt((x - centroid_x)**2 + (y - centroid_y)**2) for x, y in positions]
        avg_distance = np.mean(distances)
        std_distance = np.std(distances)
        print(f"平均半径: {avg_distance:.2f}, 半径标准差: {std_distance:.2f}")
        
        # 计算角度
        angles = [np.arctan2(y - centroid_y, x - centroid_x) * 180 / np.pi for x, y in positions]
        angle_range = max(angles) - min(angles)
        print(f"角度范围: {angle_range:.2f}度")
    
    print(f"\n前20个椅子位置:")
    for i, chair in enumerate(chairs[:20]):
        print(f"  {i+1}: 位置{chair['pos']}, 图层'{chair['layer']}'")

if __name__ == "__main__":
    analyze_chair_distribution()