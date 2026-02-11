use final_cad_lib::{BoundaryDetector, Column, Wall, DxfAnalysisData, LineEntity, CircleEntity};
use glam::DVec2;

#[test]
fn test_boundary_detector_initialization() {
    let detector = BoundaryDetector::new();
    assert!(detector.convex_boundary.is_empty());
    assert!(detector.columns.is_empty());
    assert!(detector.walls.is_empty());
}

#[test]
fn test_is_wall_layer() {
    assert!(BoundaryDetector::is_wall_layer("WALL"));
    assert!(BoundaryDetector::is_wall_layer("wall"));
    assert!(BoundaryDetector::is_wall_layer("D-WALL"));
    assert!(BoundaryDetector::is_wall_layer("I-WALL"));
    assert!(BoundaryDetector::is_wall_layer("STRUCT"));
    assert!(BoundaryDetector::is_wall_layer("boundary"));
    assert!(!BoundaryDetector::is_wall_layer("COLUMN"));
    assert!(!BoundaryDetector::is_wall_layer("FURN"));
}

#[test]
fn test_is_column_layer() {
    assert!(BoundaryDetector::is_column_layer("COLUMN"));
    assert!(BoundaryDetector::is_column_layer("colum"));
    assert!(BoundaryDetector::is_column_layer("钢柱"));
    assert!(BoundaryDetector::is_column_layer("CONCRETE_COLUMN"));
    assert!(!BoundaryDetector::is_wall_layer("WALL"));
    assert!(!BoundaryDetector::is_wall_layer("DOOR"));
}

#[test]
fn test_set_wall_material() {
    let mut detector = BoundaryDetector::new();
    let wall = Wall {
        start: DVec2::new(0.0, 0.0),
        end: DVec2::new(10.0, 10.0),
        layer: "WALL".to_string(),
        material: None,
    };
    detector.walls.push(wall);

    detector.set_wall_material(0, "Brick".to_string());

    assert_eq!(detector.walls[0].material, Some("Brick".to_string()));
}

#[test]
fn test_set_column_material() {
    let mut detector = BoundaryDetector::new();
    let column = Column {
        center: DVec2::new(5.0, 5.0),
        radius: 10.0,
        layer: "COLUMN".to_string(),
        material: None,
    };
    detector.columns.push(column);

    detector.set_column_material(0, "Steel".to_string());

    assert_eq!(detector.columns[0].material, Some("Steel".to_string()));
}

#[test]
fn test_detect_from_dxf() {
    let mut detector = BoundaryDetector::new();

    // 创建测试DXF数据
    let mut dxf_data = DxfAnalysisData::default();

    // 添加一些墙体线
    dxf_data.lines.push(LineEntity {
        start: [0.0, 0.0],
        end: [10.0, 0.0],
        layer: "WALL".to_string(),
    });
    dxf_data.lines.push(LineEntity {
        start: [10.0, 0.0],
        end: [10.0, 10.0],
        layer: "WALL".to_string(),
    });

    // 添加一些柱子
    dxf_data.circles.push(CircleEntity {
        center: [2.0, 2.0],
        radius: 10.0,  // 小半径，会被识别为柱子
        layer: "COLUMN".to_string(),
    });
    dxf_data.circles.push(CircleEntity {
        center: [8.0, 8.0],
        radius: 10.0,  // 小半径，会被识别为柱子
        layer: "STRUCTURAL-COLUMN".to_string(),
    });

    // 添加一个大圆（不应该被识别为柱子，因为半径太大且不在柱子图层）
    dxf_data.circles.push(CircleEntity {
        center: [5.0, 5.0],
        radius: 200.0,  // 大半径，不会被识别为柱子
        layer: "PIPE".to_string(),
    });

    // 设置较小的柱子半径阈值以测试功能
    detector.set_column_radius_threshold(50.0);
    detector.detect_from_dxf(&dxf_data);

    assert!(!detector.convex_boundary.is_empty());
    assert_eq!(detector.walls.len(), 2);  // 应该检测到两条墙体线
    assert_eq!(detector.columns.len(), 2);  // 应该检测到两个柱子（基于图层名）
}

#[test]
fn test_internal_external_columns() {
    let mut detector = BoundaryDetector::new();
    
    // 创建测试DXF数据
    let mut dxf_data = DxfAnalysisData::default();
    
    // 添加形成正方形边界的线
    dxf_data.lines.push(LineEntity {
        start: [0.0, 0.0],
        end: [10.0, 0.0],
        layer: "WALL".to_string(),
    });
    dxf_data.lines.push(LineEntity {
        start: [10.0, 0.0],
        end: [10.0, 10.0],
        layer: "WALL".to_string(),
    });
    dxf_data.lines.push(LineEntity {
        start: [10.0, 10.0],
        end: [0.0, 10.0],
        layer: "WALL".to_string(),
    });
    dxf_data.lines.push(LineEntity {
        start: [0.0, 10.0],
        end: [0.0, 0.0],
        layer: "WALL".to_string(),
    });
    
    // 添加内部柱子
    dxf_data.circles.push(CircleEntity {
        center: [2.0, 2.0],
        radius: 1.0,
        layer: "COLUMN".to_string(),
    });
    
    // 添加外部柱子
    dxf_data.circles.push(CircleEntity {
        center: [15.0, 15.0],
        radius: 1.0,
        layer: "COLUMN".to_string(),
    });
    
    detector.detect_from_dxf(&dxf_data);

    assert!(!detector.convex_boundary.is_empty());
    assert_eq!(detector.walls.len(), 4);  // 应该检测到四条墙体线
    assert_eq!(detector.columns.len(), 2);  // 应该检测到两个柱子
    assert_eq!(detector.get_internal_columns().len(), 1);  // 应该有一个内部柱子
    assert_eq!(detector.get_external_columns().len(), 1);  // 应该有一个外部柱子
}