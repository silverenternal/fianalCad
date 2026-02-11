use std::fs::File;
use std::io::{BufRead, BufReader};

// 专门用于分析DXF文件内容的简单解析器
fn analyze_dxf_content(file_path: &str) -> std::io::Result<()> {
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);
    let lines: Vec<String> = reader.lines().collect::<Result<Vec<_>, _>>()?;
    
    let mut in_entities_section = false;
    let mut entity_count = 0;
    let mut entity_types = std::collections::HashMap::new();
    let mut pos = 0;
    
    while pos < lines.len() {
        // Look for group code 0 (entity type)
        if pos < lines.len() {
            let code_str = lines[pos].trim();
            if let Ok(code) = code_str.parse::<i32>() {
                if code == 0 && pos + 1 < lines.len() {
                    let entity_type = lines[pos + 1].trim();
                    
                    if entity_type == "SECTION" {
                        // Look ahead for section type
                        let mut look_ahead = pos + 2; // Skip "0", "SECTION", "2"
                        if look_ahead < lines.len() && lines[look_ahead].trim() == "2" && 
                           look_ahead + 1 < lines.len() {
                            let section_name = lines[look_ahead + 1].trim();
                            if section_name == "ENTITIES" {
                                in_entities_section = true;
                                println!("Found ENTITIES section at line {}", look_ahead + 1);
                            }
                            pos = look_ahead + 2;
                            continue;
                        }
                    } else if entity_type == "ENDSEC" {
                        if in_entities_section {
                            println!("Exiting ENTITIES section at line {}", pos);
                        }
                        in_entities_section = false;
                        pos += 2;
                        continue;
                    } else if in_entities_section {
                        // Count this entity
                        entity_count += 1;
                        *entity_types.entry(entity_type.to_string()).or_insert(0) += 1;
                        
                        // Move to next entity (skip this entity's data)
                        pos += 2; // Skip code 0 and entity type
                        
                        // Skip all data until next entity
                        let mut skip_pos = pos;
                        while skip_pos < lines.len() {
                            if skip_pos < lines.len() {
                                if let Ok(skip_code) = lines[skip_pos].trim().parse::<i32>() {
                                    if skip_code == 0 {
                                        // Found next entity, stop skipping
                                        break;
                                    }
                                }
                            }
                            skip_pos += 1;
                        }
                        pos = skip_pos;
                        continue;
                    } else {
                        // Not in entities section, just advance
                        pos += 2;
                        continue;
                    }
                }
            }
        }
        pos += 1;
    }
    
    println!("Total entities found in ENTITIES section: {}", entity_count);
    println!("Entity types and counts:");
    for (entity_type, count) in &entity_types {
        println!("  {}: {}", entity_type, count);
    }
    
    Ok(())
}

fn main() -> std::io::Result<()> {
    println!("Analyzing DXF file content...");
    analyze_dxf_content(r"C:\Users\31472\IdeaProjects\finalCAD\dxfs\会议室1.dxf")?;
    Ok(())
}