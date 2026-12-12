// FFmpeg GUI entry point.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

use tauri::Manager;

fn main() {
    // WebView2 用户数据目录：优先用环境变量，否则用 exe 同级 .webview2。
    // 必须在 Builder 之前设置，因为窗口在自定义 setup 之前创建。
    #[cfg(target_os = "windows")]
    if std::env::var_os("WEBVIEW2_USER_DATA_FOLDER").is_none() {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                let udf = dir.join(".webview2");
                let _ = std::fs::create_dir_all(&udf);
                std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", &udf);
            }
        }
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // 计算 bin 与 output 目录，存入 AppState 供命令使用。
            let exe_dir = std::env::current_exe()
                .expect("failed to resolve current exe")
                .parent()
                .expect("exe has no parent")
                .to_path_buf();

            // 依次尝试：exe 同级 → Tauri resources 目录 → 向上找项目根 bin/。
            let mut candidates: Vec<std::path::PathBuf> = vec![
                exe_dir.join("ffmpeg.exe"),
                exe_dir.join("bin").join("ffmpeg.exe"),
                exe_dir.join("resources").join("ffmpeg.exe"),
                exe_dir.join("_up_").join("bin").join("ffmpeg.exe"),
                exe_dir.join("_up_").join("resources").join("ffmpeg.exe"),
            ];
            let mut dir = exe_dir.as_path();
            for _ in 0..4 {
                dir = dir.parent().unwrap_or(dir);
                candidates.push(dir.join("bin").join("ffmpeg.exe"));
            }
            let ffmpeg = candidates
                .iter()
                .find(|p| p.exists())
                .cloned()
                .unwrap_or_else(|| exe_dir.join("ffmpeg.exe"));
            let ffprobe = ffmpeg.with_file_name("ffprobe.exe");

            let output_dir = exe_dir.join("output");
            // 创建失败不应阻止 app 启动（权限受限时命令里会再试一次）。
            if let Err(e) = std::fs::create_dir_all(&output_dir) {
                eprintln!("[warn] cannot create output dir {:?}: {}", output_dir, e);
            }

            app.manage(commands::AppState {
                ffmpeg,
                ffprobe,
                output_dir,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::run_ffmpeg,
            commands::list_output_files,
            commands::snapshot_output_dir,
            commands::open_folder,
            commands::default_output_dir,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
