"""A MetaHuman (UE FBX export) -> one glTF our Engine loads.

    <python with bpy> calibration/tools/metahuman_convert.py <raw export dir> <out.glb>

The raw export comes from UE 5.8 on the MetaHuman PC (mh_build_export.py): meshes/, hair_cards/,
textures/, _actor_material_params.json, as kept in the private
PrivateAssets repo under metahuman/raw/<name>_medium.
Everything it writes is Epic Games MetaHuman content (see calibration/assets/ATTRIBUTION.md).

One skeleton of 55 joints (MetaHuman helper and face joints folded into their main bones),
face, body, clothes, hair cards on the head, materials from the baked maps, and the
character.glb clips (idle, walk, jog, ...) retargeted onto it.
"""
import bpy, math, os, sys
import numpy as np
from mathutils import Matrix, Quaternion, Vector
from PIL import Image

R = sys.argv[-2].rstrip("/") + "/"          # the raw export folder (INDEX.md, meshes/, hair_cards/, textures/)
OUT = sys.argv[-1]                          # the .glb to write
T = R + "textures/"
W = "/tmp/mhw/tex_" + os.path.basename(OUT)[:-4] + "/"
import glob, json
os.makedirs(W, exist_ok=True)
bpy.ops.wm.read_factory_settings(use_empty=True)

def imp(path):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.fbx(filepath=R + path)
    return [o for o in bpy.data.objects if o not in before]

def one(pattern):
    hits = sorted(glob.glob(R + pattern)); assert hits, pattern; return os.path.relpath(hits[0], R)
FACE_FBX = one("meshes/SKM_*FaceMesh.fbx")
body_objs = imp(one("meshes/SKM_*BodyMesh.fbx"))
face_objs = imp(FACE_FBX)
cloth_objs = imp(one("meshes/*Outfit*.fbx"))
grooms = {}      # kind (Hair, Eyebrows, Mustache, Goatee, Beard...) -> mesh
ATLAS = {}       # kind -> atlas name prefix
import re as _re
for path in sorted(glob.glob(R + "hair_cards/*_Group*_LOD0.fbx")):
    stem = os.path.basename(path).split("_Card")[0]
    kind = stem.split("_")[0]
    grp = int(_re.search(r"_Group(\d+)_", path).group(1))
    key = kind if grp == 0 else f"{kind}{grp}"
    grooms[key] = [o for o in imp(os.path.relpath(path, R)) if o.type == 'MESH'][0]
    ATLAS[key] = stem
print("grooms", ATLAS)

arm = [o for o in body_objs if o.type == 'ARMATURE'][0]
body = [o for o in body_objs if o.name.endswith("_LOD0")][0]
face = [o for o in face_objs if o.type == 'MESH' and o.name.endswith("_LOD0")][0]
cloth = [o for o in cloth_objs if o.type == 'MESH' and o.name.endswith("_LOD0")][0]
keep_meshes = {body, face, cloth, *grooms.values()}

# drop other LODs, then bake the cm->m scale of the FBX roots into the data
for o in list(bpy.data.objects):
    if o.type == 'MESH' and o not in keep_meshes:
        bpy.data.objects.remove(o)
def apply_world(o):
    mw = o.matrix_world.copy(); o.parent = None; o.matrix_world = mw
    bpy.ops.object.select_all(action='DESELECT'); o.select_set(True); bpy.context.view_layer.objects.active = o
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
for m in keep_meshes:
    apply_world(m)
apply_world(arm)
for o in list(bpy.data.objects):
    if o.type in ('EMPTY', 'ARMATURE') and o is not arm:
        bpy.data.objects.remove(o)
arm.name = os.path.basename(R.rstrip("/")).split("_")[0].capitalize()

# --- one 55-joint skeleton ------------------------------------------------------------
FINGERS = ["thumb", "index", "middle", "ring", "pinky"]
KEEP = {"pelvis", "spine_01", "spine_02", "spine_03", "spine_04", "spine_05", "neck_01", "neck_02", "head"}
for s in "lr":
    KEEP |= {f"{n}_{s}" for n in ("clavicle", "upperarm", "lowerarm", "hand", "thigh", "calf", "foot", "ball")}
    KEEP |= {f"{f}_{i:02d}_{s}" for f in FINGERS for i in (1, 2, 3)}
parent_of = {b.name: (b.parent.name if b.parent else None) for b in arm.data.bones}
# the face skeleton has more bones (FACIAL_*, its own helpers): learn their parents too
FACE_PARENTS = {}
bpy.ops.import_scene.fbx(filepath=R + FACE_FBX)
for o in list(bpy.data.objects):
    if o.type == 'ARMATURE' and o is not arm:
        FACE_PARENTS = {b.name: (b.parent.name if b.parent else None) for b in o.data.bones}
for o in list(bpy.data.objects):
    if o not in keep_meshes and o is not arm:
        bpy.data.objects.remove(o)
parent_of.update({k: v for k, v in FACE_PARENTS.items() if k not in parent_of})
def kept(name):
    while name and name not in KEEP:
        name = parent_of.get(name)
    return name or "pelvis"

def fold_groups(o):
    """Move every vertex group's weights onto its nearest kept ancestor."""
    nv = len(o.data.vertices)
    acc = {}
    for g in o.vertex_groups:
        acc.setdefault(kept(g.name), np.zeros(nv))
    idx = {g.index: kept(g.name) for g in o.vertex_groups}
    for v in o.data.vertices:
        for ge in v.groups:
            acc[idx[ge.group]][v.index] += ge.weight
    o.vertex_groups.clear()
    for name, w in acc.items():
        g = o.vertex_groups.new(name=name)
        for i in np.nonzero(w > 1e-4)[0]:
            g.add([int(i)], float(min(w[i], 1.0)), 'REPLACE')

def bind(o, groups=True):
    if groups:
        fold_groups(o)
    for md in list(o.modifiers):
        if md.type == 'ARMATURE':
            o.modifiers.remove(md)
    md = o.modifiers.new("Armature", 'ARMATURE'); md.object = arm
    o.parent = arm
for o in (body, face, cloth):
    bind(o)
for o in grooms.values():
    o.vertex_groups.clear(); g = o.vertex_groups.new(name="head"); g.add(list(range(len(o.data.vertices))), 1.0, 'REPLACE')
    bind(o, groups=False)

bpy.ops.object.select_all(action='DESELECT'); bpy.context.view_layer.objects.active = arm; arm.select_set(True)
bpy.ops.object.mode_set(mode='EDIT')
for eb in list(arm.data.edit_bones):
    if eb.name not in KEEP:
        arm.data.edit_bones.remove(eb)
bpy.ops.object.mode_set(mode='OBJECT')
print("joints", len(arm.data.bones))

# --- face: drop the translucent eye shell and tear line ------------------------------------
import bmesh
bm = bmesh.new(); bm.from_mesh(face.data)
# The FBX slot names do not match the polygons' slots, so tell the parts apart by where they sit:
# the skin is the biggest, an eye is a small ball off the middle, the lashes reach furthest forward
# of what spans both eyes (the eye shell and tear line, which are dropped), the teeth sit lowest.
slots = {}
for p in face.data.polygons:
    slots.setdefault(p.material_index, []).append(np.array(p.center))
info = {i: (len(c), np.mean(c, 0), np.min(c, 0), np.max(c, 0)) for i, c in slots.items()}
FACE_SLOTS = {}
skin_i = max(info, key=lambda i: info[i][0]); FACE_SLOTS[skin_i] = "skin"
rest = [i for i in info if i != skin_i]
eyes = [i for i in rest if info[i][3][0] - info[i][2][0] < 0.05 and abs(info[i][1][0]) > 0.015]
for i in eyes:
    FACE_SLOTS[i] = "eye_l" if info[i][1][0] > 0 else "eye_r"
eye_z = np.mean([info[i][1][2] for i in eyes])
rest = [i for i in rest if i not in eyes]
teeth = [i for i in rest if info[i][1][2] < eye_z - 0.03]
if teeth: FACE_SLOTS[max(teeth, key=lambda i: info[i][0])] = "teeth"
spans = [i for i in rest if i not in teeth]
if spans: FACE_SLOTS[min(spans, key=lambda i: info[i][2][1])] = "lashes"
drop = {i for i in info if i not in FACE_SLOTS}
print("face slots", {i: (FACE_SLOTS.get(i, "drop"), info[i][0]) for i in info})
bmesh.ops.delete(bm, geom=[f for f in bm.faces if f.material_index in drop], context='FACES')
bm.to_mesh(face.data); bm.free()

# --- textures ----------------------------------------------------------------------------
def rgba(n): return np.array(Image.open(T + n + ".png").convert("RGBA")).astype(np.float32) / 255
def save(a, name, fmt="JPEG"):
    a = (np.clip(a, 0, 1) * 255).astype(np.uint8)
    p = W + name + (".jpg" if fmt == "JPEG" else ".png")
    Image.fromarray(a).save(p, quality=92) if fmt == "JPEG" else Image.fromarray(a).save(p)
    return p
def normal_gl(n):
    """UE (DirectX) normal map -> glTF (OpenGL): flip green, rebuild blue."""
    a = rgba(n)[..., :3]; x = a[..., 0] * 2 - 1; y = -(a[..., 1] * 2 - 1)
    z = np.sqrt(np.clip(1 - x * x - y * y, 0, 1))
    return save(np.stack([x, y, z], -1) * 0.5 + 0.5, n + "_gl")
def mr_from_srmf(n, scale=1.0, cav=None):
    a = rgba(n); rough = np.clip(a[..., 1] * scale, 0.05, 1)
    occ = np.ones_like(rough)
    return save(np.stack([occ, rough, np.zeros_like(rough)], -1), n + "_mr")
def bc(n, size=None):
    im = Image.open(T + n + ".png").convert("RGB")
    if size: im = im.resize((size, size), Image.LANCZOS)
    p = W + n + ".jpg"; im.save(p, quality=92); return p

def eye(side):
    s = rgba(f"T_EyeSclera{side}_BC")[..., :3]; i = rgba(f"T_EyeIris{side}_BC")[..., :3]
    h, w, _ = s.shape; yy, xx = np.mgrid[:h, :w]
    r = np.hypot(xx - w / 2 + 0.5, yy - h / 2 + 0.5) / w
    RI = 0.16
    u = np.clip((xx - w / 2) / w / RI * 0.5 + 0.5, 0, 1) * (w - 1); v = np.clip((yy - h / 2) / h / RI * 0.5 + 0.5, 0, 1) * (h - 1)
    iris = i[v.astype(int), u.astype(int)]
    g = iris.mean(-1, keepdims=True); iris = (g + (iris - g) * 0.7) * 0.85   # UE darkens the iris under the cornea
    t = np.clip((RI - r) / 0.012, 0, 1)[..., None]                       # soft edge
    ring = np.clip(1 - np.abs(r - RI * 0.97) / 0.012, 0, 1)[..., None]   # dark limbal ring
    out = s * (1 - t) + iris * t
    out *= 1 - 0.45 * ring
    return save(out, f"eye_{side}")

PARAMS = json.load(open(R + "_actor_material_params.json"))
def groom_params(kind):
    key = {"Goatee": "Beard"}.get(kind, kind)
    for k in (key, kind, "Beard", "Hair"):
        for m in PARAMS.get(k, {}).get("materials", []):
            sc = m.get("scalars", {})
            mel = sc.get("hairMelanin") or sc.get("HairMelanin")
            if mel:
                return mel, sc.get("hairRedness") or sc.get("HairRedness") or 0.0, sc.get("WhiteAmount", 0.0)
    return 0.5, 0.2, 0.0
def melanin_rgb(mel, red):
    """Rough sRGB-ish albedo (linear 0..1) of a hair with this melanin and redness."""
    light = np.array([0.62, 0.48, 0.32]); dark = np.array([0.035, 0.028, 0.024])
    t = mel ** 0.7
    c = light * (1 - t) + dark * t
    return c * np.array([1 + 0.6 * red, 1 + 0.1 * red, 1 - 0.3 * red])
def hair_tex(groom, mel, red, white):
    a = rgba(f"{groom}_CardsAtlas_Attribute")
    cov, seed = a[..., 0], a[..., 2]
    brown = melanin_rgb(mel, red); grey = np.array([0.62, 0.60, 0.58])
    rnd = np.clip((seed - (1 - white)) / 0.05, 0, 1)[..., None]
    col = brown * (0.8 + 0.4 * a[..., 1:2]) * (1 - rnd) + grey * rnd
    alpha = np.clip(cov * (3.0 if "Eyebrows" in groom else 1.8), 0, 1)
    return save(np.concatenate([col, alpha[..., None]], -1), groom + "_cards", "PNG")

def mat(name, base=None, color=None, normal=None, mr=None, rough=0.6, alpha=None, double=False):
    m = bpy.data.materials.new(name); m.use_nodes = True; nt = m.node_tree
    p = nt.nodes["Principled BSDF"]
    def tex(path, noncolor=False):
        n = nt.nodes.new("ShaderNodeTexImage"); n.image = bpy.data.images.load(path)
        if noncolor: n.image.colorspace_settings.name = "Non-Color"
        return n
    if base:
        t = tex(base); nt.links.new(t.outputs["Color"], p.inputs["Base Color"])
        if alpha:
            gt = nt.nodes.new("ShaderNodeMath"); gt.operation = 'GREATER_THAN'; gt.inputs[1].default_value = alpha
            nt.links.new(t.outputs["Alpha"], gt.inputs[0]); nt.links.new(gt.outputs[0], p.inputs["Alpha"])
    elif color:
        p.inputs["Base Color"].default_value = (*color, 1)
    if normal:
        t = tex(normal, True); nm = nt.nodes.new("ShaderNodeNormalMap")
        nt.links.new(t.outputs["Color"], nm.inputs["Color"]); nt.links.new(nm.outputs["Normal"], p.inputs["Normal"])
    if mr:
        t = tex(mr, True); sp = nt.nodes.new("ShaderNodeSeparateColor")
        nt.links.new(t.outputs["Color"], sp.inputs["Color"])
        nt.links.new(sp.outputs["Green"], p.inputs["Roughness"]); nt.links.new(sp.outputs["Blue"], p.inputs["Metallic"])
    else:
        p.inputs["Roughness"].default_value = rough
    p.inputs["Metallic"].default_value = 0.0
    if alpha:
        m.blend_method = 'CLIP' if hasattr(m, "blend_method") else None
        try: m.surface_render_method = 'DITHERED'
        except Exception: pass
        m["gltf_alpha_cutoff"] = alpha
    m.use_backface_culling = not double
    return m

skin_face = mat("skin_face", bc("T_Head_LOD3_BC"), normal=normal_gl("T_Head_LOD3_N"), mr=mr_from_srmf("T_Head_LOD3_SRMF", 1.06))
skin_body = mat("skin_body", bc("T_Body_BC", 4096), normal=normal_gl("T_Body_N"), mr=mr_from_srmf("T_Body_SRMF", 1.06))
teeth = mat("teeth", bc("T_Teeth_BC"), normal=normal_gl("T_Teeth_N"), rough=0.2)
eyeL = mat("eye_l", eye("L"), rough=0.12); eyeR = mat("eye_r", eye("R"), rough=0.12)
lash_a = rgba(os.path.basename(sorted(glob.glob(T + "T_Eyelashes_*_Coverage.png"))[0])[:-4])[..., 0]
lashes = mat("eyelashes", save(np.concatenate([np.full(lash_a.shape + (3,), 0.06), np.clip(lash_a * 2, 0, 1)[..., None]], -1), "lashes", "PNG"), alpha=0.3, double=True, rough=0.5)
SHAPE = os.path.basename(sorted(glob.glob(T + "DG_bodyShape*_Shirt_AO.png"))[0]).split("_")[1]
def cloth_tex(part):
    ao = rgba(f"DG_{SHAPE}_{part}_AO")[..., :1]
    return save(np.repeat(0.50 * (0.35 + 0.65 * ao), 3, -1), f"cloth_{part}")
shirt = mat("shirt", cloth_tex("Shirt"), normal=normal_gl(f"DG_{SHAPE}_Shirt_Normal"), rough=0.85, double=True)
shorts = mat("shorts", cloth_tex("Short"), normal=normal_gl(f"DG_{SHAPE}_Short_Normal"), rough=0.85, double=True)

def set_mats(o, pick):
    old = [m.name for m in o.data.materials]
    new = [pick(n) for n in old]
    for i, m in enumerate(new):
        o.data.materials[i] = m
set_mats(body, lambda n: skin_body)
face_by = {"skin": skin_face, "teeth": teeth, "eye_l": eyeL, "eye_r": eyeR, "lashes": lashes}
for i in range(len(face.data.materials)):
    face.data.materials[i] = face_by[FACE_SLOTS.get(i, "skin")]
set_mats(cloth, lambda n: shirt if "Shirt" in n else shorts)
for g, o in grooms.items():
    mel, red, white = groom_params(_re.sub(r"\d+$", "", g))
    m = mat("hair_" + g.lower(), hair_tex(ATLAS[g], mel, red, white), alpha=0.35, double=True, rough=0.5)
    o.data.materials.clear(); o.data.materials.append(m); o.name = "hair_" + g.lower()
body.name, face.name, cloth.name = "body", "face", "clothes"

# --- clips: retarget character.glb's onto this skeleton -----------------------------------
before = set(bpy.data.objects); acts_before = set(bpy.data.actions)
bpy.ops.import_scene.gltf(filepath=os.path.join(os.path.dirname(os.path.abspath(__file__)), "../assets/character.glb"))
src_objs = [o for o in bpy.data.objects if o not in before]
src = [o for o in src_objs if o.type == 'ARMATURE'][0]
MAP = {"pelvis": "pelvis", "spine_01": "spine_01", "spine_03": "spine_02", "spine_05": "spine_03",
       "neck_01": "neck_01", "head": "head"}
for s in "lr":
    for n in ("clavicle", "upperarm", "lowerarm", "hand", "thigh", "calf", "foot", "ball"):
        MAP[f"{n}_{s}"] = f"{n}_{s}"
    for f in FINGERS:
        for i in (1, 2, 3):
            MAP[f"{f}_{i:02d}_{s}"] = f"{f}_{i:02d}_{s}"
order = []
def walk(b):
    order.append(b)
    for c in b.children: walk(c)
for b in arm.data.bones:
    if b.parent is None: walk(b)
SW = src.matrix_world
src_rest = {n: SW @ src.data.bones[n].matrix_local for n in set(MAP.values()) if n in src.data.bones}
k = arm.data.bones["pelvis"].head_local.z / src_rest["pelvis"].translation.z
actions = [a for a in bpy.data.actions if a not in acts_before]
print("source clips", [a.name for a in actions])
if not src.animation_data: src.animation_data_create()
if not arm.animation_data: arm.animation_data_create()
for pb in arm.pose.bones: pb.rotation_mode = 'QUATERNION'
made = []
for act in actions:
    src.animation_data.action = act
    f0, f1 = (int(round(x)) for x in act.frame_range)
    out = bpy.data.actions.new(act.name.split("|")[-1].replace("Armature", "").strip("_ ") or act.name)
    arm.animation_data.action = out
    for f in range(f0, f1 + 1):
        bpy.context.scene.frame_set(f)
        world = {}
        for b in order:
            pw = world[b.parent.name] if b.parent else Matrix.Identity(4)
            rest_local = (b.parent.matrix_local.inverted() @ b.matrix_local) if b.parent else b.matrix_local.copy()
            chain = pw @ rest_local
            sname = MAP.get(b.name)
            if sname and sname in src_rest:
                sw = SW @ src.pose.bones[sname].matrix
                d = (sw.to_quaternion() @ src_rest[sname].to_quaternion().inverted())
                rot = (d @ b.matrix_local.to_quaternion()).to_matrix().to_4x4()
                head = chain.translation
                if b.name == "pelvis":
                    head = b.head_local + (sw.translation - src_rest[sname].translation) * k
                M = Matrix.Translation(head) @ rot
            else:
                M = chain
            basis = chain.inverted() @ M
            world[b.name] = M
            pb = arm.pose.bones[b.name]
            pb.rotation_quaternion = basis.to_quaternion(); pb.keyframe_insert("rotation_quaternion", frame=f)
            if b.name == "pelvis":
                pb.location = basis.translation; pb.keyframe_insert("location", frame=f)
    made.append(out.name)
    out.use_fake_user = True
print("clips", made)
arm.animation_data.action = None
for pb in arm.pose.bones: pb.matrix_basis = Matrix.Identity(4)
for o in src_objs: bpy.data.objects.remove(o)
for a in actions: bpy.data.actions.remove(a)
for n in made: bpy.data.actions[n].name = n.rsplit(".", 1)[0]
bpy.context.scene.frame_set(0)

# --- export --------------------------------------------------------------------------------
bpy.ops.wm.save_as_mainfile(filepath=sys.argv[-1][:-4] + ".blend")
bpy.ops.object.select_all(action='SELECT')
bpy.ops.export_scene.gltf(filepath=OUT, export_format='GLB', export_animation_mode='ACTIONS',
                          export_image_format='AUTO', export_apply=False)
print("exported", OUT, os.path.getsize(OUT) // 1024, "KiB")
