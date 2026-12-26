"""check_masters.py: every master named in page/web.json and page/trailer.json: is it there, is it long enough, and does it
begin with the same picture as the preview the cut times were read from?"""
import json,cv2,numpy as np
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
O=Path('out/page-masters');P=Path('C:/Projekte/Solvane-webpics/calibration/webfilm/incoming/preview')
need={}
w=json.load(open('page/web.json'));t=json.load(open('page/trailer.json'))
for k,v in w.items(): need.setdefault(v.get('master',k),[]).append((f'page {k}',max(v['to'],v['still']+1/30)))
(_,a0,a1),(_,b0,b1)=t['music'];at=0
for s in t['shots']: need.setdefault(s['clip'],[]).append(('trailer',s['from']+s['beats']*.5));at+=s['beats']*.5
end=(a1-a0)+(b1-b0)-.25-at; need.setdefault(t['end']['clip'],[]).append(('trailer end, holds its last picture',0))
print('trailer end shot',round(end,1),'s')
def first(p):
    v=cv2.VideoCapture(str(p));ok,g=v.read();return None if not ok else cv2.resize(g,(320,180)).astype(float)
def one(n):
    m,p=O/f'{n}.mp4',P/f'{n}.mp4'
    if not m.exists(): return f'MISSING {n}: {need[n]}'
    v=cv2.VideoCapture(str(m));L=v.get(7)/v.get(5);out=[f'{a} needs {b:.1f} s, has {L:.1f}' for a,b in need[n] if b>L+.02]
    if p.exists():
        d=np.abs(first(m)-first(p)).mean(); q=cv2.VideoCapture(str(p)); 
        if d>6: out.append(f'begins with another picture than the preview ({d:.0f}); preview {q.get(7)/q.get(5):.1f} s, master {L:.1f} s')
    else: out.append('no preview to compare')
    return f'{n}: '+('; '.join(out) or 'ok')
with ThreadPoolExecutor(4) as e: print(*e.map(one,sorted(need)),sep='\n')
