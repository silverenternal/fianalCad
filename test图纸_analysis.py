#!/usr/bin/env python3
"""
测试脚本，用于验证图纸分析功能
"""

import os
import sys
import json
import subprocess

def test_dxf_analysis(dxf_file_path):
    """测试DXF文件分析"""
    print(f"正在测试DXF文件: {dxf_file_path}")
    
    if not os.path.exists(dxf_file_path):
        print(f"错误: 文件不存在 {dxf_file_path}")
        return False
    
    try:
        # 构建命令
        python_exe = r"C:\Users\31472\IdeaProjects\finalCAD\dxf_analyze\.venv\Scripts\python.exe"
        script_path = r"C:\Users\31472\IdeaProjects\finalCAD\dxf_analyze\dxf_process_script.py"
        
        cmd = [python_exe, script_path, dxf_file_path, "--operation", "analyze"]
        result = subprocess.run(cmd, capture_output=True, text=True, cwd=os.getcwd())
        
        if result.returncode != 0:
            print(f"错误: 命令执行失败")
            print(f"stderr: {result.stderr}")
            return False
            
        # 解析结果
        try:
            data = json.loads(result.stdout)
            if data.get("success"):
                print("✓ DXF分析成功")
                d = data["data"]
                stats = d["statistics"]
                print(f"  - 文件名: {d['metadata']['filename']}")
                print(f"  - 总实体数: {stats['total_entities']}")
                print(f"  - 线条: {stats['total_lines']}")
                print(f"  - 圆形: {stats['total_circles']}")
                print(f"  - 文本: {stats['total_texts']}")
                print(f"  - 多段线: {stats['total_polylines']}")
                print(f"  - 圆弧: {stats['total_arcs']}")
                return True
            else:
                print(f"错误: 分析失败 - {data.get('error', 'Unknown error')}")
                return False
        except json.JSONDecodeError as e:
            print(f"错误: 无法解析JSON输出 - {e}")
            print(f"输出: {result.stdout}")
            return False
            
    except Exception as e:
        print(f"错误: {str(e)}")
        return False

def test_pdf_analysis(pdf_file_path):
    """测试PDF文件分析"""
    print(f"正在测试PDF文件: {pdf_file_path}")
    
    if not os.path.exists(pdf_file_path):
        print(f"警告: PDF文件不存在 {pdf_file_path}，跳过测试")
        return True  # 跳过而不是失败
    
    try:
        # 构建命令
        python_exe = r"C:\Users\31472\IdeaProjects\finalCAD\dxf_analyze\.venv\Scripts\python.exe"
        script_path = r"C:\Users\31472\IdeaProjects\finalCAD\dxf_analyze\dxf_process_script.py"
        
        cmd = [python_exe, script_path, pdf_file_path, "--operation", "analyze"]
        result = subprocess.run(cmd, capture_output=True, text=True, cwd=os.getcwd())
        
        if result.returncode != 0:
            print(f"错误: 命令执行失败")
            print(f"stderr: {result.stderr}")
            return False
            
        # 解析结果
        try:
            data = json.loads(result.stdout)
            if data.get("success"):
                print("✓ PDF分析成功")
                d = data["data"]
                stats = d["statistics"]
                print(f"  - 文件名: {d['metadata']['filename']}")
                print(f"  - 总实体数: {stats['total_entities']}")
                print(f"  - 线条: {stats['total_lines']}")
                print(f"  - 圆形: {stats['total_circles']}")
                print(f"  - 文本: {stats['total_texts']}")
                print(f"  - 多段线: {stats['total_polylines']}")
                print(f"  - 圆弧: {stats['total_arcs']}")
                return True
            else:
                print(f"错误: 分析失败 - {data.get('error', 'Unknown error')}")
                return False
        except json.JSONDecodeError as e:
            print(f"错误: 无法解析JSON输出 - {e}")
            print(f"输出: {result.stdout}")
            return False
            
    except Exception as e:
        print(f"错误: {str(e)}")
        return False

def main():
    print("开始测试图纸分析功能...")
    
    # 测试DXF文件
    dxf_test_file = r"C:\Users\31472\IdeaProjects\finalCAD\dxf_analyze\test_chairs.dxf"
    dxf_success = test_dxf_analysis(dxf_test_file)
    
    # 测试PDF文件（如果存在）
    pdf_test_file = r"C:\Users\31472\IdeaProjects\finalCAD\examples\sample.pdf"
    pdf_success = test_pdf_analysis(pdf_test_file)
    
    print("\n测试总结:")
    print(f"DXF测试: {'✓ 通过' if dxf_success else '✗ 失败'}")
    print(f"PDF测试: {'✓ 通过' if pdf_success else '✗ 失败 (文件可能不存在)'}")
    
    if dxf_success:
        print("\nDXF分析功能正常工作！")
    else:
        print("\nDXF分析功能存在问题，请检查实现。")

if __name__ == "__main__":
    main()