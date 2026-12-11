# ffmpeg-tauri 目录结构说明

基于 Tauri 2 + Vite 构建的 FFmpeg GUI 桌面应用。前端为纯 HTML/CSS/JS，后端为 Rust，通过 Tauri IPC 调用系统 FFmpeg 执行转码任务。

```
ffmpeg-tauri/
├── bin/                        # FFmpeg 二进制可执行文件（运行时依赖，不参与编译）
│   ├── ffmpeg.exe              # FFmpeg 主程序（音视频处理核心）
│   └── ffprobe.exe             # FFmpeg 媒体探测工具（读取媒体信息）
│
├── src/                        # 前端源码（Vite 项目根）
│   ├── features.js             # 功能模块（音视频处理逻辑）
│   ├── index.html              # 应用入口页面
│   ├── main.js                 # 前端主脚本（页面初始化、事件绑定、与后端通信）
│   └── style.css               # 全局样式
│
├── src-tauri/                  # Rust 后端（Tauri 核心工程）
│   ├── src/
│   │   ├── commands.rs         # Tauri 自定义命令（list_output_files、snapshot_output_dir 等 IPC 接口）
│   │   └── main.rs             # 应用入口（启动 Tauri、定位 ffmpeg/ffprobe、创建 output 目录）
│   ├── build.rs                # Tauri 构建脚本（Cargo 编译阶段执行）
│   ├── Cargo.toml              # Rust 依赖与包配置（tauri 2、serde、shell-words）
│   └── tauri.conf.json         # Tauri 应用配置（窗口、打包资源、开发/构建命令）
│
├── .gitignore                  # Git 忽略规则
├── STEP_PLAN.md                # 开发步骤与计划文档
├── package.json                # 前端依赖与脚本（vite、@tauri-apps/cli）
├── vite.config.js              # Vite 配置（端口 1420、输出到 dist/）
└── 目录结构说明.md              # 本文档
```

## 目录与文件职责

### bin/
存放 FFmpeg 系列可执行文件，是应用的运行时依赖。`tauri.conf.json` 的 `bundle.resources` 将其随应用打包。

`src-tauri/src/main.rs` 启动时按以下顺序定位 ffmpeg.exe：
1. 优先取 exe 同级目录（打包模式，资源被释放到此处）；
2. 若不存在，向上最多查找 4 层目录，命中项目根的 `bin/`（开发模式）。

### src/（前端）
纯静态前端，不依赖任何 UI 框架。开发时由 Vite 托管在 `http://localhost:1420`（`vite.config.js` 中 `strictPort` 固定端口）；构建产物输出到 `dist/`，由 Tauri 打包时引用（`frontendDist: "../dist"`）。

### src-tauri/（后端）
标准 Tauri 2 Rust 工程：
- `main.rs` 负责初始化 AppState（ffmpeg/ffprobe 路径、output 目录）；
- `commands.rs` 暴露 Tauri 命令，供前端通过 `invoke` 调用（如输出目录文件列表、差集对比）；
- `Cargo.toml` 依赖：`tauri 2`、`serde`（序列化）、`shell-words`（命令行参数解析）；
- `build.rs` 是 Tauri 必需的编译期钩子。

### 运行产物（构建时生成）
- `dist/`：Vite 构建输出，由 `vite build` 生成；
- `src-tauri/target/`：Cargo 编译产物，dev 模式下 ffmpeg/ffprobe 依赖所在目录；
- `output/`：应用运行时生成，位于 exe 同级，用于存放转码输出文件。