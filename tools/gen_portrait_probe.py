#!/usr/bin/env python3
"""P0-6 定妝測試：6 位名將加孫尚香，畫風「史詩電影」（使用者 2026-12-28 選定），用 flux3-klein 在本機生圖。

要用生圖站的 Python 跑（人物特徵取自 research/officers/ 的 art_brief，壯年版）：
  ~/Gemini/Image-gen/.venv-mflux25/bin/python tools/gen_portrait_probe.py [--who liu_bei,…] [--seeds 11,22]
產出在 ~/Gemini/Image-gen/outputs/mcgrady-san/probe/epic/，已存在的圖會跳過；不進 repo，也不會被同步腳本帶進遊戲。
寫法守則：不寫否定句與比喻（模型會照字面畫出來）；不寫人名，免得帶出其他遊戲的造型；旗面寫明素色，免得長出亂碼字。
"""
import argparse
import json
import os
import sys
import time
from pathlib import Path

# 權重已在本機：不連網，也不讓 local_models 去翻金鑰檔。
os.environ["HF_HUB_OFFLINE"] = "1"
os.environ["HF_TOKEN"] = "offline"
SITE = Path.home() / "Gemini" / "Image-gen"
OUT = SITE / "outputs" / "mcgrady-san" / "probe" / "epic"
KEY = "flux3-klein"

STYLE = ("Epic cinematic key art for a historical war game set in China at the end of the Eastern Han dynasty, highly detailed "
         "digital painting, vivid saturated colours, a bright rim of light around the figure, wind-blown cloth, dynamic diagonal "
         "composition, camera at chest height. The figure is shown from the thighs up with realistic adult anatomy, a tall body and a head in natural lifelike proportion, "
         "the face sharp and finely detailed. ")
# 使用者 2026-12-28：臉上陰影不可太多、不可呆滯，也不可太 Q（張大嘴、瞪大眼、大頭）。
# 所以表情收斂：嘴多半閉著，情緒放在眉眼；逆光只留給輪廓與背景。
FACE = (" The expression is restrained, dignified and lifelike, like a serious historical film: the emotion is carried by the eyes and brows. "
        "Natural realistic facial features and skin texture. Bright soft light from the front fills the whole face, both cheeks and the eye sockets are clearly lit, bright catchlights in both eyes.")
PLATES = "lamellar armour of small rectangular {} plates laced in rows with {} cord"

# 兵器一律以《三國演義》為準（使用者 2026-12-28）：雙股劍、青龍偃月刀、丈八蛇矛（第 1、5 回）、方天畫戟（第 3 回）、倚天劍（第 41 回）。
# 演義只給名稱與重量長度，刃形（蛇矛的波浪刃、畫戟的月牙）是後世圖像的通行畫法。
# 造型依身分分開（使用者 2026-12-28）：君主、大將、猛將、權臣、軍師、騎將、女將，不可都穿同一套鎧甲。
WHO = {
    # 君主：錦袍與髮冠為主，甲只露一點。
    "liu_bei": "His lips are closed and firm, brows slightly drawn together, warm steady eyes looking into the distance with quiet resolve. "
               "He is a 46-year-old Chinese lord with a completely smooth clean-shaven face and rather large natural ears. "
               "He is dressed as a ruler: a long ivory silk robe with crossed collar and wide ochre-gold brocade borders, a broad jade-studded belt, "
               "a narrow band of dark lamellar armour visible at the waist only, a sweeping ochre cloak, and a small gilt bronze crown pinned over his topknot. "
               "He stands firm holding a matching pair of straight slender double-edged swords, one in each hand, both blades lowered and crossed before him. "
               "Behind him a long column of foot soldiers with plain ochre banners marches out of golden dawn mist, warm sunrise.",
    # 大將：錦袍罩甲。紅臉出自演義「面如重棗」；正史只寫美鬚髯，沒寫臉色。
    "guan_yu": "His lips are closed, chin slightly raised, long narrow eyes half lowered in a cool proud gaze, thick brows level and heavy. "
               "He is a tall mighty 42-year-old Chinese general with a ruddy reddish-brown complexion and a magnificent very long straight black beard blown sideways across his chest. "
               "He is dressed as a great general: a deep green brocade war robe draped over " + PLATES.format("blackened bronze", "red") + ", one armoured shoulder exposed, "
               "a wide red sash, and a folded black cloth headscarf over his topknot. "
               "He grips a heavy polearm in both hands, its shaft dark lacquered wood, its head one huge broad curved single-edged steel blade "
               "with a green-gold dragon engraved along it, the great blade raised beside his head and fully visible. "
               "Behind him a burning battlefield with torn plain crimson banners and glowing embers, golden sunset.",
    # 猛將：重甲、獸皮。
    "zhang_fei": "His jaw is clenched and lips pressed tight beneath the beard, heavy brows lowered, round dark eyes fixed on the enemy with a burning stare. "
                 "He is a massive broad-shouldered 38-year-old Chinese warrior with a thick neck and a thick bristling black beard covering his jaw. "
                 "He is dressed as a wild frontline champion: heavy rough black iron lamellar armour, a striped tiger pelt slung across one shoulder and tied with rope, "
                 "bare forearms wrapped in leather straps, and a black cloth band around his forehead. "
                 "He stands braced with a long spear gripped in both fists, its shaft dark wood and its long narrow steel blade with wavy rippling S-curved edges ending in a sharp point, "
                 "the blade raised beside his head and fully visible. "
                 "Behind him a wooden bridge over a raging river, heavy rain and a storm sky split by white-blue lightning, bright torches on the bridge.",
    # 權臣：寬袖錦袍；船頭舉酒取自演義第 48 回橫槊賦詩。
    "cao_cao": "His lips are closed with the faintest hint of a smile at one corner, one brow slightly higher than the other, narrow sharp eyes watching the viewer, measuring him. "
               "He is a lean 48-year-old Chinese chancellor with high cheekbones and a long thin black beard touched with grey. "
               "He is dressed as a powerful statesman: a sumptuous wide-sleeved midnight-blue brocade robe with silver patterns and dark red lining, a jade belt, "
               "a black fur collar, and a small black lacquered crown with a jade pin over his topknot. "
               "He raises a shallow oval red-and-black lacquered wine bowl with two small flat side handles in his left hand, his right hand rests on the gold-inlaid hilt of a long straight sword standing point down before him. "
               "He stands on the bow of a great warship at night, behind him a dark river crowded with wooden warships lit by hundreds of orange torches, a pale full moon.",
    # 年齡取 207 年出山時虛歲 27，所以無鬚（使用者 2026-12-28）；蓄鬚留給北伐時期的壯年、晚年版。
    # 軍師：綸巾、鶴氅、羽扇、四輪車，都出自演義第 52 回；不穿甲。
    "zhuge_liang": "His lips are closed in a barely visible calm smile, brows relaxed, clear deep thoughtful eyes looking slightly past the viewer. "
                   "He is a slender refined 27-year-old Chinese scholar, youthful and handsome, with a completely smooth clean-shaven face, a long narrow oval face shape, fair skin, a slim jaw, a high smooth forehead, a straight fine nose, thin gently arched eyebrows, slim shoulders, long elegant slender fingers, and long straight black hair falling loose down his back. "
                   "He is dressed as a scholar strategist: a soft plain charcoal-grey silk kerchief wrapped smoothly over his topknot, close-fitting at the brow, two long ribbons falling behind his shoulders, "
                   "and a flowing white cloak covered in layered white crane feathers with black feather tips along the hem, over a pale blue-grey scholar's robe with crossed collar and black borders. "
                   "He sits upright and at ease on the high wooden seat of a small open four-wheeled carriage, one hand holding up a wide feather fan of nine broad white crane feathers spread side by side "
                   "and bound with silk cord to one short plain wooden handle, the other hand resting on a rolled bamboo-slip scroll on his knee. "
                   "Behind him disciplined ranks of soldiers with plain white banners on an autumn plain, golden leaves in the wind, amber evening sky.",
    # 騎將。金冠插雉尾出自演義第 5 回「束髮金冠簪雉尾」；長羽彎成弧形是戲曲的畫法（使用者選定）。
    "lu_bu": "His lips are closed, jaw set, sharply slanted brows, cold arrogant eyes looking down at the viewer. "
             "He is a very tall athletic 34-year-old Chinese cavalry champion with a lean clean-shaven strong jaw, a thin black moustache and high cheekbones. "
             "He is dressed as a dazzling cavalry hero: a scarlet brocade robe with gold flower patterns over " + PLATES.format("polished silver steel", "scarlet") + ", "
             "a lion-faced gold belt buckle, and a long scarlet cloak streaming behind him. His black hair is gathered in a high topknot inside a small gold crown, "
             "and two very long slender brown-and-white barred pheasant tail feathers rise from the crown and sweep back in two high graceful arcs above his head. "
             "He rides a powerful reddish-chestnut warhorse charging toward the viewer, holding high in his right hand a long halberd with a red lacquered shaft, "
             "its steel head a long narrow straight spearhead flanked by two matching slim crescent blades, one on the left and one on the right, perfectly symmetrical, the whole head fully visible above the horse. "
             "Behind him a dust storm, sparks and the silhouette of a great fortified mountain pass gate, blazing red-orange light.",
    # 女將。正史只寫她剛猛、侍婢執刀侍立，沒寫面貌；演義說她貌美。
    "sun_shangxiang": "Her lips are closed, chin slightly raised, straight brows firm, bright clear eyes meeting the viewer with calm courage. "
                      "She is a 26-year-old Chinese noblewoman warrior, strikingly beautiful and athletic, with an oval face and straight dark eyebrows. "
                      "She is dressed as an agile swordswoman: a fitted wisteria-purple silk battle robe with crossed collar and gold brocade borders, narrow sleeves bound in leather bracers, "
                      "a light chest guard of " + PLATES.format("gilded bronze", "violet") + ", a wide sash, a short purple cape, "
                      "and black hair tied in a high knot with a gold pin and a long violet ribbon flying in the wind. "
                      "She stands ready in a balanced stance, right hand holding a straight slender single-edged iron sword with a plain cord-wrapped handle ending in a simple iron ring, the blade held diagonally across her body. "
                      "Behind her a row of adult women guards in dark robes holding upright swords on a river pier, tall river ships with plain violet sails, "
                      "flying peach blossom petals, brilliant spring morning light sparkling on the water.",
}

def main():
    ap = argparse.ArgumentParser(description="P0-6 定妝測試")
    ap.add_argument("--who", default=",".join(WHO))
    ap.add_argument("--seeds", default="11,22")
    a = ap.parse_args()
    jobs = [(w, int(k), STYLE + WHO[w] + FACE) for k in a.seeds.split(",") for w in a.who.split(",")]  # 名字打錯就在載入模型前中止
    os.chdir(SITE)
    sys.path.insert(0, str(SITE / "recipes"))
    import local_models as lm
    model = lm.load(KEY, "commercial")
    for i, (w, k, prompt) in enumerate(jobs, 1):
        path = OUT / f"{w}__{k}.png"
        if path.exists():
            print(f"[{i}/{len(jobs)}] 跳過（已存在）{path.name}", flush=True)
            continue
        t = time.time()
        lm.save(lm.generate(model, KEY, prompt=prompt, seed=k, width=768, height=1024), path)
        path.with_suffix(".json").write_text(json.dumps(
            dict(lm.license_record(KEY), seed=k, prompt=prompt), ensure_ascii=False, indent=1))
        print(f"[{i}/{len(jobs)}] {path.name} {time.time() - t:.0f} 秒", flush=True)


if __name__ == "__main__":
    main()
