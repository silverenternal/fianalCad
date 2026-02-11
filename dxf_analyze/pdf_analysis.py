"""
PDF分析模块，用于从PDF文件中提取几何信息
"""

import os
import sys
import traceback
from typing import Dict, Any, List, Tuple
import math

def extract_geometric_info(pdf_file_path: str) -> Dict[str, Any]:
    """
    从PDF文件中提取几何信息

    Args:
        pdf_file_path: PDF文件路径

    Returns:
        包含几何信息的字典
    """
    try:
        # 检查文件是否存在
        if not os.path.exists(pdf_file_path):
            return {"success": False, "error": f"File does not exist: {pdf_file_path}"}

        # 检查是否为PDF文件
        if not pdf_file_path.lower().endswith('.pdf'):
            return {"success": False, "error": "File is not a PDF"}

        # 尝试导入必要的库
        try:
            import fitz  # PyMuPDF
        except ImportError:
            return {"success": False, "error": "PyMuPDF (fitz) is not installed. Install with: pip install PyMuPDF"}

        try:
            # 打开PDF文档
            doc = fitz.open(pdf_file_path)

            # 检查是否为图片型PDF（如果矢量内容很少）
            is_image_based = is_pdf_image_based(doc)

            # 提取元数据
            metadata = {
                "format": "PDF",
                "filename": os.path.basename(pdf_file_path),
                "page_count": len(doc),
                "creation_date": doc.metadata.get("creationDate", ""),
                "producer": doc.metadata.get("producer", ""),
                "is_image_based": is_image_based
            }

            # 初始化几何实体列表
            lines = []
            circles = []
            texts = []
            polylines = []
            arcs = []

            # 遍历每一页
            for page_num in range(len(doc)):
                page = doc[page_num]

                if is_image_based:
                    # 对于图片型PDF，尝试OCR和图像处理
                    image_entities = extract_entities_from_image_pdf(page, page_num)
                    lines.extend(image_entities.get("lines", []))
                    circles.extend(image_entities.get("circles", []))
                    texts.extend(image_entities.get("texts", []))
                    polylines.extend(image_entities.get("polylines", []))
                    arcs.extend(image_entities.get("arcs", []))
                else:
                    # 提取文本
                    text_instances = page.get_text("dict")
                    for block in text_instances.get("blocks", []):
                        if "lines" in block:
                            for line in block["lines"]:
                                for span in line["spans"]:
                                    texts.append({
                                        "content": span["text"],
                                        "insert": [span["bbox"][0], span["bbox"][1]],  # 左上角坐标
                                        "layer": f"Page_{page_num}",
                                        "font": span["font"],
                                        "size": span["size"]
                                    })

                    # 提取矢量图形（形状）
                    shapes = page.get_cdrawings()
                    for shape in shapes:
                        for item in shape:
                            # 解析不同的图形元素
                            if item[0] == 'c':  # 画布操作
                                # 处理线条、圆弧等
                                for op in item[1:]:
                                    if op[0] == 'l':  # 线条
                                        # op[1] 是起点，op[2] 是终点
                                        if len(op) >= 3:
                                            start_point = op[1]
                                            end_point = op[2]
                                            lines.append({
                                                "start": [float(start_point[0]), float(start_point[1])],
                                                "end": [float(end_point[0]), float(end_point[1])],
                                                "layer": f"Page_{page_num}",
                                                "stroke_width": op[3] if len(op) > 3 else 1.0
                                            })
                                    elif op[0] == 'c':  # 曲线（贝塞尔曲线）
                                        # 对于贝塞尔曲线，我们可以将其离散化为多个线段
                                        if len(op) >= 5:  # 起点、两个控制点、终点
                                            curve_points = discretize_bezier_curve(op[1], op[2], op[3], op[4])
                                            polylines.append({
                                                "points": curve_points,
                                                "layer": f"Page_{page_num}"
                                            })

                            elif item[0] == 'ell':  # 椭圆/圆
                                # item[1] 是椭圆的边界框
                                bbox = item[1]
                                center_x = (bbox[0] + bbox[2]) / 2
                                center_y = (bbox[1] + bbox[3]) / 2
                                radius_x = abs(bbox[2] - bbox[0]) / 2
                                radius_y = abs(bbox[3] - bbox[1]) / 2

                                # 如果是圆形（近似），添加到圆形列表
                                if abs(radius_x - radius_y) < 1.0:  # 允许1像素的误差
                                    circles.append({
                                        "center": [center_x, center_y],
                                        "radius": radius_x,
                                        "layer": f"Page_{page_num}"
                                    })
                                else:
                                    # 椭圆可以看作特殊的圆弧序列
                                    ellipse_points = discretize_ellipse(center_x, center_y, radius_x, radius_y)
                                    polylines.append({
                                        "points": ellipse_points,
                                        "layer": f"Page_{page_num}"
                                    })

            # 关闭文档
            doc.close()

            # 计算统计信息
            statistics = {
                "total_lines": len(lines),
                "total_circles": len(circles),
                "total_texts": len(texts),
                "total_polylines": len(polylines),
                "total_arcs": len(arcs),
                "total_entities": len(lines) + len(circles) + len(texts) + len(polylines) + len(arcs)
            }

            # 汇总提取的信息
            extracted_data = {
                "metadata": metadata,
                "lines": lines,
                "circles": circles,
                "texts": texts,
                "polylines": polylines,
                "arcs": arcs,
                "statistics": statistics
            }

            return {"success": True, "data": extracted_data}

        except Exception as e:
            return {"success": False, "error": str(e), "traceback": traceback.format_exc()}

    except Exception as e:
        return {"success": False, "error": str(e), "traceback": traceback.format_exc()}


def is_pdf_image_based(doc) -> bool:
    """
    检查PDF是否为图片型PDF

    Args:
        doc: PyMuPDF文档对象

    Returns:
        是否为图片型PDF
    """
    # 检查第一页的内容
    if len(doc) == 0:
        return False

    page = doc[0]

    # 获取页面上的文本数量
    text = page.get_text()
    text_length = len(text.strip())

    # 获取页面上的图像数量
    image_list = page.get_images()
    image_count = len(image_list)

    # 获取矢量图形数量
    shapes = page.get_cdrawings()
    vector_count = len(shapes)

    # 如果文本很少但有很多图像，则很可能是图片型PDF
    return text_length < 100 and image_count > 0 and vector_count < 5


def extract_entities_from_image_pdf(page, page_num: int) -> Dict[str, Any]:
    """
    从图片型PDF页面中提取实体（使用OCR和图像处理）

    Args:
        page: PyMuPDF页面对象
        page_num: 页面编号

    Returns:
        包含提取实体的字典
    """
    lines = []
    circles = []
    texts = []
    polylines = []
    arcs = []

    try:
        # 尝试使用PyMuPDF的OCR功能
        import fitz

        # 获取页面的文本块（使用OCR）
        blocks = page.get_text("dict", flags=fitz.TEXTFLAGS_TEXT)

        for block in blocks.get("blocks", []):
            if "lines" in block:
                for line in block["lines"]:
                    for span in line["spans"]:
                        texts.append({
                            "content": span["text"],
                            "insert": [span["bbox"][0], span["bbox"][1]],  # 左上角坐标
                            "layer": f"Page_{page_num}_OCR",
                            "font": span["font"],
                            "size": span["size"]
                        })

        # 尝试提取图像
        image_list = page.get_images()
        for img_index, img in enumerate(image_list):
            # 获取图像的bbox
            xref = img[0]
            pix = fitz.Pixmap(doc, xref)

            # 如果Pixmap有bbox属性，添加为矩形或多段线
            if hasattr(pix, 'irect'):
                bbox = pix.irect
                # 将图像边界作为多段线添加
                polylines.append({
                    "points": [
                        [bbox.x0, bbox.y0],
                        [bbox.x1, bbox.y0],
                        [bbox.x1, bbox.y1],
                        [bbox.x0, bbox.y1],
                        [bbox.x0, bbox.y0]  # 闭合
                    ],
                    "layer": f"Page_{page_num}_Image_{img_index}"
                })

    except Exception as e:
        # 如果OCR不可用或失败，至少提取基本文本
        text = page.get_text()
        if text.strip():
            texts.append({
                "content": text[:100] + "..." if len(text) > 100 else text,  # 只取前100个字符
                "insert": [0, 0],  # 位置未知
                "layer": f"Page_{page_num}_Text",
                "font": "unknown",
                "size": 0
            })

    return {
        "lines": lines,
        "circles": circles,
        "texts": texts,
        "polylines": polylines,
        "arcs": arcs
    }


def discretize_bezier_curve(p0: Tuple[float, float], p1: Tuple[float, float], 
                           p2: Tuple[float, float], p3: Tuple[float, float], 
                           num_segments: int = 20) -> List[List[float]]:
    """
    将贝塞尔曲线离散化为多个点
    """
    points = []
    for i in range(num_segments + 1):
        t = i / num_segments
        # 三次贝塞尔曲线公式
        x = (1-t)**3 * p0[0] + 3*(1-t)**2 * t * p1[0] + 3*(1-t) * t**2 * p2[0] + t**3 * p3[0]
        y = (1-t)**3 * p0[1] + 3*(1-t)**2 * t * p1[1] + 3*(1-t) * t**2 * p2[1] + t**3 * p3[1]
        points.append([x, y])
    return points


def discretize_ellipse(center_x: float, center_y: float, radius_x: float, radius_y: float, 
                      num_segments: int = 60) -> List[List[float]]:
    """
    将椭圆离散化为多个点
    """
    points = []
    for i in range(num_segments):
        angle = 2 * math.pi * i / num_segments
        x = center_x + radius_x * math.cos(angle)
        y = center_y + radius_y * math.sin(angle)
        points.append([x, y])
    return points


def validate_file(pdf_file_path: str) -> Dict[str, Any]:
    """
    验证PDF文件是否有效
    
    Args:
        pdf_file_path: PDF文件路径
    
    Returns:
        验证结果
    """
    try:
        if not os.path.exists(pdf_file_path):
            return {"valid": False, "error": f"File does not exist: {pdf_file_path}"}

        if not pdf_file_path.lower().endswith('.pdf'):
            return {"valid": False, "error": "File is not in PDF format"}

        try:
            import fitz  # PyMuPDF
        except ImportError:
            return {"valid": False, "error": "PyMuPDF (fitz) is not installed"}

        # 尝试打开PDF文件以验证其有效性
        doc = fitz.open(pdf_file_path)
        info = {
            "format": "PDF",
            "filename": os.path.basename(pdf_file_path),
            "page_count": len(doc),
            "has_content": len(doc) > 0
        }
        doc.close()

        return {"valid": True, "info": info}

    except Exception as e:
        return {"valid": False, "error": str(e)}


def get_file_summary(pdf_file_path: str) -> Dict[str, Any]:
    """
    获取PDF文件的摘要信息
    
    Args:
        pdf_file_path: PDF文件路径
    
    Returns:
        PDF文件摘要
    """
    result = extract_geometric_info(pdf_file_path)

    if result["success"]:
        data = result["data"]
        return {
            "success": True,
            "summary": {
                "filename": data["metadata"]["filename"],
                "format": data["metadata"]["format"],
                "page_count": data["metadata"]["page_count"],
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
        print("Please provide a PDF file path as an argument")