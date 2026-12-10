import numpy as np
def lin(c): return np.where(c<=0.04045,c/12.92,((c+0.055)/1.055)**2.4)
def oklab(rgb):
    l=lin(rgb)
    M1=np.array([[0.4122214708,0.5363325363,0.0514459929],[0.2119034982,0.6806995451,0.1073969566],[0.0883024619,0.2817188376,0.6299787005]])
    lms=np.cbrt(np.maximum(l@M1.T,0))
    M2=np.array([[0.2104542553,0.7936177850,-0.0040720468],[1.9779984951,-2.4285922050,0.4505937099],[0.0259040371,0.7827717662,-0.8086757660]])
    return lms@M2.T
def desc(a):
    lab=oklab(a.reshape(-1,3)); L=lab[:,0]; C=np.hypot(lab[:,1],lab[:,2]); h=np.degrees(np.arctan2(lab[:,2],lab[:,1]))%360
    green=(h>110)&(h<160)&(C>0.02)
    sky=(h>220)&(h<280)&(C>0.02)
    sat=C/np.maximum(L,0.05)
    return dict(sat=sat.mean(),C=C.mean(),C90=np.percentile(C,90),L=L.mean(),Lsd=L.std(),L2=np.percentile(L,2),L98=np.percentile(L,98),
                Cgreen=C[green].mean() if green.sum() else np.nan, gshare=green.mean(), Csky=C[sky].mean() if sky.sum() else np.nan,
                a=lab[:,1].mean(), b=lab[:,2].mean())
