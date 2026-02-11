use final_cad_lib::testing::comprehensive_tests::{ComprehensiveTestSuite, TestConfig};
use final_cad_lib::io::scene_file::{TopologyParameters, BoundaryGenerationParameters};

fn main() {
    println!("=== FinalCAD 综合测试套件 ===\n");

    // 创建测试配置
    let config = TestConfig {
        test_file_path: "dxfs/test.dxf".to_string(), // 使用项目中的测试文件路径
        output_dir: "test_output".to_string(),
        cleaning_tolerance: 5.0,
        topology_params: TopologyParameters {
            node_merge_tolerance: 2.0,
            edge_intersection_tolerance: 1.0,
        },
        boundary_params: BoundaryGenerationParameters {
            min_room_area: 1000.0,
            connection_tolerance: 5.0,
            column_radius_threshold: 100.0,
        },
    };

    // 创建并运行测试套件
    let suite = ComprehensiveTestSuite::new(config);
    let result = suite.run_all_tests();

    println!("\n=== 测试总结 ===");
    if result.all_passed() {
        println!("✓ 所有测试均已通过！");
    } else {
        println!("✗ 部分测试失败：");
        for detail in result.get_failed_details() {
            println!("  - {}", detail);
        }
    }

    println!("\n总计: {}, 通过: {}, 失败: {}",
             result.total_tests,
             result.passed_tests,
             result.failed_tests);
}