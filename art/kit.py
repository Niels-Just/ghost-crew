"""Building blocks for the pictures: shapes, shading, light and camera, on top of Blender's Python.

Everything is rendered in greys; colour.py adds the ink blue. Lengths are in Blender units, x to the right,
y away from the camera and z up.
"""

import math

import bpy
from mathutils import Vector

# How light each material is, from black (0) to white (1).
TONES = dict(
    ink=0.0,
    bone=0.86,
    cloth=0.42,
    dark=0.13,
    wood=0.24,
    steel=0.5,
    brass=0.62,
    sail=0.8,
    white=0.95,
    glow=1,
    coral=0.42,
    teal=0.38,
    stripe=0.2,
    mid=0.5,
)

root = None  # parent of everything in the scene
materials = {}  # made so far in this scene
outline_width = 0  # 0 draws no outlines
cracks = 0  # how dark the hairline cracks in bone are, 0 to 1


# ---- the scene ----


def reset(crack_strength=0.8):
    """Start an empty scene."""
    global root, outline_width, cracks
    bpy.ops.wm.read_factory_settings(use_empty=True)
    materials.clear()
    scene = bpy.context.scene
    scene.render.engine = 'BLENDER_EEVEE'
    scene.eevee.use_raytracing = False
    scene.view_settings.view_transform = 'Standard'
    scene.world = bpy.data.worlds.new('world')
    root = bpy.data.objects.new('root', None)
    scene.collection.objects.link(root)
    outline_width = 0.034
    cracks = crack_strength


def set_outline(width):
    """Change the outline for the shapes made from now on; returns the old width."""
    global outline_width
    old, outline_width = outline_width, width
    return old


def light():
    """Soft light all round, a strong sun from the upper left and a faint one from behind."""
    world = bpy.context.scene.world
    world.use_nodes = True
    n = world.node_tree.nodes
    b = n.get('Background') or n.new('ShaderNodeBackground')
    if not n.get('World Output'):
        world.node_tree.links.new(b.outputs[0], n.new('ShaderNodeOutputWorld').inputs[0])
    b.inputs[0].default_value = (1, 1, 1, 1)
    b.inputs[1].default_value = 0.22
    sun(3.0, (48, 0, -42))
    sun(0.7, (70, 0, 120))


def sun(energy, degrees):
    l = bpy.data.lights.new('sun', 'SUN')
    l.energy = energy
    l.angle = 0.1
    o = bpy.data.objects.new('sun', l)
    o.rotation_euler = [math.radians(d) for d in degrees]
    bpy.context.scene.collection.objects.link(o)


def shot(file, width, height, scale, camera, aim):
    """Render the scene to a PNG file. `scale` is how many units fit along the picture's longer side."""
    scene = bpy.context.scene
    c = bpy.data.cameras.new('camera')
    o = bpy.data.objects.new('camera', c)
    scene.collection.objects.link(o)
    scene.camera = o
    o.location = camera
    o.rotation_euler = (Vector(aim) - Vector(camera)).to_track_quat('-Z', 'Y').to_euler()
    c.clip_end = 500
    c.type = 'ORTHO'
    c.ortho_scale = scale
    r = scene.render
    r.resolution_x = width
    r.resolution_y = height
    r.film_transparent = True
    scene.eevee.taa_render_samples = 48
    r.image_settings.file_format = 'PNG'
    r.image_settings.color_mode = 'RGBA'
    r.filepath = file
    bpy.ops.render.render(write_still=True)


# ---- shading ----


def _nodes(m):
    """An empty node tree for material `m`, with short names for adding nodes, links and arithmetic."""
    m.use_nodes = True
    nt = m.node_tree
    nt.nodes.clear()
    N = nt.nodes.new
    L = nt.links.new

    def op(o, a, b=0, c=None):
        n = N('ShaderNodeMath')
        n.operation = o
        for i, v in enumerate((a, b) + ((c,) if c is not None else ())):
            if isinstance(v, (int, float)):
                n.inputs[i].default_value = v
            else:
                L(v, n.inputs[i])
        return n.outputs[0]

    return nt, N, L, op


def mat(k, emit=0):
    """Painted look: light, half shadow and dark with a brushy edge, and a pale rim. `emit` ignores the light."""
    if (k, emit) in materials:
        return materials[k, emit]
    m = bpy.data.materials.new(k)
    materials[k, emit] = m
    nt, N, L, op = _nodes(m)
    v = TONES[k]
    e = N('ShaderNodeEmission')
    o = N('ShaderNodeOutputMaterial')
    L(e.outputs[0], o.inputs[0])
    if emit or k == 'ink':
        e.inputs[0].default_value = (v, v, v, 1)
        e.inputs[1].default_value = 1
        return m
    d = N('ShaderNodeBsdfDiffuse')
    d.inputs[0].default_value = (1, 1, 1, 1)
    q = N('ShaderNodeShaderToRGB')
    L(d.outputs[0], q.inputs[0])
    bw = N('ShaderNodeRGBToBW')
    L(q.outputs[0], bw.inputs[0])
    t = N('ShaderNodeTexCoord')
    ns = N('ShaderNodeTexNoise')
    ns.inputs['Scale'].default_value = 5
    ns.inputs['Detail'].default_value = 6
    L(t.outputs['Object'], ns.inputs[0])
    lit = op(
        'ADD', bw.outputs[0], op('MULTIPLY', op('SUBTRACT', ns.outputs[0], 0.5), 0.45)
    )  # brushy shadow edge
    x = op(
        'ADD',
        0.30,
        op(
            'ADD',
            op(
                'MULTIPLY',
                op('SMOOTH_MIN', op('MAXIMUM', op('MULTIPLY', op('SUBTRACT', lit, 0.30), 6), 0), 1, 0.1),
                0.36,
            ),
            op(
                'MULTIPLY',
                op('MINIMUM', op('MAXIMUM', op('MULTIPLY', op('SUBTRACT', lit, 0.72), 5), 0), 1),
                0.34,
            ),
        ),
    )
    lw = N('ShaderNodeLayerWeight')
    lw.inputs[0].default_value = 0.35
    rim = op('MULTIPLY', op('POWER', lw.outputs['Facing'], 2.5), 0.38)
    c = op('ADD', op('MULTIPLY', x, v), rim)
    if k in ('bone', 'sail', 'white'):  # hairline cracks, only in patches
        w = N('ShaderNodeVectorMath')
        w.operation = 'MULTIPLY_ADD'
        L(ns.outputs['Color'], w.inputs[0])
        w.inputs[1].default_value = (0.35,) * 3
        L(t.outputs['Object'], w.inputs[2])
        vo = N('ShaderNodeTexVoronoi')
        vo.feature = 'DISTANCE_TO_EDGE'
        vo.inputs['Scale'].default_value = 2.3
        L(w.outputs[0], vo.inputs[0])
        n2 = N('ShaderNodeTexNoise')
        n2.inputs['Scale'].default_value = 1.9
        L(t.outputs['Object'], n2.inputs[0])
        crack = op(
            'MULTIPLY',
            op(
                'LESS_THAN',
                vo.outputs[0],
                op('MULTIPLY', op('MAXIMUM', op('SUBTRACT', n2.outputs[0], 0.46), 0), 0.17),
            ),
            cracks if k == 'bone' else 0.0,
        )
        c = op('MULTIPLY', c, op('SUBTRACT', 1, crack))
    if k in ('wood', 'dark'):
        wv = N('ShaderNodeTexNoise')
        mp = N('ShaderNodeMapping')
        mp.inputs['Scale'].default_value = (1.2, 8, 16)
        L(t.outputs['Object'], mp.inputs[0])
        L(mp.outputs[0], wv.inputs[0])
        wv.inputs['Detail'].default_value = 7
        c = op('MULTIPLY', c, op('ADD', 0.55, op('MULTIPLY', wv.outputs[0], 0.9)))
    cb = N('ShaderNodeCombineColor')
    [L(c, cb.inputs[i]) for i in range(3)]
    L(cb.outputs[0], e.inputs[0])
    return m


def spectre(kind):
    """See-through light that shows form only at its edges. `kind`: s_line, s_hull or s_sail."""
    if kind in materials:
        return materials[kind]
    m = bpy.data.materials.new(kind)
    materials[kind] = m
    nt, N, L, op = _nodes(m)
    m.surface_render_method = 'BLENDED'
    m.use_transparency_overlap = True
    t = N('ShaderNodeTexCoord')
    lw = N('ShaderNodeLayerWeight')
    lw.inputs[0].default_value = 0.4
    rim = op('POWER', lw.outputs['Facing'], 1.8)
    ns = N('ShaderNodeTexNoise')
    ns.inputs['Scale'].default_value = 1.4
    ns.inputs['Detail'].default_value = 7
    L(t.outputs['Object'], ns.inputs[0])
    val = 0.9
    if kind == 's_line':
        a = op('ADD', 0.85, 0)
        val = 1
    elif kind == 's_hull':
        s = N('ShaderNodeSeparateXYZ')
        L(t.outputs['Object'], s.inputs[0])
        fr = op('FRACT', op('ADD', op('MULTIPLY', s.outputs[2], 7), op('MULTIPLY', ns.outputs[0], 0.35)))
        a = op(
            'ADD',
            op('ADD', op('MULTIPLY', ns.outputs[0], 0.34), op('MULTIPLY', rim, 0.55)),
            op('MULTIPLY', op('LESS_THAN', fr, 0.10), 0.30),
        )
        val = 0.55
        a = op(
            'MULTIPLY',
            a,
            op('MINIMUM', op('MAXIMUM', op('MULTIPLY', op('ADD', s.outputs[2], 1.25), 1.3), 0), 1),
        )  # keel melts into mist
    else:  # cloth: uv.y runs down the sail; holes and rags grow toward the foot, and their edges burn
        s = N('ShaderNodeSeparateXYZ')
        L(t.outputs['UV'], s.inputs[0])
        rag = N('ShaderNodeTexNoise')
        rag.inputs['Detail'].default_value = 9
        rag.inputs['Roughness'].default_value = 0.62
        mp = N('ShaderNodeMapping')
        mp.inputs['Scale'].default_value = (9, 2.6, 1)
        oi = N('ShaderNodeObjectInfo')
        cv = N('ShaderNodeCombineXYZ')
        [L(op('MULTIPLY', oi.outputs['Random'], 40), cv.inputs[i]) for i in range(2)]
        L(cv.outputs[0], mp.inputs[1])
        L(t.outputs['UV'], mp.inputs[0])
        L(mp.outputs[0], rag.inputs[0])
        keep = op(
            'SUBTRACT',
            op('SUBTRACT', rag.outputs[0], 0.24),
            op('MULTIPLY', op('POWER', s.outputs[1], 3.2), 0.38),
        )
        on = op('GREATER_THAN', keep, 0)
        burn = op('MULTIPLY', op('LESS_THAN', keep, 0.022), 0.75)
        fold = op(
            'MULTIPLY',
            op(
                'ADD',
                op('SINE', op('ADD', op('MULTIPLY', s.outputs[0], 34), op('MULTIPLY', ns.outputs[0], 9))),
                1,
            ),
            0.09,
        )
        seam = op('MULTIPLY', op('LESS_THAN', op('FRACT', op('MULTIPLY', s.outputs[0], 6)), 0.035), 0.22)
        a = op(
            'MULTIPLY',
            on,
            op(
                'ADD',
                op('ADD', op('ADD', 0.17, op('MULTIPLY', ns.outputs[0], 0.36)), op('ADD', fold, seam)),
                op('ADD', burn, op('MULTIPLY', rim, 0.35)),
            ),
        )
    e = N('ShaderNodeEmission')
    e.inputs[0].default_value = (val,) * 3 + (1,)
    tr = N('ShaderNodeBsdfTransparent')
    mx = N('ShaderNodeMixShader')
    L(op('MINIMUM', a, 1), mx.inputs[0])
    L(tr.outputs[0], mx.inputs[1])
    L(e.outputs[0], mx.inputs[2])
    o = N('ShaderNodeOutputMaterial')
    L(mx.outputs[0], o.inputs[0])
    return m


def haunt(o, kind):
    """Turn a finished shape into a spectre."""
    o.data.materials.clear()
    o.data.materials.append(spectre(kind))
    for m in list(o.modifiers):
        if m.type == 'SOLIDIFY':
            o.modifiers.remove(m)
    return o


def outline():
    if 'outline' in materials:
        return materials['outline']
    m = mat('ink', 1)
    m = m.copy()
    m.use_backface_culling = True
    m.use_backface_culling_shadow = True
    materials['outline'] = m
    return m


# ---- shapes; `k` is the material, `par` the group it belongs to ----


def fin(o, k, bevel=0, par=None, emit=0, smooth=True):
    """Finish a shape: material `k`, rounded edges, a dark outline and its parent."""
    bpy.context.view_layer.objects.active = o
    o.data.materials.clear()
    o.data.materials.append(mat(k, emit))
    o.data.materials.append(outline())
    for p in o.data.polygons:
        p.material_index = 0
        p.use_smooth = smooth
    if bevel:
        b = o.modifiers.new('b', 'BEVEL')
        b.width = bevel
        b.segments = 3
        b.limit_method = 'ANGLE'
    if outline_width:
        s = o.modifiers.new('o', 'SOLIDIFY')
        s.thickness = outline_width
        s.offset = 1
        s.use_flip_normals = True
        s.material_offset = 1
        s.use_rim = False
    o.parent = par or root
    return o


def group(x=0, y=0, z=0, s=1, rot=(0, 0, 0), par=None):
    """An invisible handle that moves, scales and turns everything attached to it."""
    e = bpy.data.objects.new('g', None)
    bpy.context.scene.collection.objects.link(e)
    e.location = (x, y, z)
    e.scale = (s,) * 3
    e.rotation_euler = rot
    e.parent = par or root
    return e


def mesh(v, f, k, **kw):
    m = bpy.data.meshes.new('m')
    m.from_pydata(v, [], f)
    m.validate()
    o = bpy.data.objects.new('m', m)
    bpy.context.scene.collection.objects.link(o)
    bpy.ops.object.select_all(action='DESELECT')
    o.select_set(True)
    bpy.context.view_layer.objects.active = o
    bpy.ops.object.mode_set(mode='EDIT')
    bpy.ops.mesh.select_all(action='SELECT')
    bpy.ops.mesh.normals_make_consistent(inside=False)
    bpy.ops.object.mode_set(mode='OBJECT')
    return fin(o, k, **kw)


def box(x, y, z, sx, sy, sz, k, bevel=0.06, rot=(0, 0, 0), **kw):
    bpy.ops.mesh.primitive_cube_add(size=1, location=(x, y, z), rotation=rot)
    o = bpy.context.object
    o.scale = (sx, sy, sz)
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    return fin(o, k, bevel=bevel, smooth=False, **kw)


def ball(x, y, z, r, k, s=(1, 1, 1), **kw):
    bpy.ops.mesh.primitive_uv_sphere_add(radius=r, location=(x, y, z), segments=32, ring_count=20)
    o = bpy.context.object
    o.scale = s
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    return fin(o, k, **kw)


def ring(x, y, z, R, r, k, rot=(math.pi / 2, 0, 0), **kw):
    bpy.ops.mesh.primitive_torus_add(
        location=(x, y, z), rotation=rot, major_radius=R, minor_radius=r, major_segments=48, minor_segments=12
    )
    return fin(bpy.context.object, k, **kw)


def lathe(prof, k, loc=(0, 0, 0), rot=(0, 0, 0), n=40, **kw):
    """A turned shape, like a vase. `prof` lists (radius, z) from bottom to top."""
    v = []
    f = []
    for r, z in prof:
        v += [(r * math.cos(2 * math.pi * i / n), r * math.sin(2 * math.pi * i / n), z) for i in range(n)]
    for j in range(len(prof) - 1):
        f += [(j * n + i, j * n + (i + 1) % n, (j + 1) * n + (i + 1) % n, (j + 1) * n + i) for i in range(n)]
    f += [tuple(range(n))[::-1], tuple(range((len(prof) - 1) * n, len(prof) * n))]
    o = mesh(v, f, k, **kw)
    o.location = loc
    o.rotation_euler = rot
    return o


def poly(pts, y, d, k, bevel=0.03, **kw):
    """A flat shape cut out of a board; `pts` are (x, z), `d` is the thickness."""
    n = len(pts)
    v = [(x, y - d / 2, z) for x, z in pts] + [(x, y + d / 2, z) for x, z in pts]
    return mesh(
        v,
        [tuple(range(n)), tuple(range(n, 2 * n))[::-1]]
        + [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)],
        k,
        bevel=bevel,
        smooth=False,
        **kw,
    )


def tube(pts, r, k, taper=None, **kw):
    """A smooth tube through these points; `taper` scales the radius at each."""
    c = bpy.data.curves.new('c', 'CURVE')
    c.dimensions = '3D'
    c.bevel_depth = r
    c.bevel_resolution = 4
    c.use_fill_caps = True
    s = c.splines.new('NURBS')
    s.points.add(len(pts) - 1)
    s.use_endpoint_u = True
    s.order_u = 3
    for i, p in enumerate(pts):
        s.points[i].co = (*p, 1)
        s.points[i].radius = taper[i] if taper else 1
    o = bpy.data.objects.new('c', c)
    bpy.context.scene.collection.objects.link(o)
    bpy.ops.object.select_all(action='DESELECT')
    o.select_set(True)
    bpy.context.view_layer.objects.active = o
    bpy.ops.object.convert(target='MESH')
    return fin(bpy.context.object, k, **kw)


def sculpt(parts, cuts, p, k='bone', voxel=0.035, smooth=8):
    """Fuse rough shapes, melt the joins, then carve the cuts out of them."""
    old = set_outline(0)
    g = group()
    os_ = [f(g) for f in parts]
    cs = [f(g) for f in cuts]
    set_outline(old)
    bpy.context.view_layer.update()
    bpy.ops.object.select_all(action='DESELECT')
    for o in os_ + cs:
        w = o.matrix_world.copy()
        o.parent = None
        o.matrix_world = w
    for o in os_:
        o.select_set(True)
    a = os_[0]
    bpy.context.view_layer.objects.active = a
    bpy.ops.object.convert(target='MESH')
    bpy.ops.object.join()
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    r = a.modifiers.new('r', 'REMESH')
    r.mode = 'VOXEL'
    r.voxel_size = voxel
    sm = a.modifiers.new('s', 'SMOOTH')
    sm.factor = 0.5
    sm.iterations = smooth
    for c in cs:
        b = a.modifiers.new('b', 'BOOLEAN')
        b.operation = 'DIFFERENCE'
        b.object = c
        b.solver = 'EXACT'
        c.hide_render = True
        c.hide_viewport = True
    s2 = a.modifiers.new('s2', 'SMOOTH')
    s2.factor = 0.4
    s2.iterations = 2
    bpy.ops.object.select_all(action='DESELECT')
    a.select_set(True)
    bpy.context.view_layer.objects.active = a
    for m in list(a.modifiers):
        bpy.ops.object.modifier_apply(modifier=m.name)
    for c in cs:
        bpy.data.objects.remove(c)
    return fin(a, k, par=p)
