//! GUI Application Binary for FinalCAD

#[cfg(feature = "gui")]
use final_cad_lib::visualization::gui_app::run_gui_app;

fn main() {
    #[cfg(feature = "gui")]
    {
        run_gui_app();
    }
    #[cfg(not(feature = "gui"))]
    {
        eprintln!("GUI feature is not enabled. Please run with --features gui flag.");
    }
}