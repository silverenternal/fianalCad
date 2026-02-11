#!/usr/bin/env python
"""
创建一个简单的测试DXF文件，包含一些椅子的模拟数据
"""

import ezdxf
from ezdxf import units

# 创建一个新的DXF文档
doc = ezdxf.new(dxfversion='R2010')
doc.units = units.MM  # 设置单位为毫米

# 获取模型空间
msp = doc.modelspace()

# 添加一些模拟的椅子（圆形实体）
# 矩形阵列的椅子
for i in range(5):
    for j in range(4):
        # 在FURN图层上创建圆形（代表椅子）
        msp.add_circle(center=(i * 100, j * 100), radius=10, dxfattribs={'layer': 'FURN-CHAIRS'})

# 添加一些单独的圆形（应该被识别为误判并过滤掉）
msp.add_circle(center=(1000, 1000), radius=12, dxfattribs={'layer': 'MISC'})
msp.add_circle(center=(1050, 1050), radius=10, dxfattribs={'layer': 'MISC'})

# 添加一些设备圆形（应该被排除规则过滤）
for i in range(3):
    msp.add_circle(center=(500 + i*50, 500), radius=8, dxfattribs={'layer': 'ELECTRICAL-EQUIPMENT'})

# 添加一些线性阵列的椅子
for i in range(6):
    msp.add_circle(center=(i * 80, 500), radius=11, dxfattribs={'layer': 'FURN-SEATING'})

# 保存DXF文件
doc.saveas('test_chairs.dxf')
print("测试DXF文件 'test_chairs.dxf' 已创建")