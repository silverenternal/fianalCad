use final_cad_lib::seating::{EnhancedSeatDetector, EnhancedSeatingConfig, EnhancedSeatInfo};
use glam::DVec2;

fn main() {
    println!("Advanced Seating Analysis Demo");
    println!("=============================");

    // 创建增强型座位检测器
    let config = EnhancedSeatingConfig {
        min_radius: 0.1,
        max_radius: 0.8,
        spacing_threshold: 1.0,
        confidence_threshold: 0.6,
        min_group_size: 3,
        enable_direction_detection: true,
        enable_layout_analysis: true,
    };

    let detector = EnhancedSeatDetector::new(config);

    // 创建一些模拟的座位数据
    let mock_seats = vec![
        EnhancedSeatInfo {
            id: "seat_1".to_string(),
            position: DVec2::new(0.0, 0.0),
            radius: 0.3,
            seat_type: "Conference Chair".to_string(),
            direction: DVec2::new(1.0, 0.0),
            confidence: 0.9,
            group_id: Some("group_1".to_string()),
            layout_pattern: final_cad_lib::seating::LayoutPattern::Linear,
            associated_entities: vec!["circle_0_0".to_string()],
        },
        EnhancedSeatInfo {
            id: "seat_2".to_string(),
            position: DVec2::new(1.0, 0.0),
            radius: 0.3,
            seat_type: "Conference Chair".to_string(),
            direction: DVec2::new(1.0, 0.0),
            confidence: 0.85,
            group_id: Some("group_1".to_string()),
            layout_pattern: final_cad_lib::seating::LayoutPattern::Linear,
            associated_entities: vec!["circle_1_0".to_string()],
        },
        EnhancedSeatInfo {
            id: "seat_3".to_string(),
            position: DVec2::new(2.0, 0.0),
            radius: 0.3,
            seat_type: "Conference Chair".to_string(),
            direction: DVec2::new(1.0, 0.0),
            confidence: 0.88,
            group_id: Some("group_1".to_string()),
            layout_pattern: final_cad_lib::seating::LayoutPattern::Linear,
            associated_entities: vec!["circle_2_0".to_string()],
        },
        EnhancedSeatInfo {
            id: "seat_4".to_string(),
            position: DVec2::new(0.5, 1.0),
            radius: 0.3,
            seat_type: "Conference Chair".to_string(),
            direction: DVec2::new(0.0, -1.0),
            confidence: 0.82,
            group_id: Some("group_2".to_string()),
            layout_pattern: final_cad_lib::seating::LayoutPattern::Linear,
            associated_entities: vec!["circle_0.5_1".to_string()],
        },
        EnhancedSeatInfo {
            id: "seat_5".to_string(),
            position: DVec2::new(1.5, 1.0),
            radius: 0.3,
            seat_type: "Conference Chair".to_string(),
            direction: DVec2::new(0.0, -1.0),
            confidence: 0.80,
            group_id: Some("group_2".to_string()),
            layout_pattern: final_cad_lib::seating::LayoutPattern::Linear,
            associated_entities: vec!["circle_1.5_1".to_string()],
        },
    ];

    println!("Created {} mock seats for analysis", mock_seats.len());

    // 分析座位关联性
    let association_network = detector.analyze_seat_associations(&mock_seats);

    println!("\nAssociation Network Analysis:");
    println!("  Total relationships: {}", association_network.relationships.len());
    println!("  Number of clusters: {}", association_network.clusters.len());
    println!("  Network density: {:.2}", association_network.density());

    // 显示一些关键座位
    let most_central = association_network.most_central_seats(3);
    println!("\nMost Central Seats:");
    for (i, (seat_id, score)) in most_central.iter().enumerate() {
        println!("  {}. {} (Score: {:.2})", i + 1, seat_id, score);
    }

    // 显示第一个集群
    if !association_network.clusters.is_empty() {
        println!("\nFirst Cluster ({} seats):", association_network.clusters[0].len());
        for seat_id in &association_network.clusters[0] {
            println!("  - {}", seat_id);
        }
    }

    // 计算网络指标
    let metrics = detector.associator.compute_network_metrics(&association_network);
    println!("\nNetwork Metrics:");
    println!("  Total Relationships: {}", metrics.total_relationships);
    println!("  Average Strength: {:.2}", metrics.avg_strength);
    println!("  Average Centrality: {:.2}", metrics.avg_centrality);
    println!("  Cluster Count: {}", metrics.cluster_count);
    println!("  Largest Cluster Size: {}", metrics.largest_cluster_size);

    println!("\nAdvanced seating analysis completed!");
    println!("- Complex geometric pattern recognition");
    println!("- Spatial relationship analysis"); 
    println!("- Seat association network analysis");
    println!("- Centrality and clustering metrics");
    println!("- Detailed layout pattern identification");
}