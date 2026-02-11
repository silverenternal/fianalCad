use final_cad_lib::io::dxf_extractor::DxfPointExtractor;
use std::collections::HashMap;

fn main() {
    println!("Testing the DXF parsing fix...");

    // 使用库函数来测试
    let file_path = r"C:\Users\31472\IdeaProjects\finalCAD\dxfs\会议室1.dxf";

    match test_dxf_extraction(file_path) {
        Ok((count, entity_stats)) => {
            println!("SUCCESS: Extracted {} points from the DXF file", count);
            println!("Entity statistics: {:?}", entity_stats);
        },
        Err(e) => eprintln!("ERROR: Failed to extract points - {}", e),
    }
}

fn test_dxf_extraction(file_path: &str) -> Result<(usize, HashMap<String, u32>), Box<dyn std::error::Error>> {
    // 使用我们更新的DXF提取器
    let mut extractor = DxfPointExtractor::new(file_path)?;
    let points = extractor.extract_points_with_stats()?;

    Ok((points.len(), extractor.get_entity_statistics()))
}