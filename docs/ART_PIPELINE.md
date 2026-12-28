# 寫實美術生產管線規格（ART_PIPELINE）

> 串接本機 **`~/Gemini/Image-gen`** 與 **Blender 5.2.2 LTS**，在 **Apple M4 / 24 GB** 硬體與 **商用授權合規** 前提下，建立可批次擴充的東漢末年寫實美術管線（人物畫風見 3.1「史詩電影」）。

---

## 一、 資產類型、模型與解析度標準

| 資產類型 | 目標路徑（`game/assets/`） | 尺寸 / 格式 | `Image-gen` 主力模型 | 授權 |
| :--- | :--- | :--- | :--- | :--- |
| **史實武將立繪（500+）** | `portraits/{officer_id}_{age}.png` | `768×1024`（3:4 直式）PNG | mflux `klein-4b` | Apache-2.0 ✅ |
| **核心名將鎖臉一致組**（40–60 人） | `portraits/{officer_id}_ref640.png` → `events/` | `640×640` 鎖臉 ref；事件 CG `1920×1080` | ComfyUI `Juggernaut XL v9` + IP-Adapter plus-face / FaceDetailer | 創作免授權 ✅ |
| **44 件寶物寫實圖鑑** | `treasures/{treasure_id}.png` | `1024×1024` PNG | ComfyUI `Juggernaut XL`（靜物光影） | 創作免授權 ✅ |
| **4K/8K 主視覺／讀取畫面／背景** | `events/bg_*.png` | `3840×2160` PNG | ComfyUI + `VAEDecodeTiled`（6 參全填）+ 選配 `SeedVR2-3B` | Apache-2.0 ✅ |
| **多人複雜群像歷史事件 CG** | `events/{event_id}.png` | `1920×1080` / 4K基底 PNG | 雲端 `apipass.dev`（GPT Image 2.6 / Nano Banana 3） | 依條款 |
| **後宮典雅仕女寫實立繪** | `consorts/{consort_id}.png` | `768×1024`（3:4 直式）PNG | mflux `klein-4b` / ComfyUI `Juggernaut XL` | Apache-2.0 / 創作免授權 ✅ |
| **3D 寫實兵模 / 城池 / 戰船** | `models/*.glb` | glTF 2.0（PBR） | Blender 5.2.2 LTS | 自建原創 ✅ |

> [!CAUTION]
> **嚴禁將 `klein-9b`（NC）、`z-image-turbo-q4`（標籤爭議先歸個人）等非商用模型用於正式遊戲資產。** 所有 mflux 批次腳本一律呼叫 `recipes/local_models.py` 的 `require(key, "commercial")`。

---

## 二、 統一命名規範

- **武將立繪**：`{officer_id}_{age_stage}.png`
  - `age_stage`：`youth`（青年 16–25）、`prime`（壯年 26–49）、`elder`（老年 50+）
  - 範例：`liu_bei_youth.png`、`liu_bei_prime.png`、`guan_yu_prime.png`、`zhuge_liang_prime.png`
- **鎖臉參考圖**：`{officer_id}_ref640.png`（裁切僅留臉部與頭髮、640×640 正方形）
- **寶物圖鑑**：`{treasure_id}.png`（範例：`red_hare.png`、`yitian_sword.png`）
- **歷史事件 CG**：`{event_id}.png`（範例：`peach_garden_oath.png`、`anti_dong_zhuo.png`）

---

## 三、 東漢末年寫實 Prompt 撰寫範本

> **原則**：一律使用完整英文成圖描述（取景、人物、漢末服裝、光線、背景）；**避免比喻詞彙**（模型會把比喻畫成實物）。

### 3.1 人物立繪範本：「史詩電影」畫風（ADR-018，`flux3-klein`）

可執行的版本在 [`tools/gen_portrait_probe.py`](../tools/gen_portrait_probe.py)（共用畫風 `STYLE`＋每人一段描述），這支腳本是**第一輪**的描述；已定案人物的描述、取捨與做法以 [`research/portraits/batch1_specs.json`](../research/portraits/batch1_specs.json) 為準（ADR-021）：
```text
Epic cinematic key art for a historical war game set in China at the end of the Eastern Han dynasty, highly detailed digital painting, vivid saturated colours, a bright rim of light around the figure, wind-blown cloth, dynamic diagonal composition, camera at chest height. The figure is shown from the thighs up with realistic adult anatomy, a tall body and a head in natural lifelike proportion, the face sharp and finely detailed. {表情：眉、眼、嘴、視線} {年齡、臉型、鬍鬚} {該身分的服裝與頭飾} {一個動作與兵器} Behind him/her {該人物專屬的場景與光線} The expression is restrained, dignified and lifelike, like a serious historical film: the emotion is carried by the eyes and brows. Natural realistic facial features and skin texture. Bright soft light from the front fills the whole face, both cheeks and the eye sockets are clearly lit, bright catchlights in both eyes.
```

- **依身分分造型與臉型、依年齡定鬍鬚、表情收斂但有神**（ADR-020）：見 [PORTRAIT_ARCHETYPES.md](PORTRAIT_ARCHETYPES.md)。
- **每人要不同**：各有主色、動作與場景，不可以六個人同一套盔甲、同一個站姿。
- **臉部打光**：臉上陰影不可太多。逆光只用在輪廓與背景，臉另外打正面柔光，這段放在提示詞最後。
- **兵器以演義為準**（ADR-019）：演義只寫名稱、重量或長度的，刃形採後世通行畫法。鎧甲與衣服維持漢末。
- **依據**：外貌、服裝取自 `research/officers/` 的 `art_brief`；用到演義的（關羽紅臉、諸葛亮羽扇）在腳本註明。
- **寫法**：不寫否定句（模型沒有負面提示詞）、不寫比喻、不寫人名；旗幟寫明 plain，免得長出亂碼字；特徵寫得太重會被畫成誇張版（「長耳垂」畫成垂到下巴、「紅臉」連手一起紅）。
- **兵器用草圖法**（ADR-021）：直接叫模型畫方天畫戟、蛇矛會變成斧頭或三叉。先讓人物握素桿 → 在圖上畫出扁平的兵器頭 → 用修圖模式上色 → **只把兵器那一塊貼回原圖**，臉、身體、坐騎不動。
- **修圖模式會悄悄改臉**：每次上色後把臉放大跟前一版並排比對，有走樣就貼回。它改不動姿勢與表情，要換姿勢就重畫；但能去鬍、減齡、換衣服。
- **審圖**：兵器有沒有斷開或兩頭都是刃、手指、耳朵、盔甲甲片、時代穿幫（帽翅、日式甲、摺扇）。

### 3.2 寶物靜物範本
```text
Photorealistic museum-style studio close-up of an ancient Chinese {item_description} from the Eastern Han Dynasty, aged bronze and jade craftsmanship, resting on dark weathered rosewood silk cloth, soft directional golden rim lighting, shallow depth of field, ultra-detailed patina and engraving, dark charcoal background, no text, no watermark
```

---

## 四、 批次產出與同步工作流

1. 於 `~/Gemini/Image-gen` 根目錄執行生圖腳本（先確認無其他模型常駐記憶體；ComfyUI 批次須每張 `POST /free {"free_memory":true,"unload_models":true}`）。
2. 生圖輸出集中於 `~/Gemini/Image-gen/outputs/mcgrady-san/`。
3. 執行同步腳本驗證命名並複製進專案：
   ```bash
   python3 tools/sync_art_from_imagegen.py --dry-run
   python3 tools/sync_art_from_imagegen.py
   ```
4. 經人工視覺抽檢（臉型一致性、無時代穿幫、無多指瑕疵）後正式入庫。
