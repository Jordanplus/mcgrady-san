# 專案狀態追蹤（STATUS — Single Source of Truth）

> **最後更新**：2026-12-27
> **當前階段**：`Phase 0 — 專案骨架與資料規格定案`
> **整體狀態**：🟢 規劃與基礎設施已就緒（準備啟動 `P0-6` 定妝測試或 `Phase 1 MVP`）

---

## 一、 階段總覽儀表板

| 階段 | 名稱 | 進度 | 狀態 |
| :--- | :--- | :---: | :---: |
| **Phase 0** | 專案骨架與資料規格定案 | `5 / 6` | 🟡 收尾中（僅剩 `P0-6` 美術定妝測試） |
| **Phase 1** | 寫實六邊形戰場原型（MVP） | `0 / 9` | ⚪ 未開始 |
| **Phase 2** | 47 城寫實大地圖與戰略循環 | `0 / 9` | ⚪ 未開始 |
| **Phase 3** | 單挑系統、PK 擴充與完整特技 | `0 / 9` | ⚪ 未開始 |
| **Phase 4** | 11 劇本資料、50+ 事件與 PK 編輯器 | `0 / 5` | ⚪ 未開始 |
| **Phase 5** | 寫實美術打磨、配樂與 macOS 打包 | `0 / 6` | ⚪ 未開始 |

---

## 二、 任務清單（對應 `PROJECT_PLAN.md` WBS）

### Phase 0：專案骨架與資料規格定案
- [x] `P0-1` 建立專案目錄骨架與治理文件（`README.md`、`PROJECT_PLAN.md`、`STATUS.md`、`TOOLCHAIN.md`、`AGENTS.md`、`.gitignore`、`docs/*`）
- [x] `P0-2` 建立 13 份 JSON Schema（`data/schemas/*.schema.json`）
- [x] `P0-3` 建立核心規則真資料（`constants.json`、12 陣型 `formations.json`、4+12 兵種 `units.json`、32+4 特技 `skills.json`、官爵與名聲 `ranks.json`、8 組君主人格 `ai_personalities.json`、47 城 `cities.json`）
- [x] `P0-4` 建立代表性測試範本資料（12 名將、24 名媛、22 諸侯公主、10 寶物、184 劇本、虎牢關戰場、2 歷史事件）
- [x] `P0-5` 初始化 Godot 4.6.3 專案（`game/project.godot`）、資料驗證器（`tools/validate_data.py`）與美術同步腳本（`tools/sync_art_from_imagegen.py`）
- [ ] `P0-6` 執行首批 `Image-gen`（`klein-4b`）三國名將寫實風格定妝測試（style probe）

### Phase 1（MVP）：寫實六邊形戰場原型
- [ ] `P1-1` Rust 工作區（`rust/mcgrady-san-core`）+ `serde` 載入 `data/` 與強型別定義
- [ ] `P1-2` Rust Pointy-Top 六邊形（Axial/Cube）與 A\* 尋路核心 + `cargo test`
- [ ] `P1-3` Rust 戰場傷害、鶴翼齊攻、傷兵與 30 日模擬 + `mcgrady-san-gdext` 橋接
- [ ] `P1-4` 天候、風向與火勢順風蔓延系統
- [ ] `P1-5` 寫實 3D 戰場 PBR 地形、HDR 光照與柔和六邊形投影 Shader
- [ ] `P1-6` GPU Compute + `MultiMeshInstance3D` + VAT 12 陣型寫實軍團視覺化
- [ ] `P1-7` 戰場 HUD（頂部 4 區/風向天氣雙圓盤/行動條/浮動卡）與首批立繪
- [ ] `P1-8` Rust 戰術 AI（影響力圖/`EvaluatorTrait`）與勝負結算畫面
- [ ] `P1-9` 確定性戰役重播（`.msanreplay`）與電影級 Action Cam 特寫鏡頭

### Phase 2：47 城寫實大地圖與戰略循環
- [ ] `P2-1` 中國 DEM 3D 沙盤與四季動態 Shader
- [ ] `P2-2` 全圖 47 城勢力連線沙盤（8 頁籤）
- [ ] `P2-3` 名聲→指令書與右上皇宮大殿議政面板（含精簡切換）
- [ ] `P2-4` 六大擔當官與 1 月年度評定會議
- [ ] `P2-5` 六大部門完整指令執行模組
- [ ] `P2-6` 外交特殊兵器研發與援軍延遲（`30/20/10日間`）
- [ ] `P2-7` JSON 存檔/讀檔系統與戰略 AI
- [ ] `P2-8` 戰略 ↔ 戰場閉環與戰後俘虜處置（`錄用/釋放/斬首`）
- [ ] `P2-9` 戰場迷霧、四季氣候戰術化與終局防疲勞（前線都督/威望勸降/反霸同盟）

### Phase 3：單挑系統、PK 擴充與完整特技
- [ ] `P3-1` 單挑狀態機（含方針、必殺珠、受傷武力紅字、換將/逃跑）
- [ ] `P3-2` 3D 寫實策馬演武舞台
- [ ] `P3-3` PK 獨立「單挑大會」（個人戰 / 團體接力戰）
- [ ] `P3-4` 補齊全部 32 項武將特技實作與測試
- [ ] `P3-5` 補齊 4 大城防隱藏絕招（火壁/大蛇薙/隕石/雷光）
- [ ] `P3-6` 雙模式開關（`classic_pk` / `realistic`）實裝
- [ ] `P3-7` 後宮宮宴、妃嬪親密度與爭寵狀態機（`rust/mcgrady-san-core/src/dynasty/harem.rs`）
- [ ] `P3-8` 子嗣四圍/特技遺傳、太傅培養與駙馬/讓位繼承（`rust/mcgrady-san-core/src/dynasty/lineage.rs`）
- [ ] `P3-9` 內廷「椒房殿」16:9 UI 與和親外交整合（`game/scenes/ui/palace_harem.tscn`）

### Phase 4：11 劇本資料、50+ 事件與 PK 編輯器
- [ ] `P4-1` 補齊 500+ 史實與奇人武將資料
- [ ] `P4-2` 補齊 44 件寶物與全部 11 個劇本
- [ ] `P4-3` 歷史事件引擎與 50+ 事件觸發鏈
- [ ] `P4-4` PK 內建編輯器（武將/城市/寶物/劇本）
- [ ] `P4-5` `Image-gen` 全量寫實美術批次生產

### Phase 5：寫實美術打磨、配樂與 macOS 打包
- [ ] `P5-1` 寫實情境插畫與 4K/8K 主視覺入庫
- [ ] `P5-2` 動態四季/勢力交響配樂、Foley 與語音管線（依 [docs/AUDIO_PIPELINE.md](file:///Users/mcgradymac/Gemini/mcgrady-san/docs/AUDIO_PIPELINE.md)）
- [ ] `P5-3` 音樂鑑賞模式（Soundware）
- [ ] `P5-4` M4 效能調校（MetalFX）、Rust Headless AI 競技場壓測與選配 Core ML NPU 模型訓練
- [ ] `P5-5` macOS ARM64 `.app` 匯出與簽章
- [ ] `P5-6` macOS 原生極致體驗（Trackpad 手勢、Game Mode、ProMotion 120Hz 自適應、iCloud Drive 同步）

---

## 三、 架構決策紀錄（ADR）

| 編號 | 決策主題 | 定案結論 | 關鍵理由 |
| :--- | :--- | :--- | :--- |
| **ADR-001 (Rev.2)** | 遊戲引擎選型 | **Godot 4.7.x（原生 Metal Forward+ / HDR / MetalFX / GPU Compute）** | 直連 Apple Metal 免 MoltenVK、內建 HDR 與 MetalFX 時間超解析升頻；本機目前 `4.6.3`，建議升級 `4.7.x` 吃滿完整效能 |
| **ADR-002 (Rev.2)** | 戰場網格拓撲 | **Pointy-Top 六邊形網格（Odd-R 儲存 + Axial/Cube 運算）** | 原版 1995 考據確為四向方格；但現代寫實 3D 重製版升級為六邊形，徹底消除斜向移動距離失真、強化鶴翼 6 鄰包圍齊攻、6 向順風火勢與更自然的 3D 地貌過渡 |
| **ADR-003 (Rev.2)** | 核心邏輯語言 | **路線 C：純 Rust `mcgrady-san-core` ＋ `mcgrady-san-gdext`（`godot-rust` v0.5.4+）** | 編譯 `aarch64-apple-darwin` 原生執行，Rayon 多執行緒加速 AI 搜尋與百局壓測（快 30–100 倍）；`serde` 強型別管理 500+ 武將與族譜；GDScript 僅負責表現層膠水與 Retina UI |
| **ADR-004** | 奇幻平衡爭議處理 | **雙模式開關（`classic_pk` / `realistic`）** | 同時滿足懷舊原味（仙術/幻術/隕石/雷光）與寫實史實派玩家需求 |
| **ADR-005** | 寫實美術生產管線 | **`/Users/mcgradymac/Gemini/Image-gen` 雙軌制** | `klein-4b`（Apache-2.0）產跨年齡 500+ 立繪；`Juggernaut XL` 鎖臉一致組產核心名將與事件 CG；嚴禁非商用權重 |
| **ADR-006** | 資料與 Mod 架構 | **全 JSON + JSON Schema + Python 驗證器** | 天然對接 PK 版武將/城市/寶物/劇本內建編輯器與社群 Mod |
| **ADR-007** | 後宮與血脈傳承 | **融合《成吉思汗4》可開關內廷系統（`enable_dynasty_harem`）** | 延長 50 年長局養成與繼承樂趣，與名聲/6 特技樹連動，程式層嚴格血親禁婚防呆 |
| **ADR-008** | 兵種與精銳體系 | **方案 B：無庫存 4 基礎兵科 ＋ 12 地域精銳兵種（與陣型正交）** | 保留五代單一兵力俐落節奏，賦予 47 城真實地緣價值，並極大化 `MultiMesh` 寫實軍團外觀辨識度 |
| **ADR-009** | 電腦 AI 架構 | **四層次協同 AI ＋ 資料驅動君主人格 ＋ 公平難度階梯** | 拒絕偷改骰子作弊；以 4 張六邊形影響力地圖、Combo 排程、1/2-ply 無頭推演與 Headless Arena 壓測達成真智慧 |
| **ADR-010** | Apple Silicon 異質運算 | **M4 CPU（Rust+Rayon）＋ GPU（MetalFX/HDR/Compute VAT）＋ NPU（Core ML `.mlpackage`）三核協同** | 各司其職發揮 24GB 統一記憶體效益；AI 預留 `EvaluatorTrait` 接輕量（5–15MB）盤面價值網路上 ANE，選配 1B–3B 對話模型進戰場前自動卸載 |
| **ADR-011** | 進階寫實、影音、重播與終局防疲勞 | **六大進階系統納入正式規劃（[AUDIO_PIPELINE.md](file:///Users/mcgradymac/Gemini/mcgrady-san/docs/AUDIO_PIPELINE.md)、[ENHANCED_SYSTEMS.md](file:///Users/mcgradymac/Gemini/mcgrady-san/docs/ENHANCED_SYSTEMS.md)）** | 涵蓋 Clean-Room 動態四季／危機交響配樂（鎖定 `/Users/mcgradymac/Gemini/music-gen`：Route A `ACE-Step 1.5` / 升級路線 `ACE Music v1 Flash` + Route B ABC/FluidSynth `make_loop.py`）與預烘語音、可開關戰場迷霧、四季氣候戰術化（冬河結冰/耗糧 `1.3×`）、確定性 `.msanreplay` + Action Cam、macOS 原生手勢/Game Mode/ProMotion/iCloud、以及都督/勸降/反霸同盟終局體系 |

---

## 四、 已知待辦與風險備註

1. **`P0-6` 定妝測試**：執行前須從 `/Users/mcgradymac/Gemini/Image-gen` 根目錄啟動，確認 `klein-4b` 權重已就位並使用 `require("klein-4b", "commercial")` 檢核。
2. **將軍官爵中高階細目**：`ranks.json` 中 `9,000–14,000` 區間已與實機畫面逐字核對；`14,500–20,000` 區間採經典漢制階梯補齊，後續進入 Phase 2 平衡時可再逐一校對微調。
3. **DEM 地形高度圖來源**：Phase 2 啟動前需挑選乾淨的開源/CC0 中國區域高度圖（SRTM / Natural Earth）進行 Blender 減面烘焙。
4. **`music-gen` 環境就緒與 ACE 升級決策**：`/Users/mcgradymac/Gemini/music-gen` Route B 尚缺 `.venv`（`mido`）；`ACE-Step-1.5` 本機 `ca1e85fe` 已近最新（距 HEAD 僅 1 筆 README commit），是否升級安裝新一代 `ACE Music v1 Flash`（需留意 `--staged`/`--backend cpp` 記憶體參數與 Community License USD 500k／Credits 標註條件）待使用者確認後啟動。

---

## 五、 變更紀錄（Changelog）

- **2026-12-27**：完成前期考據與 YouTube 4 支實機影片逐幀介面分析（更正戰場為正交四向方格、補齊實機將軍勇名表與 7 大介面規格）；完成 Phase 0 專案骨架、規劃與治理文件、9 份 JSON Schema、核心規則真資料（12 陣型/32+4 特技/官爵/47 城）、Godot 4.6.3 專案檔與自動化驗證器建置。
- **2026-12-27（擴充研究）**：完成三國時期史實與演義擴充陣型考據，排除原版既有 12 陣後提出 8 大候選新陣型（含 `MultiMeshInstance3D` 構圖與相容 JSON 規格），歸檔至 [docs/EXTRA_FORMATIONS_RESEARCH.md](file:///Users/mcgradymac/Gemini/mcgrady-san/docs/EXTRA_FORMATIONS_RESEARCH.md)。
- **2026-12-27（後宮規劃）**：新增類《成吉思汗4》內廷後宮與王朝血脈傳承系統規格（[docs/HAREM_DYNASTY_SYSTEM.md](file:///Users/mcgradymac/Gemini/mcgrady-san/docs/HAREM_DYNASTY_SYSTEM.md)）、`consorts.schema.json`、8 位三國名媛範本（`data/consorts/sample_consorts.json`）、`constants.json` 後宮常數與 `ADR-007`，並擴充 `validate_data.py` 驗證。
- **2026-12-27（諸侯公主考據）**：完成各君主之女完整考據與兩漢宗女冊封補位制度（[docs/PRINCESSES_REGISTRY.md](file:///Users/mcgradymac/Gemini/mcgrady-san/docs/PRINCESSES_REGISTRY.md)）、`princesses.schema.json` 與 22 位諸侯公主／郡主資料（[data/consorts/historical_princesses.json](file:///Users/mcgradymac/Gemini/mcgrady-san/data/consorts/historical_princesses.json)），並於 `validate_data.py` 加入 Clean-Room 禁詞檢核。
- **2026-12-27（著名美女考據）**：擴充 `data/consorts/sample_consorts.json` 至 **24 位**三國著名美女／才女／女傑（含蔡文姬、步練師、潘淑、徐氏、杜夫人、鄒氏、樊氏、郭女王、王異、辛憲英、張春華、王元姬、糜夫人、吳莧、夏侯徽、祝融夫人等），並建立 [docs/FAMOUS_BEAUTIES_REGISTRY.md](file:///Users/mcgradymac/Gemini/mcgrady-san/docs/FAMOUS_BEAUTIES_REGISTRY.md)。
- **2026-12-27（自生子嗣雙性別細化）**：於 `constants.json`、`docs/HAREM_DYNASTY_SYSTEM.md` 與 `docs/DATA_SCHEMA.md` 明確規範自生子嗣 50/50 誕生世子或公主，同享四圍/特技遺傳與太傅培養，並為成年公主設計四大出路（招婿封駙馬、外交和親、巾幗入仕帶兵任官、女儲君繼承）。
- **2026-12-27（ADR-002 Rev.2 戰場拓撲升級）**：依專案架構拍板，將寫實重製版戰場由正交四向方格升級為 **Pointy-Top 六邊形網格（Hex Grid）**（Odd-R 儲存 + Axial/Cube 運算、6 朝向、4 級側背倍率、6 向風向），全面同步 `constants.json`、`battle_map.schema.json`、`hulao_luoyang_mvp.json`、`validate_data.py` 與規劃文件。
- **2026-12-27（ADR-008 兵種系統方案 B 落地）**：新增 `units.schema.json`、`data/rules/units.json`（4 基礎兵科＋輕量相剋矩陣＋12 種地域精銳兵種）與 [docs/UNITS_AND_ELITES.md](file:///Users/mcgradymac/Gemini/mcgrady-san/docs/UNITS_AND_ELITES.md)，並與擴充陣型明確正交分工；`validate_data.py` 新增第 10 項驗證。
- **2026-12-27（ADR-009 四層次協同 AI 落地）**：新增 [docs/AI_ARCHITECTURE.md](file:///Users/mcgradymac/Gemini/mcgrady-san/docs/AI_ARCHITECTURE.md)、`ai_personalities.schema.json` 與 `data/rules/ai_personalities.json`（4 階公平難度＋8 組歷史君主人格），同步更新 `PROJECT_PLAN.md`、`validate_data.py`（第 11 項驗證）與文件索引。
- **2026-12-27（ADR-001/003 Rev.2 & ADR-010 三核協同定案）**：拍板採用 **Godot 4.7（Metal / MetalFX / HDR / Compute Shaders）＋ Rust `mcgrady-san-core`（via `godot-rust` v0.5.4+）＋ Core ML NPU（`EvaluatorTrait` 擴充槽）** 三核協同架構，建立 `rust/` 目錄骨架並同步更新全專案規劃與開發紅線。
- **2026-12-27（ADR-011 六大進階規劃納入正式規劃書）**：新增 [docs/AUDIO_PIPELINE.md](file:///Users/mcgradymac/Gemini/mcgrady-san/docs/AUDIO_PIPELINE.md) 與 [docs/ENHANCED_SYSTEMS.md](file:///Users/mcgradymac/Gemini/mcgrady-san/docs/ENHANCED_SYSTEMS.md)；於 `data/rules/constants.json` 補入 `fog_of_war`、`seasonal_tactics`、`replay_and_camera`、`endgame` 四組常數並納入 `validate_data.py` 檢核；WBS 新增 `P1-9`、`P2-9`、`P5-6` 並同步更新 `PROJECT_PLAN.md`、`STATUS.md` 與 `README.md`。
- **2026-12-27（整合 `music-gen` 雙軌管線與 ACE 升級評估）**：實測 `/Users/mcgradymac/Gemini/music-gen` 現況（`ACE-Step-1.5` `ca1e85fe` 與 `doctor.sh`）並對照上游 `ACE-Music/ACE-Music-V1-Flash`（2026-12-11），將雙軌管線、M4 24GB 記憶體紅線（`--staged`/`--backend cpp`）、授權對照（MIT vs Community License USD 500k + Credits 標註 vs FluidSynth LGPL 離線安全）與 `sync_audio_from_musicgen.py` 規劃同步更新至 `docs/AUDIO_PIPELINE.md`、`TOOLCHAIN.md`、`PROJECT_PLAN.md`、`STATUS.md`、`README.md` 與 `AGENTS.md`。
- **2026-12-27（v2.0 全專案規劃總整理與一致性校對）**：統一全文件 Schema 數量（13 份）、將 `PROJECT_PLAN.md` 與 `STATUS.md` 之 WBS 核心模組路徑全數收斂至 `rust/mcgrady-san-core/src/`、對齊 `TOOLCHAIN.md` 之 Blender Pointy-Top 六邊形格尺寸、補齊 `README.md` 目錄結構與 `PROJECT_PLAN.md` 第 3.6 節文件掛載，並移除空的舊 `game/core/` 佔位目錄。
- **2026-12-27（專案更名 `mcgrady-san`）**：將專案正式名稱由 `San5PK Realistic Remake` 更名為 **`mcgrady-san`**；同步更新 20 份設定檔、腳本與規格文件（根路徑 `/Users/mcgradymac/Gemini/mcgrady-san`、Rust crate `mcgrady-san-core` / `mcgrady-san-gdext`、重播副檔名 `.msanreplay`、App `McGradySan.app`、`Image-gen` 輸出目錄 `outputs/mcgrady-san`），並順手修正 `AI_ARCHITECTURE.md` 與 `EXTRA_FORMATIONS_RESEARCH.md` 殘留之舊版 `game/core/` 描述。
- **2026-12-27（公開開源發布準備：MIT License 與非商用 Apple-First README）**：新增 [LICENSE](file:///Users/mcgradymac/Gemini/mcgrady-san/LICENSE)（MIT，Copyright © 2026 Jordanplus），改寫 GitHub 公開版 [README.md](file:///Users/mcgradymac/Gemini/mcgrady-san/README.md)（明確標示完全開源、非商用 Open Project、專為 Apple Silicon 打造，並全數改用相對連結），補齊 `.gitignore`（Rust `target/`、Python `.venv/`、大型模型權重）並同步更新 `AGENTS.md`。
