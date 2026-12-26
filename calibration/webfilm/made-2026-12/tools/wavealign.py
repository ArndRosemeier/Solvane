"""Flicker of the wave front, wave against wave: windows of two films are paired where the picture of the front fits best."""
import subprocess, imageio_ffmpeg, numpy as np
FF=imageio_ffmpeg.get_ffmpeg_exe(); W,H=960,540; V={}; F={}
for n in ('waves','waves-repeat','waves-noshadow2'):
    b=subprocess.run([FF,'-v','error','-threads','4','-i',f'out/clips/{n}.mp4','-vf',f'scale={W}:{H}:flags=area,format=gray','-f','rawvideo','-'],capture_output=True).stdout
    v=np.frombuffer(b,np.uint8).reshape(-1,H,W)[:,255:540,:].astype(np.float32); V[n]=v
    s=np.zeros(v.shape[0]); foam=np.zeros(v.shape[0])
    for i in range(1,len(v)-1):
        a,c,d=v[i-1],v[i],v[i+1]; q=np.maximum(np.maximum(np.minimum(c-a,c-d),np.minimum(a-c,d-c)),0)
        # smooth over 4x4: fine caustics average out, a flickering front does not
        z=(c-(a+d)/2)[:284,:].reshape(71,4,240,4).mean((1,3)); s[i]=(abs(z)>8).sum()
    F[n]=s
small={n:v[:, :284,:].reshape(len(v),71,4,240,4).mean((2,4)) for n,v in V.items()}
def pair(a,b,L=15):
    A,B=small[a],small[b]; out=[]
    for i in range(20,400-L,L):
        # same camera only roughly: search the other film for the closest picture
        d=[np.abs(A[i:i+L:5]-B[j:j+L:5]).mean() for j in range(5,415-L)]; j=int(np.argmin(d))+5
        out.append((i,j,min(d),F[a][i:i+L].mean(),F[b][j:j+L].mean()))
    return out
for b in ('waves-repeat','waves-noshadow2'):
    r=pair('waves',b); print(b); print('  from  with  misfit  blocks flicking: waves | other')
    for x in r: print(f'  {x[0]:4d}  {x[1]:4d}  {x[2]:5.1f}   {x[3]:6.1f} | {x[4]:6.1f}')
    r=np.array(r); k=r[:,3]>np.median(r[:,3]); print(f'  all: {r[:,3].mean():.1f} | {r[:,4].mean():.1f};  the busier half: {r[k,3].mean():.1f} | {r[k,4].mean():.1f}')
