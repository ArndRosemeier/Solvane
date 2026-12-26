"""The middle of the kelp forest's aisle (areas/src/continent/kelp.rs), every metre: kelp_path() -> [(m, x, z)]"""
import math
M=(1<<64)-1
def mix(z):
    z=((z^(z>>30))*0xBF58476D1CE4E5B9)&M; z=((z^(z>>27))*0x94D049BB133111EB)&M; return z^(z>>31)
def h3(s,a,b): return mix((s^((a&M)*0x9E3779B97F4A7C15&M)^((b&M)*0xC2B2AE3D27D4EB4F&M))&M)
def grad(s,ix,iz,dx,dz):
    a=(h3(s,ix,iz)>>40)/(1<<24)*2*math.pi; return math.cos(a)*dx+math.sin(a)*dz
fade=lambda t:t*t*t*(t*(t*6-15)+10)
def noise(s,x,z):
    ix,iz=math.floor(x),math.floor(z);dx,dz=x-ix,z-iz
    a=[grad(s,ix+i,iz+j,dx-i,dz-j) for j in(0,1) for i in(0,1)];u,v=fade(dx),fade(dz)
    p=a[0]+(a[1]-a[0])*u;q=a[2]+(a[3]-a[2])*u;return p+(q-p)*v
def fbm(s,x,z,o=2):
    r=n=0;amp=f=1.
    for i in range(o): r+=amp*noise((s+i*7919)&M,x*f,z*f);n+=amp;amp*=.5;f*=2.03
    return r/n*1.4
L=[[-2905,-105],[-2840,-75],[-2775,-62],[-2726,-18],[-2722,60],[-2738,145]]
S=612^0x6E1B^((L[0][0]&M)<<20&M)^(L[0][1]&M)
bend=lambda k,x,z:18*fbm(S^k,x/41,z/41)
def kelp_path():
    out=[];m=0
    for a,b in zip(L,L[1:]):
        n=int(math.dist(a,b))
        for i in range(n):
            t=i/n;lx,lz=a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t;x,z=(out[-1][1:3] if out else (lx,lz))
            for _ in range(60): x,z=.5*x+.5*(lx-bend(1,x,z)),.5*z+.5*(lz-bend(2,x,z))
            out.append((m,x,z,math.hypot(x+bend(1,x,z)-lx,z+bend(2,x,z)-lz)));m+=1
    return out
if __name__=='__main__':
    for p in kelp_path()[::8]: print('%d  %.1f %.1f  err %.2f'%p)
