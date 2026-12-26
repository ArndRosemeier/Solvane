"""parity.py <clip>...: does a clip flicker every other frame? For each 40 px block the part of its brightness that flips
sign from frame to frame (amplitude at half the frame rate) against the same at neighbouring rhythms, over 1 s windows."""
import subprocess, sys, imageio_ffmpeg, numpy as np
from concurrent.futures import ThreadPoolExecutor
FF=imageio_ffmpeg.get_ffmpeg_exe(); W,H,B=960,540,20
def one(n):
    b=subprocess.run([FF,'-v','error','-threads','3','-i',f'C:/Projekte/_runs/webfilm/out/clips/{n}.mp4','-vf',f'scale={W}:{H}:flags=area,format=gray','-f','rawvideo','-'],capture_output=True,creationflags=subprocess.BELOW_NORMAL_PRIORITY_CLASS).stdout
    f=np.frombuffer(b,np.uint8).reshape(-1,H//B,B,W//B,B).mean((2,4)); best=(0,)
    for a in range(0,len(f)-32,8):
        s=abs(np.fft.rfft((f[a:a+32]-f[a:a+32].mean(0))*np.hanning(32)[:,None,None],axis=0))/8
        ex=s[16]-s[10:14].mean(0); y,x=np.unravel_index(ex.argmax(),ex.shape); best=max(best,(round(float(ex[y,x]),2),a,x*B*2,y*B*2,int((ex>1).sum())))
    return f'{n:18s} every-other-frame flicker up to {best[0]:5.2f} levels (from frame, x, y, blocks over 1: {best[1:]})'
with ThreadPoolExecutor(3) as p: print(*p.map(one,sys.argv[1:]),sep='\n')
