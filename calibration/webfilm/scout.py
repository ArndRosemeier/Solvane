import json
S=[]
def stand(id,hour=17.4,weather="clear",keys=None,**k):
    keys=keys or [dict(eye=[1.5,2.6,-5],look=[0,3,14]),dict(eye=[-8,9,-16],look=[0,3,16])]
    S.append(dict(name=id if isinstance(id,str) else k.pop('name'),at=id,hour=hour,weather=weather,still=True,keys=keys,**k))
def orbit(name,at,r,h,ly,hour=17.4,dirs=((0,-1),(1,0),(0,1),(-1,0)),**k):
    stand(at,hour,keys=[dict(eye=[a*r,h,b*r],look=[0,ly,0]) for a,b in dirs],name=name,**k)
for id,h in [('cinderwick',17.6),('solkara',17.3),('valenport',10),('valenport_gate',17.5),('oakhaven',18),('oakhaven_gate',8),('grom_vash',18.3),('grom_vash_gate',17.6),('brambleford',9),('kraghold',16),('winter_moot',21.5),('sylvaris',10),('sylvaris_canopy',17.5),('vael_root',17.5),('vael_root_canopy',9),('khaz_durn',17),('iron_gate',9),('nyx_vael',22),('morrow',20),('the_last_fire',21),('verdant_landing',9),('nomad_caravan_oasis',18.2),('aunties_acre',18),('first_flame_run',20.5),('outer_span',17.8),('broken_aqueduct',17.6),('great_mill',9.5),('three_arches_toll_bridge',8),('front_broken_wheel',18),('front_korrath_line',18.2),('front_cold_clutch',16)]:
    stand(id,h)
orbit('volcano',[1540,7610],420,90,120,19.6)
orbit('griffin',[-700,250],160,45,20,9.5)
orbit('lighthouse',[-2750,-300],90,25,25,18.4)
orbit('sirens_arch',[-1531,1807],110,20,12,17.8)
orbit('span',[-1250,3630],150,35,12,18)
orbit('pillar',[4250,-1500],120,30,25,18.2)
orbit('sheared_spire_out',[-1150,1900],130,35,25,17.6)
orbit('solkara_wide',[-1250,4650],260,95,20,18.2)
orbit('kraghold_wide',[1770,-4920],260,90,20,16.5)
orbit('valenport_wide',[-2450,-520],330,120,20,18)
orbit('grom_wide',[4050,-2650],240,80,15,18.3)
orbit('sylvaris_wide',[6850,760],260,90,30,17.6)
orbit('grounds_reef',[-1835,3775],60,10,2,17.8)
D=[dict(eye=[0,2.4,-3],look=[0,2.6,12]),dict(eye=[3,3.2,0],look=[-8,2.4,9]),dict(eye=[-3,3.2,0],look=[8,2.4,9])]
for id in 'bel_khaz_anvil bel_khaz_furnace duskhollow_ossuary saint_veyn_nave saint_veyn_glasshouse thornwall_fountain pale_conclave_astrolabe pale_conclave_index sovereign_sky sovereign_bath sheared_spire_library undercroft_cistern barrow_hill_oak roosts_great quarry_pillars caravan_grotto_spring ash_well_horses mill_race_wheel'.split():
    stand(id,13,keys=D,under_land=True)
json.dump(dict(scenes=S),open('scout.json','w'))
half=len(S)//2
json.dump(dict(scenes=S[:3]),open('try.json','w'))
print(len(S),sum(len(s['keys']) for s in S))
