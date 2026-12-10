import numpy as np
from tm import agx, aces, srgb, lin, luma
def pbr_neutral(c):
    c=c.copy(); x=c.min(-1); off=np.where(x<0.08,x-6.25*x*x,0.04); c=c-off[...,None]
    peak=c.max(-1); start=0.76; d=0.24
    newp=1-d*d/(peak+d-start); g=1-1/(0.15*(peak-newp)+1)
    scale=np.where(peak<start,1,newp/np.maximum(peak,1e-6))
    cc=c*scale[...,None]; cc=np.where((peak<start)[...,None],c,cc*(1-g[...,None])+newp[...,None]*g[...,None])
    return np.clip(cc,0,1)
SUN=dict(contrast=1.22,saturation=1.0,shadows=np.array([.95,.95,1.0]),highlights=np.array([1,1,.98]),vignette=0.18)
def vig(h,w,v):
    y,x=np.mgrid[0:h,0:w]; u=(x+.5)/w-.5; vv=(y+.5)/h-.5
    d=np.hypot(u,vv*0.75)*1.6; t=np.clip((d-0.35)/0.65,0,1); s=t*t*(3-2*t); return 1-v*s
def grade(c,g,vmap=None):
    c=np.maximum(c,0)
    if abs(g['contrast']-1)>1e-4: c=0.18*(c/0.18)**g['contrast']
    l=luma(c)[...,None]; c=np.maximum(l+(c-l)*g['saturation'],0)
    t=np.clip((luma(c)-0.05)/0.55,0,1); w=(t*t*(3-2*t))[...,None]
    c=c*(g['shadows']*(1-w)+g['highlights']*w)
    if vmap is not None: c=c*vmap[...,None]
    return np.clip(c,0,1)
def forward(hdr,tm='agx',g=SUN,vmap=None):
    f={'agx':agx,'aces':aces,'neutral':pbr_neutral}[tm]
    return grade(f(hdr),g,vmap)
def invert(img_srgb,g=SUN,vmap=None,it=60):
    target=lin(img_srgb)
    hdr=np.maximum(target,1e-4)*0.5
    for i in range(it):
        out=forward(hdr,'agx',g,vmap)
        hdr=hdr*np.clip((np.maximum(target,1e-4)/np.maximum(out,1e-4)),0.5,2.0)**0.7
        hdr=np.clip(hdr,1e-5,64)
    err=np.abs(srgb(forward(hdr,'agx',g,vmap))-img_srgb).mean()
    return hdr,err
