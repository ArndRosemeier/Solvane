"""foam.py <mp4>...: bright tiles whose brightness goes up and down from frame to frame, and sudden steps of the foam's edge."""
import subprocess, sys, imageio_ffmpeg, numpy as np
FF=imageio_ffmpeg.get_ffmpeg_exe(); W,H=960,540
for n in sys.argv[1:]:
    b=subprocess.run([FF,'-v','error','-threads','4','-i',n,'-vf',f'scale={W}:{H}:flags=area,format=gray','-f','rawvideo','-'],capture_output=True).stdout
    v=np.frombuffer(b,np.uint8).reshape(-1,H,W).astype(np.float32); t=v[:,260:540].reshape(len(v),28,10,96,10).mean((2,4))
    e=t[1:-1]-(t[:-2]+t[2:])/2; alt=np.where(e[:-1]*e[1:]<0,np.minimum(abs(e[:-1]),abs(e[1:])),0)
    r=np.lib.stride_tricks.sliding_window_view(alt,6,axis=0).mean(-1); br=np.lib.stride_tricks.sliding_window_view(t[1:-2],6,axis=0).mean(-1); r=np.where(br>170,r,0)
    print(f'{n}: bright tiles alternating {int((r>4).sum())}, strongest {r.max():.1f}')
    step=np.array([(abs(t[i+1]-t[i])>35).sum() for i in range(len(t)-1)]); top=np.argsort(-step)[:5]; print('   biggest one-frame steps (frame, tiles):',[(int(i)+1,int(step[i])) for i in sorted(top)])
    q=r.copy()
    for _ in range(3):
        i,y,x=np.unravel_index(q.argmax(),q.shape); print(f'   frame {i+1} at x={x*20} y={(y*10+260)*2} {q[i,y,x]:.1f}:',*[f'{z:.0f}' for z in t[i+1:i+11,y,x]]); q[max(0,i-20):i+20]=0
