#!/usr/bin/env python
# -*- coding: utf-8 -*-
"""
测试Python高级座位识别功能
"""

import sys
import os
sys.path.insert(0, os.path.join(os.path.dirname(__file__), "dxf_analyze"))

def test_python_advanced_recognition():
    """测试Python高级座位识别功能"""
    print("开始测试Python高级座位识别功能...")

    try:
        from dxf_analyze.advanced_seating_recognition import AdvancedSeatingRecognizer
        print("[OK] 成功导入AdvancedSeatingRecognizer")

        # 创建识别器实例
        recognizer = AdvancedSeatingRecognizer()
        print("[OK] 成功创建识别器实例")

        # 测试配置参数
        print(u"  - 椅子半径范围: {}".format(recognizer.CHAIR_RADIUS_RANGE))
        print(u"  - 阵列最小数量: {}".format(recognizer.ARRAY_MIN_COUNT))
        print(u"  - 阵列间距标准差: {}".format(recognizer.ARRAY_SPACING_STD))

        # 尝试识别测试文件
        test_dxf_path = "dxf_analyze/test_chairs.dxf"  # 使用我们创建的测试文件
        if os.path.exists(test_dxf_path):
            print(u"  - 开始识别文件: {}".format(test_dxf_path))
            result = recognizer.auto_identify_chairs(test_dxf_path)
            print(u"  - 识别完成，结果: {}".format(result))
        else:
            print(u"  - 测试文件不存在: {}".format(test_dxf_path))

    except ImportError as e:
        print(u"[ERROR] 导入失败: {}".format(e))
        return False
    except Exception as e:
        print(u"[ERROR] 执行失败: {}".format(e))
        import traceback
        traceback.print_exc()
        return False

    print("[OK] Python高级座位识别功能测试完成")
    return True

if __name__ == "__main__":
    test_python_advanced_recognition()