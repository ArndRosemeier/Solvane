"""Reduce posed triangles and bake contact shadows into a plain static GLB."""
import math
from pathlib import Path

import bmesh
import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree
from exports import Writer


def carve(vertices, faces, limit):
    mesh = bpy.data.meshes.new("carving")
    mesh.from_pydata(vertices.tolist(), [], faces.tolist())
    # Close coincident UV seams before collapse. Keep separate components
    # (especially eyes and layered garments) independent.
    bm = bmesh.new()
    bm.from_mesh(mesh)
    bmesh.ops.remove_doubles(bm, verts=list(bm.verts), dist=0.00001)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new("carving", mesh)
    bpy.context.collection.objects.link(obj)
    try:
        if len(mesh.polygons) > limit:
            mod = obj.modifiers.new("Planes", 'DECIMATE')
            mod.ratio = limit / len(mesh.polygons)
            mod.use_collapse_triangulate = True
        evaluated = obj.evaluated_get(bpy.context.evaluated_depsgraph_get())
        result = evaluated.data
        return (np.array([v.co[:] for v in result.vertices]),
                np.array([t.vertices[:] for t in result.loop_triangles]))
    finally:
        bpy.data.objects.remove(obj, do_unlink=True)
        bpy.data.meshes.remove(mesh)


def shade(points, triangles):
    # Recompute after nonuniform scaling. Remove any loose vertices left
    # by the collapse before deriving the pedestal plane.
    a, b, c = points[triangles].transpose(1, 0, 2)
    cross = np.cross(b - a, c - a)
    good = np.linalg.norm(cross, axis=1) > 1e-12
    normals = np.zeros_like(points)
    for i in range(3):
        np.add.at(normals, triangles[good, i], cross[good])
    ids, inverse = np.unique(triangles[good].ravel(), return_inverse=True)
    normals = normals[ids]
    lengths = np.linalg.norm(normals, axis=1)
    normals[lengths == 0] = [0, 1, 0]
    return ids, inverse.reshape(-1, 3), normals / np.linalg.norm(normals, axis=1)[:, None]


def occlusion(points, faces, normals, height):
    tree = BVHTree.FromPolygons(points.tolist(), faces.tolist(), all_triangles=True)
    rays = []
    for i in range(32):
        y = (i + .5) / 16 - 1
        radius = math.sqrt(1 - y * y)
        angle = i * 2.39996323
        rays.append(Vector((radius * math.cos(angle), y, radius * math.sin(angle))))
    factors = []
    reach = height * .105
    for p, n in zip(points, normals):
        n = Vector(n)
        origin = Vector(p) + n * (height * .00045)
        total = covered = 0.
        for ray in rays:
            weight = n.dot(ray)
            if weight <= 0.:
                continue
            total += weight
            hit = tree.ray_cast(origin, ray, reach)[3]
            if hit is not None:
                covered += weight * (1 - hit / reach)
        factors.append(1 - .84 * covered / total)
    return np.array(factors)[:, None]


def write_glb(path: Path, points, normals, colours, triangles):
    """One indexed primitive. No rig, textures, animation or material splits."""
    doc = dict(asset=dict(version='2.0'), scene=0, scenes=[dict(nodes=[0])], nodes=[dict(mesh=0)],
               materials=[dict(pbrMetallicRoughness=dict(metallicFactor=0, roughnessFactor=.9))],
               accessors=[], bufferViews=[], buffers=[{}])
    writer = Writer(doc, b'')

    def packed(values, kind, component, **extra):
        view = writer.view(values.tobytes())
        doc['accessors'].append(dict(bufferView=view, count=len(values), type=kind,
                                     componentType=component, **extra))
        return len(doc['accessors']) - 1

    rgba = np.column_stack((colours, np.ones(len(points))))
    attributes = dict(POSITION=writer.accessor(points), NORMAL=writer.accessor(normals),
                      COLOR_0=packed(np.rint(rgba * 255).astype('u1'), 'VEC4', 5121, normalized=True))
    indices = triangles.ravel()
    index = (writer.accessor(indices) if len(points) < 65536
             else packed(indices.astype('<u4'), 'SCALAR', 5125))
    doc['meshes'] = [dict(primitives=[dict(attributes=attributes, indices=index, material=0)])]
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(writer.finish())
