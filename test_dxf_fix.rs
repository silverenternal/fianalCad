use std::fs::File;
use std::io::{BufRead, BufReader};
use glam::DVec2;

fn main() -> std::io::Result<()> {
    println!("Testing enhanced DXF parser on 会议室1.dxf");
    
    let file_path = r"C:\\Users\\31472\\IdeaProjects\\finalCAD\\dxfs\\会议室1.dxf";
    
    // 直接使用我们更新的解析器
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
    
    // Also test the convex hull computation
    println!("\nComputing convex hull...");
    let hull = final_cad_lib::io::dxf_extractor::compute_convex_hull_from_dxf(file_path)?;
    println!("Convex hull has {} points", hull.len());
    
    Ok(())
}