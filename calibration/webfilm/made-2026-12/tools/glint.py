"""glint.py <clip> ...: points in the lower picture that are bright for one picture only, per second (pixels of 960x380)."""
import subprocess,sys,imageio_ffmpeg,numpy as np
FF=imageio_ffmpeg.get_ffmpeg_exe()
for c in sys.argv[1:]:
    raw=subprocess.run([FF,'-v','error','-i',f'out/clips/{c}.mp4','-vf','crop=1920:760:0:320,scale=960:380:flags=area,format=gray','-f','rawvideo','-'],capture_output=True).stdout
    a=np.frombuffer(raw,np.uint8).reshape(-1,380,960).astype(np.int16); n=((a[1:-1]-np.maximum(a[:-2],a[2:]))>40).sum((1,2))
    print(c,[int(n[i*30:(i+1)*30].mean()) for i in range(len(n)//30)],'worst',int(n.max()),'at %.2f s'%((n.argmax()+1)/30))
