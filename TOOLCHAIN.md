# 工具鏈與本機環境指南（TOOLCHAIN）

> 本文件記錄本專案的工具、實測版本、常用命令與踩雷規避守則。**開發機自 2026-12-27 起為 MacBook Pro M5／32 GB**；原 M4／24 GB 的實測數字保留作參考。命令一律從 repo 根目錄執行。

---

## 1. 本機硬體與工具實測

| 項目 | 實測規格 / 版本 | 路徑 |
| :--- | :--- | :--- |
| 硬體 | **Apple M5（10 核 CPU：4P＋6E／10 核 GPU）／32 GB** | macOS 27.2；內建螢幕 3024×1964 |
| 遊戲引擎 | **Godot Engine**（1a 用 `4.6.3`；目標 `4.8.x`，ADR-001 Rev.3） | M5 已裝 `4.6.3.stable`（`~/Applications/Godot.app`） |
| 核心引擎語言 | **Rust**（`mcgrady-san-core` + `godot-rust` `gdext` v0.5.4+） | M5 已裝 `1.101.0`（rustup，`~/.cargo/bin`） |
| NPU 推論橋接 | **Core ML**（`.mlpackage` via `ort` EP 或 Swift 靜態庫） | M4 38 TOPS Neural Engine（Phase 4–5 導入） |
| 3D 建模 | **Blender LTS**（glTF 2.0 `.glb`） | **M5 待安裝**（M4 原為 `5.2.2 LTS`） |
| 腳本與驗證 | Python 3 (`/opt/homebrew/bin/python3`) | 驗證器需要 `jsonschema`；沒裝就用 `uv run tools/validate_data.py` |
| 影音工具 | `ffmpeg` (`/opt/homebrew/bin/ffmpeg`) | 轉檔與分析輔助 |
| 本地 AI 生圖站 | **Image-gen**（mflux 0.25 於 `.venv-mflux25`；`flux3-klein`、`seedvr2-3b` 權重已就位；**`klein-4b` 與 ComfyUI 的 Juggernaut／IP-Adapter 權重未下載**） | `~/Gemini/Image-gen` |
| 本地音樂生產站 | **music-gen**（Route A：`ACE-Step 1.5` `6d467e4`，裝在 `~/acestep-bench/ACE-Step-1.5`；Route B：`.venv`／`mido 1.3.3`、`abc2midi`、`fluidsynth 2.5.7`、`ffmpeg 8.1.2`、`MuseScore_General.sf3`） | `~/Gemini/music-gen` |

---

## 2. 常用開發命令

```bash
# 資料完整性驗證（修改 data/ 後必跑）
python3 tools/validate_data.py

# 一鍵檢查（提交前必跑；含 Godot 匯入與 2D 棋盤）
tools/check.sh

# Godot 4.6.3 開啟編輯器
~/Applications/Godot.app/Contents/MacOS/Godot --editor --path game

# 執行 2D 除錯棋盤（要先編好 Rust 動態庫，跑過 tools/check.sh 即可）
~/Applications/Godot.app/Contents/MacOS/Godot --path game

# 預覽美術同步（乾跑）
python3 tools/sync_art_from_imagegen.py --dry-run
```

---

## 3. Image-gen 安全操作規範（依 M4 24GB 實測訂定，M5 32GB 未重測前沿用）

> 完整細節請見 `~/Gemini/Image-gen/TOOLCHAIN.md` 與 `docs/LOCAL-MODELS.md`。

1. **CWD 必須在 `~/Gemini/Image-gen` 根目錄**：腳本以相對路徑讀取 `workflows/` 並寫入 `./outputs/`，完成後再用 `tools/sync_art_from_imagegen.py` 同步進 `game/assets/`。
2. **嚴禁多模型並跑**：ComfyUI、mflux 與 `SeedVR2-3B` 必須分時單獨執行。
3. **24GB 禁用清單**：
   - `z-image-turbo` 官方 F32（31GB 必被系統 SIGKILL）
   - `qwen-image-2512`（24GB 滿載卡頓，每步 83s）
   - `klein-9b`（非商用 NC，嚴禁進入正式遊戲資產）
4. **ComfyUI 長批次防 MPS OOM**：
   - 啟動前先清殭屍：`pkill -9 -f "main.py --force-fp16"`、`lsof -ti :8188 | xargs -r kill -9`
   - 用穩定啟動方式：`venv/bin/python ComfyUI/main.py --force-fp16`
   - **每生成完 1 張**必送：`POST /free {"free_memory":true,"unload_models":true}`
   - 連續 ≥ 5 張失敗立即 fail-fast；除錯時查看 `POST /prompt` HTTP 400 的 `node_errors`
5. **高解析 `VAEDecodeTiled`**：必須傳滿 6 個參數（`tile_size 512 / overlap 64 / temporal_size 64 / temporal_overlap 8`）。
6. **`SeedVR2-3B` 放大上限**：短邊 `≤ 1536`（單次峰值約 18GB）。
7. **鎖臉參考圖預處理**：裁切至僅留臉部與頭髮，統一 **640×640 正方形**（避免帶入現代服裝與偵測失敗）。
8. **商用授權檢核**：mflux 批次腳本一律經 `recipes/local_models.py` 的 `require(key, "commercial")`。

---

## 4. `music-gen` 安全操作與 ACE 升級規範（記憶體數字為 M4 24GB 實測）

> 完整音樂架構、Stems 工作流與授權對照請見 [docs/AUDIO_PIPELINE.md](docs/AUDIO_PIPELINE.md) 及 `~/Gemini/music-gen/TOOLCHAIN.md`。

1. **雙軌環境設定**：
   - **Route A（`ACE-Step 1.5 turbo`）**：M5 的安裝位置就是 `prompt2bgm.py` 的預設 `ACESTEP_HOME`，不必另外指定：
     ```bash
     ~/acestep-bench/ACE-Step-1.5/.venv/bin/python \
       ~/Gemini/music-gen/tools/prompt2bgm.py "<prompt>" 60 20260807 105
     ```
   - 保留 `prompt2bgm.py` 中的 `mx.random.seed(SEED)`（修復 upstream MLX LM seed bug）；**只用 `acestep-v15-turbo` + `0.6B` LM**，禁用非蒸餾 `base`/`sft`（issue #1259）與 `XL 4B`。
   - **Route B（ABC / `mido` → FluidSynth）**：M5 的 `.venv`（`mido 1.3.3`）、工具與 `MuseScore_General.sf3` 皆已就緒。
2. **ACE 升級實測評估（2026-12-27）**：
   - M4 機的 `ACE-Step-1.5`（`ca1e85fe`，2026-08-29）距上游 `main`（`2e59c9d0`）僅差 1 筆 README 文件 commit（`#1409`）；M5 的是較舊的 `6d467e4`（2026-06-26）。
   - 新一代升級目標為 **`ACE-Music/ACE-Music-V1-Flash`**（2026-12-11），新增 `--abc`、`--score`（本專案用這個，不用 `--cover`）、`retake`/`replace`、`acemusic separate` 拆 Stems 與 `.ogg` 直出。
3. **M4 24GB 記憶體紅線**：
   - `ACE-Step 1.5 turbo` 單跑峰值約 `20.7 GB`；嚴禁與 `Image-gen` 或 Godot 並跑。
   - `ACE Music v1 Flash` 預設 MLX 雙載約 `24.9 GB`（LM 4-bit + draft `7.9 GB` + DiT/decoder 含 cache `17 GB`），於 24GB M4 **必須使用 `--staged` 或 `--backend cpp`**（Metal/GGML：LM 4-bit `4.3 GB` + DiT `5.2 GB`）。
4. **授權門檻提醒**：
   - `ACE-Step 1.5`：code/weights 皆 **MIT**（無條件商用）。
   - `ACE Music v1 Flash`：weights 採 **Community License**（年總營收 > **USD 500,000** 須 30 日內書面通知 `support@acemusic.ai` 另簽授權；公開散布產品須於 Credits／關於頁標註 `ACE Music` `https://acemusic.ai`）。
   - `FluidSynth`：LGPL，**僅供離線渲染，絕不嵌入遊戲本體**。

---

## 5. Blender 5.2.2 → Godot 4.6.3 匯出標準

- **格式**：glTF Binary (`.glb`)
- **單位與座標**：公尺制（1 Pointy-Top 六邊形戰場格：外接圓半徑 `2.5m`，對邊距約 `4.33m`）、Y-Up（glTF 自動轉換）、套用縮放與旋轉（Apply Transforms）。
- **貼圖**：PBR 金屬粗糙度工作流（Albedo / Normal / Roughness-Metallic），單模型貼圖預設 `1024×1024`（主城建築 `2048×2048`）。
- **士兵 LOD**：用於 `MultiMeshInstance3D` 的士兵模型目標 `≤ 800 tris`（LOD1 `≤ 300 tris`），確保 M4 上千兵同屏穩跑 60 FPS。

---

## 6. Rust 核心建置與 M4 24GB 記憶體調度（ADR-003 Rev.2 / ADR-010）

```bash
# 安裝 Rust（macOS Apple Silicon，Phase 1 開工前執行）
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup target add aarch64-apple-darwin

# 編譯與測試純 Rust 核心（不需開啟 Godot）
cargo test --manifest-path rust/Cargo.toml
cargo build --release --target aarch64-apple-darwin --manifest-path rust/Cargo.toml
```

- **24GB 統一記憶體 NPU 規範**：
  - 輕量 Core ML 盤面評估模型（`5–15 MB` FP16/INT8）可常駐記憶體，推論延遲 `< 1–2ms`。
  - 選配 1B–3B 本地對話模型（軍師即時建言／椒房殿宮宴對話，約 `1.5–2GB`）**僅於大廳或內廷按需載入，進入 3D 戰場前自動卸載**，絕不與戰場貼圖及 MetalFX 搶記憶體。
