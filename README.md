# mcgrady-san

> **開源 · 作者不營利 · 專為 Apple Silicon 打造的現代寫實 3D《三國志5 威力加強版》重製計劃。**
>
> **本專案為非官方的愛好者作品，與原作權利人無關，未獲其授權或背書。**

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Platform: macOS Apple Silicon](https://img.shields.io/badge/Platform-macOS%20Apple%20Silicon-000000?logo=apple&logoColor=white)](TOOLCHAIN.md)
[![Engine: Godot 4.6.3 Metal](https://img.shields.io/badge/Engine-Godot%204.6.3%20Metal-478CBF?logo=godotengine&logoColor=white)](PROJECT_PLAN.md)
[![Core: Rust](https://img.shields.io/badge/Core-Rust%20%2B%20gdext-DEA584?logo=rust&logoColor=black)](PROJECT_PLAN.md)
[![Status: Phase 1a not started](https://img.shields.io/badge/Status-Phase%201a%20not%20started-lightgrey)](STATUS.md)

---

## 專案宣言

- **開源（MIT License）**：本倉庫的程式碼、JSON Schema、規則資料與原創文件採用 **MIT 授權**，歡迎社群自由學習、研究、提 Issue 與發送 Pull Request。
- **作者不營利**：純粹出於對經典三國大戰略遊戲與漢末歷史考據的熱愛而發起，作者不營利，也不設課金機制；程式碼授權（MIT）不限制商用。
- **專為 Apple 打造（Apple Silicon First）**：從底層架構就針對 macOS / Apple Silicon（M 系列晶片，基準機 M4 / 24 GB）量身設計，充分釋放 **Metal Forward+ / HDR / MetalFX**、**純 Rust 原生 `aarch64-apple-darwin` 核心模擬** 與 **Apple Neural Engine（Core ML NPU）** 的異質運算優勢，並規劃原生 **Trackpad 多指手勢、Game Mode、ProMotion 120Hz 自適應與 iCloud Drive 跨 Mac 同步**。
- **版權原則**：**不包含、不解包、不散布光榮原版的程式、圖像（含 `KAODATA.S5` 頭像與地圖點陣圖）、音樂錄音或對白文本**；程式碼、美術與音訊皆為自製。遊戲規則參考公開考據，部分數值目前沿用考據結果；Phase 1a 校準時會把陣型、地形防禦與官爵三張表換成自訂值，其餘暫不更換。亦避免使用現代商業遊戲的二創角色名（驗證腳本目前只檢查公主檔的一個名字，其餘靠人工審閱）。

---

## 核心特色一覽

- **雙模式開關（`classic_pk` / `realistic`）**：兼顧原汁原味演義奇術（仙術/幻術/城防四大絕招）與寫實史實體驗。
- **Pointy-Top 六邊形寫實 3D 戰場**：由原版四向方格升級為六邊形拓撲（Odd-R 儲存 + Axial/Cube 運算、6 朝向、4 級側背倍率、6 向順風火勢），結合 GPU Compute + `MultiMesh` + VAT 呈現千人寫實軍團。
- **五圍武將能力**：在原版的武力、智力、政治、魅力之外新增**統帥**，讓善於帶兵的名將與單挑猛將各有所長。
- **經典 12 陣型 × 方案 B 兵種正交體系**：鎖定原版 `4×3` 陣型肌肉記憶並考據擴充陣（武侯八陣、偏廂車陣、玄襄疑兵、轒轀衝車）；導入無庫存 **4 基礎兵科 + 12 地域精銳兵種**，賦予 47 座城池真實地緣價值。
- **類《成吉思汗4》內廷後宮與王朝傳承（可開關）**：20 點宮宴互動、懷胎 10 月、雙性別世子/公主 50/50 誕生與四大成年出路（招婿封駙馬、外交和親 48 月同盟、巾幗入仕、女儲君繼承）、血親禁婚防呆，已考據入庫 **46 位**（22 諸侯公主／郡主 + 24 三國著名美女）。
- **四層次協同 AI + 歷史君主人格**：拒絕對骰子作弊；結合大戰略前後方輸血、戰場 4 張影響力地圖、Combo 排程、1/2-ply 無頭推演與 **8 組君主人格權重**，並預留 `EvaluatorTrait` 接軌 Core ML NPU 盤面評估網路。
- **進階寫實與終局防疲勞系統**：可開關戰場迷霧與 `無當飛軍` 伏擊、四季氣候戰術化（春漲水、夏泥濘、秋易燃、冬北國河面結冰與耗糧 `1.3×`）、輕量確定性戰役重播（`.msanreplay`）、電影級 Action Cam、動態四季／危機交響配樂，以及前線都督委任軍團、威望勸降與「反霸同盟」終局決戰。

---

## 核心技術棧

| 層級 | 技術選型 | 備註 |
| :--- | :--- | :--- |
| 遊戲引擎 | **Godot Engine（原生 Metal Forward+ / HDR / MetalFX）** | Phase 1a 用 `4.6.3`；目標 `4.8.x`，1b 開工前實測通過再換 |
| 核心模擬與 AI | **Rust `mcgrady-san-core` + `godot-rust` (`gdext` v0.5.4+)** | `aarch64-apple-darwin`、Rayon 多執行緒 |
| NPU 加速 | **Core ML（ANE）**（透過 `EvaluatorTrait`） | 輕量盤面評估網路 + 選配本地對話模型 |
| 3D 資產管線 | **Blender LTS（glTF 2.0 `.glb`）** | `5.2.2 LTS` |
| 離線 AI 美術管線 | **Image-gen（ComfyUI + mflux MLX）** | 僅限合法授權模型，離線匯入 |
| 離線音樂管線 | **music-gen（`ACE-Step 1.5` / `ACE Music v1 Flash` + ABC/FluidSynth）** | 雙軌離線渲染為 `.ogg` / `.wav` |
| 資料驅動層 | **JSON + JSON Schema**（Python 驗證器 / Rust `serde`） | **15 份 Schema**、`30/30` 合法 JSON 已通過 |
| 目標平台 | **macOS Apple Silicon**（基準機：M4 / 24 GB RAM） | 1920×1080 / Retina HiDPI 60 FPS |

---

## 專案目錄結構

```text
mcgrady-san/
├── README.md                        # 專案總覽與開源宣言（本檔）
├── LICENSE                          # MIT License
├── PROJECT_PLAN.md                  # 完整詳細開發規劃書 v2.3（架構/演算法/WBS）
├── STATUS.md                        # 活體專案狀態追蹤、Checklist 與 ADR（SSOT）
├── TOOLCHAIN.md                     # Apple Silicon 工具鏈與本機操作規範
├── AGENTS.md                        # AI 與人類協作開發守則
├── SAN5PK_MAC_REMAKE_RESEARCH.md    # 前期考據報告（1995 原版機制與實機介面拆解）
├── .gitignore
├── docs/
│   ├── DATA_SCHEMA.md               # 資料結構設計與實體關聯圖（ER Diagram）
│   ├── BATTLE_RULES_1A.md           # Phase 1a 戰鬥規則（P1-3a 照這份實作）
│   ├── UI_WIREFRAMES.md             # 7 大核心介面 ASCII Wireframe（16:9 Retina）
│   ├── ART_PIPELINE.md              # 寫實美術命名、Prompt 與離線生產規範
│   ├── AUDIO_PIPELINE.md            # 動態四季交響配樂、Foley 與語音管線
│   ├── EXTRA_FORMATIONS_RESEARCH.md # 三國史實與演義擴充陣型考據提案
│   ├── HAREM_DYNASTY_SYSTEM.md      # 類《成吉思汗4》內廷後宮與血脈傳承規格
│   ├── PRINCESSES_REGISTRY.md       # 22 位諸侯公主考據與宗女冊封補位規格
│   ├── FAMOUS_BEAUTIES_REGISTRY.md  # 24 位三國著名美女／才女／女傑考據名冊
│   ├── UNITS_AND_ELITES.md          # 兵種系統方案 B（4 基礎兵科 + 12 地域精銳）
│   ├── AI_ARCHITECTURE.md           # 四層次協同 AI、君主人格與無頭壓測規格
│   └── ENHANCED_SYSTEMS.md          # 迷霧、四季戰術化、重播鏡頭、macOS 原生與終局防疲勞
├── research/officers/               # 人物考據（名冊與逐條附原文引文的考據檔，不是遊戲資料）
├── data/                            # 100% 純資料驅動層（支援 PK 編輯器與 Mod）
│   ├── schemas/                     # 15 份 JSON Schema 驗證規格
│   ├── rules/                       # 核心規則真資料（常數/12陣型/4+12兵種/32+4特技/官爵/AI人格）
│   ├── world/                       # 47 座城池拓撲連線與座標
│   ├── officers/                    # 武將主表（Phase 0 含 12 位代表名將範本）
│   ├── consorts/                    # 後宮妃嬪與公主主表（24 名媛 + 22 諸侯公主）
│   ├── treasures/                   # 寶物主表（Phase 0 含 10 件代表寶物範本）
│   ├── scenarios/                   # 11 劇本初始設定（含 184 黃巾之亂範本）
│   ├── battle_maps/                 # Pointy-Top 六邊形戰場地圖（含洛陽・虎牢關 MVP）
│   ├── battle_setups/               # 對戰編制（雙方武將、兵力、陣型與部署）
│   └── events/                      # 歷史事件觸發器與效果定義
├── rust/                            # Rust 核心模擬與 GDExtension 橋接（已有資料載入、尋路、移動指令與橋接）
│   ├── mcgrady-san-core/            # 純 Rust crate（確定性模擬 / Rayon AI / serde / cargo test）
│   │   └── src/                     # grid / battle / strategic / duel / dynasty / ai / replay / events / data
│   └── mcgrady-san-gdext/           # godot-rust (gdext v0.5.4+) 薄型橋接層
├── game/                            # Godot 表現層專案根目錄（目前只有 2D 除錯棋盤，其餘規劃中）
│   ├── project.godot                # macOS Metal Forward+ / HiDPI 設定
│   ├── scenes/                      # Godot 視覺場景層（已有 debug_board；main_menu/world_map/battle/duel/ui 規劃中）
│   ├── shaders/                     # 四季地形混色、水體與柔和六邊形投影 Shader
│   ├── assets/                      # portraits / consorts / events / treasures / models / textures / audio
│   └── tests/                       # 表現層整合測試
└── tools/
    ├── check.sh                     # 一鍵檢查（提交前必跑）
    ├── validate_data.py             # JSON Schema、外鍵、47 城連通性、戰場地圖驗證器（需 jsonschema）
    ├── test_validate_data.py        # 驗證器的反向測試（89 種壞法都要抓到）
    ├── check_links.py               # Markdown 本地連結檢查
    └── sync_art_from_imagegen.py    # 離線寫實美術資產同步工具
```

---

## 快速開始

> 目前在 **Phase 1a**（Phase 0 已完成；Rust 資料載入、六邊形尋路、Godot 橋接探針與 2D 棋盤第一段「看與移動」已完成，還不能戰鬥）。

```bash
# 1. 驗證所有 JSON 資料、外鍵參照與 47 城雙向連通圖
python3 tools/validate_data.py

# 2. 一鍵檢查：資料、反向測試、文件連結、Rust、Godot 匯入與 2D 棋盤（沒裝的會標 SKIP）
tools/check.sh

# 3. 開啟 Godot 編輯器（macOS）
~/Applications/Godot.app/Contents/MacOS/Godot --editor --path game

# 4. 執行 2D 除錯棋盤（要先跑過第 2 步，編好 Rust 動態庫）
~/Applications/Godot.app/Contents/MacOS/Godot --path game

# 5. 預覽同步離線美術資產（乾跑模式）
python3 tools/sync_art_from_imagegen.py --dry-run
```

---

## 文件導覽

### 根目錄治理與藍圖
- 完整詳細規劃書：[PROJECT_PLAN.md](PROJECT_PLAN.md)
- 進度與架構決策（SSOT）：[STATUS.md](STATUS.md)
- Apple Silicon 工具鏈：[TOOLCHAIN.md](TOOLCHAIN.md)
- 協作與開發守則：[AGENTS.md](AGENTS.md)
- 1995 原版前期考據報告：[SAN5PK_MAC_REMAKE_RESEARCH.md](SAN5PK_MAC_REMAKE_RESEARCH.md)

### 專題設計規格（`docs/`）
- 資料結構與 ER Diagram：[docs/DATA_SCHEMA.md](docs/DATA_SCHEMA.md)
- 16:9 Retina 介面線框圖：[docs/UI_WIREFRAMES.md](docs/UI_WIREFRAMES.md)
- 寫實美術生產管線：[docs/ART_PIPELINE.md](docs/ART_PIPELINE.md)
- 立繪依身分分造型與表情：[docs/PORTRAIT_ARCHETYPES.md](docs/PORTRAIT_ARCHETYPES.md)
- 動態四季交響配樂與語音管線：[docs/AUDIO_PIPELINE.md](docs/AUDIO_PIPELINE.md)
- 擴充陣型考據提案：[docs/EXTRA_FORMATIONS_RESEARCH.md](docs/EXTRA_FORMATIONS_RESEARCH.md)
- 內廷後宮與王朝血脈傳承：[docs/HAREM_DYNASTY_SYSTEM.md](docs/HAREM_DYNASTY_SYSTEM.md)
- 諸侯公主考據名冊：[docs/PRINCESSES_REGISTRY.md](docs/PRINCESSES_REGISTRY.md)
- 三國著名美女考據名冊：[docs/FAMOUS_BEAUTIES_REGISTRY.md](docs/FAMOUS_BEAUTIES_REGISTRY.md)
- 兵種系統方案 B（4+12）：[docs/UNITS_AND_ELITES.md](docs/UNITS_AND_ELITES.md)
- 四層次協同 AI 架構：[docs/AI_ARCHITECTURE.md](docs/AI_ARCHITECTURE.md)
- 進階寫實、重播、macOS 原生與終局防疲勞：[docs/ENHANCED_SYSTEMS.md](docs/ENHANCED_SYSTEMS.md)

---

## 授權與致謝

- **專案授權**：本倉庫的程式碼、JSON Schema、規則資料與原創文件採用 [MIT License](LICENSE)（Copyright © 2026 Jordanplus）。
- **歷史與典籍**：三國歷史、地名、《三國志》、《後漢書》與《三國演義》皆屬公有領域。
- **開源與工具生態致謝**：
  - [Godot Engine](https://godotengine.org/)（MIT License）
  - [Rust](https://www.rust-lang.org/)（MIT / Apache-2.0）與 [godot-rust (`gdext`)](https://github.com/godot-rust/gdext)
  - [Blender](https://www.blender.org/)（GPL，僅用於離線建模匯出 `.glb`）
  - **音樂離線生產生態**：選配使用 [ACE Music](https://acemusic.ai)（`ACE-Step 1.5` MIT / `ACE Music v1 Flash` Community License）與 FluidSynth（LGPL，僅供離線渲染為 `.ogg`/`.wav`，**不嵌入遊戲本體**）
  - `MuseScore_General.sf3` Soundfont（MIT）
