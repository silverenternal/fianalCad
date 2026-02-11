#!/usr/bin/env python3
"""
分析DXF文件中的实体类型
"""

def analyze_dxf_entities(file_path):
    with open(file_path, 'r', encoding='utf-8') as f:
        lines = f.readlines()
    
    # 实体类型计数
    entity_counts = {}
    
    i = 0
    while i < len(lines):
        line = lines[i].strip()
        
        # 查找实体开始标记 (0)
        if line == '0':
            if i + 1 < len(lines):
                entity_type = lines[i + 1].strip()
                
                # 只统计实体类型，跳过其他组码
                if entity_type in ['LINE', 'CIRCLE', 'POINT', 'LWPOLYLINE', 'POLYLINE', 'ARC', 'HATCH', 'INSERT', 'TEXT', 'SPLINE', 'ELLIPSE']:
                    entity_counts[entity_type] = entity_counts.get(entity_type, 0) + 1
                    
                    # 跳过当前实体直到遇到下一个0或文件结束
                    i += 2
                    while i < len(lines):
                        next_line = lines[i].strip()
                        if next_line == '0':
                            break
                        i += 1
                    continue
        
        i += 1
    
    return entity_counts

if __name__ == "__main__":
    file_path = r'C:\Users\31472\IdeaProjects\finalCAD\dxfs\会议室1.dxf'
    counts = analyze_dxf_entities(file_path)
    
    print("DXF文件中的实体类型统计:")
    for entity_type, count in sorted(counts.items()):
        print(f"{entity_type}: {count}")
    
    total = sum(counts.values())
    print(f"\n总计实体数: {total}")