"""flicker.py <clip>...: where a clip flickers. A pixel flickers when it jumps away from the frames before and after it
and back again: |f1-(f0+f2)/2|, beyond what steady motion gives."""
import subprocess, sys
import imageio_ffmpeg, numpy as np
from PIL import Image
FF=imageio_ffmpeg.get_ffmpeg_exe(); W,H=960,540
def frames(name):
    p=subprocess.Popen([FF,"-v","error","-i",f"C:/Projekte/_runs/webfilm/out/clips/{name}.mp4","-vf",f"scale={W}:{H}:flags=area,format=gray","-f","rawvideo","-"],stdout=subprocess.PIPE,creationflags=subprocess.BELOW_NORMAL_PRIORITY_CLASS)
    while (b:=p.stdout.read(W*H)) and len(b)==W*H: yield np.frombuffer(b,np.uint8).reshape(H,W).astype(np.int16)
for name in sys.argv[1:]:
    f=np.stack(list(frames(name))); d=np.diff(f,axis=0)
    # reversal: up then down (or down then up) from one frame to the next, the smaller of both steps
    rev=np.where(np.sign(d[1:])*np.sign(d[:-1])<0,np.minimum(abs(d[1:]),abs(d[:-1])),0)
    mean=f.mean((1,2)); m2=abs(np.diff(mean))
    heat=(rev>12).mean(0)
    per=(rev>12).mean((1,2))*100
    g=heat.reshape(9,H//9,16,W//16).mean((1,3))*100
    print(f"{name}: {len(f)} frames; whole-picture brightness step mean {m2.mean():.2f} max {m2.max():.2f} at frame {int(m2.argmax())+1}")
    print(f"  flickering pixels per frame: mean {per.mean():.2f} % max {per.max():.2f} % at frame {int(per.argmax())+1}; per second:",*[f"{x.mean():.1f}" for x in np.array_split(per,max(1,len(per)//30))])
    print("  by place (%, rows top to bottom):"); print("\n".join("   "+" ".join(f"{x:4.1f}" for x in r) for r in g))
    h=(heat/max(heat.max(),1e-6)*255).astype(np.uint8); Image.fromarray(np.hstack([f[len(f)//2].astype(np.uint8),h])).save(f"C:/Projekte/_runs/webfilm/flicker-{name}.png")
