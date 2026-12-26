"""hot.py <clip> <from s> <to s> <tag>: the worst flickering spots of a clip, 8 neighbouring frames each, full size."""
import subprocess, sys, imageio_ffmpeg, numpy as np
from PIL import Image, ImageDraw
FF=imageio_ffmpeg.get_ffmpeg_exe(); n,a,b,tag=sys.argv[1:]; W,H=1920,1080
p=subprocess.run([FF,'-v','error','-ss',a,'-to',b,'-i',f'C:/Projekte/_runs/webfilm/out/clips/{n}.mp4','-vf','format=gray','-f','rawvideo','-'],capture_output=True).stdout
f=np.frombuffer(p,np.uint8).reshape(-1,H,W); first=round(float(a)*30); B=120
score=np.zeros((len(f)-2,H//B,W//B)); prev=f[1].astype(np.int16)-f[0]
for i in range(1,len(f)-1):
    d=f[i+1].astype(np.int16)-f[i]; r=np.where(np.sign(d)*np.sign(prev)<0,np.minimum(abs(d),abs(prev)),0); prev=d
    score[i-1]=(r>25).reshape(H//B,B,W//B,B).mean((1,3))
used=[]; out=Image.new('RGB',(8*240,4*260)); dr=ImageDraw.Draw(out); s=score.copy()
for row in range(4):
    t,y,x=np.unravel_index(s.argmax(),s.shape); used.append((int(t)+1+first,int(x)*B,int(y)*B,round(float(s[t,y,x])*100,1)))
    s[max(0,t-25):t+25,max(0,y-1):y+2,max(0,x-1):x+2]=0
    cx=min(max(x*B-60,0),W-240); cy=min(max(y*B-60,0),H-240)
    for k in range(8):
        i=min(max(t+1-3+k,0),len(f)-1); out.paste(Image.fromarray(f[i,cy:cy+240,cx:cx+240]),(k*240,row*260)); dr.text((k*240+3,row*260+244),f'{first+i} x{cx} y{cy}',fill='white')
out.save(f'C:/Projekte/_runs/webfilm/fl/{tag}.png'); print(used)
