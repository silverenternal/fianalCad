//! GUI Application Entry Point for Interactive CAD Material Assignment Interface

use eframe::egui;
use crate::{DxfAnalysisData, analyze_dxf_with_subprocess, BoundaryDetector};
#[cfg(feature = "gui")]
use crate::visualization::interactive_visualizer::InteractiveVisualizer;
use serde::{Serialize, Deserialize};

#[cfg(feature = "gui")]
pub struct CadGuiApp {
    detector: Option<BoundaryDetector>,
    dxf_data: Option<DxfAnalysisData>,  // 添加原始DXF数据存储
    dxf_loaded: bool,
    dxf_path: String,
    status_message: String,
    visualizer: Option<InteractiveVisualizer>,
    show_user_guide: bool,
    show_shortcuts: bool,
    show_about: bool,
}

/// 项目数据结构，用于保存整个项目状态
#[cfg(feature = "gui")]
#[derive(serde::Serialize)]
struct ProjectData {
    dxf_path: String,
    timestamp: String,
}

/// 结果数据结构，用于导出分析结果
#[cfg(feature = "gui")]
#[derive(serde::Serialize)]
struct ResultData {
    dxf_path: String,
    dxf_data: Option<DxfAnalysisData>,
    timestamp: String,
}

#[cfg(feature = "gui")]
impl CadGuiApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Set default visual effects
        cc.egui_ctx.set_style(egui::Style::default());

        Self {
            detector: None,
            dxf_data: None,
            dxf_loaded: false,
            dxf_path: String::new(),
            status_message: "Please load a DXF file to begin".to_string(),
            visualizer: None,
            show_user_guide: false,
            show_shortcuts: false,
            show_about: false,
        }
    }

    fn load_dxf_file(&mut self, path: &str) {
        // 验证文件路径
        if path.is_empty() {
            self.status_message = "Error: File path is empty".to_string();
            return;
        }

        // 检查文件是否存在
        if !std::path::Path::new(path).exists() {
            self.status_message = format!("Error: File does not exist: {}", path);
            return;
        }

        // 检查文件扩展名
        let path_lower = path.to_lowercase();
        if !path_lower.ends_with(".dxf") && !path_lower.ends_with(".pdf") && !path_lower.ends_with(".dwg") {
            self.status_message = format!("Error: Unsupported file format. Supported formats: DXF, PDF, DWG. Got: {}", path);
            return;
        }

        self.status_message = format!("Loading file: {}...", path);

        match analyze_dxf_with_subprocess(path) {
            Ok(analysis_data) => {
                let mut detector = BoundaryDetector::new();
                detector.detect_from_dxf(&analysis_data);

                self.detector = Some(detector);
                self.dxf_data = Some(analysis_data);  // 保存原始DXF数据
                self.dxf_loaded = true;
                self.dxf_path = path.to_string();
                self.status_message = format!("Successfully loaded: {}", path);
            }
            Err(e) => {
                self.status_message = format!("Load failed: {}", e);
                eprintln!("Error loading file {}: {}", path, e); // 将错误输出到控制台
            }
        }
    }

    fn save_project(&mut self) {
        // 简单的实现：保存当前状态到JSON文件
        if !self.dxf_loaded {
            self.status_message = "Error: No project loaded to save".to_string();
            return;
        }

        // 使用当前DXF文件路径，但替换扩展名为.fcproj (FinalCAD Project)
        let path_obj = std::path::Path::new(&self.dxf_path);
        let stem = path_obj.file_stem().and_then(|s| s.to_str()).unwrap_or("unknown");
        let parent = path_obj.parent().and_then(|p| p.to_str()).unwrap_or("");
        let project_path = if parent.is_empty() {
            format!("{}.fcproj", stem)
        } else {
            format!("{}/{}.fcproj", parent, stem)
        };

        if let Err(e) = self.save_project_to_path(&project_path) {
            self.status_message = format!("Save failed: {}", e);
        } else {
            self.status_message = format!("Project saved successfully: {}", project_path);
        }
    }

    fn save_project_as(&mut self) {
        #[cfg(feature = "gui")]
        {
            use rfd::FileDialog;

            if let Some(path) = FileDialog::new()
                .set_file_name("project.fcproj")
                .add_filter("FinalCAD Project", &["fcproj"])
                .save_file() {

                let path_str = path.to_string_lossy().to_string();
                if let Err(e) = self.save_project_to_path(&path_str) {
                    self.status_message = format!("Save failed: {}", e);
                } else {
                    self.status_message = format!("Project saved successfully: {}", path_str);
                }
            }
        }
    }

    fn save_project_to_path(&self, path: &str) -> Result<(), String> {
        use std::fs::File;
        use std::io::Write;

        // 创建项目数据结构
        let project_data = ProjectData {
            dxf_path: self.dxf_path.clone(),
            timestamp: chrono::Utc::now().to_rfc3339(),
        };

        let json_data = serde_json::to_string_pretty(&project_data)
            .map_err(|e| format!("Failed to serialize project data: {}", e))?;

        let mut file = File::create(path)
            .map_err(|e| format!("Failed to create file: {}", e))?;

        file.write_all(json_data.as_bytes())
            .map_err(|e| format!("Failed to write to file: {}", e))?;

        Ok(())
    }

    fn export_result(&mut self) {
        if !self.dxf_loaded {
            self.status_message = "Error: No project loaded to export".to_string();
            return;
        }

        #[cfg(feature = "gui")]
        {
            use rfd::FileDialog;

            if let Some(path) = FileDialog::new()
                .set_file_name("result.json")
                .add_filter("JSON Result", &["json"])
                .save_file() {

                let path_str = path.to_string_lossy().to_string();
                if let Err(e) = self.export_result_to_path(&path_str) {
                    self.status_message = format!("Export failed: {}", e);
                } else {
                    self.status_message = format!("Result exported successfully: {}", path_str);
                }
            }
        }
    }

    fn export_result_to_path(&self, path: &str) -> Result<(), String> {
        use std::fs::File;
        use std::io::Write;

        // 创建结果数据结构
        let result_data = ResultData {
            dxf_path: self.dxf_path.clone(),
            dxf_data: self.dxf_data.clone(),
            timestamp: chrono::Utc::now().to_rfc3339(),
        };

        let json_data = serde_json::to_string_pretty(&result_data)
            .map_err(|e| format!("Failed to serialize result data: {}", e))?;

        let mut file = File::create(path)
            .map_err(|e| format!("Failed to create file: {}", e))?;

        file.write_all(json_data.as_bytes())
            .map_err(|e| format!("Failed to write to file: {}", e))?;

        Ok(())
    }

    fn export_image(&mut self) {
        if !self.dxf_loaded {
            self.status_message = "Error: No project loaded to export image".to_string();
            return;
        }

        #[cfg(feature = "gui")]
        {
            use rfd::FileDialog;

            if let Some(path) = FileDialog::new()
                .set_file_name("visualization.png")
                .add_filter("PNG Image", &["png"])
                .add_filter("JPEG Image", &["jpg", "jpeg"])
                .save_file() {

                let path_str = path.to_string_lossy().to_string();
                if let Err(e) = self.export_image_to_path(&path_str) {
                    self.status_message = format!("Image export failed: {}", e);
                } else {
                    self.status_message = format!("Image exported successfully: {}", path_str);
                }
            }
        }
    }

    fn export_image_to_path(&self, _path: &str) -> Result<(), String> {
        // 这里需要实现图像导出功能
        // 由于egui本身不直接支持渲染到图像，我们需要使用其他方法
        // 暂时返回一个错误，表明此功能尚未完全实现
        Err("Image export functionality not yet implemented".to_string())
    }
}

#[cfg(feature = "gui")]
impl eframe::App for CadGuiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Top menu bar
        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    #[cfg(feature = "gui")]
                    {
                        use rfd;
                        if ui.button("Open DXF File").clicked() {
                            if let Some(path) = rfd::FileDialog::new()
                                .add_filter("CAD files", &["dxf", "pdf", "dwg"])
                                .add_filter("DXF files", &["dxf"])
                                .add_filter("PDF files", &["pdf"])
                                .add_filter("DWG files", &["dwg"])
                                .pick_file() {
                                let path_str: String = path.to_string_lossy().to_string();
                                self.load_dxf_file(&path_str);

                                // 重置可视化器以确保加载新文件的数据
                                self.visualizer = None;
                            }
                        }

                        if ui.button("Open Recent...").clicked() {
                            // TODO: Implement recent files functionality
                            ui.close_menu();
                        }
                    }

                    if ui.button("Save Project").clicked() {
                        self.save_project();
                        ui.close_menu();
                    }

                    if ui.button("Save As...").clicked() {
                        self.save_project_as();
                        ui.close_menu();
                    }

                    ui.separator();

                    if ui.button("Export Result").clicked() {
                        self.export_result();
                        ui.close_menu();
                    }

                    if ui.button("Export Image").clicked() {
                        self.export_image();
                        ui.close_menu();
                    }

                    ui.separator();

                    if ui.button("Exit").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });

                ui.menu_button("Edit", |ui| {
                    if ui.button("Undo").clicked() {
                        // TODO: Implement undo functionality
                        ui.close_menu();
                    }

                    if ui.button("Redo").clicked() {
                        // TODO: Implement redo functionality
                        ui.close_menu();
                    }

                    ui.separator();

                    if ui.button("Copy").clicked() {
                        // TODO: Implement copy functionality
                        ui.close_menu();
                    }

                    if ui.button("Paste").clicked() {
                        // TODO: Implement paste functionality
                        ui.close_menu();
                    }

                    if ui.button("Select All").clicked() {
                        // TODO: Implement select all functionality
                        ui.close_menu();
                    }
                });

                ui.menu_button("View", |ui| {
                    if ui.button("Zoom In").clicked() {
                        if let Some(ref mut visualizer) = self.visualizer {
                            visualizer.zoom_in();
                        }
                        ui.close_menu();
                    }

                    if ui.button("Zoom Out").clicked() {
                        if let Some(ref mut visualizer) = self.visualizer {
                            visualizer.zoom_out();
                        }
                        ui.close_menu();
                    }

                    if ui.button("Fit to View").clicked() {
                        if let Some(ref mut visualizer) = self.visualizer {
                            visualizer.fit_to_view();
                        }
                        ui.close_menu();
                    }

                    if ui.button("Actual Size").clicked() {
                        if let Some(ref mut visualizer) = self.visualizer {
                            visualizer.actual_size();
                        }
                        ui.close_menu();
                    }

                    ui.separator();

                    if ui.button("Toggle Grid").clicked() {
                        // TODO: Implement grid toggle functionality
                        ui.close_menu();
                    }

                    if ui.button("Toggle Axes").clicked() {
                        // TODO: Implement axes toggle functionality
                        ui.close_menu();
                    }
                });

                ui.menu_button("Tools", |ui| {
                    if ui.button("Boundary Detection").clicked() {
                        if let Some(ref mut visualizer) = self.visualizer {
                            // Already integrated in the visualizer
                        }
                        ui.close_menu();
                    }

                    if ui.button("Material Assignment").clicked() {
                        if let Some(ref mut visualizer) = self.visualizer {
                            // Already integrated in the visualizer
                        }
                        ui.close_menu();
                    }

                    if ui.button("Seat Detection").clicked() {
                        if let Some(ref mut visualizer) = self.visualizer {
                            visualizer.run_seat_detection();
                        }
                        ui.close_menu();
                    }

                    if ui.button("Door Detection").clicked() {
                        if let Some(ref mut visualizer) = self.visualizer {
                            visualizer.run_door_detection();
                        }
                        ui.close_menu();
                    }

                    ui.separator();

                    if ui.button("Preferences").clicked() {
                        // TODO: Implement preferences dialog
                        ui.close_menu();
                    }
                });

                ui.menu_button("Help", |ui| {
                    if ui.button("User Guide").clicked() {
                        self.show_user_guide = true;
                        ui.close_menu();
                    }

                    if ui.button("Keyboard Shortcuts").clicked() {
                        self.show_shortcuts = true;
                        ui.close_menu();
                    }

                    if ui.button("About").clicked() {
                        self.show_about = true;
                        ui.close_menu();
                    }
                });
            });
        });

        // Left sidebar panel for layers and properties
        egui::SidePanel::left("left_panel")
            .min_width(200.0)
            .default_width(250.0)
            .show(ctx, |ui| {
                ui.heading("Layers & Properties");

                if self.dxf_loaded {
                    // Show layer management
                    ui.collapsing("Layers", |ui| {
                        if let Some(dxf_data) = &self.dxf_data {
                            for layer in &dxf_data.layers {
                                ui.horizontal(|ui| {
                                    let mut visible = layer.visible;
                                    if ui.checkbox(&mut visible, "").changed() {
                                        // In a real implementation, we'd update the layer visibility
                                        // and refresh the display
                                    }
                                    ui.label(&layer.name);

                                    // Show color indicator if available
                                    if let Some(_color) = layer.color {
                                        ui.label("●"); // Just a placeholder symbol
                                    }
                                });
                            }
                        }
                    });

                    // Show properties panel
                    ui.collapsing("Properties", |ui| {
                        if let Some(ref detector) = self.detector {
                            ui.label(format!("Walls: {}", detector.walls.len()));
                            ui.label(format!("Columns: {}", detector.columns.len()));
                            ui.label(format!("Boundary Points: {}", detector.convex_boundary.len()));
                        }

                        if let Some(ref dxf_data) = self.dxf_data {
                            ui.label(format!("Lines: {}", dxf_data.lines.len()));
                            ui.label(format!("Circles: {}", dxf_data.circles.len()));
                            ui.label(format!("Arcs: {}", dxf_data.arcs.len()));
                            ui.label(format!("Texts: {}", dxf_data.texts.len()));
                        }
                    });
                } else {
                    ui.label("Load a file to see layers and properties");
                }
            });

        // Main content area
        egui::CentralPanel::default().show(ctx, |ui| {
            if !self.dxf_loaded {
                ui.vertical_centered(|ui| {
                    ui.heading("Welcome to FinalCAD");

                    ui.add_space(20.0);

                    ui.horizontal(|ui| {
                        ui.label("DXF File Path:");
                        ui.text_edit_singleline(&mut self.dxf_path);

                        if ui.button("Load File").clicked() {
                            if !self.dxf_path.is_empty() {
                                let path = self.dxf_path.clone();
                                self.load_dxf_file(&path);
                            }
                        }
                    });

                    ui.separator();

                    ui.label(&self.status_message);

                    ui.add_space(20.0);

                    ui.group(|ui| {
                        ui.heading("Features:");
                        ui.label("• Automatic wall and column recognition");
                        ui.label("• Visualization of convex hull boundaries");
                        ui.label("• Interactive material assignment");
                        ui.label("• Zoom and pan viewing support");
                        ui.label("• Seat and door detection");
                        ui.label("• Advanced boundary generation");
                    });

                    ui.add_space(20.0);

                    // Show recent files if available
                    ui.collapsing("Recent Files", |ui| {
                        ui.label("No recent files available");
                        // TODO: Implement recent files list
                    });
                });
            } else {
                // If DXF file is loaded, show interactive visualizer
                // Add a button to allow reloading/opening a different file
                ui.horizontal(|ui| {
                    if ui.button("Switch to Different File").clicked() {
                        self.dxf_loaded = false;
                        self.detector = None;
                        self.dxf_data = None;
                        self.visualizer = None;
                    }

                    ui.label(&format!("Current file: {}", self.dxf_path));
                });

                if let Some(ref mut detector) = self.detector {
                    // Initialize visualizer if not already present
                    if self.visualizer.is_none() {
                        // Pass both detector and dxf_data to the visualizer
                        let dxf_data_clone = self.dxf_data.clone();
                        self.visualizer = Some(InteractiveVisualizer::new(detector.clone(), dxf_data_clone));
                    }

                    if let Some(ref mut visualizer) = self.visualizer {
                        visualizer.show(ui);

                        // Update detector from visualizer
                        *detector = visualizer.get_detector().clone();
                    }
                }
            }
        });

        // Right sidebar panel for tools and options
        egui::SidePanel::right("right_panel")
            .min_width(200.0)
            .default_width(300.0)
            .show(ctx, |ui| {
                ui.heading("Tools & Options");

                if self.dxf_loaded {
                    // Show quick access tools
                    ui.collapsing("Quick Tools", |ui| {
                        if ui.button("Detect Boundaries").clicked() {
                            if let Some(ref mut visualizer) = self.visualizer {
                                visualizer.run_boundary_detection();
                            }
                        }

                        if ui.button("Assign Materials").clicked() {
                            // 材质分配通过选择元素自动激活，无需特殊按钮
                            // 可以显示提示信息
                            ui.ctx().request_repaint(); // 刷新UI以显示提示
                        }

                        if ui.button("Detect Seats").clicked() {
                            if let Some(ref mut visualizer) = self.visualizer {
                                visualizer.run_seat_detection();
                            }
                        }

                        if ui.button("Detect Doors").clicked() {
                            if let Some(ref mut visualizer) = self.visualizer {
                                visualizer.run_door_detection();
                            }
                        }
                    });

                    // Show analysis options
                    ui.collapsing("Analysis Options", |ui| {
                        ui.label("Detection Sensitivity:");
                        ui.add(egui::Slider::new(&mut 0.5f32, 0.0..=1.0).text("Sensitivity"));

                        ui.checkbox(&mut true, "Show Warnings");
                        ui.checkbox(&mut true, "Auto-Detect Elements");
                    });

                    // Show rendering options
                    ui.collapsing("Rendering Options", |ui| {
                        if let Some(ref mut visualizer) = self.visualizer {
                            ui.checkbox(&mut visualizer.show_gaps, "Show Gaps");
                            ui.checkbox(&mut visualizer.show_doors, "Show Doors");
                            ui.checkbox(&mut visualizer.show_seats, "Show Seats");
                            ui.checkbox(&mut visualizer.show_enhanced_seats, "Show Enhanced Seats");

                            ui.separator();

                            ui.label("Transparency:");
                            ui.add(egui::Slider::new(&mut 0.8f32, 0.0..=1.0).text("Opacity"));

                            ui.separator();

                            ui.label("Render Mode:");
                            egui::ComboBox::from_label("Mode")
                                .selected_text("Standard")
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut 0, 0, "Standard");
                                    ui.selectable_value(&mut 0, 1, "Wireframe");
                                    ui.selectable_value(&mut 0, 2, "Material Preview");
                                });
                        } else {
                            ui.label("Load a file to access rendering options");
                        }
                    });
                } else {
                    ui.label("Load a file to access tools");
                }
            });

        // Bottom status bar
        egui::TopBottomPanel::bottom("bottom_panel").show(ctx, |ui| {
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.label(&self.status_message);

                ui.separator();

                if self.dxf_loaded {
                    ui.label("Ready");

                    ui.separator();

                    // Show coordinates if available
                    // TODO: Implement coordinate display based on mouse position
                    ui.label("Coords: (?, ?)");
                } else {
                    ui.label("Waiting for file...");
                }
            });
        });

        // Request continuous repaint for smooth UI experience
        ctx.request_repaint();

        // Show help dialogs if needed
        self.show_help_dialogs(ctx);
    }
}

impl CadGuiApp {
    fn show_help_dialogs(&mut self, ctx: &egui::Context) {
        // User Guide Dialog
        if self.show_user_guide {
            egui::Window::new("User Guide")
                .open(&mut self.show_user_guide)
                .resizable(true)
                .default_width(600.0)
                .show(ctx, |ui| {
                    ui.heading("FinalCAD User Guide");

                    ui.separator();

                    ui.collapsing("Getting Started", |ui| {
                        ui.label("1. Click 'File' → 'Open DXF File' to load a CAD file");
                        ui.label("2. Use mouse wheel to zoom in/out");
                        ui.label("3. Click and drag to pan around the drawing");
                        ui.label("4. Click on elements to select and assign materials");
                    });

                    ui.collapsing("Navigation", |ui| {
                        ui.label("• Mouse Wheel: Zoom in/out");
                        ui.label("• Hold Left Click + Drag: Pan");
                        ui.label("• Ctrl + Plus/Minus: Zoom in/out");
                        ui.label("• Arrow Keys: Pan in directions");
                        ui.label("• Ctrl + 0: Fit to view");
                        ui.label("• Ctrl + 1: Actual size");
                    });

                    ui.collapsing("Tools", |ui| {
                        ui.label("• Select elements by clicking on them");
                        ui.label("• Use 'Tools' menu to run detection algorithms");
                        ui.label("• Assign materials through the material assignment dialog");
                    });
                });
        }

        // Keyboard Shortcuts Dialog
        if self.show_shortcuts {
            egui::Window::new("Keyboard Shortcuts")
                .open(&mut self.show_shortcuts)
                .resizable(true)
                .default_width(400.0)
                .show(ctx, |ui| {
                    ui.heading("Keyboard Shortcuts");

                    ui.label("Zoom In: Ctrl + Plus (+)");
                    ui.label("Zoom Out: Ctrl + Minus (-)");
                    ui.label("Reset View: Ctrl + 0");
                    ui.label("Actual Size: Ctrl + 1");
                    ui.label("Fit to View: Ctrl + 0");
                    ui.label("Pan Up: Arrow Up");
                    ui.label("Pan Down: Arrow Down");
                    ui.label("Pan Left: Arrow Left");
                    ui.label("Pan Right: Arrow Right");
                    ui.label("Clear Selection: Escape");
                    ui.label("Delete Material: Delete");
                });
        }

        // About Dialog
        if self.show_about {
            egui::Window::new("About FinalCAD")
                .open(&mut self.show_about)
                .resizable(false)
                .default_width(300.0)
                .show(ctx, |ui| {
                    ui.heading("FinalCAD");
                    ui.label("CAD/PDF图纸识别与边界生成系统");
                    ui.label("Version: 0.1.0");
                    ui.label("Built with Rust and egui");

                    ui.separator();

                    ui.label("Features:");
                    ui.label("- Automatic wall and column recognition");
                    ui.label("- Convex hull boundary visualization");
                    ui.label("- Interactive material assignment");
                    ui.label("- Seat and door detection");
                    ui.label("- DXF/PDF/DWG support");
                });
        }
    }
}

#[cfg(feature = "gui")]
pub fn run_gui_app() {
    // Initialize logging
    env_logger::init();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_min_inner_size([600.0, 400.0])
            .with_title("CAD Boundary and Material Recognition System"),
        ..Default::default()
    };

    eframe::run_native(
        "CAD Boundary and Material Recognition System",
        options,
        Box::new(|cc| Box::new(CadGuiApp::new(cc))),
    ).expect("Failed to run GUI application");
}

// Alternative implementation when GUI feature is not enabled
#[cfg(not(feature = "gui"))]
pub fn run_gui_app() {
    println!("GUI feature not enabled. Please compile with '--features gui' to enable GUI functionality.");
}