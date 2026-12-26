"""herd.py <mp4>...: follows points on the animals and reports single-frame jumps and steps backwards, against the ground beside them."""
import subprocess, sys, imageio_ffmpeg, numpy as np
import cv2
FF=imageio_ffmpeg.get_ffmpeg_exe(); W,H=1920,1080
for n in sys.argv[1:]:
    b=subprocess.run([FF,'-v','error','-threads','6','-i',n,'-vf',f'scale={W}:{H},format=gray','-f','rawvideo','-'],capture_output=True).stdout
    v=np.frombuffer(b,np.uint8).reshape(-1,H,W); N=len(v); ev=[]; tr=0
    for a in range(0,N-40,40):
        p0=cv2.goodFeaturesToTrack(v[a][400:],600,0.01,12); p0=p0+np.array([[[0,400]]],np.float32); p=p0.astype(np.float32); ok=np.ones(len(p),bool); P=[p[:,0]]
        for i in range(a,min(a+40,N-1)):
            q,st,er=cv2.calcOpticalFlowPyrLK(v[i],v[i+1],p,None,winSize=(21,21),maxLevel=3); r,s2,_=cv2.calcOpticalFlowPyrLK(v[i+1],v[i],q,None,winSize=(21,21),maxLevel=3)
            ok&=(st[:,0]==1)&(s2[:,0]==1)&(np.abs(r-p).max((1,2))<1.0); p=q; P.append(p[:,0])
        P=np.array(P)[:,ok]; d=np.diff(P,axis=0); g=np.median(d,axis=1,keepdims=True); own=d-g
        mv=np.abs(own.mean(0)).max(-1)>0.25; own=own[:,mv]; tr+=own.shape[1]
        med=np.median(own,axis=0,keepdims=True); off=np.linalg.norm(own-med,axis=-1); lim=np.maximum(6,4*np.linalg.norm(med,axis=-1))
        i,k=np.nonzero(off>lim); ev+=[(a+1+x,int(P[x,mv][y,0]),int(P[x,mv][y,1]),round(float(off[x,y]),1)) for x,y in zip(i,k)]
    ev.sort(key=lambda e:-e[3]); fr={}
    for e in ev: fr[e[0]]=fr.get(e[0],0)+1
    print(f'{n}: {tr} points on moving things, {len(ev)} jumps; frames with most: {sorted(fr.items(),key=lambda t:-t[1])[:6]}; largest (frame,x,y,px): {ev[:4]}')
