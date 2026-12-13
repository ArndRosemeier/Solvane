from PIL import Image, ImageDraw, ImageFont
import numpy as np, sys
def lum(im):
    a=np.asarray(im.convert('RGB')).astype(np.float32)/255
    lin=np.where(a<=0.04045,a/12.92,((a+0.055)/1.055)**2.4)
    return lin@[0.2126,0.7152,0.0722]
# stop map: log2(Y/0.18) clamped -8..+2, coloured with a simple ramp
ramp=np.array([[0,0,0],[40,0,90],[0,60,200],[0,170,170],[80,200,60],[240,220,40],[255,120,0],[255,255,255]],np.float32)
def stopmap(im):
    Y=lum(im); s=np.log2(np.maximum(Y,1e-5)/0.18)
    t=np.clip((s+8)/10,0,1)*(len(ramp)-1)
    i=np.floor(t).astype(int); f=(t-i)[...,None]; j=np.minimum(i+1,len(ramp)-1)
    return Image.fromarray((ramp[i]*(1-f)+ramp[j]*f).astype(np.uint8))
font=ImageFont.load_default(size=15)
def tile(path,label,W=480,H=270,stop=False,crop=None):
    im=Image.open(path).convert('RGB')
    if crop:
        w,h=im.size; im=im.crop((int(crop[0]*w),int(crop[1]*h),int(crop[2]*w),int(crop[3]*h)))
    Y=lum(im); med=np.median(Y); dk=(Y<0.01).mean()*100
    im=im.resize((W,H))
    if stop: im=stopmap(im)
    d=ImageDraw.Draw(im)
    txt=f"{label}  median {med:.3f}  dark {dk:.0f}%" if not stop else label+" (stops vs mid-grey)"
    d.rectangle((0,0,W,20),fill=(0,0,0)); d.text((5,2),txt,fill=(255,230,120),font=font)
    return im
rows=[r.split('|') for r in sys.argv[2:]]
W,H=480,270
sheet=Image.new('RGB',(W*max(len(r) for r in rows),H*len(rows)+30),(20,20,20))
for y,r in enumerate(rows):
    for x,cell in enumerate(r):
        p,l,*opt=cell.split('::')
        crop=(0.15,0.12,0.85,0.7) if 'hud' in opt else None
        sheet.paste(tile(p,l,stop='stop' in opt,crop=crop),(x*W,y*H))
d=ImageDraw.Draw(sheet)
d.text((5,H*len(rows)+7),"Stop maps: black <= -8, purple -7, blue -5, teal -4, green -3, yellow -1, orange 0, white +2 stops vs 18% grey (linear). Medians are linear luminance; 'dark' = share of pixels under 1%.",fill=(220,220,220),font=font)
sheet.save(sys.argv[1],quality=88)
