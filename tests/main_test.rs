//! 主测试入口文件

use final_cad_lib::testing::comprehensive_tests::run_comprehensive_tests;

fn main() {
    println!("=== FinalCAD 全面测试套件 ===\n");
    
    // 运行全面测试
    run_comprehensive_tests();
    
    println!("\n=== 测试完成 ===");
}