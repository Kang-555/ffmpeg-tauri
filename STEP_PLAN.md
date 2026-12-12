# 执行清单：ffmpeg-tauri 扁平便携包

> 状态：已完成 ｜ 进度：3/3 ｜ 更新时间：2026-12-12 09:38

## 步骤

- [x] 步骤1：改 tauri.conf.json 的 resources 为 map 形式（ffmpeg/ffprobe 落到 exe 同级） —— 已完成
- [x] 步骤2：重新打包（build.bat / --no-bundle）并检查是否是扁平结构 —— 已完成
- [x] 步骤3：清理旧的 _up_ 与脏 dist-portable，生成干净分发目录并验证 —— 已完成

## 当前步骤说明

- 全部完成。分发目录：D:\devProjects\Crx\ffmpeg-tauri\dist-portable（约 202.7MB）

## 完成记录

- 历史（已完成）：dev/打包环境问题全部修复；open_folder 改为 explorer /select；输出固定到 exe 同级 output；已能产出 --no-bundle 便携 exe（9.3MB）+ _up_\bin\ 下的 ffmpeg/ffprobe。
- 步骤1：tauri.conf.json 的 bundle.resources 由数组改为 map（"../bin/ffmpeg.exe": "ffmpeg.exe" 等）。验证：JSON 解析通过，resources 为对象形式。
- 步骤2：删旧 _up_ 后运行 build.bat 重新打包成功（1m15s）。验证：release 顶层平铺 ffmpeg-tauri.exe(9.3MB) + ffmpeg.exe(96.8MB) + ffprobe.exe(96.6MB)，_up_ 消失，output/ 已建。map 形式生效。
- 步骤3：删除含脏缓存的旧 dist-portable，重建并只拷入 4 项：ffmpeg-tauri.exe、ffmpeg.exe、ffprobe.exe、output/。验证：无多余目录（无 .webview2）、共约 202.7MB、exe 时间戳 09:34:55 为最新构建；main.rs 查找首选 exe 同级 ffmpeg.exe，output 目录按 exe_dir/output 创建。分发目录就绪。
