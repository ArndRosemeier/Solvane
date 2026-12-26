# sheet_of.py <out.png> <video> [columns] [n]: n pictures of a film side by side
import sys,subprocess,imageio_ffmpeg
from PIL import Image
import io
out,v=sys.argv[1:3]; c=int(sys.argv[3]) if len(sys.argv)>3 else 3; n=int(sys.argv[4]) if len(sys.argv)>4 else 12
ff=imageio_ffmpeg.get_ffmpeg_exe(); w=1920//c; h=w*9//16
S=Image.new('RGB',(w*c,h*((n+c-1)//c)))
for i in range(n):
    t=i*13.8/(n-1)
    r=subprocess.run([ff,'-v','error','-ss',f'{t:.2f}','-i',v,'-frames:v','1','-vf',f'scale={w}:{h}','-f','image2pipe','-c:v','png','-'],capture_output=True).stdout
    if r: S.paste(Image.open(io.BytesIO(r)),((i%c)*w,(i//c)*h))
S.save(out)
