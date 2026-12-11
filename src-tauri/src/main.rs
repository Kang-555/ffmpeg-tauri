// FFmpeg GUI entry point.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

use tauri::Manager;

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            // 计算 bin 与 output 目录，存入 AppState 供命令使用。
            let exe_dir = app
                .path()
                .current_exe()
                .expect("failed to resolve current exe")
                .parent()
                .expect("exe has no parent")
                .to_path_buf();

            // 开发模式：exe 在 target/debug/，bin 在项目根的 bin/。
            // 打包模式：ffmpeg 被 Tauri 放到 exe 同级（resources 配 ../bin/*）。
            let mut ffmpeg = exe_dir.join("ffmpeg.exe");
            let mut ffprobe = exe_dir.join("ffprobe.exe");
            if !ffmpeg.exists() {
                // 向上找项目根 bin/
                let mut dir = exe_dir.as_path();
                for _ in 0..4 {
                    dir = dir.parent().unwrap_or(dir);
                    let candidate = dir.join("bin").join("ffmpeg.exe");
                    if candidate.exists() {
                        ffmpeg = candidate.clone();
                        ffprobe = dir.join("bin").join("ffprobe.exe");
                        break;
                    }
                }
            }

            let output_dir = exe_dir.join("output");
            let _ = std::fs::create_dir_all(&output_dir);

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
            commands::open_folder,
            commands::pick_input_file,
            commands::pick_output_dir,
            commands::default_output_dir,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
