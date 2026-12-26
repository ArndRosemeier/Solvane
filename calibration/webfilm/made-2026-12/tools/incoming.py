"""Scouting JPEGs -> small copies for the branch. usage: incoming.py <scout jpg folder> <incoming folder>"""
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
from PIL import Image
PICK = {'sylvaris_canopy':'01','vael_root_canopy':'01','sheared_spire_out':'123','sylvaris_wide':'03','outer_span':'01',
 'solkara':'01','valenport_gate':'01','three_arches_toll_bridge':'01','griffin':'03','kraghold_wide':'23','bel_khaz_anvil':'0',
 'saint_veyn_nave':'12','pale_conclave_astrolabe':'012','sheared_spire_library':'012','undercroft_cistern':'02',
 'barrow_hill_oak':'0','sovereign_bath':'012','cinderwick':'0','brambleford':'0','great_mill':'0','thornwall_fountain':'0'}
def sheet(j):
    a,b=j; im=Image.open(a); q=85
    while True:
        im.save(b,quality=q,optimize=True)
        if b.stat().st_size<=1_000_000 or q<50: return b.name,q,b.stat().st_size
        q-=5
def full(j):
    a,b=j; im=Image.open(a); im.resize((2560,round(im.height*2560/im.width)),Image.LANCZOS).save(b,quality=90,optimize=True)
    return b.name,90,b.stat().st_size
def main():
    src,out=Path(sys.argv[1]),Path(sys.argv[2]); (out/'full').mkdir(parents=True,exist_ok=True)
    s=[(p,out/('sheet-'+p.stem[-2:]+'.jpg')) for p in sorted(src.glob('_sheet-*.jpg'))]
    f=[(src/f'{n}-{k}.jpg',out/'full'/f'{n}-{k}.jpg') for n,ks in PICK.items() for k in ks]
    with ProcessPoolExecutor(4) as p: a,b=list(p.map(sheet,s)),list(p.map(full,f))
    print(*a,sep='\n'); print(len(b),'full pictures,',round(sum(x[2] for x in b)/1e6,1),'MB, largest',max(x[2] for x in b))
if __name__=='__main__': main()
