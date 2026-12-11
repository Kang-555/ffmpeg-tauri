use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde::Serialize;
use tauri::{Emitter, State, Window};

pub struct AppState {
    pub ffmpeg: PathBuf,
    pub ffprobe: PathBuf,
    pub output_dir: PathBuf,
}

#[derive(Serialize, Clone)]
pub struct OutputFile {
    pub name: String,
    pub size: u64,
    pub path: String,
}

/// 列出输出目录中在 baseline 之后出现的文件。
#[tauri::command]
pub fn list_output_files(state: State<'_, AppState>, baseline: Vec<String>) -> Result<Vec<OutputFile>, String> {
    let base: HashSet<String> = baseline.into_iter().collect();
    let mut result = Vec::new();
    let entries = fs::read_dir(&state.output_dir).map_err(|e| e.to_string())?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if base.contains(&name) {
            continue;
        }
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let size = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        result.push(OutputFile {
            name,
            size,
            path: path.to_string_lossy().to_string(),
        });
    }
    result.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(result)
}

/// 执行前快照输出目录文件名（供 list_output_files 做差集）。
#[tauri::command]
pub fn snapshot_output_dir(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    if let Ok(entries) = fs::read_dir(&state.output_dir) {
        for entry in entries.flatten() {
            if entry.path().is_file() {
                names.push(entry.file_name().to_string_lossy().to_string());
            }
        }
    }
    Ok(names)
}

/// 在资源管理器中打开指定文件夹。
#[tauri::command]
pub fn open_folder(path: String) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    Command::new("explorer")
        .arg(&path)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// 打开文件选择对话框（用 PowerShell 调 Windows 公共对话框，避免额外依赖）。
#[tauri::command]
pub fn pick_input_file(initial_dir: String) -> Result<Option<String>, String> {
    #[cfg(target_os = "windows")]
    {
        let ps = format!(
            "Add-Type -AssemblyName System.Windows.Forms; \
             $d = New-Object System.Windows.Forms.OpenFileDialog; \
             $d.InitialDirectory = '{}'; \
             $d.Filter = '视频文件 (*.mp4;*.avi;*.mkv;*.mov;*.flv;*.wmv;*.m4v)|*.mp4;*.avi;*.mkv;*.mov;*.flv;*.wmv;*.m4v|所有文件 (*.*)|*.*'; \
             if ($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {{ $d.FileName }}",
            initial_dir.replace('\'', "''")
        );
        let output = Command::new("powershell")
            .args(["-NoProfile", "-STA", "-Command", &ps])
            .output()
            .map_err(|e| e.to_string())?;
        let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if text.is_empty() {
            Ok(None)
        } else {
            Ok(Some(text))
        }
    }
    #[cfg(not(target_os = "windows"))]
    Ok(None)
}

/// 打开目录选择对话框。
#[tauri::command]
pub fn pick_output_dir(initial_dir: String) -> Result<Option<String>, String> {
    #[cfg(target_os = "windows")]
    {
        let ps = format!(
            "Add-Type -AssemblyName System.Windows.Forms; \
             $d = New-Object System.Windows.Forms.FolderBrowserDialog; \
             $d.SelectedPath = '{}'; \
             if ($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {{ $d.SelectedPath }}",
            initial_dir.replace('\'', "''")
        );
        let output = Command::new("powershell")
            .args(["-NoProfile", "-STA", "-Command", &ps])
            .output()
            .map_err(|e| e.to_string())?;
        let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if text.is_empty() {
            Ok(None)
        } else {
            Ok(Some(text))
        }
    }
    #[cfg(not(target_os = "windows"))]
    Ok(None)
}

#[tauri::command]
pub fn default_output_dir(state: State<'_, AppState>) -> Result<String, String> {
    Ok(state.output_dir.to_string_lossy().to_string())
}

/// 执行 ffmpeg 命令：替换占位符 -> 分词 -> 启动进程 -> 实时推日志事件。
#[tauri::command]
pub async fn run_ffmpeg(
    window: Window,
    state: State<'_, AppState>,
    command: String,
    input_path: String,
    output_dir: String,
) -> Result<i32, String> {
    if input_path.is_empty() {
        return Err("请先选择输入视频".to_string());
    }
    if !PathBuf::from(&input_path).exists() {
        return Err(format!("输入文件不存在：{}", input_path));
    }
    fs::create_dir_all(&output_dir).map_err(|e| e.to_string())?;

    let stem = PathBuf::from(&input_path)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "output".to_string());
    let output_base = PathBuf::from(&output_dir).join(stem);
    let resolved = command
        .replace("{input}", &input_path)
        .replace("{output}", &output_base.to_string_lossy());

    let tokens = shell_words::split(&resolved).map_err(|e| e.to_string())?;
    if tokens.is_empty() {
        return Err("命令为空".to_string());
    }

    let mut program = tokens[0].clone();
    let name_lower = program.to_lowercase();
    if name_lower == "ffmpeg" || name_lower == "ffmpeg.exe" {
        program = state.ffmpeg.to_string_lossy().to_string();
    } else if name_lower == "ffprobe" || name_lower == "ffprobe.exe" {
        program = state.ffprobe.to_string_lossy().to_string();
    }
    if !PathBuf::from(&program).exists() {
        return Err(format!("找不到可执行文件：{}", program));
    }

    let _ = window.emit("ffmpeg-log", format!("$ {}\n", resolved));

    let mut child = Command::new(&program)
        .args(&tokens[1..])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;

    // 把 stdout/stderr 读出来并推给前端（简单同步实现，避免额外依赖）。
    use std::io::Read;
    let mut combined = Vec::new();
    if let Some(mut out) = child.stdout.take() {
        let _ = out.read_to_end(&mut combined);
    }
    if let Some(mut err) = child.stderr.take() {
        let _ = err.read_to_end(&mut combined);
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&combined);
    let _ = window.emit("ffmpeg-log", text.to_string());

    Ok(status.code().unwrap_or(-1))
}
