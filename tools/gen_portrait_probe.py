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
         "composition, low camera angle. The figure is shown from the thighs up and fills most of the picture, the face large, sharp and clearly lit. ")
PLATES = "lamellar armour of small rectangular {} plates laced in rows with {} cord"

WHO = {
    "liu_bei": "He wears " + PLATES.format("dark bronze", "ochre") + " over an ivory robe with crossed collar, and a wide warm ochre cloak. "
               "A folded dark brown cloth headscarf covers his topknot, its two ends flying in the wind. "
               "He leans into a long stride and raises one straight sword high in his right hand, his empty left hand open and stretched forward to lead his men. "
               "He is a 46-year-old Chinese commander with a completely smooth clean-shaven face, rather large natural ears, "
               "a weathered kind face and calm resolute eyes. "
               "Behind him a long column of foot soldiers with plain ochre banners marches out of golden dawn mist, warm sunrise backlight.",
    # 劉備不用黃頭巾，免得看成黃巾軍。
    # 關羽的紅臉出自演義「面如重棗」；正史只寫美鬚髯，沒寫臉色。
    "guan_yu": "He wears " + PLATES.format("blackened bronze", "red") + " over a dark robe, and a heavy deep-green cloak. "
               "A folded black cloth headscarf covers his topknot. He strides forward gripping a long spear with a straight double-edged iron blade in both hands. "
               "He is a tall mighty 42-year-old Chinese general with a ruddy reddish-brown complexion, long narrow eyes, thick swept-up eyebrows "
               "and a magnificent very long straight black beard blown sideways across his chest. "
               "Behind him a burning battlefield with torn plain crimson banners and glowing embers, brilliant golden sunset backlight.",
    "zhang_fei": "He wears " + PLATES.format("black iron", "blue") + " over an indigo robe with the sleeves tied back, and a short torn indigo cloak. "
                 "A black cloth band is tied around his forehead. He stands planted on a wooden bridge, gripping a long spear diagonally in both fists, its shaft plain brown wood and its short leaf-shaped iron "
                 "blade raised beside his head, roaring with his mouth wide open. "
                 "He is a massive broad-shouldered 38-year-old Chinese general with a thick neck, wide round dark brown eyes and a thick bristling black beard covering his jaw. "
                 "Behind him a raging river, heavy rain and a storm sky split by white-blue lightning, warm torchlight from the front.",
    "cao_cao": "He wears " + PLATES.format("silvered steel", "dark blue") + " under a sweeping midnight-blue silk cloak with a dark red lining. "
               "A soft wrinkled dark silk cloth is wrapped around his topknot and tied at the front. One hand rests on the large iron ring pommel of the straight sword at his belt, the other sweeps his cloak aside. "
               "He is a lean 48-year-old Chinese warlord of modest height with long narrow eyes, high cheekbones, a long thin black beard touched with grey, "
               "lips closed with one corner barely raised, a cold calculating gaze straight at the viewer. "
               "Behind him a wide dark river at night crowded with wooden warships lit by hundreds of orange torches, a pale full moon, cool moonlight and warm firelight on his face.",
    # 羽扇與頭巾出自演義；正史只寫身高八尺、容貌甚偉。
    "zhuge_liang": "He wears a flowing white silk robe with wide sleeves, crossed collar and broad black borders, and a long pale grey cloak. "
                   "A folded dark silk headscarf covers his topknot. His right hand holds up a broad round fan made of many overlapping white crane feathers on a short handle, his left arm sweeps forward to command. "
                   "He is a tall imposing 44-year-old Chinese strategist with a noble handsome lean face, a neat medium-length black beard, "
                   "and clear brilliant concentrated eyes. "
                   "Behind him disciplined ranks of crossbowmen in dark armour with plain white banners on an autumn plain, golden leaves flying in the wind, dramatic amber evening sun breaking through clouds.",
    "lu_bu": "He wears " + PLATES.format("polished dark iron", "scarlet") + " over a scarlet brocade robe, and a long scarlet cloak streaming behind him. "
             "His long black hair is tied in a high topknot with a scarlet cloth band, loose strands flying. "
             "He rides a powerful reddish-chestnut warhorse charging toward the viewer, a long cavalry spear held high in his right hand, its straight iron blade pointing up and forward above the horse. "
             "He is a very tall athletic 34-year-old Chinese horseman with a lean clean-shaven strong jaw, a thin black moustache, high cheekbones and fierce predatory eyes. "
             "Behind him a dust storm, sparks and the silhouette of a great fortified mountain pass gate, blazing red-orange light.",
    # 正史只寫她剛猛、侍婢執刀侍立，沒寫面貌；演義說她貌美。
    "sun_shangxiang": "She wears a wisteria-purple silk Han dynasty robe wrapped closely around the body with crossed collar and wide gold brocade borders, sleeves bound at the wrists with leather bracers, "
                      "under a fitted chest guard of " + PLATES.format("gilded bronze", "violet") + ", and a long purple cloak. "
                      "Her black hair is swept into a low knot at the nape held by two plain gold hairpins, loose strands flying in the wind. "
                      "She stands in a fighting stance, both hands firmly gripping the hilt of a straight slender single-edged sword held upright beside her shoulder. "
                      "She is a 26-year-old Chinese noblewoman, strikingly beautiful and athletic, with an oval face, straight dark eyebrows, sharp narrow dark eyes, lips closed, a fierce fearless stare at the viewer. "
                      "Behind her a row of adult women guards in dark robes holding upright swords on a river pier, tall river ships with plain violet sails, "
                      "flying peach blossom petals, brilliant spring morning backlight sparkling on the water.",
}


def main():
    ap = argparse.ArgumentParser(description="P0-6 定妝測試")
    ap.add_argument("--who", default=",".join(WHO))
    ap.add_argument("--seeds", default="11,22")
    a = ap.parse_args()
    jobs = [(w, int(k), STYLE + WHO[w]) for k in a.seeds.split(",") for w in a.who.split(",")]  # 名字打錯就在載入模型前中止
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
