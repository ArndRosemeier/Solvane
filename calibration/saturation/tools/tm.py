import numpy as np
from measure_lib import oklab
def srgb(l): l=np.clip(l,0,1); return np.where(l<=0.0031308,12.92*l,1.055*l**(1/2.4)-0.055)
def lin(c): return np.where(c<=0.04045,c/12.92,((c+0.055)/1.055)**2.4)
def aces(x): return np.clip((x*(2.51*x+0.03))/(x*(2.43*x+0.59)+0.14),0,1)
inset=np.array([[0.842479062253094,0.0423282422610123,0.0423756549057051],[0.0784335999999992,0.878468636469772,0.0784336],[0.0792237451477643,0.0791661274605434,0.879142973793104]]).T
outset=np.array([[1.19687900512017,-0.0528968517574562,-0.0529716355144438],[-0.0980208811401368,1.15190312990417,-0.0980434501171241],[-0.0990297440797205,-0.0989611768448433,1.15107367264116]]).T
# WGSL mat3x3(cols): mat*v where given vectors are columns -> M = cols stacked as columns -> np: M = np.array(cols).T ; apply M@v
def luma(v): return v@np.array([0.2126,0.7152,0.0722])
def agx(c,look=True):
    v=c*1.25
    v=v@inset.T
    lo,hi=-12.47393,4.026069
    v=(np.clip(np.log2(np.maximum(v,1e-10)),lo,hi)-lo)/(hi-lo)
    x2=v*v;x4=x2*x2
    v=15.5*x4*x2-40.14*x4*v+31.96*x4-6.868*x2*v+0.4298*x2+0.1191*v-0.00232
    if look:
        l=np.maximum(luma(v),0)**1.12
        v=l[...,None]+(np.maximum(v,0)**1.12-l[...,None])*1.15
    v=v@outset.T
    return np.clip(np.maximum(v,0)**2.2,0,1)
# Test albedos (sRGB) lit so that a 0.18 grey card maps to scene 0.18*k
albedos={'grass':(88,120,50),'dry grass':(170,150,90),'red earth':(150,80,50),'sky blue(emit)':(90,140,210),'foliage dark':(40,70,35),'skin':(200,150,120)}
if __name__=="__main__":
   for k in [0.5,1.0,2.0,4.0]:
    print(f"--- scene light x{k} (grey 0.18 -> {0.18*k:.2f})")
    for n,a in albedos.items():
      x=lin(np.array(a)/255)*k
      for name,f in (('agx',lambda x:agx(x)),('aces',aces),('clip',lambda x:np.clip(x,0,1))):
        o=f(x[None,:])[0]; lab=oklab(srgb(o)[None,:])[0]; C=np.hypot(lab[1],lab[2])
        print(f"{n:15}{name:5} L={lab[0]:.3f} C={C:.3f} srgb={np.round(srgb(o)*255).astype(int)}")
