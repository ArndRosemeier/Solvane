"""cutpage.py [clip ...]: web.py of C:/Projekte/Solvane-page on out/page-masters, two clips at a time at low priority."""
import json,os,subprocess,sys
from concurrent.futures import ThreadPoolExecutor
P='C:/Projekte/Solvane-page/calibration/webfilm/'; os.environ['PATH']=os.path.abspath('bin')+os.pathsep+os.environ['PATH']
names=sys.argv[1:] or [n for n in json.load(open(P+'web.json')) if n!='fight-steel']
def one(n):
    r=subprocess.run([sys.executable,'-B',P+'web.py',os.path.abspath('out/page-masters'),n],capture_output=True,text=True,creationflags=subprocess.BELOW_NORMAL_PRIORITY_CLASS)
    print(r.stdout.strip() or f'FAILED {n}: {r.stderr[-300:]}',flush=True); return r.returncode
with ThreadPoolExecutor(2) as e: bad=sum(map(bool,e.map(one,names)))
print(len(names),'clips,',bad,'failed'); sys.exit(bool(bad))
