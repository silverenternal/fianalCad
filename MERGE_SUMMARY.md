# 合并后的示例文件说明

在本次重构中，我们将原来的多个示例文件合并为了更简洁高效的版本。以下是合并后的主要示例文件及其功能：

## 1. dxf_analyzer.rs

这个示例合并了原来 `debug_dxf.rs` 和 `detailed_dxf_analysis.rs` 的功能，可以分析 DXF 文件并提供基本信息或详细信息。

### 使用方法：
```bash
# 基本分析
cargo run --example dxf_analyzer

# 详细分析
cargo run --example dxf_analyzer -- --detailed
```

## 2. component_debugger.rs

这个示例合并了原来 `debug_entities.rs` 和 `debug_furniture.rs` 的功能，可以调试 DXF 文件中的组件和实体。

### 使用方法：
```bash
# 显示所有实体及其映射
cargo run --example component_debugger

# 仅显示家具统计
cargo run --example component_debugger -- --furniture
```

## 3. seating_visualizer.rs

这个示例合并了原来 `simple_seating_grid_visualizer.rs` 和 `multi_strategy_seating_visualizer.rs` 的功能，可以可视化座位识别结果。

### 使用方法：
```bash
# 单一策略模式
cargo run --example seating_visualizer

# 多策略模式
cargo run --example seating_visualizer -- --multi
```

## 4. convex_hull_demo.rs

这个示例合并了原来 `closed_door_convex_hull.rs` 和 `validate_door_closure.rs` 的功能，演示凸包算法和关门功能。

### 使用方法：
```bash
# 演示模式
cargo run --example convex_hull_demo

# 验证模式（需要启用python-integration功能）
cargo run --example convex_hull_demo -- --validate
```

## 5. 保留的示例文件

以下文件因功能独特而保留：

- `analyze_layers.rs` - 分析图层信息
- `boundary_material_assignment.rs` - 边界材质分配
- `count_openings.rs` - 统计开口
- `demo_boundary_column_detection.rs` - 边界柱子检测演示
- `advanced_seating_recognition_demo.rs` - 高级座位识别
- `run_gui.rs` - GUI运行器

## 优势

1. **减少重复代码** - 通过合并相似功能的文件，减少了代码重复
2. **易于维护** - 更少的文件意味着更容易维护
3. **灵活的选项** - 通过命令行参数提供不同的功能模式
4. **保持功能完整性** - 所有原有功能都得到保留