use std::process::Command;
use std::path::Path;
use std::env;
use std::path::PathBuf;

fn get_project_root() -> Option<PathBuf> {
    let mut current_dir = env::current_dir().ok()?;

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

fn resolve_project_path<P: AsRef<Path>>(relative_path: P) -> Option<PathBuf> {
    let project_root = get_project_root()?;
    Some(project_root.join(relative_path))
}

fn get_python_exe_path() -> Option<PathBuf> {
    let mut python_path = resolve_project_path("dxf_analyze/.venv/")?;

    // Add platform-specific executable name
    if cfg!(windows) {
        python_path.push("Scripts/python.exe");
    } else {
        python_path.push("bin/python");
    }

    Some(python_path)
}

fn get_python_script_path(script_name: &str) -> Option<PathBuf> {
    let mut script_path = resolve_project_path("dxf_analyze/")?;
    script_path.push(script_name);
    Some(script_path)
}

fn main() {
    // 测试Python脚本是否存在及可执行
    let python_exe = get_python_exe_path().expect("Failed to determine Python executable path");
    let script_path = get_python_script_path("dxf_process_script.py").expect("Failed to determine Python script path");

    println!("Testing Python script execution...");
    println!("Python executable: {}", python_exe.display());
    println!("Script path: {}", script_path.display());
    
    // 检查Python可执行文件是否存在
    if !std::path::Path::new(python_exe).exists() {
        println!("ERROR: Python executable does not exist at: {}", python_exe);
        return;
    }
    
    // 检查脚本是否存在
    if !std::path::Path::new(script_path).exists() {
        println!("ERROR: Script does not exist at: {}", script_path);
        return;
    }
    
    // 尝试运行Python版本命令来测试Python环境
    let output = Command::new(python_exe)
        .arg("--version")
        .output()
        .expect("Failed to execute Python version command");
    
    if output.status.success() {
        println!("Python version: {}", String::from_utf8_lossy(&output.stdout));
    } else {
        println!("ERROR: Failed to get Python version. Status: {}", output.status);
        println!("Stderr: {}", String::from_utf8_lossy(&output.stderr));
        return;
    }
    
    // 尝试运行脚本但传入--help参数来测试脚本是否可执行
    let output = Command::new(python_exe)
        .arg(script_path)
        .arg("--help")
        .output()
        .expect("Failed to execute Python script with --help");
    
    if output.status.success() {
        println!("Python script is executable. Help output length: {} bytes", output.stdout.len());
    } else {
        println!("WARNING: Python script returned non-zero exit code with --help. This might be normal if the script expects required arguments.");
        println!("Stdout: {}", String::from_utf8_lossy(&output.stdout));
        println!("Stderr: {}", String::from_utf8_lossy(&output.stderr));
    }
    
    println!("Python integration test completed.");
}