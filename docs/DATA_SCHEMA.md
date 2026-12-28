# 資料結構設計規格（DATA_SCHEMA）

本專案採用 **100% 純 JSON 資料驅動架構**，所有資料皆放置於 `data/`，並對應 `data/schemas/*.schema.json` 與 `tools/validate_data.py` 驗證規則。此結構同時支援 **PK 內建編輯器即時寫回** 與 **玩家社群 Mod**。

---

## 一、 實體關聯圖（ER Diagram）

```mermaid
erDiagram
    SCENARIO ||--o{ FACTION : contains
    FACTION ||--o{ CITY : controls
    FACTION ||--|| OFFICER : ruler
    FACTION ||--o{ OFFICER : employs
    CITY }o--o{ CITY : neighbors
    CITY ||--|| BATTLE_MAP : uses_map
    OFFICER }o--o{ FORMATION : knows
    OFFICER }o--o{ SKILL : unlocks_6_tree
    OFFICER }o--o| RANK : holds_unique_rank
    OFFICER }o--o{ TREASURE : owns
    EVENT }o--o{ OFFICER : involves
    EVENT }o--o{ CITY : triggers_at
```

---

## 二、 資料檔案索引與鍵值規範

| 檔案路徑 | Schema 檔案 | 主鍵 | 核心說明 |
| :--- | :--- | :--- | :--- |
| `data/rules/constants.json` | `constants.schema.json` | — | 全域常數：戰鬥規則（`battle`，逐項說明見 [BATTLE_RULES_1A.md](BATTLE_RULES_1A.md)）、名聲1000、經驗60000、軍師門檻、城防絕招門檻、四季與雙模式 |
| `data/rules/formations.json` | `formations.schema.json` | `id` | **12 種陣型**（依實機 4×3 索引 `0..11` 固定順序）＋ 地形防禦／移動消耗矩陣 |
| `data/rules/units.json` | `units.schema.json` | `id` | **方案 B 兵種體系**：4 基礎兵科相剋矩陣 ＋ 12 種地域精銳兵種（解鎖城池/訓練門檻/上限） |
| `data/rules/ai_personalities.json` | `ai_personalities.schema.json` | `id` | **4 階公平難度**（`easy/normal/hard/super_pk`）＋ **8 組歷史君主人格權重** |
| `data/rules/skills.json` | `skills.schema.json` | `id` | **32 項武將特技 + 4 大城防隱藏絕招**，含寫實模式覆寫欄位 `realistic_override` |
| `data/rules/ranks.json` | `ranks.schema.json` | `id` | 名聲→每月指令書表（3~10）＋ 唯一將軍官爵階梯表（勇名→帶兵上限） |
| `data/world/cities.json` | `cities.schema.json` | `id` | **47 座三國城池**、州區域、正規化地圖座標、雙向連通鄰接表 |
| `data/officers/*.json` | `officers.schema.json` | `id` | 武將五圍（`lea` 統帥、`war`、`int`、`pol`、`cha`）、生卒年、陣型清單、6 特技經驗解鎖樹、勇名、`art_profile` |
| `data/treasures/*.json` | `treasures.schema.json` | `id` | 寶物分類（劍/馬/兵書/醫書/璽）、屬性/單挑/行軍加成 |
| `data/scenarios/*.json` | `scenarios.schema.json` | `id` | 劇本年月、勢力、君主、名聲、初始城池歸屬與武將分配 |
| `data/battle_maps/*.json` | `battle_map.schema.json` | `id` | Pointy-Top 六邊形戰場（`width × height` Odd-R 儲存、地形符號表、主城/關隘/兵糧庫、部署點；糧庫用 `side` 記所屬方） |
| `data/battle_setups/*.json` | `battle_setup.schema.json` | `id` | 一場對戰的初始編制：地圖、月份、天候、風向、雙方糧與每隊的武將、兵力、兵科、陣型、朝向、部署格、士氣、訓練、總大將 |
| `data/events/*.json` | `events.schema.json` | `id` | 歷史事件觸發條件（年份/角色/城池/寶物）與狀態效果清單 |
| `data/consorts/*.json` | `consorts.schema.json` / `princesses.schema.json` | `id` | 三國著名美女／名媛（24 位）與諸侯公主／郡主（22 位考據資料，合計 46 位），含才學傾向、特技遺傳池與 `art_profile` |

---

## 三、 關鍵欄位設計說明

### 3.1 `formations.json` 的固定 4×3 矩陣索引
為保留老玩家視覺肌肉記憶，`grid_index` 嚴格固定為實機順序：
- Row 0：`0: zhui_xing`（錐行）、`1: gou_xing`（鉤行）、`2: ji_xing`（箕形）、`3: he_yi`（鶴翼）
- Row 1：`4: yu_lin`（魚鱗）、`5: yan_yue`（偃月）、`6: feng_shi`（鋒矢）、`7: heng_e`（衡軛）
- Row 2：`8: chang_she`（長蛇）、`9: fang_yuan`（方圓）、`10: yan_xing`（雁行）、`11: shui_zhen`（水陣）

### 3.2 `officers.json` 的 `art_profile`（對接 `Image-gen`）
每位武將可定義 `art_profile` 供離線批次腳本讀取：
- `age_stages`：`["youth", "prime", "elder"]`（決定需產出幾張跨年齡寫實立繪）
- `visual_archetype`：漢末服飾與臉型定位（如 `imperial_warlord`, `shu_strategist`, `heavy_general`）
- `face_lock_required`：核心名將設 `true`，改走 ComfyUI IP-Adapter 鎖臉一致組，確保頭像、單挑與歷史事件 CG 100% 同一張臉。

### 3.3 PK 編輯器與存檔相容原則
- 遊戲本體 `data/` 視為唯讀基準資料；玩家透過 PK 內建編輯器自訂或修改的武將/寶物/劇本，執行期寫入 Godot `user://mods/` 或 `user://saves/` 並以 `id` 覆蓋合併（Overlay Merge）。
- 存檔採版本化格式（`save_version: 1`），並記錄 `mode`（`classic_pk` / `realistic`）與 `rng_seed`。

### 3.4 執行期 `HEIR`（自生子嗣）資料欄位說明
於內廷後宮誕生之自生子嗣（寫入存檔 `dynasty.heirs[]`）支援雙性別與多元成年路徑：
- `gender`：`"M"`（世子）| `"F"`（公主）
- `father_id` / `mother_id` / `tutor_id`（`8–14` 歲太傅，可為名將／軍師或名媛／母妃）
- `role_path`：`juvenile`（幼年）| `officer`（世子元服入列）| `princess_unmarried`（待字公主）| `princess_married_fuma`（招婿成婚）| `princess_diplomatic_marriage`（外交和親）| `princess_commissioned`（巾幗入仕帶兵任官）
- `is_designated_heir`：`bool`（支援 `allow_female_heir`，公主亦可立為儲君）
