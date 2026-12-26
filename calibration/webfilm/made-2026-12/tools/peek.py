"""peek.py <first> <count> <out>: that many finished hall pictures in script order, four a row, with names."""
import json,sys,os
from PIL import Image,ImageDraw
from concurrent.futures import ThreadPoolExecutor
j=json.load(open('rooms.json')); a,n=int(sys.argv[1]),int(sys.argv[2])
fs=[f"{s['name']}-{k}" for s in j['scenes'] for k in range(len(s['keys']))][a:a+n]
def f(x):
    try: return Image.open(f'out/rooms/{x}.png').convert('RGB').resize((480,270))
    except Exception as e: return None
ims=list(ThreadPoolExecutor(6).map(f,fs)); o=Image.new('RGB',(1920,((len(fs)+3)//4)*270))
for i,m in enumerate(ims):
    if m: o.paste(m,((i%4)*480,(i//4)*270))
    ImageDraw.Draw(o).text(((i%4)*480+5,(i//4)*270+4),f'{a+i} {fs[i]}',fill=(255,80,80))
o.save(sys.argv[3]); print(len(fs),'asked,',sum(m is not None for m in ims),'there')
