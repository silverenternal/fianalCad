//! 性能优化和测试功能演示

use final_cad_lib::performance::optimizer::{PerformanceTimer, SimpleCache, ParallelGeometryProcessor};
use final_cad_lib::testing::comprehensive_tests::TestSuite;
use glam::DVec2;

fn main() {
    println!("=== FinalCAD 性能优化和测试功能演示 ===\n");

    // 演示性能计时器
    demonstrate_performance_timer();
    
    // 演示缓存功能
    demonstrate_cache();
    
    // 演示并行处理
    demonstrate_parallel_processing();
    
    // 运行测试套件
    run_tests();
    
    println!("\n=== 演示完成 ===");
}

fn demonstrate_performance_timer() {
    println!("1. 性能计时器演示:");
    
    let timer = PerformanceTimer::new("示例操作");
    // 模拟一些计算
    std::thread::sleep(std::time::Duration::from_millis(10));
    timer.print_elapsed();
    
    println!();
}

fn demonstrate_cache() {
    println!("2. 缓存功能演示:");
    
    let mut cache = SimpleCache::new(3); // 容量为3的缓存
    
    // 添加一些数据
    cache.insert("key1", "value1");
    cache.insert("key2", "value2");
    cache.insert("key3", "value3");
    
    println!("  缓存大小: {}", cache.len());
    println!("  包含key1: {}", cache.contains_key(&"key1"));
    
    // 获取值
    if let Some(value) = cache.get(&"key2") {
        println!("  key2的值: {}", value);
    }
    
    // 添加第四个元素，会导致第一个元素被淘汰
    cache.insert("key4", "value4");
    println!("  添加key4后缓存大小: {}", cache.len());
    println!("  仍然包含key1: {}", cache.contains_key(&"key1"));
    
    println!();
}

fn demonstrate_parallel_processing() {
    println!("3. 并行处理演示:");
    
    // 创建一些几何数据
    let points = vec![
        (0.0, 0.0),
        (1.0, 1.0),
        (2.0, 2.0),
        (3.0, 3.0),
        (4.0, 4.0),
    ];
    
    let segments = vec![
        ((0.0, 0.0), (5.0, 0.0)),
        ((0.0, 0.0), (0.0, 5.0)),
        ((2.5, 0.0), (2.5, 5.0)),
    ];
    
    let timer = PerformanceTimer::new("并行距离计算");
    let distances = ParallelGeometryProcessor::parallel_distance_to_segments(&points, &segments);
    let duration = timer.elapsed_ms();
    
    println!("  计算了{}个点到{}条线段的距离", points.len(), segments.len());
    println!("  并行处理耗时: {}ms", duration);
    
    // 显示第一个点到各线段的距离
    if !distances.is_empty() {
        println!("  第一个点到各线段的距离: {:?}", distances[0]);
    }
    
    println!();
}

fn run_tests() {
    println!("4. 运行测试套件:");
    
    let mut suite = TestSuite::new();
    suite.run_all_tests();
}