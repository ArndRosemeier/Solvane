"""altern.py <mp4>...: true light/dark alternation, over the whole film: a tile (16 px) goes A B A B A for 5 frames: each step
over 6 levels, while every second frame comes back to within a third of the step. Movement does not do that."""
import subprocess, sys, imageio_ffmpeg, numpy as np
from concurrent.futures import ThreadPoolExecutor
FF=imageio_ffmpeg.get_ffmpeg_exe(); W,H,B=1920,1072,16
def one(p):
    r=subprocess.run([FF,'-v','error','-threads','3','-i',p,'-vf',f'scale=1920:1080,crop={W}:{H}:0:0,scale={W//B}:{H//B}:flags=area,format=gray','-f','rawvideo','-'],capture_output=True,creationflags=subprocess.BELOW_NORMAL_PRIORITY_CLASS).stdout
    f=np.frombuffer(r,np.uint8).reshape(-1,H//B,W//B).astype(np.float32); d=np.diff(f,axis=0); n=len(d)-3
    st=np.stack([d[i:n+i] for i in range(4)]); alt=np.where((np.sign(st[0])==-np.sign(st[1]))&(np.sign(st[1])==-np.sign(st[2]))&(np.sign(st[2])==-np.sign(st[3])),1,0)
    step=np.abs(st).min(0); back=np.maximum(np.abs(f[2:n+2]-f[:n]),np.maximum(np.abs(f[3:n+3]-f[1:n+1]),np.abs(f[4:n+4]-f[2:n+2])))
    hit=(alt==1)&(step>6)&(back<step/3); per=hit.sum((1,2)); sec=[int(per[a:a+30].sum()) for a in range(0,len(per),30)]
    i=int((step*hit).reshape(n,-1).max(1).argmax()); y,x=np.unravel_index((step*hit)[i].argmax(),hit[i].shape)
    return f'{p[-34:]:34s} total {int(per.sum())}, strongest {float((step*hit).max()):.0f} at frame {i} ({x*B},{y*B}); per second {sec}'
with ThreadPoolExecutor(2) as q: print(*q.map(one,sys.argv[1:]),sep='\n')
