use final_cad_lib::seating::{EnhancedSeatDetector, EnhancedSeatingConfig};

fn main() {
    println!("Enhanced Seating Detection Demo");
    println!("==============================");

    // 创建增强型座位检测器配置
    let config = EnhancedSeatingConfig {
        min_radius: 0.1,           // 最小半径
        max_radius: 0.8,           // 最大半径
        spacing_threshold: 1.0,    // 间距阈值
        confidence_threshold: 0.6, // 置信度阈值
        min_group_size: 3,         // 最小组大小
        enable_direction_detection: true,  // 启用方向检测
        enable_layout_analysis: true,      // 启用布局分析
    };

    // 创建检测器实例
    let detector = EnhancedSeatDetector::new(config);

    println!("Enhanced seat detector initialized with:");
    println!("  - Min radius: {}m", detector.config.min_radius);
    println!("  - Max radius: {}m", detector.config.max_radius);
    println!("  - Spacing threshold: {}m", detector.config.spacing_threshold);
    println!("  - Confidence threshold: {}", detector.config.confidence_threshold);
    println!("  - Min group size: {}", detector.config.min_group_size);
    println!("  - Direction detection: {}", detector.config.enable_direction_detection);
    println!("  - Layout analysis: {}", detector.config.enable_layout_analysis);

    println!("\nThis demo shows the enhanced seating detection capabilities:");
    println!("- Multiple detection algorithms");
    println!("- Seat grouping and clustering");
    println!("- Layout pattern analysis (linear, circular, grid, cluster)");
    println!("- Direction and orientation detection");
    println!("- Confidence scoring");
    println!("- Quality assessment");
}