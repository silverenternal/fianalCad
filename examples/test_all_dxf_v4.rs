use final_cad_lib::algorithms::convex_hull::convex_hull_from_dxf_convex_hull_entities_v4;

fn main() {
    println!("Testing the latest V4 specialized convex hull DXF entity extractor...");
    
    let dxf_files = vec![
        r"C:\Users\31472\IdeaProjects\finalCAD\dxfs\会议室1.dxf",
        r"C:\Users\31472\IdeaProjects\finalCAD\dxfs\会议室2.dxf",
        r"C:\Users\31472\IdeaProjects\finalCAD\dxfs\报告厅1.dxf",
        r"C:\Users\31472\IdeaProjects\finalCAD\dxfs\报告厅2.dxf",
        r"C:\Users\31472\IdeaProjects\finalCAD\dxfs\报告厅3.dxf",
        r"C:\Users\31472\IdeaProjects\finalCAD\dxfs\报告厅4.dxf",
        r"C:\Users\31472\IdeaProjects\finalCAD\dxfs\报告厅5.dxf",
        r"C:\Users\31472\IdeaProjects\finalCAD\dxfs\example.dxf",
    ];

    for file_path in dxf_files {
        println!("\nTesting file: {}", file_path);
        
        match convex_hull_from_dxf_convex_hull_entities_v4(file_path) {
            Ok(hull) => {
                println!("  SUCCESS: Calculated convex hull with {} points", hull.len());
                
                if !hull.is_empty() {
                    println!("  Hull points range:");
                    let min_x = hull.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
                    let max_x = hull.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
                    let min_y = hull.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
                    let max_y = hull.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max);
                    println!("    X: {:.2} to {:.2}", min_x, max_x);
                    println!("    Y: {:.2} to {:.2}", min_y, max_y);
                }
            },
            Err(e) => {
                eprintln!("  ERROR: Failed to calculate convex hull - {}", e);
            }
        }
    }
}