"""full.py <folder in out> <picture>:<name>...: 2560x1440 jpg into incoming/full."""
import sys
from PIL import Image
from concurrent.futures import ProcessPoolExecutor
D=f'out/{sys.argv[1]}/'; W='C:/Projekte/Solvane-webpics/calibration/webfilm/incoming/full/'
def f(a):
    p,n=a.split(':'); im=Image.open(D+p+'.png').convert('RGB'); assert im.size==(3200,1800),im.size
    im.resize((2560,1440),Image.LANCZOS).save(W+n+'.jpg',quality=92,subsampling=0); return n
if __name__=='__main__': print(list(ProcessPoolExecutor(5).map(f,sys.argv[2:])))
