use std::fs;
use std::path::Path;

// 创建一个简单的测试DXF文件用于验证渲染逻辑
fn create_test_dxf() -> std::io::Result<()> {
    let dxf_content = r#"  0
SECTION
  2
HEADER
  9
$ACADVER
  1
AC1015
  0
ENDSEC
  0
SECTION
  2
ENTITIES
  0
LINE
  8
0
 10
0.0
 20
0.0
 30
0.0
 11
100.0
 21
0.0
 31
0.0
  0
CIRCLE
  8
0
 10
50.0
 20
50.0
 30
0.0
 40
25.0
  0
TEXT
  8
0
 10
25.0
 20
25.0
 30
0.0
 40
10.0
  1
Sample Text
  0
ENDSEC
  0
EOF
"#;

    fs::write("test_simple.dxf", dxf_content)?;
    println!("Created test_simple.dxf");
    Ok(())
}

fn main() {
    println!("Creating test DXF file...");
    if let Err(e) = create_test_dxf() {
        eprintln!("Error creating test DXF file: {}", e);
    } else {
        println!("Test DXF file created successfully.");
        println!("You can now run the GUI with: cargo run --features gui -- test_simple.dxf");
    }
}