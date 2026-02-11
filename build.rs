// build.rs
use std::env;

fn main() {
    // 检查是否启用了python-integration特性
    if cfg!(feature = "python-integration") {
        // 设置环境变量以确保PyO3使用正确的Python解释器
        if let Ok(_profile) = env::var("PROFILE") {
            println!("cargo:rerun-if-env-changed=PROFILE");

            // 检查是否存在虚拟环境
            let current_dir = env::current_dir().expect("无法获取当前目录");
            let venv_path = current_dir.join("dxf_env").join("Scripts").join("python.exe");

            if venv_path.exists() {
                // 设置PYTHON_SYS_EXECUTABLE环境变量
                println!("cargo:rustc-env=PYO3_PYTHON={}", venv_path.display());
            } else {
                // 尝试使用dxf_analyze目录下的虚拟环境
                let dxf_venv_path = current_dir.join("dxf_analyze").join(".venv").join("Scripts").join("python.exe");
                if dxf_venv_path.exists() {
                    println!("cargo:rustc-env=PYO3_PYTHON={}", dxf_venv_path.display());
                }
            }
        }
    }
}