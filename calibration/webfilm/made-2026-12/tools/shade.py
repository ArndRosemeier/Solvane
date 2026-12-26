"""shade.py <mp4> <from s> <to s>: a body going light, dark, light in its own old shadow. 80 px tiles, all pixels darker/lighter together:
the median pixel change of a tile (movement of texture cancels out) that turns its sign five frames in a row."""
import subprocess, sys, imageio_ffmpeg, numpy as np
FF=imageio_ffmpeg.get_ffmpeg_exe(); p,a,b=sys.argv[1],float(sys.argv[2]),float(sys.argv[3]); W,H,B=960,520,40
r=subprocess.run([FF,'-v','error','-threads','3','-ss',str(a),'-i',p,'-t',str(b-a),'-vf','scale=960:540:flags=area,crop=960:520:0:0,format=gray','-f','rawvideo','-'],capture_output=True).stdout
f=np.frombuffer(r,np.uint8).reshape(-1,H,W); t=f.reshape(len(f),H//B,B,W//B,B).transpose(0,1,3,2,4).reshape(len(f),H//B,W//B,-1).astype(np.float32)
d=np.log((np.median(t,-1)+4)); d=np.diff(d,axis=0); s=d*((-1.)**np.arange(len(d)))[:,None,None]
k=np.stack([s[i:i+5] for i in range(len(s)-4)]); run=np.where((k>0).all(1)|(k<0).all(1),np.abs(k).min(1),0)
print(f'{p[-34:]:34s} {a}-{b} s: {int((run>0.06).sum())} tile runs over 6 %, strongest {100*(np.exp(run.max())-1):.0f} % at {a+run.max((1,2)).argmax()/30:.2f} s')
if '-v' in sys.argv:
    for i in np.argsort(-run.max((1,2)))[:8]:
        y,x=np.unravel_index(run[i].argmax(),run[i].shape); print(f'  {100*(np.exp(run[i].max())-1):.0f} % at {a+i/30:.2f} s, tile {x*80},{y*80}')
