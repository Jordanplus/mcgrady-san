# mcgrady-san（《三國志5 威力加強版》寫實畫面 Mac 版）— 完整開發規劃書（PROJECT_PLAN）

> **版本**：v2.3（使用者已核可 Phase 0 與 Phase 1a，並於 2026-12-28 採納改進計劃；見 STATUS.md〈計劃審核〉）
> **更新日期**：2026-12-28
> **關聯文件**：[STATUS.md](STATUS.md) | [docs/DATA_SCHEMA.md](docs/DATA_SCHEMA.md) | [docs/UI_WIREFRAMES.md](docs/UI_WIREFRAMES.md) | [docs/ART_PIPELINE.md](docs/ART_PIPELINE.md) | [docs/AUDIO_PIPELINE.md](docs/AUDIO_PIPELINE.md) | [docs/UNITS_AND_ELITES.md](docs/UNITS_AND_ELITES.md) | [docs/HAREM_DYNASTY_SYSTEM.md](docs/HAREM_DYNASTY_SYSTEM.md) | [docs/AI_ARCHITECTURE.md](docs/AI_ARCHITECTURE.md) | [docs/ENHANCED_SYSTEMS.md](docs/ENHANCED_SYSTEMS.md) | [docs/BATTLE_RULES_1A.md](docs/BATTLE_RULES_1A.md)

---

## 一、 專案願景與核心支柱

本專案旨在以 **現代寫實 3D PBR 視覺** 與 **Apple Silicon 原生 Metal 效能**，重製光榮 1995/1996 年《三國志V 威力加強版》的核心樂趣與深度。不含原版程式、圖像、音樂、文本；規則參考公開考據（ADR-016）。

### 1.1 五大必保留核心靈魂
1. **12 陣型 × 地形適性博弈**：每種陣型在平地、山岳、水上具備截然不同的攻防與移動消耗；鶴翼唯一齊攻、箕形/鉤行高傷兵轉化（不死兵）、方圓極限防禦、長蛇山地飛馳。
2. **中央集權 × 名聲指令書 × 年度評定**：君主「名聲（0–1000）」掛鉤每月 `3–10` 次指令上限；每年 1 月依 6 大部門指派擔當官，滿 4 部門召開評定會議制定年度目標。
3. **RPG 級武將養成感**：五圍屬性（**統帥**、武力、智力、政治、魅力；統帥為本作新增，ADR-015）；經驗值 `0–60,000` 解鎖 6 項特技與新陣型；勇名冊封唯一將軍職提升帶兵上限（`5,000` → `20,000`）。
4. **四季流轉的史詩氛圍**：隨春、夏、秋、冬同步切換中國大地圖色調、戰場植被積雪與動態交響配樂。
5. **PK 版全套擴充**：47 座城池、11 個劇本、500+ 武將（含奇人）、44 件寶物、50+ 歷史事件、獨立「單挑大會（個人戰/團體戰）」、城防四大隱藏絕招與高自由度內建編輯器。

### 1.2 雙模式開關設計（開局可選）

| 維度 | `classic_pk`（經典演義模式） | `realistic`（寫實史實模式） |
| :--- | :--- | :--- |
| **超自然特技（仙術/幻術/妖術/占卜）** | 完整保留原版效果與仙人登場 | 寫實重構（醫營急救/疑兵伏擊/鳴鼓亂軍/斥候占候），關閉不老仙人 |
| **城防隱藏四大絕招（火壁/大蛇薙/隕石/雷光）** | 條件達標即可施放 | 停用隕石與雷光，保留火油溝牆（寫實火壁） |
| **戰術 AI 與單挑防呆** | 貼近原版，保留殘血誘敵單挑趣味 | 強化戰術換陣、搶糧與齊攻，修正明顯誘騙漏洞 |

---

## 二、 系統軟體架構設計

```mermaid
flowchart TB
    subgraph DataLayer["1. 資料驅動層（data/ — JSON + Schema 驗證）"]
        D1["rules/*.json<br/>常數 / 12陣型 / 4+12兵種 / 32+4特技 / 官爵 / AI人格"]
        D2["world/cities.json<br/>47城座標與雙向鄰接拓撲"]
        D3["officers / treasures / events<br/>武將 / 寶物 / 歷史事件"]
        D4["scenarios / battle_maps<br/>11劇本 / Pointy-Top 六邊形戰場圖"]
    end

    subgraph CoreLayer["2. 核心模擬與 AI 引擎（rust/ — 純 Rust + Rayon + serde / 零引擎相依）"]
        C1["mcgrady-san-core/grid 正交→六邊形 (q,r,s)<br/>Cube 距離 / A* 尋路 / 範圍投射"]
        C2["mcgrady-san-core/battle 確定性模擬器<br/>陣型傷害 / 兵種相剋 / 6向火勢 / 30日"]
        C3["mcgrady-san-core/strategic 戰略引擎<br/>名聲指令書 / 擔當官 / 評定 / 內政外交"]
        C4["mcgrady-san-core/duel 單挑與大會狀態機"]
        C5["mcgrady-san-core/dynasty 內廷後宮與血脈傳承"]
        C6["mcgrady-san-core/ai 四層次協同 AI<br/>EvaluatorTrait ↔ Core ML NPU (.mlpackage)"]
        C7["mcgrady-san-gdext（godot-rust v0.5.4+）<br/>薄型 GDExtension C-ABI 橋接層"]
    end

    subgraph PresentationLayer["3. 表現層（game/ — Godot Metal Forward+ / HDR / MetalFX）"]
        P1["MainMenu & ScenarioSelect"]
        P2["WorldMap3D<br/>DEM 山河沙盤 / 四季 Shader / 47 城模型"]
        P3["Battlefield3D<br/>PBR / HDR / MetalFX / GPU Compute + MultiMesh VAT"]
        P4["DuelArena3D<br/>3D 策馬演武舞台 / 電影必殺鏡頭"]
        P5["Retina UI & AudioManager<br/>古銅毛玻璃面板 / 動態四季交響配樂"]
    end

    subgraph ArtLayer["4. 離線美術與音樂管線（Image-gen + music-gen + Blender 5.2.2）"]
        A1["~/Gemini/Image-gen<br/>klein-4b 跨年齡立繪 / ComfyUI 鎖臉 CG / 寶物"]
        A2["Blender 5.2.2 LTS<br/>漢末城池 / 士兵騎兵弓手 / 戰船攻城器 .glb"]
        A3["~/Gemini/music-gen<br/>ACE-Step 1.5 / ACE Music v1 Flash<br/>+ ABC/FluidSynth make_loop.py"]
    end

    DataLayer --> C1 & C2 & C3 & C4 & C5 & C6
    C1 & C2 & C3 & C4 & C5 & C6 --> C7
    C7 <-->|Signals & Immutable Snapshots| PresentationLayer
    DataLayer -.->|Prompt / ID 驅動批次產出| ArtLayer
    ArtLayer -->|sync_art / sync_audio / glTF 2.0| PresentationLayer
```

### 2.1 Apple Silicon M4 三核硬體分工矩陣（CPU / GPU / NPU — ADR-010）

| 運算單元 | 承載技術棧 | 負責任務 | 24GB 統一記憶體守則 |
| :--- | :--- | :--- | :--- |
| **M4 CPU（10 核）** | **Rust `mcgrady-san-core` + Rayon** | 六邊形尋路、全部確定性規則、影響力圖、Combo 排程、1/2-ply 與 MCTS 搜尋樹、Headless AI 壓測 | 核心結構緊湊，零 GC 停頓 |
| **M4 GPU（Metal）** | **Godot Forward+ HDR + MetalFX + Compute Shaders** | 寫實 PBR 地貌、體積煙霧與火海、**GPU Compute 驅動千兵 `MultiMesh` + VAT 動畫**、**MetalFX 70–75% 內部解析度升頻 4K 60FPS** | 壓縮貼圖與 LOD 分級，禁止無上限 4K 來源貼圖進場景 |
| **M4 NPU（38 TOPS ANE）** | **Core ML `.mlpackage`**（經 `ort` EP 或 Swift 靜態庫） | ① **輕量盤面評估網路**（5–15MB，`<1–2ms` 推論大局勝率與候選走法）；② **選配 1B–3B 本地對話模型**（軍師即時建言／椒房殿動態宮宴對話） | 評估網路常駐 `<20MB`；選配對話模型僅於大廳/內廷按需載入，**進 3D 戰場前自動卸載** |

### 設計原則
1. **邏輯與畫面徹底解耦**：`rust/mcgrady-san-core/` 嚴禁引入任何 Godot 節點或 API，以 `cargo test` 獨立高速驗證；`rust/mcgrady-san-gdext/` 僅作薄型資料橋接；`game/` GDScript 僅負責 3D 表現、Shader、音效與 Retina UI。
2. **確定性亂數（Seeded RNG）**：每場戰役與單挑使用核心自帶的亂數產生器與獨立種子，支援重播、除錯與平衡驗證。
3. **100% 資料驅動**：所有數值、地圖、劇本與事件集中於 `data/*.json`，PK 內建編輯器與社群 Mod 可直接讀寫相同 Schema。

---

## 三、 核心數值與演算法規格

### 3.1 戰略數值規則
* **武將五圍**：`lea`（統帥）、`war`（武力）、`int`（智力）、`pol`（政治）、`cha`（魅力），範圍 `1..100`。
* **統帥的作用（ADR-015，原版沒有這項）**：帶兵看統帥，個人勇武看武力。
  * 部隊攻擊：統帥與武力各占一半。
  * 部隊防禦：統帥越高，受到的傷害越低（見 §3.2 `LeadDef`；統帥 50 為基準 1.0）。
  * 訓練部隊的效率：改看統帥。
  * **不影響**：單挑（只看武力）、帶兵上限（仍由勇名與官爵決定）、軍師資格。
* **軍師判定**：`int >= 90 && pol >= 80`（自動解鎖 `20,000` 帶兵上限與建言權限）。
* **經驗與解鎖**：`exp` 上限 `60,000`，隨內政/外交/計謀/戰鬥/修行累積，依序解鎖武將 `skill_tree` 中的 6 項特技與新陣型。
* **名聲與指令書**：`fame` 範圍 `0..1000`：`<400→3`, `400..599→4`, `600..699→5`, `700..799→6`, `800..899→7`, `900..999→9`, `1000→10`。
* **勇名與將軍位**：依 `data/rules/ranks.json` 唯一冊封（同勢力每一將軍名號不可重複）；君主與軍師無視勇名直享 `20,000`。
* **年度評定**：每年 1 月若勢力擁有 `>= 4` 種不同部門擔當官，召開評定會議決定年度目標（年底達成名聲 `+20~30`，未達倒扣）。

### 3.2 Pointy-Top 六邊形戰術網格（Hex Grid）
> 原版 1995 考據確為四向方格；本寫實 3D 重製版依 `ADR-002 (Rev.2)` 正式升級為 **Pointy-Top 六邊形網格**（消除斜向距離失真、強化 6 鄰包圍齊攻與自然 3D 地貌）。

* **座標與方向**：地圖 JSON 採 **Odd-R Offset** 儲存；核心運算轉為 **Axial/Cube `(q, r, s)`**（`s = -q - r`）。6 朝向向量：`0: E(1,0)`, `1: NE(1,-1)`, `2: NW(0,-1)`, `3: W(-1,0)`, `4: SW(-1,1)`, `5: SE(0,1)`（移動後支援 6 向選擇或「維持不變」）。
* **距離與法術區域**：
  * Cube 距離：`d = max(|dq|, |dr|, |ds|)`。
  * 直線火壁：沿 6 軸任一方向延伸最遠 `8` 格（城防 ≥ 800）。
  * 大蛇薙：60°/120° 六角扇形最遠 `7` 格（城防 ≥ 900）。
  * 隕石 / 雷光：以目標點（雷光為自身）六角半徑 `3` 格範圍判定（城防 ≥ 900 / 950）。
* **戰鬥規則**：Phase 1a 的完整規則寫在 [docs/BATTLE_RULES_1A.md](docs/BATTLE_RULES_1A.md)，數值在 `data/rules/constants.json` 的 `battle`。本節只列公式骨架，係數一律寫鍵名（省略 `battle.`）。
* **A\* 尋路成本公式**：

  ```text
  StepCost = ceil(terrain_move_cost[地形][陣型的地形適性] × movement.weather_cost_percent / 100 × ZocPenalty)
  ```

  * `ZocPenalty`：1a 固定 1.0，保留在 `movement.zoc_cost_percent`；控制區是「進入後當日停止」，不加成本。
* **方向性傷害公式**：

  ```text
  BaseAtk = Troops ^ damage.troops_exponent
          × (damage.lea_war_base + (Lea + War) / damage.lea_war_divisor)
          × (damage.training_morale_base + (Training + Morale) / damage.training_morale_divisor)
  LeadDef = damage.lead_def_base + 守方統帥 / damage.lead_def_divisor
  Damage  = BaseAtk × FormationAtk / (max(1, FormationDef + TerrainDef) × LeadDef)
          × UnitMatchupMult × DirMult × JointMult × SkillMult
          × damage.overall_multiplier × Rand
  ```

  * 係數是起點，由 `P1-3c` 校準。`Rand` 在 `damage.random_permille_min` 到 `damage.random_permille_max` 之間抽整數千分比。
  * `UnitMatchupMult`：依 `data/rules/units.json` 的 4 基礎兵科相剋矩陣，精銳兵種另套用地域特性與屬性修正（詳見 [docs/UNITS_AND_ELITES.md](docs/UNITS_AND_ELITES.md)）。
  * `DirMult`（6 方向 4 級分層）：依相差 0、1、2、3 格取 `direction_damage_multiplier` 的 `front`、`front_flank`、`rear_flank`、`rear`。
  * `JointMult`：鶴翼陣發動「一齊攻擊」，與目標相鄰、當日尚未行動的友軍可加入，為 `1 + joint_attack.bonus_per_helper × 協力隊數`。
  * **傷兵轉化**：損失的 `wounded.base_percent` 轉入 `wounded`，箕形、鉤行再加陣型的 `wounded_ratio_bonus`（可用治療/仙術/籠城恢復）。
* **天候、風向與火勢蔓延**：
  * 每個日末依 `weather` 區段抽隔日天候（`sunny` 晴 / `cloudy` 陰 / `rain` 雨 / `storm` 豪雨）與 **6 向風向**（`E/NE/NW/W/SW/SE`，代碼是風吹去的方向）。
  * `rain`/`storm` 自動撲滅火格並禁止火計與火箭；晴/陰天火勢每個日末依 `fire` 區段的機率向**順風相鄰格**蔓延（左右兩側機率較低）；部隊在自己那一方的回合結束時仍在火格上就燒傷（藤甲部隊傷害加倍；水神水上免疫）。
* **戰場勝負判定**（日數上限 `max_days`）：
  * 任一方的總大將部隊被擊破或潰散，該方立即戰敗；一方全軍被擊破，也是該方戰敗。
  * 攻方勝：佔領主城（踏上後到守方回合結束時仍站在上面）。
  * 守方勝：守滿 `max_days` 日未失主城。
  * 斷糧懲罰：兵糧歸零後，每個日末依 `supply` 區段扣全軍士氣與兵力。

### 3.3 單挑與擂台賽狀態機
* **戰場單挑**：相鄰部隊發起 → AI 依武力/體力/兵力差評估應戰 → 進入「重視攻擊 / 重視防禦 / 鬥志 / 逃跑 / 委任」回合循環 → 累積必殺珠（1/2/3 珠）施展必殺（受傷武力**變紅暫降**）→ 勝負/逃跑結算士氣、勇名、俘虜機率與換將。
* **PK 單挑大會（`勝ち抜き戦` / 淘汰賽）**：支援個人戰與多人團體接力戰，獨立於主戰役可直接從主選單進入。

### 3.4 四層次協同 AI 設計（詳見 [docs/AI_ARCHITECTURE.md](docs/AI_ARCHITECTURE.md)）
* **第 1 層（大戰略 AI）**：47 城自動區分 `frontline` / `rear_economy` 輸血、名聲指令書效用評分、1 月評定高達成率選題、方案 B 精銳產地奪取、反滾雪球合縱外交與 48 月和親。
* **第 2 層（戰前編組 AI）**：依目標戰場地貌選配兵種 × 陣型，精算援軍抵達日數與「強行」調度。
* **第 3 層（六邊形戰術 AI）**：即時計算 4 張影響力地圖（`DangerMap`、`FlankMap`、`FireWindMap`、`ObjectiveMap`）＋ **Combo Planner**（控場輔助 → 卡位抗騎 → 鶴翼 6 鄰齊攻/背襲收割）＋ 30 日攻守心態切換 ＋ **1-ply / 2-ply 無頭前瞻推演**。
* **第 4 層（單挑與君主人格）**：雙模式反誘騙單挑判定 ＋ `ai_personalities.json` 8 組歷史君主人格權重；4 階公平難度（`hard` 零作弊、`super_pk` 僅透明微幅效率加成）。

### 3.5 進階寫實、影音、macOS 原生與終局防疲勞系統
詳見 [docs/AUDIO_PIPELINE.md](docs/AUDIO_PIPELINE.md) 與 [docs/ENHANCED_SYSTEMS.md](docs/ENHANCED_SYSTEMS.md)（數值統一收束於 `data/rules/constants.json`）：
* **動態四季交響配樂、Foley 與語音管線**：採用 `~/Gemini/music-gen` 雙軌離線產出（Route A `ACE-Step 1.5 turbo` MIT 保底／推薦升級 `ACE Music v1 Flash` 採 `--staged` 或 `--backend cpp` + Route B ABC/FluidSynth `make_loop.py`）並以 `tools/sync_audio_from_musicgen.py` 響度正規化匯入；嚴守版權紅線（禁服部隆之原版錄音）、四季大地圖 Crossfade、魏/蜀/吳文化戰曲、剩餘日數 `<= 5` 危機戰鼓層、Soundware 音樂鑑賞室，以及離線預烘 `.ogg` 語音（選配動態語音於進戰場前強制卸載守 24GB 紅線）。
* **戰場迷霧與斥候視野（可開關）**：基礎 3 格視野、森林遮蔽、高地／騎兵 `+1`、`無當飛軍` 真隱身伏擊並連動 `玄襄疑兵`。
* **四季真實氣候戰術化**：春漲水（水計 `+20%`）、夏豪雨泥濘、秋風火盛（火蔓延 `+20%` ＋ 秋收）、冬北國 `snow` 河面結冰可踏冰渡河且遠征耗糧 `1.3×`。
* **確定性戰役重播（`.msanreplay`）＋ Action Cam**：依 `rng_seed` 與指令日誌重播（50–300 KB），搭配可隨時切換／略過之電影級特寫鏡頭。
* **macOS 原生極致體驗**：Trackpad 多指手勢（Pinch/Pan/Rotate）、macOS Game Mode、ProMotion 120Hz 自適應幀率與 iCloud Drive 跨 Mac 存檔／重播同步。
* **中後期破局防無聊與終局大決戰**：`>= 8` 城解鎖前線都督委任軍團（看統帥與政治）、名聲 `>= 950` 且兵力 `>= 5×` 威望勸降、`>= 20` 城稱王觸發「反霸同盟」終局決戰。

### 3.6 擴充陣型考據、內廷後宮與王朝血脈傳承
* **擴充陣型考據提案**：排除原版既有 12 陣後之史實與演義候選陣型（聚焦武侯八陣、偏廂車陣、玄襄疑兵、轒轀衝車等，與方案 B 兵種正交），詳見 [docs/EXTRA_FORMATIONS_RESEARCH.md](docs/EXTRA_FORMATIONS_RESEARCH.md)。
* **類《成吉思汗4》內廷後宮與血脈傳承（`enable_dynasty_harem` 可開關）**：20 點宮宴互動、懷胎 10 月、雙性別世子/公主 50/50 誕生與四大出路（招婿封駙馬、外交和親 48 月同盟、巾幗入仕、女儲君繼承）、太傅培養與血親禁婚防呆，詳見 [docs/HAREM_DYNASTY_SYSTEM.md](docs/HAREM_DYNASTY_SYSTEM.md)。
* **史實人物名冊（共 46 位入庫）**：22 位諸侯公主／郡主（含兩漢宗女冊封補位與二創角色名禁詞檢核）詳見 [docs/PRINCESSES_REGISTRY.md](docs/PRINCESSES_REGISTRY.md)；24 位三國著名美女／才女／女傑詳見 [docs/FAMOUS_BEAUTIES_REGISTRY.md](docs/FAMOUS_BEAUTIES_REGISTRY.md)。

---

## 四、 16:9 Retina UI/UX 流程規格

完整線框圖與色彩規範詳見 [docs/UI_WIREFRAMES.md](docs/UI_WIREFRAMES.md)，核心畫面狀態流如下：

```mermaid
stateDiagram-v2
    [*] --> MainMenu
    MainMenu --> ScenarioSelect: 新遊戲
    MainMenu --> DuelTournament: 單挑模式
    MainMenu --> EditorOverlay: 登錄武將 / 寶物
    MainMenu --> SoundRoom: 音樂鑑賞
    ScenarioSelect --> WorldMapStrategy: 選定君主與模式開局
    WorldMapStrategy --> AnnualCouncil: 每年 1 月 (≥4 擔當官)
    AnnualCouncil --> WorldMapStrategy
    WorldMapStrategy --> BattleTactical: 出征 / 受襲
    BattleTactical --> DuelArena: 觸發單挑
    DuelArena --> BattleTactical
    BattleTactical --> PostBattlePrisoners: 戰役結束（錄用/釋放/斬首）
    PostBattlePrisoners --> WorldMapStrategy
    DuelTournament --> DuelArena
```

---

## 五、 寫實 3D 美術與 Image-gen 管線規格

詳見 [docs/ART_PIPELINE.md](docs/ART_PIPELINE.md) 與 [TOOLCHAIN.md](TOOLCHAIN.md)：
* **軍團渲染**：以 `MultiMeshInstance3D` 在單格上實例化 30–60 名漢末士兵／騎兵／弓手／戰船，依 12 陣型幾何座標排列並支援變陣插值。
* **AI 資產雙軌制（M4 24GB 嚴守商用授權）**：
  * **500+ 跨年齡立繪**：mflux `klein-4b`（Apache-2.0，同 seed 青/中/老年三階段）。
  * **40–60 核心名將鎖臉組 & 事件 CG**：ComfyUI `Juggernaut XL` + IP-Adapter plus-face / FaceDetailer（PuLID 依賴非商用人臉模型，不用於正式資產）。
  * **44 寶物與 4K/8K 主視覺**：ComfyUI `VAEDecodeTiled`（6 參數全填零接縫）+ `SeedVR2-3B`（短邊 ≤1536）。
  * **多人複雜歷史事件群像**：`cloud/generate_image.py`（`apipass.dev`）備援。

---

## 六、 Phase 0 ~ Phase 5 細部工作分解結構（WBS）

### Phase 0：專案骨架與資料規格定案
| 任務 ID | 任務名稱 | 主要交付物 | 驗收標準（DoD） |
| :--- | :--- | :--- | :--- |
| `P0-1` | 建立專案目錄骨架與治理文件 | `README.md`, `PROJECT_PLAN.md`, `STATUS.md`, `TOOLCHAIN.md`, `AGENTS.md`, `.gitignore`, `docs/*` | 文件齊全且互相連結有效 |
| `P0-2` | 建立 15 份 JSON Schema 規格 | `data/schemas/*.schema.json` | 合法 JSON，覆蓋所有核心實體 |
| `P0-3` | 建立核心規則與 47 城真資料 | `data/rules/*.json`（含 `units.json`, `ai_personalities.json`）, `data/world/cities.json` | 12 陣型、4+12 兵種、32+4 特技、官爵表、8 組君主人格、47 城雙向連通無孤島 |
| `P0-4` | 建立代表性測試範本資料 | `sample_officers.json`, `sample_consorts.json`, `historical_princesses.json`, `sample_treasures.json`, `01_yellow_turbans.json`, `hulao_luoyang_mvp.json`, `sample_events.json` | 所有 ID 外鍵參照一致（含 24 名媛 + 22 諸侯公主） |
| `P0-5` | 初始化 Godot 4.6.3 專案與工具 | `game/project.godot`, `tools/validate_data.py`, `tools/sync_art_from_imagegen.py` | `tools/check.sh` 通過（資料驗證、反向測試、Godot 匯入無 ERROR） |
| `P0-6` | 首批 Image-gen 寫實風格定妝測試 | 劉/關/張/曹/諸葛/呂布 風格 probe 與同步驗證 | 確認 `flux3-klein` 漢末寫實厚塗 Prompt 基準（ADR-014；與 1a 並行、不擋 1a，使用者點名才跑） |

### Phase 1（MVP）：六邊形戰場原型（ADR-013：拆成 1a／1b）

**先證明規則好玩，再投入 3D。1a 沒過關不開始 1b。**

#### Phase 1a：規則核心可玩（陽春 2D，不做美術）

> 任務表於 2026-12-28 重排（使用者同意，Q2）。`G` 編號是規則缺口，原文與預設值在 [改進計劃存檔](docs/reviews/2026-12-27_improvement_plan.json)；裁決以 [STATUS.md](STATUS.md) 為準。各任務的完整驗收見存檔的 `wbs_changes` 與對應行動（`P1-8c` 對 A10、A11，`P1-3c` 對 A13）。

| 任務 ID | 任務名稱 | 主要交付物 | 驗收標準（DoD） |
| :--- | :--- | :--- | :--- |
| `P1-0` | 橋接探針 | `rust/` 工作區、最小的 `mcgrady-san-gdext`（`godot = "=0.5.6"`、`api-4-6`） | Godot 4.6.3 不開視窗呼叫 Rust 函式並 assert；`tools/check.sh` 在 Godot 匯入前先 `cargo build`，並多一行橋接探針 PASS，改掉回傳值會變 FAIL。失敗時把 gdext 移出 workspace，不擋 `P1-3a`；期限是 `P1-10a` 動工前 |
| `P1-1` | `serde` 資料載入器 | `rust/mcgrady-san-core/src/data/` | 1a 用得到的檔案有強型別（`constants.json` 的 `battle` 區段、陣型、基礎兵科與相剋矩陣、官爵、戰場圖、武將；編制檔的型別由行動 A6 補上，不擋本項勾選），以 Rust 型別為準：`deny_unknown_fields`、代碼用 enum、武將的字可為空、載入函式吃字串；其餘檔案只驗證是合法 JSON。提交 repo 根目錄的 `rust-toolchain.toml`、`rust/clippy.toml`、`rust/Cargo.lock` |
| `P1-2` | Pointy-Top 六邊形與 A\* 尋路 | `rust/mcgrady-san-core/src/grid/` | 12 陣型跨地形耗時與 6 方向計算全過；成本 99 以上不可通行；每日可達格照 G4；可帶入天候係數、不可進入、可穿越不可停留、進入後當日停止的格子；同分路徑的選擇是決定性的；虎牢關平地型陣型到主城最低成本 25、封住三個關隘格後 38，與 Python 驗證器相同 |
| `P1-10a` | 2D 棋盤第一段：看與移動 | `game/scenes/debug_board/` | 用 Godot 2D 做（D4）；經橋接取得盤面快照，畫出虎牢關與部隊，能選一隊並依可達格移動；附不開視窗的驗證腳本 |
| `P1-3a` | 戰鬥模擬器 | `rust/mcgrady-san-core/src/battle/` | 實作 `docs/BATTLE_RULES_1A.md`，用腳本化指令不開畫面跑完虎牢關；第一個戰鬥 commit 就附兩個獨立行程的決定性測試；G30 參考對局寫成單元測試，先以起始係數通過 |
| `P1-3b` | 正式橋接 | `rust/mcgrady-san-gdext/` | 照 G38 的六個入口，指令型別可序列化 |
| `P1-10b` | 2D 棋盤第二段：雙方都由人操作 | `game/scenes/debug_board/` | 能近戰、弓矢、換陣、齊攻、選朝向、結束回合；顯示日數、天候、風向、雙方糧與每隊狀態；滑過格子顯示地形防禦與移動成本；攻擊前顯示預期傷害區間與方向等級；附陣型對地形速查表；可復原移動（該隊行動前）；點到走不到的格子時說明原因（太遠，或被敵軍控制區擋下） |
| `P1-8c` | 無頭對戰器與 1a 過關報告 | `rust/mcgrady-san-arena/` | 同參數在兩個獨立行程的輸出逐位元相同；報告含勝率與 95% 區間、天數完整分布、結束原因、行為計數；`tools/check.sh` 含 20 場冒煙測試；先做骨架與節奏探針。節奏探針的守方腳本要會回防主城（取代存檔 A11 的「守關不動」，使用者 2026-12-28） |
| `P1-8a` | 簡化戰術 AI 與勝負結算 | `rust/mcgrady-san-core/src/ai/` | 會移動、選目標、換陣、搶糧庫；雙方 AI 能無頭打完 30 日；對全軍待機的守方勝率至少 95%（G36）；行為計數整批為 0 視為沒測到；守方每次結束回合前，不得讓敵軍隔日走得到空的主城，做得到時就要佔住主城或擋路（使用者 2026-12-28）；回報三個腳本化剝削者對基準 AI 的勝率 |
| `P1-10c` | 2D 棋盤第三段：對 AI | `game/scenes/debug_board/` | 可選攻方或守方，有勝負畫面，可指定亂數種子重開；不開視窗經橋接跑完固定種子的一場，終局雜湊與純 Rust 相同並納入 `tools/check.sh`；手感與可讀性由使用者白天驗 |
| `P1-4` | 天候、風向與 6 向火勢順風蔓延 | `weather.rs`, `fire.rs` | 晴天順風擴散、雨天自動滅火與禁火；數值全取自資料（G23–G29），火計是唯一起火來源（G24）；棋盤顯示火格並可下火計；用對戰器比較有火勢與沒有火勢各 200 場 |
| `P1-3c` | 校準與換值 | `data/rules/`、換損矩陣報告 | **正面約 10 擊擊潰同等兵力**（D2），以 G30 參考對局測試（未加整體係數時約 89 擊，整體係數起始值 8.9 時約 10 擊，G32）；統帥權重照 G33；換損矩陣照 G34；**12 陣型、地形防禦矩陣與官爵換成自訂值**（D3、G35）並移除 `ranks.json` 的 `verified_in_video`；官爵表修正強弓與四平；地圖檢查照 G39 |

**執行順序**（夜間挑工作以此為準，不照編號）：`P1-0` → `P1-1` → `P1-2` → 行動 A5 → A6 → A12 → A9 第 1 項 → `P1-10a` → `P1-3a` → `P1-3b` → `P1-10b` → `P1-8c` → `P1-8a` → `P1-10c` → 第一次基準量測 → `P1-4` → `P1-3c` → 驗收量測與使用者親自玩。行動的做法在存檔的 `actions`。

**`P1-3a` 動工前必須存在**：`docs/BATTLE_RULES_1A.md`（行動 A5）與 `data/battle_setups/hulao_mvp.json`（行動 A6），而且規則文件的〈待裁決〉已清空。**第一次基準量測前必須生效**：量測協定（A25）與夜間受保護路徑（A26）。

**1a 過關條件（使用者 2026-12-27 核可，D1）**
1. 使用者親自玩完一場虎牢關，並認為值得繼續做。
2. AI 對打至少 200 場（固定 seed 範圍）：攻方勝率 35–65%，中位天數 10–25 日。
3. 沒有必勝陣型：任一陣型全隊統一使用時，勝率不超過 65%。
4. 同 seed、同指令重跑，最終狀態雜湊完全一致。

**1a 規則範圍（G31）**：細節寫在 `docs/BATTLE_RULES_1A.md`（由行動 A5 建立）。

| 納入 | 不納入 |
| :--- | :--- |
| 12 陣型與換陣、基礎兵科相剋（編制只用步、騎、弓）、近戰、弓矢、齊攻、傷兵、士氣、糧與糧庫、天候與風向、火計與火勢 | 其餘特技與被動（`SkillMult` 固定 1.0）、12 精銳兵種特性、單挑、援軍、迷霧、四季修正、城防絕招、寶物、突擊、退卻、計略 |

**時間箱與未審上限（Q3）**：對戰器第一次跑出完整報告後，最多 10 個夜間場次或 3 個日曆週，先到為準。到期未過關就依序處理：先把量測範圍縮到陸上陣型並關掉火計；再回頭看 D2 的節奏；仍不行就由使用者三選一（調門檻、改規則、停）。每一步都只能由使用者啟動。另外，累積兩晚未併入 `main` 時，第三晚只做測試與修補，不開新任務（夜間挑工作前先檢查這一條）；使用者每天早上只看四樣：晨報、新增的測試名稱、門檻數字、core 對外介面的變動。這些數字沒有工期基準，跑完三晚後校正一次。

#### Phase 1b：寫實 3D 表現
| 任務 ID | 任務名稱 | 主要交付物 | 驗收標準（DoD） |
| :--- | :--- | :--- | :--- |
| `P1-5` | 寫實 3D 戰場 PBR、HDR 與柔和六邊形投射 | `game/scenes/battle/*`, `game/shaders/*` | PBR 地貌＋HDR 火光＋懸停柔和六邊形與 6 向箭頭 |
| `P1-6` | GPU Compute + `MultiMesh` + VAT 軍團渲染 | `formation_visualizer.gd` + 基礎 `.glb` 兵模 | 600–1500 名士兵實例 M4 穩跑 60 FPS，陣型清晰可辨 |
| `P1-7` | 戰場 HUD 與首批寫實武將立繪 | 頂部 4 區狀態條、風向/天氣雙圓盤、行動條、浮動卡 | 完整還原實機考據資訊密度，支援 Retina |
| `P1-8b` | 完整戰術 AI（影響力圖/`EvaluatorTrait`）與結算畫面 | `rust/mcgrady-san-core/src/ai/` | 支援 `Danger/Flank/FireWind/Objective` 與完整 30 日攻防 |
| `P1-9` | 確定性戰役重播（`.msanreplay`）與 Action Cam | `rust/mcgrady-san-core/src/replay/`, `action_cam.gd` | 支援指令日誌存讀重播（可驗證零漂移）與可切換特寫鏡頭 |

> **凍結到 1b 結束（第一個可匯出的 `.app`，Q8）**：內廷後宮（`P3-7`～`P3-9`）、NPU／Core ML（`P5-4` 的選配部分）、語音（`P5-2` 的語音部分）、iCloud 同步（`P5-6` 的一部分）。規格保留，但不投入實作或擴寫。

**1a 過關時的計劃重審**：1b 的過關條件、交付階梯、砍項順序與 Phase 2 以後的任務重排，在那次重審定稿後才寫進本文件。下列裁決已定（使用者 2026-12-28），到期才執行：

| 裁決 | 內容 | 何時執行 |
| :--- | :--- | :--- |
| Q4 Godot 版本 | 目標 `4.8.x`；整個 1a 留在 `4.6.3`；等 4.8.1 發布且實測通過再換 | 最晚 1b 開工前 |
| Q6 對外定位 | 改成「受 1990 年代經典三國戰棋啟發的原創作品」，另取遊戲名，遊戲內標題與 15 份 schema 的 `title`、`$id` 一併替換；玩法與五大支柱不動 | 1b 介面動工前 |
| Q7 先做給誰 | 先做給自己玩；承諾只到「單場 3D 戰役的 `.app`」，每到一級再決定要不要往下；README 的特色清單與招募語改寫成願景 | 1a 過關重審 |
| Q9 資產存放 | 另開資產 repo（可先私有），授權另立聲明；主 repo 只放程式、資料與同步腳本。在那之前，生成的圖檔留在本機、不 commit | 第一批正式立繪前（`P1-7`） |
| Q10 後宮資格年齡 | 內廷相關資格年齡一律 18 歲以上，修訂納入條件的表述，並由驗證器檢查；預設開關不動 | 後宮解凍或任何名媛立繪生成之前 |

### Phase 2：47 城寫實大地圖與戰略循環
| 任務 ID | 任務名稱 | 主要交付物 | 驗收標準（DoD） |
| :--- | :--- | :--- | :--- |
| `P2-1` | 中國 DEM 3D 沙盤與四季 Shader | `game/scenes/world_map/*` | 47 城就位，春夏秋冬即時色彩與雲霧過渡 |
| `P2-2` | 47 城勢力連線沙盤（8 頁籤） | `world_overview_panel.tscn` | `勢力/武器/所領/城市/兵力/軍糧/陣形/結束` 切換 |
| `P2-3` | 名聲→指令書與皇宮大殿議政面板 | `palace_hud.tscn` | 支援「皇宮大殿」與「精簡指令列」切換 |
| `P2-4` | 六大擔當官與 1 月年度評定會議 | `rust/mcgrady-san-core/src/strategic/`, `council_ui.tscn` | 滿 4 部門自動開會，年底正確獎懲名聲 |
| `P2-5` | 內政/人事/軍事/外交/計謀/特殊指令 | 完整指令執行模組與確認視窗 | 開發/募徵兵/訓練/搜索/登用/造謠/修行/宴會全通 |
| `P2-6` | 外交特殊兵器研發與援軍到達延遲 | 樓船/衝車/強弩/戰車 + `30/20/10日間` 計算 | 研發後部隊可裝備；援軍按日進場 |
| `P2-7` | 存檔/讀檔系統與大戰略 AI（輸血/合縱） | `rust/mcgrady-san-core/src/data/save.rs`, `rust/mcgrady-san-core/src/ai/strategic.rs` | JSON 存讀檔無遺失，AI 勢力前線輸血並穩定推進 5 年 |
| `P2-8` | 戰略 ↔ 戰場無縫閉環與戰後俘虜 | 戰前編組表＋戰後 `錄用/釋放/斬首` | 可由大地圖出征→戰場→俘虜處置→返圖 |
| `P2-9` | 戰場迷霧、四季戰術化與終局防疲勞（都督/勸降/反霸同盟） | `fog_of_war`, `seasonal_tactics`, `endgame` | 迷霧可開關、北國冬河結冰與耗糧 `1.3×`、`8/20` 城門檻正常觸發 |

### Phase 3：單挑系統、PK 擴充與完整特技
| 任務 ID | 任務名稱 | 主要交付物 | 驗收標準（DoD） |
| :--- | :--- | :--- | :--- |
| `P3-1` | 單挑狀態機（含方針與必殺珠） | `rust/mcgrady-san-core/src/duel/` | 支援攻/防/鬥志/逃跑/委任/換將/受傷武力紅字 |
| `P3-2` | 3D 寫實策馬演武舞台 | `game/scenes/duel/duel_arena_3d.tscn` | 兩軍圍觀、紅藍推拉氣勢條、毛筆必殺與勝負大字 |
| `P3-3` | PK 獨立「單挑大會」模式 | 個人淘汰賽 / 多人團體接力賽 UI | 主選單直接開打並完整結算冠軍 |
| `P3-4` | 補齊全部 32 項武將特技 | `rust/mcgrady-san-core/src/battle/skills.rs` | 每項特技含自動化單元測試 |
| `P3-5` | 補齊 4 大城防隱藏絕招 | 火壁/大蛇薙/隕石/雷光 | 滿足名聲/城防/天候條件時可施放並具特效 |
| `P3-6` | 雙模式開關實裝（Classic/Realistic） | `realistic_override` 切換邏輯 | 開局切換可正確改變法術/絕招/AI 行為 |
| `P3-7` | 後宮宮宴、妃嬪親密度與爭寵狀態機 | `rust/mcgrady-san-core/src/dynasty/harem.rs` | 20 點互動值、5 性格偏好、懷胎 10 月與 18 月爭寵判定 |
| `P3-8` | 子嗣遺傳、太傅培養與駙馬/讓位繼承 | `rust/mcgrady-san-core/src/dynasty/lineage.rs` | 確定性五圍/特技遺傳、血親禁婚防呆、15 歲元服與讓位 |
| `P3-9` | 內廷「椒房殿」16:9 UI 與和親外交 | `game/scenes/ui/palace_harem.tscn` | 妃嬪名冊、族譜、宮宴互動、和親 48 月同盟與名聲抉擇 |

### Phase 4：11 劇本資料、50+ 事件與 PK 編輯器
| 任務 ID | 任務名稱 | 主要交付物 | 驗收標準（DoD） |
| :--- | :--- | :--- | :--- |
| `P4-1` | 補齊 500+ 史實與奇人武將資料 | `data/officers/all_officers.json` | 通過 `validate_data.py`，含壽命與 6 特技樹 |
| `P4-2` | 補齊 44 件寶物與全部 11 個劇本 | `data/treasures/*`, `data/scenarios/*` | 全部 11 劇本可無錯誤開局 |
| `P4-3` | 歷史事件引擎與 50+ 事件鏈 | `rust/mcgrady-san-core/src/events/`, `data/events/*` | 桃園/反董卓/連環計/三顧茅廬/五虎等正常觸發 |
| `P4-4` | PK 內建編輯器（武將/城市/寶物/劇本） | `game/scenes/ui/editor_*.tscn` | 可新增/修改並即時存檔、讀入新開局 |
| `P4-5` | Image-gen 全量寫實美術批次生產 | 500+ 立繪（跨年齡）/ 44 寶物 / 50+ 鎖臉 CG | 全部符合 `docs/ART_PIPELINE.md` 與授權規範 |

### Phase 5：寫實美術打磨、配樂與 macOS 打包
| 任務 ID | 任務名稱 | 主要交付物 | 驗收標準（DoD） |
| :--- | :--- | :--- | :--- |
| `P5-1` | 寫實情境插畫與 4K/8K 主視覺入庫 | `VAEDecodeTiled` / `SeedVR2-3B` 成品 | 全遊戲無 placeholder 佔位圖 |
| `P5-2` | 動態四季/勢力交響配樂、Foley 與語音管線 | `AdaptiveAudioManager` + `music-gen` 匯入腳本 `tools/sync_audio_from_musicgen.py` + [AUDIO_PIPELINE.md](docs/AUDIO_PIPELINE.md) | 經 `~/Gemini/music-gen` 產出四季淡入淡出、文化戰曲、危機戰鼓 Stems 與預烘語音，並完成 `-14 LUFS / -1 dBTP` 正規化 |
| `P5-3` | 音樂鑑賞模式（Soundware） | `sound_room.tscn` | 主選單可自由播放所有原創曲目 |
| `P5-4` | M4 效能調校（MetalFX）與 Headless AI 競技場壓測 | Profiler 報告、100 場虎牢關 / 10 年回歸報告、選配 Core ML NPU 評估網路 | 千兵 Retina 穩跑 60 FPS；AI 指標達標 |
| `P5-5` | macOS ARM64 `.app` 匯出與簽章 | `build/McGradySan.app` | 可在 macOS 本機獨立雙擊啟動遊玩 |
| `P5-6` | macOS 原生極致體驗（Trackpad / Game Mode / ProMotion / iCloud） | 手勢控制器、Bundle Game Mode、120Hz 自適應與 iCloud 同步 | 雙指縮放旋轉流暢、靜止降頻省電、存檔與 `.msanreplay` 跨 Mac 同步 |

---

## 七、 風險管理與品質保證

| 風險項目 | 影響 | 緩解對策 |
| :--- | :---: | :--- |
| **M4 24GB 批次生圖 OOM** | 高 | 嚴禁多模型並跑；ComfyUI 每張強制 `POST /free` 卸載模型；禁用 31GB `z-image-turbo` F32 與 `qwen-image-2512` |
| **500+ 武將美術製作瓶頸** | 中 | Phase 1–3 先用 12–30 位代表名將驗證管線，Phase 4 採腳本化背景批次生成與統一調色 |
| **版權合規風險** | 高 | 嚴禁解包/複製光榮執行檔、頭像、地圖點陣、音樂錄音；生圖腳本強制經 `require(key, "commercial")` |
| **M4 24GB 音樂生成 OOM 與授權合規** | 高 | 嚴禁與 `Image-gen`/Godot 並跑；`ACE-Step 1.5 turbo` 單跑（MIT，峰值 `20.7 GB`）；若升級 `ACE Music v1 Flash` 必用 `--staged` 或 `--backend cpp`，並遵守年營收 USD 500k 門檻與 Credits 標註；`FluidSynth` 僅離線渲染不嵌入遊戲 |
| **戰略/戰術 AI 失衡或無趣** | 中 | `rust/mcgrady-san-core/` 純 Rust 無頭解耦設計，以 Rayon 執行百局競技場自動壓測，定期檢驗勝率、30 日平局率與指令書節奏 |
| **核心數值改動破壞相容** | 中 | 所有 `data/*.json` 變更必須通過 `python3 tools/validate_data.py` |
