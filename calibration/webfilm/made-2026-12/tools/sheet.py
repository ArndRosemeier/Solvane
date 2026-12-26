# sheet.py <json> <folder> <out prefix>: contact sheets, 3 across, 9 a sheet.
import json,sys
from PIL import Image,ImageDraw
from concurrent.futures import ThreadPoolExecutor
j,d,p=sys.argv[1:4]
n=[f"{s['name']}-{k}" for s in json.load(open(j))['scenes'] for k in range(len(s['keys']))]
ims=list(ThreadPoolExecutor(6).map(lambda x:Image.open(f'{d}/{x}.png').convert('RGB').resize((640,360),Image.LANCZOS),n))
for q in range(0,len(n),9):
    b=ims[q:q+9]; o=Image.new('RGB',(1920,((len(b)+2)//3)*360))
    for i,m in enumerate(b): o.paste(m,((i%3)*640,(i//3)*360)); ImageDraw.Draw(o).text(((i%3)*640+5,(i//3)*360+4),n[q+i],fill='red')
    o.save(f'{p}{q//9}.png')
