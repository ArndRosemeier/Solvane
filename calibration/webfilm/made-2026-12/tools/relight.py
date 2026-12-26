# relight.py <class>…: turns the scene so that the sun stands on the camera's side, and frames both fighters. Film from the right, trial stills from the left.
import json,math,sys,copy
BIG={'obsidian_berserker','frost_giant','frost_troll','bark_warden','crystal_wyrm'}; INSIDE={'cleric','enchanter'}
def sun(h):
    a=math.radians((h-6)*15); return math.degrees(math.atan2(math.cos(a),math.sin(a)*.62))   # azimuth from +z to +x
for c in sys.argv[1:]:
    f=f'cls/{c}.json'; j=json.load(open(f)); film=j['scenes'][0]; tr=j['scenes'][1]
    big=any(x['intent']['Cheat']['Spawn']['creature'] in BIG for x in film['act'] if isinstance(x['intent'],dict) and isinstance(x['intent'].get('Cheat'),dict) and 'Spawn' in x['intent']['Cheat'])
    R=[([4.8,1.3,-2.8],[0,2.0,2.2],54),([6.2,1.4,0.8],[0,2.0,2.0],54)] if big else [([3.8,1.5,-2.0],[0,1.35,1.5],48),([4.6,1.5,1.5],[0,1.3,1.3],48)]
    T=R+[(R[0][0][:1]+[1.4,3.8],[0,1.4,0.6],50)]
    k=lambda e,l,v,s:dict(eye=[round(e[0]*s,2)]+e[1:],look=l,fov=v)
    film['keys']=[k(*r,1) for r in R]
    tr['keys']=[k(*r,-1) for r in T]+[k(*T[2],1)]
    if c not in INSIDE:
        p=sun(film['hour']); film['yaw']=round((p+105)%360,1); tr['yaw']=film['yaw']   # trial: the same way round, seen from the shaded side
    json.dump(j,open(f,'w'),indent=1); print(c,'big' if big else 'small','yaw',film.get('yaw'))
