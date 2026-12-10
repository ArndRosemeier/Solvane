import sys, numpy as np
from PIL import Image
root=sys.argv[1]
def lin(c): return np.where(c<=0.04045,c/12.92,((c+0.055)/1.055)**2.4)
def oklab(rgb):
    l=lin(rgb)
    M1=np.array([[0.4122214708,0.5363325363,0.0514459929],[0.2119034982,0.6806995451,0.1073969566],[0.0883024619,0.2817188376,0.6299787005]])
    lms=np.cbrt(l@M1.T)
    M2=np.array([[0.2104542553,0.7936177850,-0.0040720468],[1.9779984951,-2.4285922050,0.4505937099],[0.0259040371,0.7827717662,-0.8086757660]])
    return lms@M2.T
def load(p,size=None):
    im=Image.open(p).convert('RGB')
    if size: im=im.resize(size,Image.LANCZOS)
    return np.asarray(im,dtype=np.float32)/255
def stats(a):
    lab=oklab(a.reshape(-1,3)); L=lab[:,0]; C=np.hypot(lab[:,1],lab[:,2])
    mx=a.reshape(-1,3).max(1); mn=a.reshape(-1,3).min(1); S=np.where(mx>0,(mx-mn)/np.maximum(mx,1e-6),0)
    return L,C,S
rows=[]
print(f"{'pair':12} {'C shot':>7} {'C tgt':>7} {'ratio':>6} {'C90 s':>6} {'C90 t':>6} {'S shot':>6} {'S tgt':>6} {'L shot':>6} {'L tgt':>6}  C ratio by L bin (dark..bright)")
for line in open(sys.argv[2]):
    n,s,t=line.split()
    try:
        T=load(f"{root}/{t}"); S_=load(f"{root}/{s}",(T.shape[1],T.shape[0]))
    except Exception as e: print(n,'ERR',e); continue
    Ls,Cs,Ss=stats(S_); Lt,Ct,St=stats(T)
    bins=[0,0.35,0.5,0.65,0.8,1.01]; br=[]
    for i in range(5):
        ms=(Ls>=bins[i])&(Ls<bins[i+1]); mt=(Lt>=bins[i])&(Lt<bins[i+1])
        br.append(f"{(Cs[ms].mean()/Ct[mt].mean()) if ms.sum()>500 and mt.sum()>500 else float('nan'):.2f}")
    r=Cs.mean()/Ct.mean(); rows.append((n,r,Ls.mean(),Lt.mean()))
    print(f"{n:12} {Cs.mean():7.4f} {Ct.mean():7.4f} {r:6.2f} {np.percentile(Cs,90):6.3f} {np.percentile(Ct,90):6.3f} {Ss.mean():6.3f} {St.mean():6.3f} {Ls.mean():6.3f} {Lt.mean():6.3f}  {' '.join(br)}")
rs=np.array([r[1] for r in rows]); print("median chroma ratio shot/target:",np.median(rs),"mean",rs.mean(), "n",len(rs), "below 1:",(rs<1).sum())
