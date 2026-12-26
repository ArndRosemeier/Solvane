"""pops.py <out.png> <clip>:<frame>...: the frame, the next one and their difference x4."""
import subprocess, sys, imageio_ffmpeg, numpy as np
from PIL import Image, ImageDraw
FF=imageio_ffmpeg.get_ffmpeg_exe(); c=sys.argv[2:]; out=Image.new('RGB',(1920,len(c)*376)); dr=ImageDraw.Draw(out)
for r,x in enumerate(c):
    n,a=x.split(':'); a=int(a)
    b=subprocess.run([FF,'-v','error','-threads','2','-ss',f'{max(0,(a-.5)/30)}','-i',f'out/clips/{n}.mp4','-frames:v','2','-vf','scale=640:360:flags=area,format=rgb24','-f','rawvideo','-'],capture_output=True).stdout
    f=np.frombuffer(b,np.uint8).reshape(-1,360,640,3).astype(int)
    for k,q in enumerate((f[0],f[1],np.clip(abs(f[1]-f[0])*4,0,255))): out.paste(Image.fromarray(q.astype(np.uint8)),(k*640,r*376))
    dr.text((4,r*376+362),f'{n}: {a}, {a+1}, difference x4',fill='yellow')
out.save(sys.argv[1])
