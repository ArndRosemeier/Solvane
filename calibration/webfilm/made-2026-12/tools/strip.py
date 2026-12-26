"""strip.py <out.png> <clip>:<from s>:<x>,<y>,<w>,<h> ...: 18 pictures in a row, cut out (pixels of the 1920 film), six a row."""
import subprocess,sys,imageio_ffmpeg
from PIL import Image,ImageDraw
FF=imageio_ffmpeg.get_ffmpeg_exe(); jobs=sys.argv[2:]; o=None
for j,a in enumerate(jobs):
    c,t,b=a.split(':'); n=round(float(t)*30); x,y,w,h=map(int,b.split(',')); hh=round(320*h/w)
    o=o or Image.new('RGB',(1920,3*hh*len(jobs)+8*len(jobs)))
    raw=subprocess.run([FF,'-v','error','-ss',f'{n/30-0.005:.4f}','-i',f'out/clips/{c}.mp4','-frames:v','18','-vf',f'crop={w}:{h}:{x}:{y},scale=320:{hh}','-f','rawvideo','-pix_fmt','rgb24','-'],capture_output=True).stdout
    for k in range(18):
        p=((k%6)*320,j*(3*hh+8)+(k//6)*hh); o.paste(Image.frombytes('RGB',(320,hh),raw[k*320*hh*3:(k+1)*320*hh*3]),p); ImageDraw.Draw(o).text((p[0]+4,p[1]+3),str(n+k),fill='red')
o.save(sys.argv[1])
