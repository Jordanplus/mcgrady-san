# 專案狀態追蹤（STATUS — Single Source of Truth）

> **最後更新**：2026-12-28
> **當前階段**：`Phase 1a — 規則核心可玩`（Phase 0 已全部完成）
> **整體狀態**：🟢 規劃 v2.3 已核可，改進計劃已採納；Phase 1a 進行中

---

## 計劃審核

| 狀態 | 範圍 | 使用者原文 |
| :--- | :--- | :--- |
| **已通過** | Phase 0（含 `P0-6`）與 **Phase 1a**；1b 以後要等 1a 過關。從 `P1-3a` 起的任務，要等 `docs/BATTLE_RULES_1A.md` 與 `data/battle_setups/hulao_mvp.json` 都存在才可開工 | 2026-12-27：「都按照建議，但是我覺得可以新增統帥這個能力」 |

> 這個狀態只能依使用者的話更改。`/san-overnight` 開工前會讀這裡。

**D1–D8 裁決**（2026-12-27，題目見 [審核頁](docs/reviews/2026-12-27_plan_review.html)）

| 題目 | 裁決 | 落點 |
| :--- | :--- | :--- |
| D1 1a 過關門檻 | 照提案四條 | `PROJECT_PLAN.md` Phase 1a |
| D2 戰鬥節奏 | 正面約 10 擊擊潰同等兵力 | `P1-3c` |
| D3 淨室說法 | 聲明已改寫；陣型、地形防禦與官爵數值於 1a 校準時自訂 | ADR-016、`P1-3c` |
| D4 2D 棋盤 | Godot 2D | `P1-10a`～`P1-10c` |
| D5 效能標準 | 維持 M4／24 GB，達標時在 Mac mini 上量 | ADR-012 |
| D6 音樂轉譜 | 統一用 `--score`，不用 `--cover` | `docs/AUDIO_PIPELINE.md` §5.2 |
| D7 前線都督 | 原建議「智力與政治」是因為沒有統率屬性；新增統帥後改為**統帥與政治**（使用者 2026-12-28 確認，Q5） | `docs/ENHANCED_SYSTEMS.md` §5.1 |
| D8 夜間成果 | 本機夜間分支，早上看過再併 | `/san-overnight` |

**改進計劃裁決**（2026-12-28）。使用者原文：「都按照您建議的選項，commit push」

這句話回覆的是整份改進計劃，沒有逐項討論；39 項規則缺口、四條夜間規則與 Q1–Q10 都記為照建議。原文與預設值在 [存檔](docs/reviews/2026-12-27_improvement_plan.json)（Q1–Q10 的完整選項只留本機）。

| 題目 | 裁決 | 落點 |
| :--- | :--- | :--- |
| 規則缺口 G1–G39 | 全部照預設。其中 G2、G3、G5、G8、G9、G11、G15、G20 標為「試玩後複核」 | 行動 A5、A6 |
| 夜間規則四條 | 同意，逐字寫入 | `/san-overnight` |
| Q1 第一晚範圍 | 只做四塊：Rust 工作區、橋接探針、`P1-1`、`P1-2` | 存檔的 `first_night`；之後的順序見 `PROJECT_PLAN.md` 執行順序 |
| Q2 重排 1a 任務表 | 整包同意，6 項變 12 項；D1 四條不動 | `PROJECT_PLAN.md` Phase 1a |
| Q3 時間箱與未審上限 | 兩個都設：10 個夜間場次或 3 週；累積兩晚未併就不開新任務 | `PROJECT_PLAN.md` Phase 1a |
| Q4 Godot 版本 | 目標 `4.8.x`，1a 留 `4.6.3`，等 4.8.1 發布且實測通過再換 | ADR-001 (Rev.3) |
| Q5 前線都督 | 統帥與政治 | D7 |
| Q6 對外定位 | 改成「受啟發的原創作品」並另取遊戲名；1b 介面動工前執行 | `PROJECT_PLAN.md` 1a 過關重審 |
| Q7 先做給誰 | 先做給自己玩，承諾到單場 3D 戰役 | 同上 |
| Q8 凍結期限 | 延長到 1b 結束（已生效） | `PROJECT_PLAN.md` Phase 1b 凍結說明 |
| Q9 資產存放 | 另開資產 repo；在那之前生成的圖檔不 commit | `PROJECT_PLAN.md` 1a 過關重審 |
| Q10 後宮資格年齡 | 內廷相關資格年齡一律 18 歲以上、修訂表述，預設開關不動；後宮解凍前執行 | 同上 |

**1a 開工後的裁決**（2026-12-28）

| 題目 | 裁決 | 落點 |
| :--- | :--- | :--- |
| D-Q1 友軍站在「進入後當日必須停止」的格子（G7 與 G22 重疊） | 視為進不去，跨日尋路與每日可達格一致；代價是可能為暫時擋路的友軍繞遠路 | `P1-2` 已實作（`7fa12a4`）；已寫進 `docs/BATTLE_RULES_1A.md`。使用者原文：「照建議」 |
| R-Q1 雙方總大將在同一個日末一起倒下 | 守方勝 | `docs/BATTLE_RULES_1A.md` 第 10 節；`P1-3a` 實作。使用者原文：「雙方大將那個找你建議，守方勝利」 |
| R-Q2 糧庫屬於哪一方 | 戰場圖的糧庫加 `side` 欄位 | 已實作（資料、schema、Rust、驗證器）。R-Q2 到 P-Q3 的使用者原文：「好」（回覆「六題都照建議」） |
| R-Q3 同一方各隊能否交錯行動 | 可以交錯移動與行動 | 規則文件第 3 節；`P1-3a` 實作 |
| R-Q4 齊攻怎麼發動 | 算近戰的一種，鶴翼近戰時自選 0 到 4 隊協力 | 規則文件第 8 節；`P1-3a` 實作 |
| P-Q1 人物考究做到哪一級 | S、A 級完整考據，B 級精簡，C 級只留名冊 | `research/officers/`；提前做 `P4-1` 的考據部分，不動遊戲資料 |
| P-Q2 人物數值的依據 | 正史為主（含裴注）；正史沒寫的才用演義，並標明 | 同上 |
| P-Q4 女性人物的依據 | 正史之外，可用演義或民間傳說，並標明來源；現代商業遊戲的原創角色仍不採用 | `research/officers/README.md`。使用者原文：「我覺得女性可能正史不多，可以用演義或民間傳說」 |
| P-Q5 傳說人物 | 開放民間傳說的男性人物，只收童淵這類有名的少數幾位，僅經典模式登場；先查清出處與著作權 | 同上。使用者原文：「好」（回覆收錄童淵的建議） |
| P-Q6 女性用名 | 只要查得到名字的線索就用名字，並標明出處；「黃月英」保留 | 同上。使用者原文：「女性在那時空背景大多沒有名字留下，因此針對女性只要有蛛絲馬跡的都用名字」 |
| P-Q7 其餘考據的分工 | S、A 級初稿用 Opus，B 級用 Sonnet 並先試跑兩份，全部由 Opus 反向查證；傳說人物只收有古籍出處的 10 位女性。B 級試跑未過門檻（2.0 倍），改為每份各配一位 Opus 逐條查證後續做 | `.claude/skills/llm-task-dispatch/`。使用者原文：「除了黃月英，其他都照建議」；「按照建議」 |
| P-Q3 史料不足的能力 | 依身分給較低的預設值，並標明「不足」 | 同上；定案數值時套用 |
| P-Q8 修正名媛資料的史實錯誤 | 照勘誤表修正說明、頭銜與史實分級；不動 id、數值與機制 | `data/consorts/`、`docs/PRINCESSES_REGISTRY.md`、`docs/FAMOUS_BEAUTIES_REGISTRY.md`。P-Q8 到 P-Q12 的使用者原文：「好」（回覆「這 5 題都照建議做嗎」） |
| P-Q9 名媛顯示名稱 | 甄姬、甘夫人、糜夫人改為甄宓、甘梅、糜綠筠；其他照舊。資料檔沒有別名欄，舊稱寫在說明裡 | 同上 |
| P-Q10 美貌算不算魅力 | 算，男女同一標準：絕色加 15、貌美加 5，上限 96，並註明因外貌 | 考據檔的 `abilities.cha.looks`；規則在 `research/officers/README.md`。遊戲數值未動 |
| P-Q11 評分標準統一 | 皇帝與宗室男性史料不足時一律用文臣預設；占卜特技要有本人實際占驗；只管家事不算政治 | 已改 22 位；反向查證後同規則再改 4 位（司馬徽移除占卜，孫尚香政治、曹昂與孫慮改預設）。規則同上 |
| P-Q12 保存原文與檢查程式 | 程式進 repo；史書原文留在專案資料夾，不上傳 GitHub | `research/officers/check_dossier.py`、`research/sources/`（gitignore） |

---

## 一、 階段總覽儀表板

| 階段 | 名稱 | 進度 | 狀態 |
| :--- | :--- | :---: | :---: |
| **Phase 0** | 專案骨架與資料規格定案 | `6 / 6` | ✅ 完成 |
| **Phase 1a** | 規則核心可玩（陽春 2D） | `4 / 12` | 🟡 進行中 |
| **Phase 1b** | 寫實 3D 表現 | `0 / 5` | ⚪ 1a 過關後 |
| **Phase 2** | 47 城寫實大地圖與戰略循環 | `0 / 9` | ⚪ 未開始 |
| **Phase 3** | 單挑系統、PK 擴充與完整特技 | `0 / 9` | ⚪ 未開始 |
| **Phase 4** | 11 劇本資料、50+ 事件與 PK 編輯器 | `0 / 5` | ⚪ 未開始 |
| **Phase 5** | 寫實美術打磨、配樂與 macOS 打包 | `0 / 6` | ⚪ 未開始 |

---

## 二、 任務清單（對應 `PROJECT_PLAN.md` WBS）

### Phase 0：專案骨架與資料規格定案
- [x] `P0-1` 建立專案目錄骨架與治理文件（`README.md`、`PROJECT_PLAN.md`、`STATUS.md`、`TOOLCHAIN.md`、`AGENTS.md`、`.gitignore`、`docs/*`）
- [x] `P0-2` 建立 15 份 JSON Schema（`data/schemas/*.schema.json`）
- [x] `P0-3` 建立核心規則真資料（`constants.json`、12 陣型 `formations.json`、4+12 兵種 `units.json`、32+4 特技 `skills.json`、官爵與名聲 `ranks.json`、8 組君主人格 `ai_personalities.json`、47 城 `cities.json`）
- [x] `P0-4` 建立代表性測試範本資料（12 名將、24 名媛、22 諸侯公主、10 寶物、184 劇本、虎牢關戰場、2 歷史事件）
- [x] `P0-5` 初始化 Godot 4.6.3 專案（`game/project.godot`）、資料驗證器（`tools/validate_data.py`）與美術同步腳本（`tools/sync_art_from_imagegen.py`）
- [x] `P0-6` 執行首批 `Image-gen`（`flux3-klein`，ADR-014）三國名將寫實風格定妝測試（style probe）

### Phase 1a：規則核心可玩（過關條件見 `PROJECT_PLAN.md`；依執行順序排列）

開工日與完成日填實際日期，用來算產能。

| 完成 | 任務 | 開工日 | 完成日 |
| :---: | :--- | :--- | :--- |
| [x] | `P1-0` 橋接探針（Rust 工作區＋最小 gdext，Godot 4.6.3 能載入） | 2026-12-28 | 2026-12-28 |
| [x] | `P1-1` `serde` 資料載入器與強型別 | 2026-12-28 | 2026-12-28 |
| [x] | `P1-2` Pointy-Top 六邊形與 A\* 尋路 | 2026-12-28 | 2026-12-28 |
| [x] | `P1-10a` 2D 棋盤第一段：看與移動 | 2026-12-28 | 2026-12-28 |
| [ ] | `P1-3a` 戰鬥模擬器 | — | — |
| [ ] | `P1-3b` 正式橋接 | — | — |
| [ ] | `P1-10b` 2D 棋盤第二段：雙方都由人操作 | — | — |
| [ ] | `P1-8c` 無頭對戰器與 1a 過關報告 | — | — |
| [ ] | `P1-8a` 簡化戰術 AI 與勝負結算 | — | — |
| [ ] | `P1-10c` 2D 棋盤第三段：對 AI | — | — |
| [ ] | `P1-4` 天候、風向與火勢順風蔓延 | — | — |
| [ ] | `P1-3c` 校準與換值（D2、D3） | — | — |

### Phase 1b：寫實 3D 表現
- [ ] `P1-5` 寫實 3D 戰場 PBR 地形、HDR 光照與柔和六邊形投影 Shader
- [ ] `P1-6` GPU Compute + `MultiMeshInstance3D` + VAT 12 陣型寫實軍團視覺化
- [ ] `P1-7` 戰場 HUD（頂部 4 區/風向天氣雙圓盤/行動條/浮動卡）與首批立繪
- [ ] `P1-8b` 完整戰術 AI（影響力圖/`EvaluatorTrait`）與勝負結算畫面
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
- [ ] `P3-8` 子嗣五圍/特技遺傳、太傅培養與駙馬/讓位繼承（`rust/mcgrady-san-core/src/dynasty/lineage.rs`）
- [ ] `P3-9` 內廷「椒房殿」16:9 UI 與和親外交整合（`game/scenes/ui/palace_harem.tscn`）

### Phase 4：11 劇本資料、50+ 事件與 PK 編輯器
- [ ] `P4-1` 補齊 500+ 史實與奇人武將資料
- [ ] `P4-2` 補齊 44 件寶物與全部 11 個劇本
- [ ] `P4-3` 歷史事件引擎與 50+ 事件觸發鏈
- [ ] `P4-4` PK 內建編輯器（武將/城市/寶物/劇本）
- [ ] `P4-5` `Image-gen` 全量寫實美術批次生產

### Phase 5：寫實美術打磨、配樂與 macOS 打包
- [ ] `P5-1` 寫實情境插畫與 4K/8K 主視覺入庫
- [ ] `P5-2` 動態四季/勢力交響配樂、Foley 與語音管線（依 [docs/AUDIO_PIPELINE.md](docs/AUDIO_PIPELINE.md)）
- [ ] `P5-3` 音樂鑑賞模式（Soundware）
- [ ] `P5-4` M4 效能調校（MetalFX）、Rust Headless AI 競技場壓測與選配 Core ML NPU 模型訓練
- [ ] `P5-5` macOS ARM64 `.app` 匯出與簽章
- [ ] `P5-6` macOS 原生極致體驗（Trackpad 手勢、Game Mode、ProMotion 120Hz 自適應、iCloud Drive 同步）

---

## 三、 架構決策紀錄（ADR）

| 編號 | 決策主題 | 定案結論 | 關鍵理由 |
| :--- | :--- | :--- | :--- |
| **ADR-001 (Rev.3)** | 遊戲引擎選型 | **Godot，目標 4.8.x（原生 Metal Forward+ / HDR / MetalFX / GPU Compute）；整個 1a 留在 4.6.3** | 直連 Apple Metal 免 MoltenVK。原目標 4.7.x 改掉（使用者同意，2026-12-28，Q4）：4.7 的 MetalFX temporal 與 Forward+ 點光源各有一個只在 4.8 修掉的錯誤。等 4.8.1 發布且實測通過再換，最晚在 1b 開工前，M4 與 M5 一起換 |
| **ADR-002 (Rev.2)** | 戰場網格拓撲 | **Pointy-Top 六邊形網格（Odd-R 儲存 + Axial/Cube 運算）** | 原版 1995 考據確為四向方格；但現代寫實 3D 重製版升級為六邊形，徹底消除斜向移動距離失真、強化鶴翼 6 鄰包圍齊攻、6 向順風火勢與更自然的 3D 地貌過渡 |
| **ADR-003 (Rev.2)** | 核心邏輯語言 | **路線 C：純 Rust `mcgrady-san-core` ＋ `mcgrady-san-gdext`（`godot-rust` v0.5.4+）** | 編譯 `aarch64-apple-darwin` 原生執行，Rayon 多執行緒加速 AI 搜尋與百局壓測（快 30–100 倍）；`serde` 強型別管理 500+ 武將與族譜；GDScript 僅負責表現層膠水與 Retina UI |
| **ADR-004** | 奇幻平衡爭議處理 | **雙模式開關（`classic_pk` / `realistic`）** | 同時滿足懷舊原味（仙術/幻術/隕石/雷光）與寫實史實派玩家需求 |
| **ADR-005** | 寫實美術生產管線 | **`~/Gemini/Image-gen` 雙軌制** | `klein-4b`（Apache-2.0）產跨年齡 500+ 立繪；`Juggernaut XL` 鎖臉一致組產核心名將與事件 CG；嚴禁非商用權重 |
| **ADR-006** | 資料與 Mod 架構 | **全 JSON + JSON Schema + Python 驗證器** | 天然對接 PK 版武將/城市/寶物/劇本內建編輯器與社群 Mod |
| **ADR-007** | 後宮與血脈傳承 | **融合《成吉思汗4》可開關內廷系統（`enable_dynasty_harem`）** | 延長 50 年長局養成與繼承樂趣，與名聲/6 特技樹連動，程式層嚴格血親禁婚防呆 |
| **ADR-008** | 兵種與精銳體系 | **方案 B：無庫存 4 基礎兵科 ＋ 12 地域精銳兵種（與陣型正交）** | 保留五代單一兵力俐落節奏，賦予 47 城真實地緣價值，並極大化 `MultiMesh` 寫實軍團外觀辨識度 |
| **ADR-009** | 電腦 AI 架構 | **四層次協同 AI ＋ 資料驅動君主人格 ＋ 公平難度階梯** | 拒絕偷改骰子作弊；以 4 張六邊形影響力地圖、Combo 排程、1/2-ply 無頭推演與 Headless Arena 壓測達成真智慧 |
| **ADR-010** | Apple Silicon 異質運算 | **M4 CPU（Rust+Rayon）＋ GPU（MetalFX/HDR/Compute VAT）＋ NPU（Core ML `.mlpackage`）三核協同** | 各司其職發揮 24GB 統一記憶體效益；AI 預留 `EvaluatorTrait` 接輕量（5–15MB）盤面價值網路上 ANE，選配 1B–3B 對話模型進戰場前自動卸載 |
| **ADR-011** | 進階寫實、影音、重播與終局防疲勞 | **六大進階系統納入正式規劃（[AUDIO_PIPELINE.md](docs/AUDIO_PIPELINE.md)、[ENHANCED_SYSTEMS.md](docs/ENHANCED_SYSTEMS.md)）** | 涵蓋原創動態四季／危機交響配樂（鎖定 `~/Gemini/music-gen`：Route A `ACE-Step 1.5` / 升級路線 `ACE Music v1 Flash` + Route B ABC/FluidSynth `make_loop.py`）與預烘語音、可開關戰場迷霧、四季氣候戰術化（冬河結冰/耗糧 `1.3×`）、確定性 `.msanreplay` + Action Cam、macOS 原生手勢/Game Mode/ProMotion/iCloud、以及都督/勸降/反霸同盟終局體系 |
| **ADR-012** | 開發機轉移 | **主開發機改為 MacBook Pro M5／32 GB**（原 M4／24 GB） | 使用者決定。repo 內連結改相對路徑、外部管線改 `~/Gemini/...`，兩台機器通用；效能基準機維持 M4／24 GB（使用者裁決 D5） |
| **ADR-013** | Phase 1 拆分 | **1a 規則核心可玩（2D）→ 過關 → 1b 寫實 3D** | 使用者同意（2026-12-27）。避免規則不好玩時賠掉整套 3D 工作；過關門檻已核可（D1） |
| **ADR-014** | 定妝測試模型 | **`P0-6` 用 `flux3-klein`** | 使用者指定（2026-12-27）。M5 已有權重；授權有條件：年營收低於 US$5M、散布前審圖。ADR-005 的 500+ 立繪主力是否跟著改，等定妝結果再決定 |
| **ADR-015** | 新增「統帥」能力 | **武將、名媛、公主由四圍改為五圍，新增 `lea`（統帥）** | 使用者決定（2026-12-27）。原版沒有這項，屬本作自訂。讓名將與猛將有區別：統帥管部隊攻防與訓練，武力管單挑並占部隊攻擊一半；帶兵上限仍看勇名與官爵。作用方式與 58 人的數值由 Claude 擬定，於 `P1-3c` 校準 |
| **ADR-016** | 不再自稱淨室開發 | **聲明改為「不含原版程式、圖像、音樂、文本；規則參考公開考據」** | 使用者同意（D3）。陣型與部分官爵數值目前來自原版考據，與 Clean-Room 說法不符 |
| **ADR-017** | 同種子結果一致的技術規格 | **core 自帶 PCG32、狀態一律整數、不用 `HashMap`／`HashSet`、Rayon 只用在場與場之間、搜尋預算用節點數；每日狀態算 FNV-1a 64 位元雜湊** | 使用者同意（2026-12-28，規則缺口 G37，原文在改進計劃存檔）。core 的相依樹不得出現 `godot`；A\* 同分用固定順序；同種子在兩個獨立行程各跑一次，每日雜湊須相同。戰鬥與 AI 各用一條獨立亂數串流，範圍抽樣用自寫的整數版；次方用純 Rust 的 `libm` 套件，算完立即取整；狀態以固定欄位順序序列化後才算雜湊 |
| **ADR-018** | 人物立繪畫風 | **「史詩電影」：動態構圖、低角度、逆光、鮮明飽和色，每人各有主色與場景** | 使用者決定（2026-12-28）：原本的寫實油畫厚塗「看起來就不想玩了」，看過 5 種方向後選 1。仍屬寫實，3D 戰場方向不變。取代 `PROJECT_PLAN.md` 中 `P0-6` 的「厚塗」字樣（過關條件原文未改） |
| **ADR-019** | 立繪的兵器與臉部打光 | **兵器以《三國演義》為準；臉部正面柔光、少陰影；呂布戴金冠插長雉尾** | 使用者決定（2026-12-28）。演義沒寫兵器的才看正史，再沒有才配漢末通用兵器；鎧甲與衣服仍照漢末。其餘人物的演義兵器尚未補查 |
| **ADR-020** | 立繪依身分分造型與臉型、依年齡定鬍鬚、表情收斂但有神 | **十六種造型（君主、權臣、大將、猛將、騎將、水軍、儒將、軍師、文官、方士、異族、女性等），規則見 [docs/PORTRAIT_ARCHETYPES.md](docs/PORTRAIT_ARCHETYPES.md)** | 使用者決定要分職業、表情不可呆滯也不可太 Q、年輕時無鬚（2026-12-28）；分類細節由 Claude 擬定並經一輪反向查證（24 項問題，已據以修正；修正後沒有第二輪查證）。尚未逐人分類，也沒有程式讀取 |
| **ADR-021** | 武將全身架勢、人物不畫老、兵器草圖法 | **武將一律全身、有動作的架勢（可騎馬）；君主、權臣、軍師半身；武將預設盛年樣貌；張飛可張口怒喝** | 使用者決定（2026-12-28）：「武將都全身架勢版」「好像罰站」「怎麼都把人畫老」。規則見 [docs/PORTRAIT_ARCHETYPES.md](docs/PORTRAIT_ARCHETYPES.md) 第四節。修正 ADR-020 的「嘴閉著、不要大動作」。盛年取 25–30 歲，黃忠、嚴顏、黃蓋、程普這類老將例外（使用者同意）。沒有程式讀取，靠人工遵守 |

---

## 四、 已知待辦與風險備註

1. **`P0-6` 定妝測試**：執行前須從 `~/Gemini/Image-gen` 根目錄啟動，並以 `require(<model>, "commercial")` 檢核。模型為 `flux3-klein`（ADR-014）；腳本為 `tools/gen_portrait_probe.py`，用 `.venv-mflux25` 跑。**使用者已於 2026-12-28 逐張選定 7 位共 8 張**（劉備、曹操、諸葛亮兩個年紀、關羽、張飛、呂布、孫尚香），描述與做法見 `research/portraits/batch1_specs.json`，圖留在本機 `outputs/mcgrady-san/probe/epic/chosen/`，未進 repo 與遊戲。限制：多數定案圖有手工後製，不是單靠提示詞就能重現，量產 500+ 張前要先估工時；諸葛亮的墨藍高綸巾配淺袍與商業遊戲造型相近，公開發行前建議改墨黑（未裁決）；定案圖沒有再送 Gemini 或 GPT 審。
2. **陣型、地形防禦與官爵數值**：目前 12 陣型、地形防禦矩陣與 `ranks.json` 的 `9,000–14,000` 區間沿用原版考據值，`P1-3c` 校準時換成自訂值（ADR-016、G35）。
3. **DEM 地形高度圖來源**：Phase 2 啟動前需挑選乾淨的開源/CC0 中國區域高度圖（SRTM / Natural Earth）進行 Blender 減面烘焙。
4. **ACE 升級決策**：M5 上 Route B 已就緒（`doctor.sh` 通過）、Route A 已安裝但本次未試跑。是否升級 `ACE Music v1 Flash` 待裁決，實測計畫見 `~/Gemini/music-gen/PROJECT_PLAN.md`。
5. **M5 開發環境**：Rust `1.101.0`、Godot `4.6.3` 已就緒，Blender 尚未安裝（1b 才需要）；`rust-toolchain.toml` 釘 `1.101.0`。gdext `0.5.6` 在此版編過，並能在 Godot `4.6.3` 載入；全新快取時 Godot 匯入會在收尾崩潰，`tools/check.sh` 已先登錄擴充避開。

---

## 五、 變更紀錄（Changelog）

- **2026-12-27**：完成前期考據與 YouTube 4 支實機影片逐幀介面分析（更正戰場為正交四向方格、補齊實機將軍勇名表與 7 大介面規格）；完成 Phase 0 專案骨架、規劃與治理文件、9 份 JSON Schema、核心規則真資料（12 陣型/32+4 特技/官爵/47 城）、Godot 4.6.3 專案檔與自動化驗證器建置。
- **2026-12-27（擴充研究）**：完成三國時期史實與演義擴充陣型考據，排除原版既有 12 陣後提出 8 大候選新陣型（含 `MultiMeshInstance3D` 構圖與相容 JSON 規格），歸檔至 [docs/EXTRA_FORMATIONS_RESEARCH.md](docs/EXTRA_FORMATIONS_RESEARCH.md)。
- **2026-12-27（後宮規劃）**：新增類《成吉思汗4》內廷後宮與王朝血脈傳承系統規格（[docs/HAREM_DYNASTY_SYSTEM.md](docs/HAREM_DYNASTY_SYSTEM.md)）、`consorts.schema.json`、8 位三國名媛範本（`data/consorts/sample_consorts.json`）、`constants.json` 後宮常數與 `ADR-007`，並擴充 `validate_data.py` 驗證。
- **2026-12-27（諸侯公主考據）**：完成各君主之女完整考據與兩漢宗女冊封補位制度（[docs/PRINCESSES_REGISTRY.md](docs/PRINCESSES_REGISTRY.md)）、`princesses.schema.json` 與 22 位諸侯公主／郡主資料（[data/consorts/historical_princesses.json](data/consorts/historical_princesses.json)），並於 `validate_data.py` 加入 Clean-Room 禁詞檢核。
- **2026-12-27（著名美女考據）**：擴充 `data/consorts/sample_consorts.json` 至 **24 位**三國著名美女／才女／女傑（含蔡文姬、步練師、潘淑、徐氏、杜夫人、鄒氏、樊氏、郭女王、王異、辛憲英、張春華、王元姬、糜夫人、吳莧、夏侯徽、祝融夫人等），並建立 [docs/FAMOUS_BEAUTIES_REGISTRY.md](docs/FAMOUS_BEAUTIES_REGISTRY.md)。
- **2026-12-27（自生子嗣雙性別細化）**：於 `constants.json`、`docs/HAREM_DYNASTY_SYSTEM.md` 與 `docs/DATA_SCHEMA.md` 明確規範自生子嗣 50/50 誕生世子或公主，同享四圍/特技遺傳與太傅培養，並為成年公主設計四大出路（招婿封駙馬、外交和親、巾幗入仕帶兵任官、女儲君繼承）。
- **2026-12-27（ADR-002 Rev.2 戰場拓撲升級）**：依專案架構拍板，將寫實重製版戰場由正交四向方格升級為 **Pointy-Top 六邊形網格（Hex Grid）**（Odd-R 儲存 + Axial/Cube 運算、6 朝向、4 級側背倍率、6 向風向），全面同步 `constants.json`、`battle_map.schema.json`、`hulao_luoyang_mvp.json`、`validate_data.py` 與規劃文件。
- **2026-12-27（ADR-008 兵種系統方案 B 落地）**：新增 `units.schema.json`、`data/rules/units.json`（4 基礎兵科＋輕量相剋矩陣＋12 種地域精銳兵種）與 [docs/UNITS_AND_ELITES.md](docs/UNITS_AND_ELITES.md)，並與擴充陣型明確正交分工；`validate_data.py` 新增第 10 項驗證。
- **2026-12-27（ADR-009 四層次協同 AI 落地）**：新增 [docs/AI_ARCHITECTURE.md](docs/AI_ARCHITECTURE.md)、`ai_personalities.schema.json` 與 `data/rules/ai_personalities.json`（4 階公平難度＋8 組歷史君主人格），同步更新 `PROJECT_PLAN.md`、`validate_data.py`（第 11 項驗證）與文件索引。
- **2026-12-27（ADR-001/003 Rev.2 & ADR-010 三核協同定案）**：拍板採用 **Godot 4.7（Metal / MetalFX / HDR / Compute Shaders）＋ Rust `mcgrady-san-core`（via `godot-rust` v0.5.4+）＋ Core ML NPU（`EvaluatorTrait` 擴充槽）** 三核協同架構，建立 `rust/` 目錄骨架並同步更新全專案規劃與開發紅線。
- **2026-12-27（ADR-011 六大進階規劃納入正式規劃書）**：新增 [docs/AUDIO_PIPELINE.md](docs/AUDIO_PIPELINE.md) 與 [docs/ENHANCED_SYSTEMS.md](docs/ENHANCED_SYSTEMS.md)；於 `data/rules/constants.json` 補入 `fog_of_war`、`seasonal_tactics`、`replay_and_camera`、`endgame` 四組常數並納入 `validate_data.py` 檢核；WBS 新增 `P1-9`、`P2-9`、`P5-6` 並同步更新 `PROJECT_PLAN.md`、`STATUS.md` 與 `README.md`。
- **2026-12-27（整合 `music-gen` 雙軌管線與 ACE 升級評估）**：實測 `/Users/mcgradymac/Gemini/music-gen` 現況（`ACE-Step-1.5` `ca1e85fe` 與 `doctor.sh`）並對照上游 `ACE-Music/ACE-Music-V1-Flash`（2026-12-11），將雙軌管線、M4 24GB 記憶體紅線（`--staged`/`--backend cpp`）、授權對照（MIT vs Community License USD 500k + Credits 標註 vs FluidSynth LGPL 離線安全）與 `sync_audio_from_musicgen.py` 規劃同步更新至 `docs/AUDIO_PIPELINE.md`、`TOOLCHAIN.md`、`PROJECT_PLAN.md`、`STATUS.md`、`README.md` 與 `AGENTS.md`。
- **2026-12-27（v2.0 全專案規劃總整理與一致性校對）**：統一全文件 Schema 數量（13 份）、將 `PROJECT_PLAN.md` 與 `STATUS.md` 之 WBS 核心模組路徑全數收斂至 `rust/mcgrady-san-core/src/`、對齊 `TOOLCHAIN.md` 之 Blender Pointy-Top 六邊形格尺寸、補齊 `README.md` 目錄結構與 `PROJECT_PLAN.md` 第 3.6 節文件掛載，並移除空的舊 `game/core/` 佔位目錄。
- **2026-12-27（專案更名 `mcgrady-san`）**：將專案正式名稱由 `San5PK Realistic Remake` 更名為 **`mcgrady-san`**；同步更新 20 份設定檔、腳本與規格文件（根路徑 `/Users/mcgradymac/Gemini/mcgrady-san`、Rust crate `mcgrady-san-core` / `mcgrady-san-gdext`、重播副檔名 `.msanreplay`、App `McGradySan.app`、`Image-gen` 輸出目錄 `outputs/mcgrady-san`），並順手修正 `AI_ARCHITECTURE.md` 與 `EXTRA_FORMATIONS_RESEARCH.md` 殘留之舊版 `game/core/` 描述。
- **2026-12-27（公開開源發布準備：MIT License 與非商用 Apple-First README）**：新增 [LICENSE](LICENSE)（MIT，Copyright © 2026 Jordanplus），改寫 GitHub 公開版 [README.md](README.md)（明確標示完全開源、非商用 Open Project、專為 Apple Silicon 打造，並全數改用相對連結），補齊 `.gitignore`（Rust `target/`、Python `.venv/`、大型模型權重）並同步更新 `AGENTS.md`。
- **2026-12-27（ADR-012 開發機轉移至 M5／32 GB）**：移除寫死的 `/Users/mcgradymac/...` 路徑（本 changelog 的歷史紀錄保留原文），`sync_art_from_imagegen.py` 預設來源改用家目錄；依 M5 實測更新 `TOOLCHAIN.md` 與 `docs/AUDIO_PIPELINE.md` 的安裝現況。
- **2026-12-27（Phase 0 補強）**：驗證器接上 13 份 JSON Schema，新增 24 種壞法的反向測試與一鍵檢查 `tools/check.sh`；重做虎牢關地圖（舊圖攻方第 1 日可到主城，且繞過關隘不增加成本）；原本的 Godot 檢查指令因沒有主場景會跳對話框卡住，改為 `--import` 加時限並檢查輸出；Phase 1 拆成 1a／1b（ADR-013）；新增夜間 skill `/san-overnight`。
- **2026-12-27（計劃核可與新增統帥）**：使用者核可 Phase 1a 並裁決 D1–D8；新增第五項能力 `lea`（統帥，ADR-015），同步 3 份 schema、58 筆人物資料、傷害公式、遺傳公式與介面線框，反向測試增為 27 種；依 D3 改寫淨室聲明（ADR-016）、依 D6 改用 `--score`。
- **2026-12-28（採納改進計劃，v2.3）**：多角度審核得到 84 條發現，統整成改進計劃，使用者全數照建議採納。1a 任務表由 6 項重排為 12 項並加上執行順序、規則範圍與時間箱；Godot 目標改為 4.8.x（ADR-001 Rev.3）；新增決定性規格（ADR-017）；`/san-overnight` 補四條夜間規則；公開文件如實修正（非官方聲明、授權範圍、立繪一律描繪成年人）。
- **2026-12-28（1a 第一晚）**：完成 `P1-0` 橋接探針、`P1-1` 資料載入器、`P1-2` 六邊形與 A\* 尋路；`tools/check.sh` 加上 Rust 與橋接檢查並改為平行執行。
- **2026-12-28（A5、A6、A12、A9 第 1 項）**：新增 1a 規則文件 [docs/BATTLE_RULES_1A.md](docs/BATTLE_RULES_1A.md) 與虎牢關編制檔；驗證器改為掃描整個目錄並檢查欄位名稱、範圍與跨欄位一致性，反向測試增為 85 種；`check.sh` 檢查 core 的相依樹不含 Godot。4 個獨立代理反向驗證後已修正；`P1-3a` 動工前的 R-Q2、R-Q3、R-Q4 已裁決。
- **2026-12-28（人物考究第一批）**：從《三國志》含裴注、《後漢書》、《三國演義》整理約 1,778 人的名冊與 40 位完整考據，存於 `research/officers/`，報告見 [docs/reviews/2026-12-28_officer_batch1.html](docs/reviews/2026-12-28_officer_batch1.html)。
- **2026-12-28（人物考究完成）**：S、A、B 級 821 位（女性 74 位）全部完成考據並經反向查證；名冊 1,935 人，其中 C 級 1,114 人只留名冊。遊戲資料只改了名媛的名字、說明與史實分級。總報告與 P-Q8–P-Q12 裁決結果見 [docs/reviews/2026-12-28_officer_research_report.html](docs/reviews/2026-12-28_officer_research_report.html)。
- **2026-12-28（`P0-6` 定妝完成）**：7 位共 8 張立繪由使用者逐張選定；畫風、兵器、造型、姿勢與年齡規則寫入 ADR-018–ADR-021。Phase 0 全部完成。
- **2026-12-28（`P1-10a` 2D 棋盤第一段）**：core 新增 `battle` 模組（狀態快照、可走格、移動指令），橋接以 JSON 字串進出；`game/scenes/debug_board/` 畫出虎牢關與雙方 10 隊，可點選並移動，設為專案主場景。目前沒有回合先後與日數，兩方都能動、每隊一次，朝向不變；這些依計劃由 `P1-3a` 與 `P1-10b` 補上。`tools/check.sh` 加入不開視窗的棋盤驗證。
- **2026-12-28（2D 棋盤試玩）**：視窗改為自動最大化、建築名稱不再被部隊蓋住。試玩並獨立重算的結果（晴天、只算移動、整場不換陣）：守軍留在原位時，攻方到主城最少要張飛 3、曹操 4、關羽 5、張角 6、劉備 6 日，沒有守軍時都是 2 日；關羽中途換陣也能 3 日到。滿編張飛踏上空的主城後，守軍一天內打不掉（理論上限 9,429，需事先換陣並齊攻）。使用者同意三項並已寫入 `PROJECT_PLAN.md`：`P1-8a` 守方要會回防主城；`P1-8c` 節奏探針的守方腳本也要會回防；`P1-10b` 加復原移動與走不到的原因。
