# 执行清单：ffmpeg-tauri 项目

> 状态：进行中 ｜ 进度：3/5 ｜ 更新时间：2026-12-11 20:42

## 步骤

- [x] 步骤1：初始化项目骨架（目录 + package.json + vite 配置 + 复制 bin） —— 已完成
- [x] 步骤2：Rust 后端（tauri.conf.json + Cargo.toml + main.rs + commands.rs：执行 ffmpeg/列文件/打开文件夹） —— 已完成
- [x] 步骤3：前端三栏界面（index.html + style.css + features.js + main.js） —— 已完成
- [ ] 步骤4：npm install 与编译验证（tauri build） —— **进行中**
- [ ] 步骤5：产物验证与运行测试

## 当前步骤说明

- 做什么：npm install 安装依赖，运行 tauri build 编译
- 涉及文件：package.json（执行）
- 预期产出：编译通过，生成 exe

## 完成记录

- 步骤1：创建目录结构（src/, src-tauri/src, src-tauri/icons, bin/），复制 ffmpeg.exe/ffprobe.exe 到 bin/，创建 package.json、vite.config.js、.gitignore。验证：package.json JSON 解析通过。
- 步骤2：编写 Rust 后端。tauri.conf.json（窗口 1100x700、resources 带 bin 下两个 exe、图标空用默认）；Cargo.toml（tauri 2、serde、shell-words）；main.rs（setup 计算 ffmpeg/output 路径并 manage AppState）；commands.rs（run_ffmpeg 占位符替换+分词+进程执行+emit 日志、list_output_files/snapshot_output_dir、open_folder、pick_input_file/pick_output_dir 用 PowerShell 对话框、default_output_dir）。验证：JSON 解析通过，7 个注册命令均有实现。
- 步骤3：前端三栏界面。features.js（截图/转码功能注册表）、index.html（三栏结构）、style.css（深色日志窗口、悬停高亮等）、main.js（invoke 后端、listen 日志事件、功能按钮、结果双击打开文件夹、占位符命令执行）。验证：node --check 语法通过。
