import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { FEATURES } from "./features.js";

const $ = (id) => document.getElementById(id);

const inputPath = $("input-path");
const outputDir = $("output-dir");
const commandBox = $("command");
const logBox = $("log");
const results = $("results");
const runBtn = $("run");

let lastInputDir = "";
let baseline = [];

function appendLog(text) {
  if (!text) return;
  logBox.textContent += text;
  logBox.scrollTop = logBox.scrollHeight;
}

function formatSize(bytes) {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / 1024 / 1024).toFixed(1)} MB`;
}

function renderResults(files) {
  results.innerHTML = "";
  for (const f of files) {
    const item = document.createElement("div");
    item.className = "result-item";
    item.innerHTML = `<div>${escapeHtml(f.name)} <span class="size">(${formatSize(f.size)})</span></div><div class="size">${escapeHtml(f.path)}</div>`;
    item.addEventListener("dblclick", () => {
      invoke("open_folder", { path: f.path }).catch((e) => appendLog(`\n[打开失败] ${e}\n`));
    });
    results.appendChild(item);
  }
}

function escapeHtml(s) {
  return String(s).replace(/[&<>"']/g, (c) => ({
    "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;",
  }[c]));
}

async function init() {
  const dir = await invoke("default_output_dir");
  outputDir.value = dir;
  lastInputDir = dir;

  // 功能按钮
  const container = $("feature-buttons");
  for (const feature of FEATURES) {
    const btn = document.createElement("button");
    btn.textContent = feature.name;
    btn.addEventListener("click", () => { commandBox.value = feature.command; });
    container.appendChild(btn);
  }

  // 实时日志事件
  await listen("ffmpeg-log", (event) => appendLog(event.payload));

  $("pick-input").addEventListener("click", async () => {
    const path = await invoke("pick_input_file", { initialDir: lastInputDir });
    if (path) {
      inputPath.value = path;
      lastInputDir = path.substring(0, path.lastIndexOf("\\"));
    }
  });

  $("pick-output").addEventListener("click", async () => {
    const path = await invoke("pick_output_dir", { initialDir: outputDir.value || dir });
    if (path) outputDir.value = path;
  });

  runBtn.addEventListener("click", async () => {
    if (!inputPath.value) {
      appendLog("\n[提示] 请先选择输入视频\n");
      return;
    }
    runBtn.disabled = true;
    logBox.textContent = "";
    try {
      baseline = await invoke("snapshot_output_dir");
      const code = await invoke("run_ffmpeg", {
        command: commandBox.value,
        inputPath: inputPath.value,
        outputDir: outputDir.value || dir,
      });
      appendLog(`\n[结束] 退出码 ${code}\n`);
      const files = await invoke("list_output_files", { baseline });
      renderResults(files);
    } catch (e) {
      appendLog(`\n[错误] ${e}\n`);
    } finally {
      runBtn.disabled = false;
    }
  });
}

init();
