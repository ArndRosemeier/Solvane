"""rootmotion.py <glb>...: does a walk clip carry the animal forward and snap back at its loop?"""
import json,struct,sys,os,numpy as np
for p in sys.argv[1:]:
    b=open(p,'rb').read(); n=struct.unpack('<I',b[12:16])[0]; g=json.loads(b[20:20+n]); B=b[28+n:]
    def acc(i):
        a=g['accessors'][i]; v=g['bufferViews'][a['bufferView']]; dt={5126:'<f4',5122:'<i2',5120:'i1'}[a['componentType']]; k={'SCALAR':1,'VEC3':3,'VEC4':4}[a['type']]
        return np.frombuffer(B,dt,a['count']*k,v.get('byteOffset',0)+a.get('byteOffset',0)).reshape(-1,k).astype(float)
    for a in g.get('animations',[]):
        if a['name'].lower() not in('walk','walkslow','trot','run','walk_loop') and 'walk' not in a['name'].lower(): continue
        best=(0,'')
        L=0
        for c in a['channels']:
            s=a['samplers'][c['sampler']]; t=acc(s['input'])[:,0]; L=max(L,t[-1])
            if c['target']['path']=='translation':
                v=acc(s['output']); gap=float(np.linalg.norm(v[-1]-v[0])); best=max(best,(round(gap,3),g['nodes'][c['target']['node']].get('name'),'range',np.round(np.ptp(v,axis=0),3).tolist()))
        print(os.path.basename(p),a['name'],f'{L:.3f} s','biggest start-to-end gap:',best)
