use final_cad_lib::algorithms::convex_hull::convex_hull_from_dxf_convex_hull_entities_v3;

fn main() {
    println!("Testing the latest V3 specialized convex hull DXF entity extractor...");
    
    let file_path = r"C:\Users\31472\IdeaProjects\finalCAD\dxfs\会议室1.dxf";
    
    match convex_hull_from_dxf_convex_hull_entities_v3(file_path) {
        Ok(hull) => {
            println!("SUCCESS: Calculated convex hull with {} points", hull.len());
            println!("First few points of the convex hull:");
            for (i, point) in hull.iter().take(5).enumerate() {
                println!("  {}: ({:.2}, {:.2})", i, point.x, point.y);
            }
            if hull.len() > 5 {
                println!("  ... and {} more points", hull.len() - 5);
            }
        },
        Err(e) => {
            eprintln!("ERROR: Failed to calculate convex hull - {}", e);
        }
    }
}