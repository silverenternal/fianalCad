//! 座位阵列识别功能演示
//! 展示如何使用优化的座位识别算法

use final_cad_lib::seating::{OptimizedSeatingRecognizer, ArrayType};

fn main() {
    println!("=== 座位阵列识别功能演示 ===\n");

    // 创建优化的座位识别器
    let recognizer = OptimizedSeatingRecognizer::default();
    
    println!("✓ 创建优化座位识别器成功");
    println!("  - 最小半径: {}m", recognizer.min_radius());
    println!("  - 最大半径: {}m", recognizer.max_radius());
    println!("  - 最少座位数/阵列: {}", recognizer.min_seats_per_array());
    println!("  - 间距容差: {}m", recognizer.spacing_tolerance());

    // 演示不同的阵列类型
    println!("\n✓ 支持的阵列类型:");
    println!("  - {:?}", ArrayType::Linear);
    println!("  - {:?}", ArrayType::Rectangular);
    println!("  - {:?}", ArrayType::Circular);
    println!("  - {:?}", ArrayType::Cluster);
    println!("  - {:?}", ArrayType::Custom);

    println!("\n✓ 优化特性:");
    println!("  - 高效的空间聚类算法(DBSCAN)");
    println!("  - 多尺度模式匹配");
    println!("  - 智能阵列模式检测");
    println!("  - 并行处理支持");
    println!("  - 基于阵列特征的智能过滤");

    println!("\n✓ 使用方法:");
    println!("  1. 使用 analyze_dxf_with_subprocess() 解析DXF文件");
    println!("  2. 调用 recognizer.recognize_seating_arrays_from_analysis()");
    println!("  3. 获取识别结果和统计信息");

    println!("\n座位阵列识别功能已成功集成到系统中！");
}