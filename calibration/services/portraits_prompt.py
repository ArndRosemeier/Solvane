import json, subprocess, sys, os
from concurrent.futures import ThreadPoolExecutor
q=json.load(open('/home/user/solvane/data/world/veridia/quests.json'))
role={'innkeeper':'an innkeeper, in an apron over a linen shirt, warm tavern firelight and shelves of mugs behind',
 'grave_keeper':'a temple grave-keeper in a hooded priestly robe with a holy sun pendant, candles and stone behind',
 'banker':'a guild banker in a fine dark coat with a brass ledger chain and spectacles, a vault of strongboxes behind',
 'trainer':'a guild master and teacher'}
hall={'arms':'a veteran warrior in worn plate and a scarred face, weapon racks behind',
 'arcane':'a scholar-mage in robes with arcane sigils, books and a glowing orb behind',
 'faith':'a priestly healer in vestments with a holy symbol, a chapel behind',
 'roads':'a weathered ranger and road-master in leather and a travel cloak, maps and a bow behind',
 'shadow':'a sinister pale necromancer-knight in black, faint green candlelight and bones behind'}
people={'human':'human','halfling':'halfling (small cheerful folk with curly hair and round faces)','orc':'orc with grey-green skin, small tusks and a heavy brow, wearing bone and iron ornaments'}
def one(p):
    out=f'/tmp/portraits/{p["id"]}.png'
    if any(f.startswith(p['id']+'.') for f in os.listdir('.')): return
    sex='woman' if p.get('body')=='f' else 'man'
    r=hall[p['hall']] if p.get('hall') else role[p['serves']]
    prompt=(f'Painted fantasy RPG character portrait, head and shoulders, three-quarter view, of {p["name"]}, {p["title"]}: '
            f'a {people[p["people"]]} {sex}, {r}. Rich oil-painting style, dramatic warm rim light, dark softly blurred background, '
            'realistic face just below photoreal, detailed skin and fabric, no text, no frame, no border.')
    r=subprocess.run(['python3','/mnt/project-files/tools/openrouter/or.py','image',prompt,'--model','meta/muse-image','--out',out,'--aspect','1:1'],capture_output=True,text=True)
    print(p['id'], r.returncode, r.stdout.strip()[-80:], r.stderr.strip()[-200:], flush=True)
ps=[p for p in q['people'] if p.get('serves')]
with ThreadPoolExecutor(6) as ex: list(ex.map(one, ps))
