"""jerks.py <out.png> <clip>...: motion.py on several films at once; then a row of 6 pictures round each of the
strongest moments (8 px or more, at most 8 rows a film, moments nearer than 0.2 s are one)."""
import re,subprocess,sys,imageio_ffmpeg
from concurrent.futures import ThreadPoolExecutor
from PIL import Image,ImageDraw
FF=imageio_ffmpeg.get_ffmpeg_exe(); LOW=subprocess.BELOW_NORMAL_PRIORITY_CLASS
def test(c): return c,subprocess.run(['C:/Projekte/_runs/webfilm/venv/Scripts/python.exe','motion.py',f'out/clips/{c}.mp4'],capture_output=True,text=True,creationflags=LOW).stdout
rows=[]
with ThreadPoolExecutor(4) as e:
    for c,o in e.map(test,sys.argv[2:]):
        f=[(float(p),float(t),int(x),int(y)) for t,p,x,y in re.findall(r'([\d.]+) s .*?most\s+([\d.]+) px .*?near (\d+), (\d+)',o)]
        big=sorted(m for m in f if m[0]>=8); print(f"{c:22s} {len(f):3d} moments, {len(big)} of 8 px or more:",', '.join(f'{t:.2f}s {p:.0f}px' for p,t,x,y in sorted(big,key=lambda m:m[1])))
        got=[]
        for p,t,x,y in big[::-1]:
            if all(abs(t-g[1])>.2 for g in got) and len(got)<8: got.append((p,t,x,y))
        rows+=[(c,*g) for g in sorted(got,key=lambda m:m[1])]
def cut(r):
    c,p,t,x,y=r; n=round(t*30); X=min(max(int(x*1.5)-240,0),1440); Y=min(max(int(y*1.5)-135,0),810); k0=max(n-2,0)
    raw=subprocess.run([FF,'-v','error','-ss',f'{k0/30-0.005 if k0 else 0:.4f}','-i',f'out/clips/{c}.mp4','-frames:v','6','-vf',f'crop=480:270:{X}:{Y},scale=320:180','-f','rawvideo','-pix_fmt','rgb24','-'],capture_output=True,creationflags=LOW).stdout
    o=Image.new('RGB',(1920,180)); S=320*180*3
    for k in range(len(raw)//S): o.paste(Image.frombytes('RGB',(320,180),raw[k*S:(k+1)*S]),(k*320,0)); ImageDraw.Draw(o).text((k*320+4,3),f'{c} {(k0+k)/30:.2f}s {p:.0f}px' if k==0 else f'{(k0+k)/30:.2f}s',fill='red')
    return o
with ThreadPoolExecutor(4) as e: P=list(e.map(cut,rows))
for q in range(0,len(P),10):
    o=Image.new('RGB',(1920,184*len(P[q:q+10])))
    for i,m in enumerate(P[q:q+10]): o.paste(m,(0,i*184))
    o.save(sys.argv[1].replace('.png',f'-{q//10}.png')); print('sheet',sys.argv[1].replace('.png',f'-{q//10}.png'),*{r[0] for r in rows[q:q+10]})
