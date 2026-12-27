# 專案協作與開發守則（AGENTS.md）

本文件定義 AI 代理與人類開發者於 `/Users/mcgradymac/Gemini/mcgrady-san` 工作區協作時必須遵守的規範。

## 1. 語言與文件規範
- 所有溝通、註解、規劃文件與遊戲內顯示文字一律使用 **繁體中文（台灣）**。
- 程式碼識別符、JSON key、檔案名稱與 `Image-gen` Prompt 一律使用清晰英文 `snake_case`（類別名 `PascalCase`）。
- 每當完成任何 WBS 任務或改變架構決策，必須同步更新 [STATUS.md](file:///Users/mcgradymac/Gemini/mcgrady-san/STATUS.md)。

## 2. 架構紅線
- **三層嚴格解耦（ADR-003 Rev.2）**：確定性核心模擬與 AI 邏輯位於 **`rust/mcgrady-san-core/`**（純 Rust crate，**嚴禁**引入任何 Godot API 或 UI 依賴）；**`rust/mcgrady-san-gdext/`** 僅做薄型 `godot-rust`（`gdext`）橋接；`game/` GDScript 僅負責 3D 表現、Shader、音效與 Retina UI。
- **戰場拓撲原則**：1995 年原版為四向方格，但本寫實 3D 重製版依 `ADR-002 (Rev.2)` 升級為 **Pointy-Top 六邊形網格（Hex Grid）**——地圖 JSON 採 **Odd-R Offset** 儲存，核心運算採 **Axial/Cube `(q, r, s)`**（`s = -q - r`）、Cube 距離 `max(|dq|, |dr|, |ds|)`、**6 方向朝向（E/NE/NW/W/SW/SE）** 與 **6 向風向**。
- **單一真相來源**：規則、陣型、兵種、特技、官爵、城池、武將、寶物、劇本、後宮與 AI 人格皆儲存於 `data/`；程式碼內不得寫死平衡常數。
- **確定性模擬**：戰鬥與單挑內所有隨機判定須經注入之 PRNG seed，利於重播與測試。

## 3. 驗證紀律
- 每次新增或修改 `data/**/*.json` 後，**必須**執行並通過：
  ```bash
  python3 /Users/mcgradymac/Gemini/mcgrady-san/tools/validate_data.py
  ```
- 每次修改 `rust/mcgrady-san-core/` 後，**必須**執行並通過：
  ```bash
  cargo test --manifest-path /Users/mcgradymac/Gemini/mcgrady-san/rust/Cargo.toml
  ```
- 每次修改 `game/project.godot` 或表現層腳本後，**必須**執行 Godot 無頭啟動檢查：
  ```bash
  /Applications/Godot.app/Contents/MacOS/Godot --headless --path /Users/mcgradymac/Gemini/mcgrady-san/game --quit
  ```

## 4. Clean-Room 版權與開源合規紅線
- **專案定位**：`mcgrady-san` 為**完全開源（MIT License）、非商業用途、專為 Apple Silicon 打造之 Open Project**。
- 僅可使用公有領域之三國歷史、地名、《三國演義》典故與原創設計。
- **嚴禁**解包、引用或複製光榮原版執行檔、`KAODATA.S5` 頭像、地圖點陣素材、服部隆之原版配樂錄音或逐字對話文本。
- 使用 `/Users/mcgradymac/Gemini/Image-gen` 產出正式遊戲資產時，**僅限可商用授權模型**（如 `klein-4b`、`FLUX.1-schnell GGUF + PuLID`、`SeedVR2-3B`、`Juggernaut XL`、符合條件之 `flux3-klein`），嚴禁使用 `klein-9b` 等非商用權重。
- 使用 `/Users/mcgradymac/Gemini/music-gen` 產出正式音樂時，**FluidSynth（LGPL）嚴禁嵌入遊戲本體**，僅供離線渲染為 `.ogg`/`.wav`；`ACE-Step 1.5`（MIT）可無條件商用；若升級採用 `ACE Music v1 Flash`，須遵守其 Community License（個人與關聯企業年總營收逾 **USD 500,000** 須於 30 日內書面通知 `support@acemusic.ai` 另簽授權，且公開散布之產品須於 Credits／關於頁與專案頁面標註 `ACE Music` `https://acemusic.ai`）。
