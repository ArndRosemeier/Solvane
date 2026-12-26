"""stills.py <clip>:<s>[:<name>]...: copy the kept 2560 stills nearest to these seconds into incoming/full as <name>-<s>."""
import shutil,sys
from pathlib import Path
W=Path('C:/Projekte/Solvane-webpics/calibration/webfilm/incoming/full')
for a in sys.argv[1:]:
    c,t,*n=a.split(':'); p=min(Path('out/stills',c).glob('*.jpg'),key=lambda p:abs(int(p.stem)/30-float(t)))
    d=W/f"{(n or [c])[0]}-{int(p.stem)/30:04.1f}s.jpg".replace('.','_',1); shutil.copyfile(p,d); print(d.name,p.stat().st_size//1024,'KB')
