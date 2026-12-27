# 寫實美術生產管線規格（ART_PIPELINE）

> 串接本機 **`/Users/mcgradymac/Gemini/Image-gen`** 與 **Blender 5.2.2 LTS**，在 **Apple M4 / 24 GB** 硬體與 **商用授權合規** 前提下，建立可批次擴充的東漢末年寫實厚塗美術管線。

---

## 一、 資產類型、模型與解析度標準

| 資產類型 | 目標路徑（`game/assets/`） | 尺寸 / 格式 | `Image-gen` 主力模型 | 授權 |
| :--- | :--- | :--- | :--- | :--- |
| **史實武將立繪（500+）** | `portraits/{officer_id}_{age}.png` | `768×1024`（3:4 直式）PNG | mflux `klein-4b` | Apache-2.0 ✅ |
| **核心名將鎖臉一致組**（40–60 人） | `portraits/{officer_id}_ref640.png` → `events/` | `640×640` 鎖臉 ref；事件 CG `1920×1080` | ComfyUI `Juggernaut XL v9` + IP-Adapter plus-face / FaceDetailer（或 `FLUX.1-schnell GGUF + PuLID`） | 創作免授權 / Apache-2.0 ✅ |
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

### 3.1 武將立繪範本（`klein-4b` / `Juggernaut XL`）
```text
Realistic historical oil-painted portrait of a Chinese general from the late Eastern Han Dynasty (c. 200 AD), {age} years old male, {face_and_beard_description}, wearing authentic Han dynasty lamellar iron armor (zhajia) with dark bronze fastenings over a deep {faction_color} silk robe, stern dignified expression, half-body waist-up framing facing slightly right, dramatic chiaroscuro warm lantern side lighting, soft muted misty battlefield tent background, fine brushstroke texture, highly detailed skin pores and weathered metal patina, no text, no watermark, no modern elements
```

### 3.2 寶物靜物範本
```text
Photorealistic museum-style studio close-up of an ancient Chinese {item_description} from the Eastern Han Dynasty, aged bronze and jade craftsmanship, resting on dark weathered rosewood silk cloth, soft directional golden rim lighting, shallow depth of field, ultra-detailed patina and engraving, dark charcoal background, no text, no watermark
```

---

## 四、 批次產出與同步工作流

1. 於 `/Users/mcgradymac/Gemini/Image-gen` 根目錄執行生圖腳本（先確認無其他模型常駐記憶體；ComfyUI 批次須每張 `POST /free {"free_memory":true,"unload_models":true}`）。
2. 生圖輸出集中於 `/Users/mcgradymac/Gemini/Image-gen/outputs/mcgrady-san/`。
3. 執行同步腳本驗證命名並複製進專案：
   ```bash
   python3 /Users/mcgradymac/Gemini/mcgrady-san/tools/sync_art_from_imagegen.py --dry-run
   python3 /Users/mcgradymac/Gemini/mcgrady-san/tools/sync_art_from_imagegen.py
   ```
4. 經人工視覺抽檢（臉型一致性、無時代穿幫、無多指瑕疵）後正式入庫。
