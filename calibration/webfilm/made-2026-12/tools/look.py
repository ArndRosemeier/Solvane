"""look.py <name> <sheet>...: stack contact sheets (3 per picture) to look at them."""
import sys
from PIL import Image
d='C:/Projekte/_runs/webfilm/out/clips/'; n=sys.argv[2:]
for g in range(0,len(n),3):
    ims=[Image.open(d+x+'.jpg') for x in n[g:g+3]]; ims=[m.resize((1920,round(m.height*1920/m.width))) for m in ims]
    s=Image.new('RGB',(1920,sum(m.height for m in ims))); y=0
    for m in ims: s.paste(m,(0,y)); y+=m.height
    f=f'C:/Projekte/_runs/webfilm/look-{sys.argv[1]}{g//3}.jpg'; s.save(f,quality=88); print(f,n[g:g+3])
