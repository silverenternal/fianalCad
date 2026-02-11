#!/usr/bin/env python
"""
分析DXF文件中的所有实体
"""

import ezdxf
import sys

def analyze_dxf_entities(filename):
    """分析DXF文件中的所有实体"""
    doc = ezdxf.readfile(filename)
    modelspace = doc.modelspace()
    
    print("=== DXF文件实体分析 ===")
    print(f"文件: {filename}")
    print(f"DXF版本: {doc.dxfversion}")
    print()
    
    circles = []
    lines = []
    texts = []
    other_entities = []
    
    for entity in modelspace:
        if entity.dxftype() == "CIRCLE":
            circles.append({
                "center": (entity.dxf.center.x, entity.dxf.center.y),
                "radius": entity.dxf.radius,
                "layer": entity.dxf.layer
            })
        elif entity.dxftype() == "LINE":
            lines.append({
                "start": (entity.dxf.start.x, entity.dxf.start.y),
                "end": (entity.dxf.end.x, entity.dxf.end.y),
                "layer": entity.dxf.layer
            })
        elif entity.dxftype() == "TEXT":
            texts.append({
                "insert": (entity.dxf.insert.x, entity.dxf.insert.y),
                "text": entity.dxf.text,
                "layer": entity.dxf.layer
            })
        else:
            other_entities.append({
                "type": entity.dxftype(),
                "layer": entity.dxf.layer,
                "center": (entity.dxf.center.x if hasattr(entity.dxf, 'center') else None,
                          entity.dxf.center.y if hasattr(entity.dxf, 'center') else None) if hasattr(entity.dxf, 'center') else None
            })
    
    print(f"圆形实体数量: {len(circles)}")
    for i, circle in enumerate(circles):
        print(f"  圆形{i+1}: 位置={circle['center']}, 半径={circle['radius']}, 图层='{circle['layer']}'")
    
    print(f"\n直线实体数量: {len(lines)}")
    for i, line in enumerate(lines):
        print(f"  直线{i+1}: 起点={line['start']}, 终点={line['end']}, 图层='{line['layer']}'")
    
    print(f"\n文本实体数量: {len(texts)}")
    for i, text in enumerate(texts):
        print(f"  文本{i+1}: 位置={text['insert']}, 内容='{text['text']}', 图层='{text['layer']}'")
    
    print(f"\n其他实体数量: {len(other_entities)}")
    for i, other in enumerate(other_entities):
        print(f"  其他{i+1}: 类型={other['type']}, 图层='{other['layer']}', 位置={other['center']}")
    
    print(f"\n总计实体数量: {len(circles) + len(lines) + len(texts) + len(other_entities)}")
    
    # 按图层统计
    layers = {}
    for entity in modelspace:
        layer = entity.dxf.layer
        if layer not in layers:
            layers[layer] = 0
        layers[layer] += 1
    
    print(f"\n按图层统计:")
    for layer, count in layers.items():
        print(f"  '{layer}' 图层: {count} 个实体")

if __name__ == "__main__":
    if len(sys.argv) > 1:
        analyze_dxf_entities(sys.argv[1])
    else:
        analyze_dxf_entities("test_chairs.dxf")