//! Path utility functions for the CAD application
//!
//! Contains functions for handling file paths in a cross-platform way

use std::path::{Path, PathBuf};

/// Get the project root directory by looking for Cargo.toml
pub fn get_project_root() -> Option<PathBuf> {
    let mut current_dir = std::env::current_dir().ok()?;
    
    // Walk up the directory tree until we find Cargo.toml or reach root
    loop {
        if current_dir.join("Cargo.toml").exists() {
            return Some(current_dir);
        }
        
        // If we can't go up anymore, we've reached the root
        if !current_dir.pop() {
            break;
        }
    }
    
    None
}

/// Resolve a path relative to the project root
pub fn resolve_project_path<P: AsRef<Path>>(relative_path: P) -> Option<PathBuf> {
    let project_root = get_project_root()?;
    Some(project_root.join(relative_path))
}

/// Get the Python executable path in a cross-platform way
pub fn get_python_exe_path() -> Option<PathBuf> {
    let mut python_path = resolve_project_path("dxf_analyze/.venv/")?;
    
    // Add platform-specific executable name
    if cfg!(windows) {
        python_path.push("Scripts/python.exe");
    } else {
        python_path.push("bin/python");
    }
    
    Some(python_path)
}

/// Get the path to a Python script in the dxf_analyze directory
pub fn get_python_script_path(script_name: &str) -> Option<PathBuf> {
    let mut script_path = resolve_project_path("dxf_analyze/")?;
    script_path.push(script_name);
    Some(script_path)
}