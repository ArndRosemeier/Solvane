"""row.py <out.png> <clip>:<from s>:<step in pictures>:<x>,<y>,<w>,<h>...: one row of 6 pictures for each."""
import subprocess,sys,imageio_ffmpeg
from PIL import Image,ImageDraw
from concurrent.futures import ThreadPoolExecutor
FF=imageio_ffmpeg.get_ffmpeg_exe()
def row(a):
    c,t,step,b=a.split(':'); t=round(float(t)*30)/30; step=int(step); x,y,w,h=map(int,b.split(',')); hh=round(320*h/w); o=Image.new('RGB',(1920,hh))
    raw=subprocess.run([FF,'-v','error','-ss',f'{max(t-.005,0):.4f}','-i',f'out/clips/{c}.mp4','-vf',f"select='not(mod(n\\,{step}))',crop={w}:{h}:{x}:{y},scale=320:{hh}",'-frames:v','6','-fps_mode','vfr','-f','rawvideo','-pix_fmt','rgb24','-'],capture_output=True).stdout
    S=320*hh*3
    for k in range(len(raw)//S): o.paste(Image.frombytes('RGB',(320,hh),raw[k*S:(k+1)*S]),(k*320,0)); ImageDraw.Draw(o).text((k*320+4,3),f'{c} {t+k*step/30:.2f}s',fill='red')
    return o
if __name__=='__main__':
    with ThreadPoolExecutor(4) as e: R=list(e.map(row,sys.argv[2:]))
    o=Image.new('RGB',(1920,sum(r.size[1]+6 for r in R))); y=0
    for r in R: o.paste(r,(0,y)); y+=r.size[1]+6
    o.save(sys.argv[1])
