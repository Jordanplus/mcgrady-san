# 音訊、動態四季交響配樂與語音管線（AUDIO_PIPELINE.md）

本文件定義《三國志5 威力加強版》寫實 Mac 重製版之**音效（SFX / Foley）、動態多層適應式配樂（Adaptive Orchestral BGM）與選配本地神經語音**技術規格與資產製作管線。所有音訊資源嚴格遵守 Clean-Room 版權紅線，並針對 Apple Silicon（M4 / 24 GB Unified Memory）與 Godot 4.7.x（Metal Forward+ / AudioServer）進行低延遲調校。

---

## 1. Clean-Room 版權與授權紅線

- **嚴禁引用原版音訊**：禁止解包、取樣、重混或直接模仿服部隆之（Takayuki Hattori）為 1995 年原版《三國志V》所譜寫之原版旋律錄音與音效檔案。
- **原創交響與漢唐雅樂語彙**：採用公有領域之中國傳統五聲音階（宮商角徵羽）、編鐘、古琴、琵琶、笛簫、嗩吶、戰鼓與西洋管弦樂編制，以**完全原創旋律與和聲**營造宏大東漢三國史詩氛圍。
- **授權記錄**：所有第三方 Foley 擬音、開源取樣樂器庫（SoundFont / SFZ / CC0）或商用 AI 音樂生成結果，須於 `game/assets/audio/LICENSES.md` 逐筆登記來源、授權條款與商業使用權確認。
- **開發命名與目錄**：音訊檔案一律使用英文 `snake_case`（`.ogg` Vorbis 串流配樂 / `.wav` 48kHz 16-bit 短促擬音），存放於 `game/assets/audio/{bgm,sfx,voice,ambience}/`。

---

## 2. 動態多層適應式交響配樂（Adaptive BGM）

透過 Godot `AudioStreamSynchronized` / `AudioStreamInteractive` 與雙軌 Crossfade 巴士架構，讓配樂隨季節、勢力文化與戰局張力即時演變：

### 2.1 四季大地圖交響層（World Map Crossfade）
| 季節 | 音色主軸 | 速度 / 情緒 | 切換方式 |
| :--- | :--- | :--- | :--- |
| **春（Spring）** | 竹笛、古箏、輕盈弦樂撥奏 | Moderato / 生機萌發 | 換季 2.5s 等功率 Crossfade |
| **夏（Summer）** | 宏亮銅管、大提琴持續音、遠方雷鳴環境層 | Allegro / 昂揚熾熱 | 換季 2.5s 等功率 Crossfade |
| **秋（Autumn）** | 蕭、中提琴、二胡長音 | Andante / 蕭瑟肅殺 | 換季 2.5s 等功率 Crossfade |
| **冬（Winter）** | 低音提琴、編鐘泛音、寒風環境層 | Largo / 蒼涼凝重 | 換季 2.5s 等功率 Crossfade |

### 2.2 三大文化圈與勢力戰場曲（Battle Cultural Themes）
依據**進攻方或主視角勢力**之文化圈動態切換基礎戰曲：
- **魏（北疆鐵騎）**：低沉銅管齊奏、戰鼓進行曲、金屬號角（雄渾紀律感）。
- **蜀（巴蜀仁義）**：二胡／竹笛對位弦樂、急促琵琶輪指（昂揚悲壯感）。
- **吳（江東水師）**：古琴泛音、清脆木魚／編磬、流暢木管（靈動浩渺感）。
- **群雄／黃巾（亂世爭鳴）**：大鼓、嗩吶、混聲低吟（狂放蒼涼感）。

### 2.3 戰場危機疊層（Tension Stem Layering）
在同一首戰場曲內同步對齊 **3 條 Stems（節拍鎖定）**，由 `rust/mcgrady-san-core` 傳回戰況快照驅動淡入淡出：
- **Base Stem**：常駐行軍與排陣節奏。
- **Combat Stem**：當回合發生交戰、火計蔓延或衝鋒時淡入（+1.0s fade-in / 4.0s fade-out）。
- **Crisis Drum Stem**：滿足下列任一條件立即推升戰鼓與銅管高潮層：
  - 攻防戰剩餘日數 `<= 5` 日
  - 己方君主／主將兵力低於 `30%` 或士氣低於 `30`
  - 觸發「背水一戰」或「反霸同盟」終局大決戰

### 2.4 單挑、後宮內廷、歷史事件與音樂鑑賞室（Soundware）
- **單挑（Duel）**：高密度中國大鼓、鐃鈸、急弦對飆；「一擊必殺」特寫瞬間自動觸發 0.3s 低頻 Impact Drop + 暫時壓低 BGM（Sidechain Ducking -6dB）。
- **內廷後宮（Dynasty / Harem）**：獨立柔和室內樂（古箏、阮咸、輕簫），營造溫婉宮廷氛圍，可於 `enable_dynasty_harem = false` 時停用。
- **歷史事件／破局結算**：專曲專用（群雄討董、三顧茅廬、赤壁烈火、稱王登基、統一天下）。
- **音樂鑑賞室（Soundware）**：致敬原版《三國志V》威力加強版經典功能，於主選單內建 **Soundware 鑑賞室**，支援全曲目播放、季節 Stem 手動混音試聽與作曲靈感筆記。

---

## 3. 寫實 Foley 擬音與環境音清冊

所有短促音效透過 Godot `AudioStreamRandomizer` 隨機微調 Pitch（`±5%`）與 Volume（`±1.5 dB`），避免千軍萬馬重複觸發產生機械感。

| 分類 | 音效 ID 範例 | 說明與觸發時機 | 格式與空間化 |
| :--- | :--- | :--- | :--- |
| **兵種移動** | `march_infantry`, `march_cavalry_hoof`, `march_naval_oar` | 步兵整齊踏步、鐵騎奔馳馬蹄、水軍搖櫓破浪 | `.wav` 48kHz / 3D 距離衰減 |
| **接戰打擊** | `hit_spear_thrust`, `hit_blade_clash`, `hit_arrow_volley`, `hit_siege_ram` | 長槍刺擊、刀劍金鐵交鳴、萬箭齊發破空與落箭、衝車撞城門 | `.wav` 48kHz / 動態群體數量疊加 |
| **計略奇術** | `strat_fire_ignite`, `strat_fire_roar`, `strat_water_flood`, `strat_rockslide`, `strat_phantom_wind` | 火計點燃與烈焰蔓延、決堤洪流、落石轟鳴、幻術／妖術異音 | `.wav` 48kHz / Stereo + Reverb |
| **陣型號令** | `cmd_war_horn`, `cmd_formation_drum`, `cmd_retreat_gong`, `cmd_duel_challenge` | 變陣戰鼓、總攻號角、鳴金收兵鑼聲、單挑戰書喝聲 | `.wav` 48kHz / UI Bus 清晰層 |
| **環境音層** | `amb_wind_plain`, `amb_rain_heavy`, `amb_river_flow`, `amb_snow_blizzard` | 隨 `hex_pointy_top` 地塊地形、風向與四季氣候即時混合 | `.ogg` Loop / Ambience Bus |
| **內政介面** | `ui_bamboo_slip`, `ui_seal_stamp`, `ui_coin_clink`, `ui_page_turn` | 竹簡展開、玉璽／木印蓋章、錢糧入庫、史冊翻頁 | `.wav` 48kHz / UI Bus 乾音 |

### 3.1 Godot AudioBus 混音拓撲
```text
Master (Limiter -0.5 dBTP)
├── BGM        (Sidechain 受 SFX/Voice 高優先事件微幅閃避 -4 dB)
├── Ambience   (隨鏡頭高度 Zoom Out 自動提高風聲、降低局部水聲)
├── SFX_Battle (群體戰場擬音，含動態 Low-Pass 隨鏡頭距離調變)
├── SFX_UI     (介面反饋，不受戰場距離與暫停影響)
└── Voice      (選配武將短語音，獨立音量滑桿)
```

---

## 4. 選配本地神經語音與記憶體紅線

為兼顧寫實臨場感與 M4 24 GB Unified Memory 紅線，武將語音採 **「離線預烘為主、本地推理選配」** 雙軌制：

1. **核心預設方案（Zero Runtime Overhead）**：
   - 於開發階段使用商用授權之神經 TTS 或專業配音，針對名將開戰、發動特技、單挑喝聲、撤退、內政進言等短台詞（1–3 秒），**離線預生成並壓縮為 `.ogg` 語音包**（`game/assets/audio/voice/<officer_id>/`）。
   - 執行期僅佔用數十 MB 串流緩衝，完全不搶佔 MetalFX / 戰場模型 / Core ML NPU 資源。
2. **選配動態台詞（Optional Local Voice / LLM Hook）**：
   - 若使用者於設定開啟「動態君臣對話與語音」，可串接 `ADR-010` 定義之本地輕量 1B–3B 模型於**大地圖內政／後宮回合**生成個人化簡短進言與語音快取。
   - **24 GB 統一記憶體硬性紅線**：進入 3D 六邊形戰場前，系統**必須主動卸載**選配之本地語音／LLM 模型權重，並僅保留已快取之 `.ogg` 檔案於磁碟或輕量記憶體，絕不與戰場高畫質渲染或 `EvaluatorTrait` Core ML 模型爭搶記憶體。

---

## 5. 本地音樂生產管線（`/Users/mcgradymac/Gemini/music-gen`）與 ACE 升級策略

本專案正式採用既有本地音樂站 `/Users/mcgradymac/Gemini/music-gen` 之雙獨立離線生產管線（比照 `/Users/mcgradymac/Gemini/Image-gen` 之離線匯入模式，**不將模型或 FluidSynth 嵌入遊戲本體**）。

### 5.1 本機實測現況（2026-12-27）
- **Route A（神經網路文生音樂）**：已安裝 `ACE-Step-1.5` 於 `/Users/mcgradymac/Gemini/music-gen/ACE-Step-1.5`（含 Python 3.12 `.venv` 與 `acestep-v15-turbo`、`acestep-5Hz-lm-0.6B`、`acestep-5Hz-lm-1.7B`、`Qwen3-Embedding-0.6B`、`vae`）。
  - 注意：`music-gen/tools/prompt2bgm.py` 預設 `ACESTEP_HOME` 為 `~/acestep-bench/ACE-Step-1.5`，執行時須顯式指定 `ACESTEP_HOME=/Users/mcgradymac/Gemini/music-gen/ACE-Step-1.5`；該腳本以 `mx.random.seed(SEED)` 修復 upstream MLX LM seed bug，**必須保留不可移除**。
- **Route B（ABC / Python `mido` → MIDI → FluidSynth → OGG）**：經 `music-gen/tools/doctor.sh` 實測，`abc2midi 5.03`、`fluidsynth 2.5.5`、`ffmpeg 8.1.1`（含 `libvorbis`）與 `MuseScore_General.sf3`（38MB MIT）皆已 `OK`；僅 `music-gen/.venv`（含 `mido`）尚未建立。內建 `tools/make_loop.py` 可將殘響尾音疊回開頭，產生無縫循環 `.ogg`。

### 5.2 ACE 升級路線實測評估
- **`ACE-Step 1.5` 本身已近最新**：本機 commit `ca1e85fe`（2026-08-29）距上游 `ACE-Music/ACE-Step-1.5` `main` HEAD `2e59c9d0`（2026-12-14）僅差 1 筆 README 文件更新（`#1409: highlight ACE Music v1 Flash in the README`），無須對 1.5 做大改版。
- **新一代升級目標：`ACE-Music/ACE-Music-V1-Flash`**（2026-12-11 發布，Qwen3.5 2B Looped Transformer + DSpark + 2B DiT + 48kHz stereo decoder）：
  - **關鍵新能力**：支援原生 Apple Silicon MLX 與 `--backend cpp`（Metal/GGML）、`--abc` 先寫譜再生成、`--cover` 依據 ABC 樂譜或錄音轉寫實交響、`retake` / `replace` 局部微調、`acemusic separate` 拆出 Stems、直接匯出 `.ogg` Vorbis，且 `audio.cpp` 可選配 Foley 擬音與語音模型。
  - **三軌混合生產工作流（完美對接本專案 §2.3 Stems）**：
    1. 以 Route B（ABC 記譜／`mido`）精準編寫五聲音階主題與節拍架構；
    2. 交由 `ACE Music v1 Flash --cover` 轉譯為寫實交響／漢唐雅樂 48kHz 立體聲母帶；
    3. 以 `acemusic separate` 拆解為節拍鎖定之 `Base / Combat / Crisis Drum` 3 軌 Stems，再經 `make_loop.py` 思維處理無縫循環尾音。

### 5.3 M4 24GB 記憶體紅線與授權對照表

| 路線 / 模型 | 本機狀態 / 建議參數 | M4 24GB 記憶體守則 | 授權條款與商業合規條件 |
| :--- | :--- | :--- | :--- |
| **Route A 保底：`ACE-Step 1.5 turbo`** | 已安裝 `ca1e85fe`（只用 `turbo` + `0.6B` LM） | 峰值約 `20.7 GB`；獨立單跑，嚴禁與 Image-gen / Godot 並跑；**禁用非蒸餾 `base`/`sft`（issue #1259）與 `XL 4B`** | code 與 weights 皆為 **MIT**；無條件商用、無營收上限、無強制標註 |
| **Route A 升級：`ACE Music v1 Flash`** | 推薦升級（2026-12-11 新架構） | 預設 MLX 雙載約 `24.9 GB`（LM 4-bit + draft `7.9 GB` + DiT/decoder 含 MLX cache `17 GB`）吃緊；**必須使用 `--staged`（卸載 LM 再跑 DiT）或 `--backend cpp`（Metal/GGML：LM 4-bit `4.3 GB` + DiT `5.2 GB`）** | code `Apache-2.0`；weights 採 **`ACE Music v1 Flash Community License Agreement`**：允許商用，但年總營收超過 **USD 500,000** 須 30 日內書面通知 `support@acemusic.ai` 另簽授權；公開散布之產品須於 Credits／關於頁與專案頁面標註 `ACE Music`（`https://acemusic.ai`；單獨 `.ogg` 音檔免標註） |
| **Route B：`abc2midi` + `FluidSynth`** | 僅缺 `.venv`（`mido`） | 極輕量（CPU 離線渲染） | `FluidSynth` 為 **LGPL**，**僅供離線渲染為 `.ogg`/`.wav`，嚴禁嵌入遊戲本體**；`MuseScore_General.sf3` 為 MIT |

### 5.4 音訊匯入管線規劃（`tools/sync_audio_from_musicgen.py`）
Phase 5（`P5-2`）規劃比照 [sync_art_from_imagegen.py](file:///Users/mcgradymac/Gemini/mcgrady-san/tools/sync_art_from_imagegen.py) 實作 `tools/sync_audio_from_musicgen.py`：
- 掃描 `/Users/mcgradymac/Gemini/music-gen/out/` 產出之 `.wav`/`.ogg` 與 Stems；
- 以 `ffmpeg` 自動進行響度正規化（目標 **`-14 LUFS / -1 dBTP`**）並轉壓 Godot 標準 `.ogg`（配樂／環境層）或 48kHz 16-bit `.wav`（短促 Foley）；
- 同步匯入 `game/assets/audio/{bgm,sfx,voice,ambience}/` 並自動附加來源、模型版本與授權條款至 `game/assets/audio/LICENSES.md`。

---

## 6. 與常數及排程之連動

- **單一真相來源**：音訊觸發門檻（如剩餘 `<= 5` 日切換危機戰鼓、Action Cam 閃避音量等）對齊 `data/rules/constants.json`（見 `replay_and_camera` 與戰場規則）。
- **里程碑對照**：音訊管線建置與動態四季/危機混音實作對應 [PROJECT_PLAN.md](file:///Users/mcgradymac/Gemini/mcgrady-san/PROJECT_PLAN.md) 之 **`P5-2`**（音效、動態四季交響配樂與語音管線）。
