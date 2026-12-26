"""long.py <clip>...: a sheet of 24 frames of a long take, spread evenly, with their seconds."""
import subprocess, sys, imageio_ffmpeg, numpy as np
from PIL import Image, ImageDraw
FF=imageio_ffmpeg.get_ffmpeg_exe()
for n in sys.argv[1:]:
    b=subprocess.run([FF,'-v','error','-threads','4','-i',f'out/clips/{n}.mp4','-vf','fps=1,scale=480:270,format=rgb24','-f','rawvideo','-'],capture_output=True).stdout
    f=np.frombuffer(b,np.uint8).reshape(-1,270,480,3); pick=np.linspace(0,len(f)-1,24).round().astype(int); o=Image.new('RGB',(1920,1710)); d=ImageDraw.Draw(o)
    for k,i in enumerate(pick): o.paste(Image.fromarray(f[i]),((k%4)*480,(k//4)*285)); d.text(((k%4)*480+4,(k//4)*285+271),f'{i} s',fill='yellow')
    o.save(f'fl/long-{n}.jpg',quality=88)
