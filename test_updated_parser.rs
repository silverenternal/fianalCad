use std::fs;
use std::path::Path;

fn main() {
    println!("Testing enhanced DXF parser on 会议室1.dxf");
    
    // 使用我们更新的DXF解析器
    let file_path = r"C:\Users\31472\IdeaProjects\finalCAD\dxfs\会议室1.dxf";
    
    // 直接调用我们更新的解析函数
    match test_dxf_parsing(file_path) {
        Ok(count) => println!("Successfully parsed DXF file, extracted {} points", count),
        Err(e) => eprintln!("Error parsing DXF file: {}", e),
    }
}

fn test_dxf_parsing(file_path: &str) -> std::io::Result<usize> {
    let mut extractor = final_cad_lib::io::dxf_extractor::DxfPointExtractor::new(file_path)?;
    let points = extractor.extract_points()?;
    
    println!("Extracted {} points from the DXF file", points.len());
    
    // Print first few points to verify
    println!("First 10 points:");
    for (i, point) in points.iter().take(10).enumerate() {
        println!("  {}: ({:.2}, {:.2})", i, point.x, point.y);
    }
    
    if points.len() > 10 {
        println!("  ... and {} more points", points.len() - 10);
    }
    
    Ok(points.len())
}