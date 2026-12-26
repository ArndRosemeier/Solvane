"""churn.py <mp4> [<mp4>...]: does the breaking front change on its way in, without flickering?
Bright, textured patches (foam of the front) are found again 1, 5, 15 and 30 pictures later by template matching (they
may move and grow a little); printed is the median likeness (1 = same picture). Stiff front: stays high at 15.
Flicker: already low at 1, or 2 pictures alike better than 1."""
import cv2,sys,numpy as np
from concurrent.futures import ThreadPoolExecutor
W,H,PW,PH=1280,720,96,48; LAG=(1,2,5,15,30)
def one(p):
    c=cv2.VideoCapture(p); F=[]
    while True:
        ok,f=c.read()
        if not ok: break
        F.append(cv2.cvtColor(cv2.resize(f,(W,H),interpolation=cv2.INTER_AREA),cv2.COLOR_BGR2GRAY))
    R={k:[] for k in LAG}; n=0
    for i in range(0,len(F)-max(LAG),10):
        g=F[i]; b=cv2.boxFilter(g.astype(np.float32),-1,(PW,PH)); v=cv2.boxFilter(g.astype(np.float32)**2,-1,(PW,PH))-b*b
        d=cv2.boxFilter(cv2.absdiff(g,F[i+15]).astype(np.float32),-1,(PW,PH)); d[:int(H*.6)]=0; s=np.where((b>np.percentile(b,60))&(d>10),v,0)
        for _ in range(4):
            y,x=np.unravel_index(s[PH:H-PH,PW:W-PW].argmax(),(H-2*PH,W-2*PW)); y+=PH; x+=PW
            if s[y,x]<150: break
            s[max(0,y-PH):y+PH,max(0,x-PW):x+PW]=0; n+=1
            t=g[y-PH//2:y+PH//2,x-PW//2:x+PW//2]
            for k in LAG:
                m=8+7*k; q=F[i+k][max(0,y-PH//2-m):y+PH//2+m,max(0,x-PW//2-m):x+PW//2+m]
                R[k].append(max(cv2.matchTemplate(q,cv2.resize(t,None,fx=z,fy=z),cv2.TM_CCOEFF_NORMED).max() for z in ((1,) if k<5 else (.92,1,1.1,1.2))))
    return f"{p.split('/')[-1]:28s} {n:4d} patches  "+'  '.join(f'{k}p: {np.median(R[k]):.2f} (low 10%: {np.percentile(R[k],10):.2f})' for k in LAG)
with ThreadPoolExecutor(3) as e: print(*e.map(one,sys.argv[1:]),sep='\n')
