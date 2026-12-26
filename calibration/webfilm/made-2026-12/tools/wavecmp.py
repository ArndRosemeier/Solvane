"""wavecmp.py: every-other-frame flicker of two films, per second, share of moving foam blocks and their mean."""
import subprocess, imageio_ffmpeg, numpy as np
FF=imageio_ffmpeg.get_ffmpeg_exe(); W,H=960,540; res={}; vids={}
for n in ('waves','waves-noshadow2'):
    b=subprocess.run([FF,'-v','error','-threads','4','-i',f'out/clips/{n}.mp4','-vf',f'scale={W}:{H}:flags=area,format=gray','-f','rawvideo','-'],capture_output=True).stdout
    v=np.frombuffer(b,np.uint8).reshape(-1,H,W).astype(np.float32); vids[n]=v
    # second difference against both neighbours: a pixel that jumps out and back
    o=[]
    for i in range(1,len(v)-1):
        a,c,d=v[i-1],v[i],v[i+1]; up=np.minimum(c-a,c-d); dn=np.minimum(a-c,d-c); s=np.maximum(np.maximum(up,dn),0)
        o.append(((s>12).mean()*1000, s[:, :].mean()))
    res[n]=np.array(o)
m=min(map(len,res.values())); print('frames',{k:len(v) for k,v in vids.items()})
print('second:  share of pixels that flick out and back (per 1000)  waves | no shadow tricks')
for s in range(0,m,30): print(f'{s//30:3d}  {res["waves"][s:s+30,0].mean():6.2f} | {res["waves-noshadow2"][s:s+30,0].mean():6.2f}')
print('whole film', *[f'{k}: {v[:m,0].mean():.2f}, mean {v[:m,1].mean():.3f}' for k,v in res.items()])
d=[abs(vids['waves'][i]-vids['waves-noshadow2'][i]).mean() for i in range(0,m,30)]; print('how different the two films are, by second:',*[f'{x:.1f}' for x in d])
