use final_cad_lib::visualization::universal_visualizer::UniversalVisualizer;

fn main() {
    println!("Testing the fixed UniversalVisualizer with problematic DXF files...");
    
    let problematic_files = vec![
        (r"C:\Users\31472\IdeaProjects\finalCAD\dxfs\会议室1.dxf", r"C:\Users\31472\IdeaProjects\finalCAD\output_meeting_room.png"),
        (r"C:\Users\31472\IdeaProjects\finalCAD\dxfs\报告厅2.dxf", r"C:\Users\31472\IdeaProjects\finalCAD\output_concert_hall.png"),
    ];
    
    let visualizer = UniversalVisualizer::new(1024, 1024);
    
    for (input_path, output_path) in problematic_files {
        println!("\nProcessing: {} -> {}", input_path, output_path);
        
        match visualizer.visualize_dxf_file(input_path, output_path, None) {
            Ok(()) => {
                println!("  Successfully created visualization: {}", output_path);
            },
            Err(e) => {
                eprintln!("  Error creating visualization: {}", e);
            }
        }
    }
    
    println!("\nCheck the output PNG files to verify that the convex hulls now include more points!");
}