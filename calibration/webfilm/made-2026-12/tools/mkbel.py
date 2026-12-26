"""Bel-Khaz from the dungeon's own camera views. At yaw 0: right = -world x, ahead = world z."""
import json,re
L=json.load(open('C:/Projekte/Solvane-film/data/looks/dungeons/sunken_forge_of_bel_khaz.json',encoding='utf-8'))['views']
t=open('out/rooms/stdout.txt').read()
at=lambda n:tuple(map(float,re.search(rf'bel_khaz-{n} at \[([\d.\-]+), ([\d.\-]+), ([\d.\-]+)\]',t).groups()))
def key(n,o,fov):
    f=lambda p:[round(o[0]-p[0],2),round(p[1]-o[1],2),round(p[2]-o[2],2)]
    return {'eye':f(L[n]['eye']),'look':f(L[n]['look']),'fov':fov}
o,a=at('great_shaft'),at('anvil'); s=dict(hour=13,still=True,under_land=True,settle=1)
sc=[{'name':'bel-khaz-shaft','at':'sunken_forge_of_bel_khaz/great_shaft',**s,'keys':[key('crusher',o,66),key('inspection',o,66),key('turn',o,70),key('gantry',o,66)]},
    {'name':'bel-khaz-heart','at':'sunken_forge_of_bel_khaz/anvil',**s,'keys':[key('heart',a,60),key('moat',a,60),key('heart',a,78)]}]
json.dump({'scenes':sc},open('bel.json','w'),indent=1); print(o,a); [print(k) for x in sc for k in x['keys']]
