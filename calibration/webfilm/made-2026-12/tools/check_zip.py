"""check_zip.py: the packed page: number of files, films, sha256, and nothing named on the page is missing."""
import zipfile,hashlib,re
from collections import Counter
from pathlib import Path
O=Path('C:/Projekte/_runs/webfilm/out');z=O/'Solvane-Website.zip';f=zipfile.ZipFile(z);n=f.namelist()
print('bad:',f.testzip(),len(n),'files',z.stat().st_size,'bytes','index at top:','index.html' in n,'video:',sum(x.startswith('video/') for x in n))
print(hashlib.sha256(z.read_bytes()).hexdigest());print(Counter(x.split('/')[0] for x in n))
o=zipfile.ZipFile(O/'Solvane-Website-0.919.zip');print('films changed or new against the first package:',[x for x in n if x.startswith('video') and (x not in o.namelist() or o.read(x)!=f.read(x))])
t='\n'.join(f.read(x).decode('utf8') for x in n if x.endswith(('.html','.js','.css')) and 'manual-data' not in x)
r=set(re.findall(r'(?:video|media|fonts)/[\w./-]+\.\w+',t));print('named on the page but missing:',sorted(x for x in r if x not in n)[:20],len(r),'named')
