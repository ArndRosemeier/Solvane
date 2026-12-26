"""jumps.py <clip>...: single-frame jumps: places where one frame's change stands far above the frames around it."""
import subprocess, sys, imageio_ffmpeg, numpy as np
from concurrent.futures import ThreadPoolExecutor
FF=imageio_ffmpeg.get_ffmpeg_exe(); W,H,B=960,540,20
def one(n):
    b=subprocess.run([FF,'-v','error','-threads','3','-i',f'C:/Projekte/_runs/webfilm/out/clips/{n}.mp4','-vf',f'scale={W}:{H}:flags=area,format=gray','-f','rawvideo','-'],capture_output=True,creationflags=subprocess.BELOW_NORMAL_PRIORITY_CLASS).stdout
    f=np.frombuffer(b,np.uint8).reshape(-1,H,W).astype(np.int16); d=np.stack([np.abs(f[i+1]-f[i]).reshape(H//B,B,W//B,B).mean((1,3)) for i in range(len(f)-1)])
    near=np.stack([np.median(np.concatenate([d[max(0,i-6):max(i,1)],d[i:i+1]]),0) for i in range(len(d))])
    ex=(d>3*near+5); cnt=ex.sum((1,2)); hits=[]
    for i in np.argsort(-cnt)[:40]:
        if cnt[i]<4: break
        if all(abs(i-h[0])>4 for h in hits):
            y,x=np.nonzero(ex[i]); hits.append((int(i)+1,int(cnt[i]),int(np.median(x))*B*2,int(np.median(y))*B*2))
    return f'{n:18s} '+('no jumps' if not hits else 'jumps (frame, blocks of 40 px, middle x, y): '+' '.join(map(str,sorted(hits[:6]))))
with ThreadPoolExecutor(3) as p: print(*p.map(one,sys.argv[1:]),sep='\n')
