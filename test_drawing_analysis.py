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
    print(f"Testing DXF file: {dxf_file_path}")
    
    if not os.path.exists(dxf_file_path):
        print(f"Error: File does not exist {dxf_file_path}")
        return False
    
    try:
        # 构建命令
        python_exe = r"C:\Users\31472\IdeaProjects\finalCAD\dxf_analyze\.venv\Scripts\python.exe"
        script_path = r"C:\Users\31472\IdeaProjects\finalCAD\dxf_analyze\dxf_process_script.py"
        
        cmd = [python_exe, script_path, dxf_file_path, "--operation", "analyze"]
        result = subprocess.run(cmd, capture_output=True, text=True, cwd=os.getcwd())
        
        if result.returncode != 0:
            print(f"Error: Command execution failed")
            print(f"stderr: {result.stderr}")
            return False
            
        # 解析结果
        try:
            data = json.loads(result.stdout)
            if data.get("success"):
                print("SUCCESS: DXF analysis completed")
                d = data["data"]
                stats = d["statistics"]
                print(f"  - Filename: {d['metadata']['filename']}")
                print(f"  - Total entities: {stats['total_entities']}")
                print(f"  - Lines: {stats['total_lines']}")
                print(f"  - Circles: {stats['total_circles']}")
                print(f"  - Texts: {stats['total_texts']}")
                print(f"  - Polylines: {stats['total_polylines']}")
                print(f"  - Arcs: {stats['total_arcs']}")
                return True
            else:
                print(f"Error: Analysis failed - {data.get('error', 'Unknown error')}")
                return False
        except json.JSONDecodeError as e:
            print(f"Error: Could not parse JSON output - {e}")
            print(f"Output: {result.stdout}")
            return False
            
    except Exception as e:
        print(f"Error: {str(e)}")
        return False

def test_pdf_analysis(pdf_file_path):
    """测试PDF文件分析"""
    print(f"Testing PDF file: {pdf_file_path}")
    
    if not os.path.exists(pdf_file_path):
        print(f"Warning: PDF file does not exist {pdf_file_path}, skipping test")
        return True  # Skip rather than fail
    
    try:
        # 构建命令
        python_exe = r"C:\Users\31472\IdeaProjects\finalCAD\dxf_analyze\.venv\Scripts\python.exe"
        script_path = r"C:\Users\31472\IdeaProjects\finalCAD\dxf_analyze\dxf_process_script.py"
        
        cmd = [python_exe, script_path, pdf_file_path, "--operation", "analyze"]
        result = subprocess.run(cmd, capture_output=True, text=True, cwd=os.getcwd())
        
        if result.returncode != 0:
            print(f"Error: Command execution failed")
            print(f"stderr: {result.stderr}")
            return False
            
        # 解析结果
        try:
            data = json.loads(result.stdout)
            if data.get("success"):
                print("SUCCESS: PDF analysis completed")
                d = data["data"]
                stats = d["statistics"]
                print(f"  - Filename: {d['metadata']['filename']}")
                print(f"  - Total entities: {stats['total_entities']}")
                print(f"  - Lines: {stats['total_lines']}")
                print(f"  - Circles: {stats['total_circles']}")
                print(f"  - Texts: {stats['total_texts']}")
                print(f"  - Polylines: {stats['total_polylines']}")
                print(f"  - Arcs: {stats['total_arcs']}")
                return True
            else:
                print(f"Error: Analysis failed - {data.get('error', 'Unknown error')}")
                return False
        except json.JSONDecodeError as e:
            print(f"Error: Could not parse JSON output - {e}")
            print(f"Output: {result.stdout}")
            return False
            
    except Exception as e:
        print(f"Error: {str(e)}")
        return False

def main():
    print("Starting drawing analysis test...")
    
    # 测试DXF文件
    dxf_test_file = r"C:\Users\31472\IdeaProjects\finalCAD\dxf_analyze\test_chairs.dxf"
    dxf_success = test_dxf_analysis(dxf_test_file)
    
    # 测试PDF文件（如果存在）
    pdf_test_file = r"C:\Users\31472\IdeaProjects\finalCAD\examples\sample.pdf"
    pdf_success = test_pdf_analysis(pdf_test_file)
    
    print("\nTest Summary:")
    print(f"DXF Test: {'PASS' if dxf_success else 'FAIL'}")
    print(f"PDF Test: {'PASS' if pdf_success else 'FAIL (file may not exist)'}")
    
    if dxf_success:
        print("\nDXF analysis is working correctly!")
    else:
        print("\nDXF analysis has issues, please check the implementation.")

if __name__ == "__main__":
    main()