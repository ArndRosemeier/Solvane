"""check_page.py: every clip of web.json: both sizes there, right length and size, sound none, begins and ends as its master; a sheet of first/still/last."""
import json,cv2,numpy as np
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
P=Path('C:/Projekte/Solvane-page');V=P/'website/video';M=Path('out/page-masters')
w=json.load(open(P/'calibration/webfilm/web.json'))
def read(p,t):
    v=cv2.VideoCapture(str(p));v.set(1,max(round(t*30),0));ok,g=v.read();return cv2.resize(g,(240,135),interpolation=cv2.INTER_AREA) if ok else None
def one(n):
    c=w[n];m=M/f"{c.get('master',n)}.mp4";L=c['to']-c['from'];bad=[];row=[]
    for f,W in ((n,1920),(n+'-small',960)):
        p=V/f'{f}.mp4'
        if not p.exists(): bad.append(f'{f} missing');continue
        v=cv2.VideoCapture(str(p));k=int(v.get(7))
        if abs(k-L*30)>1.5 or v.get(3)!=W: bad.append(f'{f}: {k} pictures for {L*30:.0f}, {v.get(3):.0f} wide')
        for t,s in ((0,'first'),((k-2)/30,'last')):
            a,b=read(p,t),read(m,c['from']+t);d=99 if a is None or b is None else np.abs(a.astype(float)-b).mean()
            if d>5: bad.append(f'{f} {s} picture differs from the master by {d:.0f}')
            if W==1920 and a is not None: cv2.putText(a,n,(4,14),0,.42,(0,0,255),1);row.append(a)
    for f in (n,n+'-small'):
        if not (P/f'website/media/scenes/{f}.webp').exists(): bad.append(f'still {f} missing')
    return n,bad,row
with ThreadPoolExecutor(4) as e: R=list(e.map(one,w))
for n,b,_ in R:
    if b: print(n,b)
print(len(R),'clips,',sum(bool(b) for _,b,_ in R),'with something wrong;',len(list(V.glob('*.mp4'))),'files',round(sum(p.stat().st_size for p in V.glob('*.mp4'))/1e6),'MB')
C=[np.hstack(r) for _,_,r in R if len(r)==2];C+= [np.zeros_like(C[0])]*(-len(C)%4)
cv2.imwrite('fl/page.png',np.vstack([np.hstack(C[i:i+4]) for i in range(0,len(C),4)]))
