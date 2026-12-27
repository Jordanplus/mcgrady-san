# 進階寫實戰爭、重播鏡頭、macOS 原生體驗與終局防疲勞系統（ENHANCED_SYSTEMS.md）

本文件彙整《三國志5 威力加強版》寫實 Mac 重製版除核心內政、陣型、兵種、後宮與 AI 外之五大進階系統設計。所有系統皆遵守 **ADR-002（Pointy-Top Hex Grid）**、**ADR-003（純 Rust `mcgrady-san-core` 確定性模擬）**、**ADR-004（`classic_pk` / `realistic` 雙模式可切換）** 與 **ADR-006（JSON 資料驅動）** 原則，關鍵數值統一收束於 [constants.json](file:///Users/mcgradymac/Gemini/mcgrady-san/data/rules/constants.json)。

---

## 1. 戰場迷霧與斥候視野（Fog of War & Scouting）

將三國時代「伏兵奇襲、偵察虛實、空城疑兵」的情報博弈實體化於 Pointy-Top 六邊形戰場（`enable_fog_of_war` 可於開局切換；`classic_pk` 模式預設關閉以維持原版全圖透明體驗，`realistic` 模式預設開啟）。

### 1.1 視野計算規則（Axial / Cube 距離）
- **基礎視野半徑**：一般部隊為 `3` 格（對應 `constants.json -> fog_of_war.base_vision_range = 3`）。
- **地形遮蔽與制高點**：
  - `mountain` / `highland` 等高地地形上站立時，視野半徑 `+1`。
  - `forest` / `deep_forest` 具視線遮蔽效果（需相鄰 1 格或進入林地才可偵破內部未行動之伏兵，除非擁有偵察特技或 `無當飛軍`）。
- **兵種與特技加成**：
  - 騎兵類（`cavalry` 基礎兵科及西涼鐵騎、白馬義從等精銳）機動斥候視野 `+1`。
  - **真隱身伏擊**：`無當飛軍`（南中／山地特種精銳，詳見 [UNITS_AND_ELITES.md](file:///Users/mcgradymac/Gemini/mcgrady-san/docs/UNITS_AND_ELITES.md)）於 `forest` 或 `mountain` 待機且未發動攻擊時維持真隱身，僅在相鄰距離 `<= 1` 格或遭「火計逼出」時現形。
  - 連動 `玄襄疑兵` 擴充陣型／計略：未經高智力部隊偵察確認前，迷霧邊緣的敵方旗幟將呈現虛實難辨之疑兵標記。
- **三階迷霧視覺（Godot 表現層）**：
  1. **未探索（Unexplored）**：覆蓋寫實宣紙墨霧／低層山嵐雲海，僅見大尺度地形輪廓。
  2. **曾探索（Shrouded）**：保留靜態地形與城池建築，不顯示敵軍即時動向，僅留最後一次目擊之殘影標記與回合數。
  3. **可見（Visible）**：完整動態渲染 3D 軍團、陣型與狀態。

---

## 2. 四季真實氣候戰術化（Seasonal Tactics）

除了視覺上的春夏秋冬地貌與 Shader 調色盤切換，四季氣候直接介入戰場物理法則與遠征後勤（`constants.json -> seasonal_tactics`）：

| 季節 | 氣候現象 | 戰術與後勤影響 | 常數鍵值 |
| :--- | :--- | :--- | :--- |
| **春（Spring）** | 融雪春雨、江河漲水 | 水計威力 `+20%`（`1.2×`），低窪灘地移動微阻滯 | `spring_water_bonus_mult: 1.2` |
| **夏（Summer）** | 豪雨雷暴、道路泥濘 | 豪雨機率上升；雨天火計受抑、騎兵／攻城車於泥濘地消耗額外移動力 | `summer_heavy_rain_chance: 0.35` |
| **秋（Autumn）** | 天高物燥、秋風勁吹、秋收 | **火計蔓延機率 `+20%`（`1.2×`）**；大地圖秋季豐收糧草結算 | `autumn_fire_spread_bonus_mult: 1.2` |
| **冬（Winter）** | 北國嚴寒、冰封江河 | 北方雪景地塊（`snow` 區帶）**河面結冰**，允許步兵與輕騎直接踏冰渡河（但受火計融冰落水風險）；嚴冬遠征行軍耗糧 **`1.3×`** | `winter_march_supply_mult: 1.3`, `winter_north_river_freeze: true` |

> [!TIP]
> 戰場每回合的 6 向風向（`ADR-002 Rev.2`）與四季氣候同步傳遞給 Godot GPU 粒子與 `AudioStream` 環境音層，確保玩家「看見雪與風向，就知道能不能放火或踏冰過河」。

---

## 3. 確定性戰役重播（`.msanreplay`）與電影級特寫鏡頭（Action Cam）

### 3.1 確定性戰役重播（`.msanreplay`）
受惠於 `ADR-003 (Rev.2)` 純 Rust 確定性核心模擬（所有隨機判定經注入之 `u64` PRNG seed），整場數十日的六邊形大會戰可壓縮為極輕量之指令紀錄檔：
- **檔案格式**：副檔名 `.msanreplay`（Schema 版本 `format_version: 1`），內含：
  - 劇本／戰場地圖雜湊與初始快照摘要（確保版本一致）
  - 雙方陣容、陣型、兵種、武將與官爵快照
  - `rng_seed: u64` 確定性亂數種子
  - 依時間軸排序之原子指令日誌（`TurnCommand`：移動、變陣、攻擊、計略、單挑、撤退）
- **跨平台體積與用途**：單場戰役通常僅 **50–300 KB**，支援：
  - 戰後一鍵儲存／分享（含 iCloud Drive 自動同步）
  - 自由時間軸播放、暫停、倍速（`0.5×` / `1×` / `2×` / `4×`）與自由鏡頭攝影
  - 回歸測試與 AI 平衡性評估（CI 可直接重播驗證 `mcgrady-san-core` 零非預期漂移）

### 3.2 電影級行動特寫鏡頭（Action Cam）
- **觸發時機**：發動重大名將特技（如「火計連環」、「水計決堤」）、騎兵突擊「背襲（`1.4×`）」、單挑「一擊必殺」或「反霸同盟」破城瞬間，鏡頭自動自戰術俯視平滑過渡至低角度電影特寫視角（`action_cam_default_enabled: true`）。
- **玩家控制與無障礙**：
  - 可於遊戲設定或快捷鍵即時開關。
  - 播放期間按 `Space` / `Esc` 或滑鼠點擊可瞬間切回戰術俯視鏡頭，絕不拖慢高強度戰略節奏。

---

## 4. macOS 原生極致體驗（Apple Silicon & Ecosystem）

專為 MacBook Pro / Mac Studio（M 系列晶片）打造原生級手感，而非單純跨平台移植：

1. **Trackpad 原生多指手勢**：
   - 雙指捏合（Pinch）：無段式平滑縮放戰場與大地圖鏡頭（對接 Godot `MagnifyGestureEvent`）。
   - 雙指平移／旋轉（Pan / Rotate）：絲滑平移與 360° 環繞檢視 Pointy-Top 六邊形立體地形高低差。
   - 三指輕掃或快捷手勢：快速開關戰術沙盤俯視模式／重置北方朝向。
2. **macOS Game Mode 與 ProMotion 120Hz 自適應**：
   - 透過應用程式 Bundle 設定啟用 macOS **Game Mode**，優先調度 P-Core 與 Metal GPU，並降低藍牙耳機與控制器延遲。
   - **ProMotion 120Hz 自適應幀率**：活躍操作與鏡頭移動時跑滿 120 FPS（搭配 MetalFX）；靜止閱讀內政簡報、後宮對話或暫停選單時動態降頻（如 30–60 FPS），顯著降低筆電風扇噪音與耗電。
3. **iCloud Drive 跨 Mac 雲端同步**：
   - 支援將存檔（`saves/`）、自訂劇本微調、`*.msanreplay` 戰役重播檔與名將鎖定資產索引安全同步至使用者之 iCloud Drive 容器目錄（採衝突保留時間戳副本策略，絕不靜默覆寫）。

---

## 5. 中後期破局防無聊與終局大決戰（Endgame Anti-Fatigue）

解決傳統大型戰略遊戲在「佔領超過半壁江山後微操繁瑣、垃圾時間冗長」的通病，所有門檻值統一由 `constants.json -> endgame` 控制：

### 5.1 前線都督委任軍團（Viceroy / Legion Automation）
- **解鎖條件**：勢力擁有城池數 `>= 8`（`viceroy_unlock_cities: 8`）。
- **核心機制**：玩家可任命高統率／高政治武將為**「前線都督」**，劃分後方經濟區（自動運糧徵兵）或前線攻伐區（指定攻略目標城池）。
- **AI 接管與指令權**：被委任軍團直接復用 `ADR-009` 之四層次戰略與戰術 AI 獨立運作（遵守君主人格權重），玩家可隨時介入調整目標、抽調精銳或收回直轄權，將注意力集中於關鍵主戰場。

### 5.2 高名聲威望勸降（Prestige Surrender）
- **觸發條件**：己方君主名聲 `>= 950`（`surrender_min_fame: 950`）且總兵力達目標殘存勢力 **`>= 5×`**（`surrender_force_ratio: 5.0`）。
- **外交演繹**：滿足條件時解鎖「威望勸降」使者指令（弱小孤城或仁德/怯戰型 AI 君主成功率顯著上升；剛烈型如關羽、張飛、董卓或宿敵勢力則保有拒絕死戰之歷史氣節）。成功勸降可免去無意義的清掃戰，並完整收編城池與武將。

### 5.3 稱王與「反霸同盟」終局大決戰（Anti-Hegemon Coalition）
- **觸發條件**：勢力城池數達到 `>= 20`（`hegemon_city_threshold: 20`），且天下尚存至少 2 個具備抵抗能力之獨立勢力時，觸發「**稱王／霸業震動天下**」史詩事件。
- **同盟AI行為**：
  - 剩餘諸侯將克服短暫嫌隙組成「**反霸同盟**」，暫停內耗並共享戰場視野與聯軍援軍。
  - 系統同步推升 [AUDIO_PIPELINE.md](file:///Users/mcgradymac/Gemini/mcgrady-san/docs/AUDIO_PIPELINE.md) 之危機與終局交響層，帶來一場真正考驗整體調度、精銳兵團與名將陣容的高潮大決戰。
- **結算回饋**：擊潰反霸同盟主力或完成威望收編後，觸發動態編年史回顧（串聯 `.msanreplay` 關鍵戰役、家族世系譜與名將列傳）。

---

## 6. 常數與里程碑對照

| 系統 | `constants.json` 區段 | `PROJECT_PLAN.md` WBS |
| :--- | :--- | :--- |
| 戰場迷霧與斥候視野 | `fog_of_war` | `P2-9` |
| 四季真實氣候戰術化 | `seasonal_tactics` | `P2-9` |
| 確定性戰役重播 & Action Cam | `replay_and_camera` | `P1-9` |
| macOS Trackpad / Game Mode / ProMotion / iCloud | （系統原生與表現層設定） | `P5-6` |
| 前線都督 / 威望勸降 / 反霸同盟 | `endgame` | `P2-9` |
| 動態音訊與語音管線 | 詳見 [AUDIO_PIPELINE.md](file:///Users/mcgradymac/Gemini/mcgrady-san/docs/AUDIO_PIPELINE.md) | `P5-2` |
