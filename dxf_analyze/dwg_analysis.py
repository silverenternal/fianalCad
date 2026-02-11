"""
DWG分析模块，用于从DWG文件中提取几何信息
通过将DWG转换为DXF后使用现有的DXF分析功能
"""

import os
import sys
import tempfile
import traceback
from typing import Dict, Any

def extract_geometric_info(dwg_file_path: str) -> Dict[str, Any]:
    """
    从DWG文件中提取几何信息
    
    Args:
        dwg_file_path: DWG文件路径
    
    Returns:
        包含几何信息的字典
    """
    try:
        # 检查文件是否存在
        if not os.path.exists(dwg_file_path):
            return {"success": False, "error": f"File does not exist: {dwg_file_path}"}
        
        # 检查是否为DWG文件
        if not dwg_file_path.lower().endswith('.dwg'):
            return {"success": False, "error": "File is not a DWG"}
        
        # 尝试导入必要的库
        try:
            import ezdxf
            from ezdxf import recover
        except ImportError:
            return {"success": False, "error": "ezdxf is not installed. Install with: pip install ezdxf"}
        
        try:
            # 尝试直接读取DWG文件（如果ezdxf支持）
            try:
                doc = ezdxf.readfile(dwg_file_path)
            except:
                # 如果直接读取失败，尝试恢复模式
                doc, auditor = recover.readfile(dwg_file_path)
                if auditor.has_errors:
                    print(f"Auditor found {len(auditor.errors)} errors in {dwg_file_path}", file=sys.stderr)
            
            # 将DWG文档临时保存为DXF格式，然后使用现有的DXF分析功能
            with tempfile.NamedTemporaryFile(mode='w', suffix='.dxf', delete=False) as temp_dxf:
                temp_dxf_path = temp_dxf.name
                
            # 将DWG内容写入临时DXF文件
            doc.saveas(temp_dxf_path)
            
            # 现在使用现有的DXF分析功能
            import dxf_analysis
            result = dxf_analysis.extract_dxf_info(temp_dxf_path)
            
            # 清理临时文件
            os.unlink(temp_dxf_path)
            
            return result
        
        except Exception as e:
            return {"success": False, "error": str(e), "traceback": traceback.format_exc()}
    
    except Exception as e:
        return {"success": False, "error": str(e), "traceback": traceback.format_exc()}


def validate_file(dwg_file_path: str) -> Dict[str, Any]:
    """
    验证DWG文件是否有效
    
    Args:
        dwg_file_path: DWG文件路径
    
    Returns:
        验证结果
    """
    try:
        if not os.path.exists(dwg_file_path):
            return {"valid": False, "error": f"File does not exist: {dwg_file_path}"}

        if not dwg_file_path.lower().endswith('.dwg'):
            return {"valid": False, "error": "File is not in DWG format"}

        try:
            import ezdxf
            from ezdxf import recover
        except ImportError:
            return {"valid": False, "error": "ezdxf is not installed"}

        # 尝试打开DWG文件以验证其有效性
        try:
            # 尝试直接读取
            doc = ezdxf.readfile(dwg_file_path)
        except:
            # 如果直接读取失败，尝试恢复模式
            try:
                doc, auditor = recover.readfile(dwg_file_path)
            except:
                return {"valid": False, "error": "Unable to read DWG file even in recovery mode"}

        info = {
            "format": "DWG",
            "filename": os.path.basename(dwg_file_path),
            "version": doc.dxfversion,
            "units": str(doc.units)
        }

        return {"valid": True, "info": info}

    except Exception as e:
        return {"valid": False, "error": str(e)}


def get_file_summary(dwg_file_path: str) -> Dict[str, Any]:
    """
    获取DWG文件的摘要信息
    
    Args:
        dwg_file_path: DWG文件路径
    
    Returns:
        DWG文件摘要
    """
    result = extract_geometric_info(dwg_file_path)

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


if __name__ == "__main__":
    # 示例用法
    import sys
    if len(sys.argv) > 1:
        result = extract_geometric_info(sys.argv[1])
        print(json.dumps(result, ensure_ascii=False, indent=2))
    else:
        print("Please provide a DWG file path as an argument")