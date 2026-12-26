import subprocess, imageio_ffmpeg, numpy as np
FF=imageio_ffmpeg.get_ffmpeg_exe(); W,H=1920,1080
p=subprocess.Popen([FF,'-v','error','-i','C:/Projekte/_runs/webfilm/out/clips/stag.mp4','-vf','format=rgb24','-f','rawvideo','-'],stdout=subprocess.PIPE)
c=[]; prev=None; inner=[]
while len(b:=p.stdout.read(W*H*3))==W*H*3:
    f=np.frombuffer(b,np.uint8).reshape(H,W,3).astype(np.int16)[380:1000,600:1500]
    lo=f.min(2); m=(lo>150)&(f.max(2)-lo<75)
    ys,xs=np.nonzero(m); c.append((np.median(xs),np.median(ys),m.sum()) if m.sum()>2000 else (0,0,0))
    g=f.mean(2)[::2,::2]; inner.append(0 if prev is None else abs(g-prev).mean()); prev=g
c=np.array(c); d=np.diff(c[:,0]); 
for a in range(150,300,30): print(f'x step {a:3d}:',*[f'{v:5.1f}' for v in d[a:a+30]]); print('   change:',*[f'{v:5.1f}' for v in inner[a+1:a+31]])
