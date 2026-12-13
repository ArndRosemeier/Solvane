"""Bake the Mirror-Thrall into the ordinary animated creature path. Requires NumPy.

Metres, +Z forward. All joints use the centre of the mirror as bind pivot.
The hovering frame, split bezel, palm, shards and relief have real depth.
There is one thin continuous silvered surface, visible from both sides.
"""
from pathlib import Path
from math import cos, sin, pi, tau, exp, sqrt
from struct import pack
import json
import numpy as np

HERE = Path(__file__).resolve().parent
DEST = HERE.parents[1] / "game/assets/creatures/creature_mirror_thrall.glb"
BONES = ("suspension", "reflection", "west", "east", "crown", "pendulum",
         "hour", "minute", "palm", "cuff")
# One primitive per finish. A translucent material uses vertex alpha, including
# the glass figure. Silver bevels stay bright at grazing angles against dark rooms.
FINISH = {
    #                         base colour             metal rough  emission
    "Chased gold":            ((.95,.49,.108),          .82, .26, (.045,.014,.002)),
    "Polished silver":        ((.79,.92,1.),            .96, .065,(.018,.032,.05)),
    "Midnight enamel":        ((.027,.049,.15),         .57, .22, (0,0,.012)),
    "Prism":                  ((.095,.57,.97),         .46, .10, (.045,.28,.59)),
    "Living glass":           ((.9,.98,1.),             .38, .13, (.46,.56,.63)),
}
GOLD, SILVER, INK, GEM, GLASS = FINISH
verts = {m: [] for m in FINISH}
tris = {m: [] for m in FINISH}


def unit(p):
    return p / np.linalg.norm(p)


def vertex(mat, bone, p, normal, alpha=1., uv=(0., 0.)):
    point = (p[0], p[1]+1.046, p[2])
    verts[mat].append((point, normal, (1.,1.,1.,alpha), uv, (BONES.index(bone),0,0,0)))
    return len(verts[mat])-1


def quad(m, a,b,c,d):
    tris[m].extend((a,b,c, a,c,d))


def tube(bone, mat, path, r, sides=6):
    """Sweep a circular wire along a planar scroll or a tilted hoop."""
    p = np.array(path)
    start = len(verts[mat])
    ref = np.eye(3)[np.argmin(np.ptp(p, axis=0))]
    for j, at in enumerate(p):
        t = unit(p[min(j+1,len(p)-1)] - p[max(0,j-1)])
        u = unit(np.cross(t, ref))
        v = np.cross(t, u)
        for i in range(sides):
            a = tau*i/sides
            n = u*cos(a)+v*sin(a)
            vertex(mat, bone, at + r*n, n)
            if j:
                k = start + sides*(j-1)
                h = (i+1)%sides
                quad(mat, k+i, k+h, k+h+sides, k+i+sides)


def jewel(bone, mat, centre, radii, tilt=0., alpha=1., facets=7):
    """Cut marquise stone. Each face has a separate normal."""
    x,y,z = centre
    a,b,c = radii
    def point(u,v,w):
        return np.array([x+a*u*cos(tilt)-b*v*sin(tilt),
                         y+a*u*sin(tilt)+b*v*cos(tilt), z+c*w])
    def girdle(i):
        return point(cos(tau*i/facets),0,sin(tau*i/facets))
    for sign in (-1,1):
        for i in range(facets):
            p,q,t = girdle(i+sign), girdle(i), point(0,sign,0)
            n = unit(np.cross(q-p,t-p))
            for v in (p,q,t):
                tris[mat].append(vertex(mat,bone,v,n,alpha))


def oval(a, radius=1., depth=0.):
    return (.364*radius*cos(a), .546*radius*sin(a), depth)


def relief():
    """Sculpt brow, cheekbones, nose, chin and raised hand in the glass."""
    def sample(x,y):
        def dome(cx,cy,w,h):
            return exp(-((x-cx)/w)**2-((y-cy)/h)**2)
        head = dome(.12,.29,.45,.43)
        nose = dome(.129,.262,.074,.115)
        cheek = sum(dome(cx,.28,.12,.12) for cx in (-.11,.36))
        jaw = dome(.12,.04,.22,.11)
        palm = dome(-.67,-.18,.24,.31)
        shoulders = dome(.03,-.57,.82,.29)
        edge = max(0.,1-x*x-y*y)
        z = edge*(.023+.105*head+.047*nose+.026*cheek+.038*jaw+
                  .16*palm+.08*shoulders)
        # Clear outer glass, denser around the eyes and gilt mask.
        opacity = .30+.28*edge+.23*dome(.12,.38,.43,.115)+.10*palm
        return z, opacity

    def add(x,y):
        z, alpha = sample(x,y)
        d = .002
        dx = (sample(x+d,y)[0]-sample(x-d,y)[0])/(2*d*.364)
        dy = (sample(x,y+d)[0]-sample(x,y-d)[0])/(2*d*.546)
        return vertex(GLASS,"reflection",(.364*x,.546*y,z),
                      unit(np.array([-dx,-dy,1.])),alpha,((1+x)/2,(1-y)/2))

    # Concentric topology keeps a flush, unbroken rim on both sides.
    add(0.,0.)
    count = 80
    for ring in range(1,29):
        k = len(verts[GLASS])
        for i in range(count):
            a = tau*i/count
            add(cos(a)*ring/28,sin(a)*ring/28)
            j = (i+1)%count
            if ring == 1:
                tris[GLASS].extend((0,k+i,k+j))
            else:
                quad(GLASS,k+i-count,k+i,k+j,k+j-count)


def frame():
    relief()
    angles = np.linspace(0,tau,81)
    for radius,depth,wire,mat in [(1.04,0,.029,INK),(1.0,0,.012,SILVER),
                                   (1.072,.011,.009,GOLD),(1.072,-.011,.009,GOLD)]:
        tube("suspension",mat,[oval(a,radius,depth) for a in angles],wire,8)
    for s,bone in [(-1,"west"),(1,"east")]:
        # A floating broken outer frame and three nested Art Nouveau scrolls.
        for r,w,m in [(1.20,.012,GOLD),(1.245,.006,SILVER)]:
            tube(bone,m,[(s*x,y,z) for x,y,z in
                 (oval(a,r,.042*sin(3*a)) for a in np.linspace(-1.22,1.22,49))],w)
        jewel(bone,GOLD,(s*.455,0,0),(.059,.186,.060))
        jewel(bone,GEM,(s*.462,0,0),(.050,.134,.078),alpha=.85)
        for side in (-1,1):
            t = np.linspace(0,1,29)
            scroll = [(s*(.355+(.096-.079*u)*cos(8*u)),
                       side*(.245+(.153-.128*u)*sin(8*u)), .012) for u in t]
            tube(bone,GOLD,scroll,.007)
            jewel(bone,GEM,scroll[-1],(.016,.03,.017))
            for a in (.28,.76,1.11):
                x,y,z = oval(a,1.126)
                jewel(bone,SILVER,(s*x,side*y,z),(.015,.031,.023),-s*side*a*.75)
    for sign,bone in [(1,"crown"),(-1,"pendulum")]:
        for s in (-1,1):
            arc = [(s*(.26*(1-u)+.025*sin(tau*u)),
                    sign*(.443+.247*u+.014*sin(2*tau*u)),0.) for u in np.linspace(0,1,35)]
            tube(bone,GOLD,arc,.012)
            jewel(bone,SILVER,(s*.099,sign*.616,0),(.027,.109,.028),-.55*s*sign)
        jewel(bone,GOLD,(0,sign*.615,0),(.071,.13,.052))
        jewel(bone,GEM,(0,sign*.629,0),(.049,.086,.080))
        jewel(bone,GEM,(0,sign*.782,0),(.023,.055,.022),alpha=.8)
    # Opposed silver crescents turn out of plane on the strike.
    for s,bone in [(-1,"hour"),(1,"minute")]:
        arc = [(s*.50*cos(a),.73*sin(a),.11*sin(a*2)) for a in np.linspace(-.9,.9,35)]
        tube(bone,SILVER,arc,.006)
        for point in (arc[0],arc[-1]):
            jewel(bone,GEM,point,(.018,.063,.018),s*point[1])
        jewel(bone,SILVER,(s*.534,.005,0),(.034,.16,.048))
        jewel(bone,GOLD,(s*.534,.005,0),(.039,.043,.052))


def gesture():
    # The duelist's second hand emerges from the right of the mirror.
    # Wrist socket and articulated cuff stay behind the fingers in the lunge.
    for z,r in [(-.107,.10),(-.082,.086),(-.062,.081)]:
        tube("cuff",GOLD,[(r*cos(a),r*sin(a),z) for a in np.linspace(0,tau,25)],.009)
    for i in range(8):
        a = i*tau/8
        jewel("cuff",SILVER,(.068*cos(a),.068*sin(a),-.125),(.016,.034,.081))
    jewel("palm",GEM,(0.,0.,0.),(.079,.103,.041),alpha=.57,facets=10)
    for x, length in [(-.051,.105),(-.017,.122),(.018,.11),(.051,.089)]:
        jewel("palm",GEM,(x,.068+length*.30,.008),(.017,length*.47,.019),-2*x,.69)
        jewel("palm",SILVER,(x*1.14,.067+length*.64,.010),(.017,.014,.017))
        jewel("palm",GEM,(x*1.24,.068+length*.83,.018),(.015,length*.32,.017),-2*x,.74)
    jewel("palm",GEM,(-.086,.005,.021),(.023,.071,.024),.88,.75)
    jewel("palm",GOLD,(0,.012,.044),(.037,.045,.009))
    jewel("palm",GEM,(0,.012,.054),(.023,.032,.009))


def pose(clip,t,bone):
    """A closed curve per travelling clip. Attack contact at 40 percent."""
    wave = sin(t*tau)
    pace = {"Walk":.5,"Run":1.}.get(clip,0.)
    def pulse(lo,peak,hi):
        if not lo < t < hi:
            return 0.
        u = (t-lo)/(peak-lo) if t <= peak else (hi-t)/(hi-peak)
        return u*u*(3-2*u)

    striking = clip == "Attack"
    hit = pulse(.20,.40,.83) if striking else 0.
    wind = pulse(0,.19,.38) if striking else 0.
    fade = t if clip == "Death" else 0.
    burst = sin(fade*pi)
    size = 1.
    x=y=z=0.
    axis, angle = 2,0.
    if bone == "suspension":
        y = 1.046+.041*wave-.81*fade**2
        z = -.115*wind+.265*hit
        axis,angle = 0,.22*pace-.16*wind+.11*hit+.54*fade
        size = 1.-.999*fade**4
    elif bone == "reflection":
        z = .014*wave+.105*hit
        axis,angle = 1,.04*wave-.13*wind+.1*hit
        size = 1.-.998*min(1.,fade*2.35)
    elif bone in ("west","east","hour","minute"):
        s = 1 if bone in ("east","minute") else -1
        hand = bone in ("hour","minute")
        x = s*(.015+.009*wave+.09*hit+.185*burst)
        z = -.08*pace
        axis = 1
        angle = s*((.21+.12*wave if hand else .045*wave)+.31*pace+
                   (.99 if hand else -.35)*hit+.3*wind+2.35*fade)
    elif bone in ("crown","pendulum"):
        s = 1 if bone == "crown" else -1
        y = s*(.012+.012*wave+.042*hit+.09*burst)
        angle = s*(.054*wave+.13*hit+.62*fade)
    else:
        extension = pulse(.135,.40,.76) if striking else 0.
        size = .001+1.22*(pulse(.08,.30,.9) if striking else 0.)
        x,y,z = .22-.158*extension,-.1+.112*extension,.05+.78*extension
        axis,angle = 2,-.44+.66*extension
    q = [0.,0.,0.,cos(angle/2)]
    q[axis] = sin(angle/2)
    return (x,y,z),q,(size,)*3


class Glb:
    def __init__(self):
        self.binary = bytearray()
        self.views, self.accessors = [], []

    def view(self,data):
        self.views.append(dict(buffer=0,byteOffset=len(self.binary),byteLength=len(data)))
        self.binary.extend(data)
        self.binary.extend(bytes(-len(data)%4))
        return len(self.views)-1

    def accessor(self,values,integer=False):
        a = np.array(values,dtype="<u2" if integer else "<f4").reshape(len(values),-1)
        assert np.isfinite(a).all()
        shape = {1:"SCALAR",2:"VEC2",3:"VEC3",4:"VEC4",16:"MAT4"}[a.shape[1]]
        acc = dict(bufferView=self.view(a.tobytes()),componentType=5123 if integer else 5126,
                   count=len(a),type=shape)
        if shape in ("SCALAR","VEC3"):
            acc.update(min=a.min(0).tolist(),max=a.max(0).tolist())
        self.accessors.append(acc)
        return len(self.accessors)-1

    def bake(self):
        image = self.view((HERE/"glass_duelist.jpg").read_bytes())
        materials, primitives = [], []
        for i,(name,(rgb,metal,rough,glow)) in enumerate(FINISH.items()):
            assert max(tris[name]) < len(verts[name]) < 65536
            # A bend tighter than the wire radius turns the inside of a
            # scroll inside out. Check every triangle before writing the GLB.
            triangles = np.array(tris[name]).reshape(-1, 3)
            p, n = (np.array([v[i] for v in verts[name]])[triangles] for i in (0, 1))
            a, b, c = p.transpose(1, 0, 2)
            facing = (np.cross(b-a, c-a) * n.mean(axis=1)).sum(axis=1)
            assert np.all(facing > 0), f"{name} has a folded or degenerate face"
            pbr = dict(baseColorFactor=[*rgb,1.],metallicFactor=metal,roughnessFactor=rough)
            mat = dict(name=name,pbrMetallicRoughness=pbr,emissiveFactor=glow,
                       doubleSided=True,alphaMode="BLEND" if name in (GEM,GLASS) else "OPAQUE")
            if name == GLASS:
                pbr.update(baseColorTexture=dict(index=0))
                mat.update(emissiveTexture=dict(index=0))
            materials.append(mat)
            keys = ("POSITION","NORMAL","COLOR_0","TEXCOORD_0","JOINTS_0")
            attr = {k:self.accessor(col,k=="JOINTS_0") for k,col in zip(keys,zip(*verts[name]))}
            attr["WEIGHTS_0"] = self.accessor([(1,0,0,0)]*len(verts[name]))
            primitives.append(dict(attributes=attr,indices=self.accessor(tris[name],True),material=i))
        animations = []
        for clip,duration in [("Idle",3.4),("Walk",1.82),("Run",1.12),("Attack",.84),("Death",1.21)]:
            samples = np.linspace(0,1,41)
            times = self.accessor(samples*duration)
            channels, samplers = [], []
            for j,name in enumerate(BONES):
                frames = [pose(clip,t,name) for t in samples]
                for path,values in zip(("translation","rotation","scale"),zip(*frames)):
                    channels.append(dict(sampler=len(samplers),target=dict(node=j,path=path)))
                    samplers.append(dict(input=times,output=self.accessor(values)))
            animations.append(dict(name=clip,channels=channels,samplers=samplers))
        nodes = [dict(name=b) for b in BONES]
        nodes[0].update(children=list(range(1,len(nodes))),translation=[0,1.046,0])
        nodes.append(dict(name="The unfinished reflection",mesh=0,skin=0))
        bind = np.eye(4)
        bind[3,1] = -1.046  # glTF stores matrices in column-major order
        ibm = self.accessor([bind]*len(BONES))
        doc = dict(asset=dict(version="2.0",generator="Solvane mirror_duelist.py"),
                   scene=0,scenes=[dict(nodes=[0,len(BONES)])],nodes=nodes,
                   skins=[dict(skeleton=0,joints=list(range(len(BONES))),inverseBindMatrices=ibm)],
                   meshes=[dict(primitives=primitives)],materials=materials,animations=animations,
                   images=[dict(bufferView=image,mimeType="image/jpeg")],textures=[dict(source=0)],
                   buffers=[dict(byteLength=len(self.binary))],bufferViews=self.views,accessors=self.accessors)
        meta = json.dumps(doc,separators=(",",":")).encode()
        meta += b" "*(-len(meta)%4)
        data = pack("<4sIII4s",b"glTF",2,28+len(meta)+len(self.binary),len(meta),b"JSON")
        DEST.write_bytes(data+meta+pack("<I4s",len(self.binary),b"BIN\0")+self.binary)
        print(DEST.name, DEST.stat().st_size, "bytes",sum(map(len,tris.values()))//3,"triangles")


if __name__ == "__main__":
    frame()
    gesture()
    Glb().bake()
