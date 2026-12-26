"""big.py <out> <no>...: pictures by their number in rooms.json, two a row at 960x540."""
import json,sys
from PIL import Image,ImageDraw
n=[f"{s['name']}-{k}" for s in json.load(open('rooms.json'))['scenes'] for k in range(len(s['keys']))]; w=list(map(int,sys.argv[2:]))
o=Image.new('RGB',(1920,((len(w)+1)//2)*540))
for i,k in enumerate(w):
    o.paste(Image.open(f'out/rooms/{n[k]}.png').convert('RGB').resize((960,540),Image.LANCZOS),((i%2)*960,(i//2)*540)); ImageDraw.Draw(o).text(((i%2)*960+6,(i//2)*540+4),f'{k} {n[k]}',fill='red')
o.save(sys.argv[1])
