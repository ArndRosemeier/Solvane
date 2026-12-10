import numpy as np
from tm import lin
M1=np.array([[0.4122214708,0.5363325363,0.0514459929],[0.2119034982,0.6806995451,0.1073969566],[0.0883024619,0.2817188376,0.6299787005]])
M2=np.array([[0.2104542553,0.7936177850,-0.0040720468],[1.9779984951,-2.4285922050,0.4505937099],[0.0259040371,0.7827717662,-0.8086757660]])
iM1=np.linalg.inv(M1); iM2=np.linalg.inv(M2)
CENTERS=np.array([30,75,110,145,200,260])  # red, gold, yellow-green, green, cyan, blue (Oklab hue deg)
def mixer(c_lin, sat, shift=None):
    """c_lin linear display rgb. sat: 6 chroma multipliers; shift: 6 hue shifts (deg). Smooth (cosine) blend between centres."""
    lab=np.cbrt(np.maximum(c_lin,0)@M1.T)@M2.T
    L,a,b=lab[...,0],lab[...,1],lab[...,2]; C=np.hypot(a,b); h=np.degrees(np.arctan2(b,a))%360
    w=np.stack([np.maximum(0,np.cos(np.radians(np.clip(((h-cc+180)%360-180)*180/ (2*55),-90,90))))**2 for cc in CENTERS],-1)
    w=w/np.maximum(w.sum(-1,keepdims=True),1e-6)
    s=(w*np.array(sat)).sum(-1); C2=C*s
    h2=h+((w*np.array(shift)).sum(-1) if shift is not None else 0)
    a2=C2*np.cos(np.radians(h2)); b2=C2*np.sin(np.radians(h2))
    lms=np.stack([L,a2,b2],-1)@iM2.T
    return np.clip((lms**3)@iM1.T,0,1)
