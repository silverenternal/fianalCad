//! DXF去噪示例程序
//! 
//! 该程序演示如何使用HDBSCAN算法对CAD图纸进行去噪处理

use final_cad_lib::algorithms::dxf_denoising::{denoise_points, DenoiseConfig};
use final_cad_lib::algorithms::clustering::hdbscan_cad_points;
use ndarray::Array2;

fn main() {
    println!("=== DXF去噪示例程序 ===\n");
    
    // 示例1: 基本点云去噪
    example_basic_denoising();
    
    // 示例2: 配置不同的去噪参数
    example_configurable_denoising();
    
    // 示例3: 使用HDBSCAN直接进行聚类
    example_direct_hdbscan();
}

fn example_basic_denoising() {
    println!("示例1: 基本点云去噪");
    
    // 创建测试数据：一些聚类和噪声点
    let points = [
        // 第一个聚类
        [0.0, 0.0],
        [1.0, 1.0],
        [2.0, 2.0],
        [1.5, 0.5],
        // 第二个聚类
        [10.0, 10.0],
        [11.0, 11.0],
        [12.0, 12.0],
        // 噪声点
        [50.0, 50.0],
        [100.0, 100.0],
    ];
    
    println!("原始点集:");
    for (i, point) in points.iter().enumerate() {
        println!("  点 {}: ({:.2}, {:.2})", i, point[0], point[1]);
    }
    
    // 使用默认配置进行去噪
    let config = DenoiseConfig::default();
    let result = denoise_points(&points, &config);
    
    println!("\n去噪结果:");
    println!("  保留的点索引: {:?}", result.kept_entities);
    println!("  噪声点索引: {:?}", result.noise_entities);
    println!("  聚类数量: {}", result.n_clusters);
    println!("  噪声点数量: {}", result.n_noise);
    println!("  聚类标签: {:?}", result.cluster_labels);
    
    // 打印保留的点
    println!("\n保留的点:");
    for &idx in &result.kept_entities {
        println!("  点 {}: ({:.2}, {:.2})", idx, points[idx][0], points[idx][1]);
    }
    
    // 打印噪声点
    println!("\n噪声点:");
    for &idx in &result.noise_entities {
        println!("  点 {}: ({:.2}, {:.2})", idx, points[idx][0], points[idx][1]);
    }
    
    println!();
}

fn example_configurable_denoising() {
    println!("示例2: 可配置的去噪参数");
    
    // 创建测试数据
    let points = [
        // 紧密聚类
        [0.0, 0.0],
        [0.1, 0.1],
        [0.2, 0.2],
        // 较松散的聚类
        [5.0, 5.0],
        [5.5, 5.5],
        [6.0, 6.0],
        [6.5, 6.5],
        // 单独的噪声点
        [20.0, 20.0],
        [30.0, 30.0],
    ];
    
    // 使用较小的最小聚类大小
    let config = DenoiseConfig {
        min_cluster_size: 2,  // 只需要2个点就能形成聚类
        min_samples: 2,
        distance_threshold: 1.0,
        preprocessing_enabled: true,
        ..DenoiseConfig::default()
    };
    
    let result = denoise_points(&points, &config);
    
    println!("配置参数:");
    println!("  最小聚类大小: {}", config.min_cluster_size);
    println!("  最小样本数: {}", config.min_samples);
    println!("  启用预处理: {}", config.preprocessing_enabled);
    
    println!("\n结果:");
    println!("  保留的点: {:?}", result.kept_entities);
    println!("  噪声点: {:?}", result.noise_entities);
    println!("  聚类数: {}, 噪声数: {}", result.n_clusters, result.n_noise);
    
    println!();
}

fn example_direct_hdbscan() {
    println!("示例3: 直接使用HDBSCAN算法");
    
    // 创建测试数据
    let points = [
        [0.0, 0.0],
        [1.0, 1.0],
        [2.0, 2.0],
        [1.5, 0.5],
        [10.0, 10.0],
        [11.0, 11.0],
        [100.0, 100.0], // 噪声点
    ];
    
    // 直接使用HDBSCAN算法
    let points_array = Array2::from_shape_fn((points.len(), 2), |(i, j)| points[i][j]);
    let cluster_result = hdbscan_cad_points(&points_array, 2, 2);
    
    println!("HDBSCAN聚类结果:");
    for (i, &label) in cluster_result.labels.iter().enumerate() {
        let point_type = if label == -1 { "噪声" } else { &format!("聚类{}", label) };
        println!("  点{} ({:.2}, {:.2}): {}", i, points[i][0], points[i][1], point_type);
    }
    
    println!("总聚类数: {}", cluster_result.n_clusters);
    println!("噪声点数: {}", cluster_result.n_noise);
    
    println!();
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_example_functions() {
        // 简单测试示例函数能否正常运行
        example_basic_denoising();
        example_configurable_denoising();
        example_direct_hdbscan();
    }
}