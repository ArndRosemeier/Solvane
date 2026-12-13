"""Player-scale lineup of the dungeon fittings (issue #373), beside a 1.8 m stand-in.

    <python with bpy 4.5> -I lineup.py -- ../../game/assets/props/dungeon/*.glb

Writes lineup.png here (Cycles, CPU, ~25 s). Whole models only; the reliquary stands on the altar.
"""
import bpy, math, os, sys
bpy.ops.wm.read_factory_settings(use_empty=True)
files = sys.argv[sys.argv.index('--')+1:]
x = 0.0
order = ['cell_door','portcullis','wall_grille','altar','reliquary','chest.','floor_grate.']
altar_x = 0
def key(f):
    for i,o in enumerate(order):
        if o in f.split('/')[-1]: return i
    return 99
files = sorted([f for f in files if not any(s in f for s in ('_base','_lid','_slab','_grate.'))], key=key)
gap = 0.4
for f in files:
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=f)
    new = [o for o in bpy.data.objects if o not in before and o.type=='MESH']
    w = max(o.dimensions.x for o in new)
    for o in new: o.location.x = x + w/2
    if 'altar' in f: altar_x = x + w/2
    if 'reliquary' in f:
        for o in new: o.location.x = altar_x; o.location.z = 0.98; o.location.x = altar_x + 0.33; o.location.y = 0.12
        continue
    x += w + gap
# a 1.8 m player stand-in: capsule
bpy.ops.mesh.primitive_cylinder_add(radius=0.25, depth=1.8, location=(-0.6, 0, 0.9))
bpy.ops.mesh.primitive_plane_add(size=40, location=(x/2, 0, 0))
mat = bpy.data.materials.new('floor'); mat.diffuse_color=(0.35,0.33,0.3,1)
bpy.context.object.data.materials.append(mat)
cam = bpy.data.cameras.new('c'); co = bpy.data.objects.new('c', cam); bpy.context.scene.collection.objects.link(co)
co.location = (x/2 - 0.5, -9.5, 3.4); co.rotation_euler = (math.radians(77), 0, 0); cam.lens = 28
bpy.context.scene.camera = co
sun = bpy.data.lights.new('s','SUN'); sun.energy=3; so=bpy.data.objects.new('s',sun); so.rotation_euler=(math.radians(50),math.radians(10),math.radians(-30)); bpy.context.scene.collection.objects.link(so)
w = bpy.data.worlds.new('w'); w.color=(0.25,0.27,0.3); bpy.context.scene.world=w
sc = bpy.context.scene; sc.render.engine='CYCLES'; sc.cycles.samples=24; sc.cycles.device='CPU'
sc.render.resolution_x=1800; sc.render.resolution_y=640; sc.render.filepath=os.path.join(os.path.dirname(os.path.abspath(__file__)), 'lineup.png')
bpy.ops.render.render(write_still=True)
