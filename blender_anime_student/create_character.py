"""
Procedural 3D modeling & sculpting script for Blender 5.3+
Creates a stylized anime schoolgirl character wearing:
- Sailor fuku (white long-sleeve blouse, navy sailor collar with white stripes, light blue ribbon)
- Dark navy pleated skirt
- White calf-high socks & black loafers
- Dark hair with bangs and two long braided pigtails
- Navy school bag held in her right hand

Run headless:
    blender -b --python create_character.py
"""

import math
import os
import bpy
import bmesh
from mathutils import Vector, Euler, Matrix

OUT_DIR = os.path.dirname(os.path.abspath(__file__))
BLEND_PATH = os.path.join(OUT_DIR, "anime_student.blend")


# ---------------------------------------------------------------------------
# Scene & Helper Utilities
# ---------------------------------------------------------------------------

def clear_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def get_or_create_collection(name, parent=None):
    if name in bpy.data.collections:
        return bpy.data.collections[name]
    col = bpy.data.collections.new(name)
    if parent is None:
        bpy.context.scene.collection.children.link(col)
    else:
        parent.children.link(col)
    return col


def link_to_collection(obj, col):
    for c in list(obj.users_collection):
        c.objects.unlink(obj)
    col.objects.link(obj)


def set_smooth(obj, subsurf_levels=0):
    if obj.type != 'MESH':
        return
    for poly in obj.data.polygons:
        poly.use_smooth = True
    if subsurf_levels > 0:
        mod = obj.modifiers.new(name="Subsurf", type='SUBSURF')
        mod.levels = subsurf_levels
        mod.render_levels = subsurf_levels


def make_material(name, base_color, roughness=0.5, metallic=0.0, specular=0.35, emission=None):
    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    nodes = mat.node_tree.nodes
    links = mat.node_tree.links
    nodes.clear()

    out = nodes.new(type='ShaderNodeOutputMaterial')
    out.location = (300, 0)

    bsdf = nodes.new(type='ShaderNodeBsdfPrincipled')
    bsdf.location = (0, 0)
    bsdf.inputs['Base Color'].default_value = (*base_color, 1.0)
    bsdf.inputs['Roughness'].default_value = roughness
    bsdf.inputs['Metallic'].default_value = metallic
    if 'Specular IOR Level' in bsdf.inputs:
        bsdf.inputs['Specular IOR Level'].default_value = specular
    if emission is not None and 'Emission Color' in bsdf.inputs:
        bsdf.inputs['Emission Color'].default_value = (*emission, 1.0)
        bsdf.inputs['Emission Strength'].default_value = 0.25

    links.new(bsdf.outputs['BSDF'], out.inputs['Surface'])
    return mat


def assign_material(obj, mat):
    if obj.data.materials:
        obj.data.materials[0] = mat
    else:
        obj.data.materials.append(mat)


def create_mesh_object(name, bm, col, mat=None, subsurf=1):
    mesh = bpy.data.meshes.new(name + "_mesh")
    bm.normal_update()
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    link_to_collection(obj, col)
    if mat:
        assign_material(obj, mat)
    set_smooth(obj, subsurf_levels=subsurf)
    return obj


def create_curve_tube(name, points, radii, col, mat=None, bevel_res=6, res_u=12):
    curve_data = bpy.data.curves.new(name + "_curve", type='CURVE')
    curve_data.dimensions = '3D'
    curve_data.resolution_u = res_u
    curve_data.bevel_depth = 1.0
    curve_data.bevel_resolution = bevel_res
    curve_data.use_fill_caps = True

    spline = curve_data.splines.new('NURBS')
    spline.points.add(len(points) - 1)
    for i, (pt, rad) in enumerate(zip(points, radii)):
        spline.points[i].co = (pt[0], pt[1], pt[2], 1.0)
        spline.points[i].radius = rad
    spline.use_endpoint_u = True
    spline.order_u = min(4, len(points))

    obj = bpy.data.objects.new(name, curve_data)
    link_to_collection(obj, col)
    if mat:
        assign_material(obj, mat)
    return obj


# ---------------------------------------------------------------------------
# Materials Palette
# ---------------------------------------------------------------------------

def build_materials():
    return {
        "skin": make_material("Skin_Anime", (0.93, 0.70, 0.58), roughness=0.58, specular=0.20),
        "blush": make_material("Skin_Blush", (0.92, 0.45, 0.45), roughness=0.75, specular=0.05),
        "hair": make_material("Hair_Dark", (0.022, 0.016, 0.015), roughness=0.32, specular=0.45),
        "hair_tie": make_material("Hair_Tie", (0.06, 0.10, 0.22), roughness=0.5),
        "eye_white": make_material("Eye_White", (0.98, 0.98, 0.99), roughness=0.18, specular=0.6),
        "eye_iris": make_material("Eye_Iris", (0.045, 0.030, 0.025), roughness=0.12, specular=0.8),
        "eye_highlight": make_material("Eye_Highlight", (1.0, 1.0, 1.0), roughness=0.05, emission=(1.0, 1.0, 1.0)),
        "mouth_inner": make_material("Mouth_Inner", (0.68, 0.18, 0.22), roughness=0.4),
        "teeth": make_material("Teeth_White", (0.97, 0.96, 0.94), roughness=0.25),
        "blouse": make_material("Uniform_Blouse_White", (0.92, 0.93, 0.96), roughness=0.72, specular=0.10),
        "collar_navy": make_material("Uniform_Navy", (0.025, 0.045, 0.11), roughness=0.68, specular=0.12),
        "stripe_white": make_material("Uniform_Stripe_White", (0.96, 0.97, 0.99), roughness=0.55),
        "ribbon_blue": make_material("Uniform_Ribbon_LightBlue", (0.30, 0.68, 0.92), roughness=0.48, specular=0.25),
        "skirt_navy": make_material("Uniform_Skirt_Navy", (0.020, 0.035, 0.085), roughness=0.70, specular=0.10),
        "socks_white": make_material("Socks_White", (0.94, 0.94, 0.96), roughness=0.75, specular=0.08),
        "shoe_black": make_material("Loafer_Black", (0.018, 0.018, 0.022), roughness=0.20, specular=0.75),
        "bag_navy": make_material("Bag_Navy", (0.035, 0.060, 0.14), roughness=0.55, specular=0.25),
        "metal": make_material("Metal_Silver", (0.75, 0.77, 0.80), roughness=0.25, metallic=0.85),
    }


# ---------------------------------------------------------------------------
# Head & Stylized Anime Face (Sculpted Profile)
# ---------------------------------------------------------------------------

def build_head_and_face(col, mats):
    # Head base: deformed UV sphere into cute anime head proportions
    # Head center around Z = 1.44, height ~ 0.22m
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=32, v_segments=24, radius=0.105)

    for v in bm.verts:
        x, y, z = v.co.x, v.co.y, v.co.z
        # Slightly narrow horizontally, slightly deeper front-to-back
        x *= 0.92
        y *= 0.96
        # Taper chin smoothly at the bottom front
        if z < 0.0:
            t = min(1.0, abs(z) / 0.105)
            x *= (1.0 - 0.34 * (t ** 1.6))
            if y < 0:  # front is -Y
                y *= (1.0 - 0.14 * (t ** 1.3))
                z -= 0.014 * (t ** 1.5)  # cute pointed chin
            else:
                y *= (1.0 - 0.25 * (t ** 1.4))
        # Subtle cheek fullness
        if -0.055 < z < -0.005 and y < -0.04:
            cheek_factor = math.exp(-((abs(x) - 0.048) ** 2) / 0.0008) * math.exp(-((z + 0.028) ** 2) / 0.0006)
            y -= 0.008 * cheek_factor
        # Subtle nose bridge & tip
        if -0.025 < z < 0.015 and y < -0.08 and abs(x) < 0.018:
            nose_f = math.exp(-(x ** 2) / 0.00009) * math.exp(-((z + 0.010) ** 2) / 0.00018)
            y -= 0.011 * nose_f
        # Slight eye socket indentation
        if -0.005 < z < 0.025 and y < -0.06 and 0.02 < abs(x) < 0.062:
            sock_f = math.exp(-((abs(x) - 0.038) ** 2) / 0.00025) * math.exp(-((z - 0.008) ** 2) / 0.0002)
            y += 0.005 * sock_f

        v.co = Vector((x, y, z))

    head = create_mesh_object("Head", bm, col, mats["skin"], subsurf=2)
    head.location = (0, 0, 1.445)
    head.rotation_euler = (math.radians(-3), 0, math.radians(3))

    # Ears
    for side in (-1, 1):
        bm_e = bmesh.new()
        bmesh.ops.create_uvsphere(bm_e, u_segments=14, v_segments=12, radius=0.018)
        for v in bm_e.verts:
            v.co.x *= 0.45
            v.co.z *= 1.35
            v.co.y *= 0.75
        ear = create_mesh_object(f"Ear_{'L' if side > 0 else 'R'}", bm_e, col, mats["skin"], subsurf=1)
        ear.parent = head
        ear.location = (side * 0.092, 0.006, -0.01)
        ear.rotation_euler = (0, math.radians(side * -12), math.radians(side * 18))

    # Stylized Anime Eyes (curved plaques + iris + highlights)
    for side in (-1, 1):
        ex = side * 0.036
        ey = -0.089
        ez = 0.006

        # Sclera (white of eye)
        bm_w = bmesh.new()
        bmesh.ops.create_uvsphere(bm_w, u_segments=20, v_segments=16, radius=0.019)
        for v in bm_w.verts:
            v.co.x *= 1.05
            v.co.y *= 0.35
            v.co.z *= 0.88
        sclera = create_mesh_object(f"Eye_Sclera_{'L' if side > 0 else 'R'}", bm_w, col, mats["eye_white"], subsurf=1)
        sclera.parent = head
        sclera.location = (ex, ey, ez)
        sclera.rotation_euler = (0, 0, math.radians(side * -14))

        # Iris
        bm_i = bmesh.new()
        bmesh.ops.create_uvsphere(bm_i, u_segments=20, v_segments=16, radius=0.0125)
        for v in bm_i.verts:
            v.co.x *= 0.92
            v.co.y *= 0.32
            v.co.z *= 1.05
        iris = create_mesh_object(f"Eye_Iris_{'L' if side > 0 else 'R'}", bm_i, col, mats["eye_iris"], subsurf=1)
        iris.parent = head
        iris.location = (ex, ey - 0.0035, ez)
        iris.rotation_euler = (0, 0, math.radians(side * -14))

        # Eye Highlights (2 cute anime catchlights)
        for hi_idx, (hx, hz, hr) in enumerate([(-0.004, 0.005, 0.0035), (0.004, -0.004, 0.002)]):
            bm_h = bmesh.new()
            bmesh.ops.create_uvsphere(bm_h, u_segments=10, v_segments=8, radius=hr)
            for v in bm_h.verts:
                v.co.y *= 0.3
            hl = create_mesh_object(f"Eye_HL_{side}_{hi_idx}", bm_h, col, mats["eye_highlight"], subsurf=0)
            hl.parent = head
            hl.location = (ex + hx, ey - 0.0068, ez + hz)

        # Upper Eyelash arch
        lash_pts = [
            (ex - side * 0.020, ey - 0.003, ez - 0.002),
            (ex - side * 0.010, ey - 0.007, ez + 0.013),
            (ex + side * 0.005, ey - 0.007, ez + 0.014),
            (ex + side * 0.020, ey - 0.002, ez + 0.002),
        ]
        lash = create_curve_tube(f"Eyelash_{'L' if side > 0 else 'R'}", lash_pts, [0.0018, 0.0028, 0.0028, 0.0015], col, mats["hair"])
        lash.parent = head

        # Eyebrow
        brow_pts = [
            (ex - side * 0.017, ey - 0.004, ez + 0.024),
            (ex, ey - 0.007, ez + 0.028),
            (ex + side * 0.017, ey - 0.003, ez + 0.025),
        ]
        brow = create_curve_tube(f"Eyebrow_{'L' if side > 0 else 'R'}", brow_pts, [0.0014, 0.0018, 0.0012], col, mats["hair"])
        brow.parent = head

        # Soft cheek blush
        bm_b = bmesh.new()
        bmesh.ops.create_uvsphere(bm_b, u_segments=14, v_segments=10, radius=0.014)
        for v in bm_b.verts:
            v.co.x *= 1.3
            v.co.y *= 0.22
            v.co.z *= 0.75
        blush = create_mesh_object(f"Blush_{'L' if side > 0 else 'R'}", bm_b, col, mats["blush"], subsurf=1)
        blush.parent = head
        blush.location = (side * 0.048, -0.077, -0.021)
        blush.rotation_euler = (0, 0, math.radians(side * -22))

    # Cheerful Anime Smile (open happy smile with upper teeth)
    bm_m = bmesh.new()
    bmesh.ops.create_uvsphere(bm_m, u_segments=18, v_segments=12, radius=0.018)
    for v in bm_m.verts:
        v.co.x *= 1.25
        v.co.y *= 0.3
        v.co.z *= 0.65
        if v.co.z > 0:
            v.co.z *= 0.45
    mouth = create_mesh_object("Mouth_Smile", bm_m, col, mats["mouth_inner"], subsurf=1)
    mouth.parent = head
    mouth.location = (0, -0.088, -0.048)

    bm_t = bmesh.new()
    bmesh.ops.create_cube(bm_t, size=0.022)
    for v in bm_t.verts:
        v.co.x *= 1.35
        v.co.y *= 0.25
        v.co.z *= 0.35
    teeth = create_mesh_object("Mouth_Teeth", bm_t, col, mats["teeth"], subsurf=1)
    teeth.parent = head
    teeth.location = (0, -0.090, -0.045)

    return head


# ---------------------------------------------------------------------------
# Hair: Cap, Bangs (Flequillo) & Two Long Braided Pigtails (Dos Trenzas)
# ---------------------------------------------------------------------------

def build_braid(name, start_pos, mid_pos, end_pos, col, mats, parent_head=None):
    """Builds a realistic 3D 3-strand braided pigtail along a smooth path."""
    # Interpolate a smooth quadratic Bezier centerline
    steps = 48
    p0 = Vector(start_pos)
    p1 = Vector(mid_pos)
    p2 = Vector(end_pos)

    def bezier(t):
        return ((1 - t) ** 2) * p0 + 2 * (1 - t) * t * p1 + (t ** 2) * p2

    # Build 3 interwoven strands
    for strand_idx in range(3):
        phase = strand_idx * (2.0 * math.pi / 3.0)
        pts = []
        radii = []
        for i in range(steps + 1):
            t = i / steps
            center = bezier(t)
            # Tangent
            dt = 0.01
            tang = (bezier(min(1.0, t + dt)) - bezier(max(0.0, t - dt))).normalized()
            # Local frame
            ref = Vector((0, -1, 0)) if abs(tang.y) < 0.9 else Vector((1, 0, 0))
            right = tang.cross(ref).normalized()
            fwd = right.cross(tang).normalized()

            # Braid figure-8 / helix weave
            freq = 9.5 * 2.0 * math.pi
            amp_x = 0.0105 * (1.0 - 0.35 * t)
            amp_y = 0.0055 * (1.0 - 0.35 * t)
            offset = right * (amp_x * math.sin(freq * t + phase)) + fwd * (amp_y * math.cos(2 * (freq * t + phase) * 0.5))

            pts.append(center + offset)
            # Taper radius smoothly toward the tip
            r = 0.0085 * (1.0 - 0.42 * (t ** 1.2))
            radii.append(r)

        strand = create_curve_tube(f"{name}_Strand{strand_idx}", pts, radii, col, mats["hair"], bevel_res=4, res_u=6)
        if parent_head:
            strand.parent = parent_head

    # Hair tie near the bottom of the braid (t ~ 0.86)
    tie_pos = bezier(0.86)
    bm_tie = bmesh.new()
    bmesh.ops.create_uvsphere(bm_tie, u_segments=14, v_segments=10, radius=0.010)
    for v in bm_tie.verts:
        v.co.z *= 0.45
    tie = create_mesh_object(f"{name}_Tie", bm_tie, col, mats["hair_tie"], subsurf=1)
    tie.location = tie_pos
    if parent_head:
        tie.parent = parent_head

    # Tapered hair tip below the tie
    tip_pts = [bezier(0.86), bezier(0.93), bezier(1.02)]
    tip = create_curve_tube(f"{name}_Tip", tip_pts, [0.008, 0.010, 0.0015], col, mats["hair"], bevel_res=4, res_u=6)
    if parent_head:
        tip.parent = parent_head


def build_hair(head, col, mats):
    # Hair cap covering top, back and sides of skull
    bm_cap = bmesh.new()
    bmesh.ops.create_uvsphere(bm_cap, u_segments=32, v_segments=24, radius=0.114)
    to_del = []
    for v in bm_cap.verts:
        v.co.x *= 0.94
        v.co.y *= 1.00
        # Keep top and back, cut out front face opening
        if v.co.y < -0.025 and v.co.z < 0.032:
            to_del.append(v)
        elif v.co.z < -0.055 and v.co.y < 0.04:
            to_del.append(v)
    bmesh.ops.delete(bm_cap, geom=to_del, context='VERTS')
    cap = create_mesh_object("Hair_Cap", bm_cap, col, mats["hair"], subsurf=2)
    cap.parent = head
    cap.location = (0, 0.006, 0.008)

    # Wispy Front Bangs (Flequillo) - 9 overlapping curved locks across forehead
    bang_configs = [
        # (x_top, x_tip, z_tip, width, depth_y)
        (-0.068, -0.075, 0.018, 0.017, -0.090),
        (-0.052, -0.058, 0.022, 0.018, -0.096),
        (-0.035, -0.039, 0.025, 0.018, -0.102),
        (-0.018, -0.020, 0.023, 0.018, -0.105),
        (0.000,   0.000, 0.025, 0.019, -0.106),
        (0.018,   0.020, 0.023, 0.018, -0.105),
        (0.035,   0.039, 0.025, 0.018, -0.102),
        (0.052,   0.058, 0.022, 0.018, -0.096),
        (0.068,   0.075, 0.018, 0.017, -0.090),
    ]
    for idx, (xt, xb, zb, w, dy) in enumerate(bang_configs):
        pts = [
            (xt * 0.6, -0.035, 0.115),
            (xt, -0.088, 0.075),
            (xb, dy, 0.045),
            (xb * 1.03, dy + 0.004, zb),
        ]
        radii = [w * 0.5, w * 0.9, w * 0.75, 0.002]
        lock = create_curve_tube(f"Hair_Bang_{idx}", pts, radii, col, mats["hair"], bevel_res=3, res_u=8)
        lock.parent = head

    # Side face-framing locks (mechones laterales)
    for side in (-1, 1):
        pts = [
            (side * 0.078, -0.025, 0.065),
            (side * 0.094, -0.042, 0.010),
            (side * 0.086, -0.050, -0.045),
            (side * 0.074, -0.052, -0.095),
        ]
        side_lock = create_curve_tube(f"Hair_SideLock_{'L' if side > 0 else 'R'}", pts, [0.009, 0.012, 0.009, 0.002], col, mats["hair"])
        side_lock.parent = head

    # Two Long Braided Pigtails (Dos Trenzas Largas) hanging forward over shoulders/chest
    # Left braid (viewer's right, +X)
    build_braid(
        "Braid_L",
        start_pos=(0.092, 0.015, -0.020),
        mid_pos=(0.125, -0.055, -0.175),
        end_pos=(0.110, -0.095, -0.340),
        col=col,
        mats=mats,
        parent_head=head,
    )
    # Right braid (viewer's left, -X)
    build_braid(
        "Braid_R",
        start_pos=(-0.092, 0.015, -0.020),
        mid_pos=(-0.125, -0.055, -0.175),
        end_pos=(-0.115, -0.088, -0.335),
        col=col,
        mats=mats,
        parent_head=head,
    )


# ---------------------------------------------------------------------------
# Body, Neck, Arms, Hands, Legs
# ---------------------------------------------------------------------------

def build_body_and_limbs(col, mats):
    # Neck (smooth vertical tube from torso into head)
    create_curve_tube(
        "Neck",
        [(0, 0.004, 1.26), (0, 0.004, 1.32), (0, 0.002, 1.38)],
        [0.044, 0.037, 0.036],
        col,
        mats["skin"],
        bevel_res=6,
        res_u=8,
    )

    # Legs (smooth stylized anime legs from hip/skirt down to ankles)
    # Left leg (+X), Right leg (-X) - slight cheerful stance
    leg_configs = [
        ("Leg_L", (0.068, 0.0, 0.85), (0.082, -0.005, 0.50), (0.092, 0.01, 0.07)),
        ("Leg_R", (-0.068, 0.0, 0.85), (-0.080, 0.005, 0.50), (-0.088, 0.015, 0.07)),
    ]
    for name, p_top, p_knee, p_ankle in leg_configs:
        pts = [
            p_top,
            ((p_top[0] + p_knee[0]) * 0.5, (p_top[1] + p_knee[1]) * 0.5 - 0.004, 0.67),
            p_knee,
            ((p_knee[0] + p_ankle[0]) * 0.5, (p_knee[1] + p_ankle[1]) * 0.5 + 0.006, 0.30),
            p_ankle,
        ]
        radii = [0.055, 0.047, 0.038, 0.040, 0.025]
        create_curve_tube(name, pts, radii, col, mats["skin"], bevel_res=6, res_u=12)

    # White Calf-High Socks (aligned cleanly over lower legs, +0.004m wider than leg)
    sock_configs = [
        ("Sock_L", (0.085, 0.002, 0.38), (0.088, 0.006, 0.25), (0.092, 0.010, 0.065)),
        ("Sock_R", (-0.083, 0.008, 0.38), (-0.085, 0.011, 0.25), (-0.088, 0.015, 0.065)),
    ]
    for name, p1, p2, p3 in sock_configs:
        create_curve_tube(name, [p1, p2, p3], [0.043, 0.044, 0.030], col, mats["socks_white"], bevel_res=6, res_u=10)
        # Ribbed top cuff ring
        bm_c = bmesh.new()
        bmesh.ops.create_cone(bm_c, cap_ends=False, segments=24, radius1=0.045, radius2=0.045, depth=0.022)
        bmesh.ops.solidify(bm_c, geom=bm_c.faces[:], thickness=0.003)
        cuff = create_mesh_object(f"{name}_Cuff", bm_c, col, mats["socks_white"], subsurf=1)
        cuff.location = p1

    # Black School Loafers
    shoe_configs = [
        ("Loafer_L", (0.095, -0.025, 0.032), math.radians(-10)),
        ("Loafer_R", (-0.090, -0.018, 0.032), math.radians(12)),
    ]
    for name, loc, rot_z in shoe_configs:
        bm_s = bmesh.new()
        bmesh.ops.create_uvsphere(bm_s, u_segments=20, v_segments=14, radius=0.05)
        for v in bm_s.verts:
            v.co.x *= 0.74
            v.co.y *= 1.95
            v.co.z *= 0.62
            if v.co.z < -0.012:
                v.co.z = -0.012  # flat sole
            if v.co.y < -0.04:
                v.co.z *= 0.75  # tapered toe box
        shoe = create_mesh_object(name, bm_s, col, mats["shoe_black"], subsurf=1)
        shoe.location = loc
        shoe.rotation_euler = (0, 0, rot_z)

    # Stylized Hands (palm + thumb)
    hand_configs = [
        ("Hand_L", (0.405, -0.050, 1.075), (0.2, 0.1, -0.3), 1),
        ("Hand_R", (-0.280, -0.085, 1.135), (-0.3, 0.0, 0.2), -1),
    ]
    for name, loc, rot, side in hand_configs:
        bm_h = bmesh.new()
        bmesh.ops.create_uvsphere(bm_h, u_segments=16, v_segments=12, radius=0.030)
        for v in bm_h.verts:
            v.co.x *= 0.88
            v.co.y *= 1.15
            v.co.z *= 0.72
        hand = create_mesh_object(name, bm_h, col, mats["skin"], subsurf=1)
        hand.location = loc
        hand.rotation_euler = rot


# ---------------------------------------------------------------------------
# Sailor Fuku Outfit (Blouse, Sailor Collar + Stripes, Ribbon, Pleated Skirt)
# ---------------------------------------------------------------------------

def build_sailor_uniform(col, mats):
    # 1. White Sailor Blouse Torso (from waist Z=0.87 to shoulders Z=1.29)
    bm_t = bmesh.new()
    rings = 14
    segs = 32
    ring_verts = []
    # Profile: (z, rx, ry, y_offset)
    profile = [
        (0.865, 0.148, 0.104, 0.000),  # bottom hem cleanly over skirt
        (0.920, 0.136, 0.094, 0.000),
        (0.980, 0.124, 0.086, 0.002),  # waist
        (1.050, 0.130, 0.090, 0.000),
        (1.120, 0.138, 0.096, -0.005), # chest
        (1.190, 0.144, 0.090, -0.002),
        (1.250, 0.148, 0.080, 0.005),  # shoulders
        (1.290, 0.068, 0.056, 0.005),  # neck opening
    ]
    for z, rx, ry, y_off in profile:
        row = []
        for i in range(segs):
            ang = 2.0 * math.pi * i / segs
            x = rx * math.cos(ang)
            y = ry * math.sin(ang) + y_off
            # Subtle fabric folds
            fold = 0.0022 * math.sin(ang * 7.0 + z * 8.0)
            row.append(bm_t.verts.new((x + fold * math.cos(ang), y + fold * math.sin(ang), z)))
        ring_verts.append(row)

    for r in range(len(ring_verts) - 1):
        for i in range(segs):
            ni = (i + 1) % segs
            bm_t.faces.new((ring_verts[r][i], ring_verts[r][ni], ring_verts[r + 1][ni], ring_verts[r + 1][i]))

    blouse = create_mesh_object("Blouse_Torso", bm_t, col, mats["blouse"], subsurf=1)

    # 2. Long Sleeves + Rounded Shoulder Caps (smoothly joined into torso)
    for side, s_loc in [("L", (0.132, 0.005, 1.228)), ("R", (-0.132, 0.005, 1.228))]:
        bm_sh = bmesh.new()
        bmesh.ops.create_uvsphere(bm_sh, u_segments=16, v_segments=12, radius=0.048)
        sh = create_mesh_object(f"Shoulder_{side}", bm_sh, col, mats["blouse"], subsurf=1)
        sh.location = s_loc

    # Left sleeve (+X)
    l_pts = [
        (0.125, 0.005, 1.235),
        (0.220, -0.012, 1.155),
        (0.315, -0.032, 1.095),
        (0.385, -0.045, 1.080),
    ]
    create_curve_tube("Sleeve_L", l_pts, [0.052, 0.048, 0.043, 0.036], col, mats["blouse"], bevel_res=6, res_u=10)

    # Right sleeve (-X) - bent up holding school bag
    r_pts = [
        (-0.125, 0.005, 1.235),
        (-0.205, -0.008, 1.135),
        (-0.250, -0.045, 1.075),
        (-0.275, -0.078, 1.125),
    ]
    create_curve_tube("Sleeve_R", r_pts, [0.052, 0.048, 0.043, 0.036], col, mats["blouse"], bevel_res=6, res_u=10)

    # 3. Navy Sailor Collar (V-neck front + wide square back flap, cleanly outside blouse)
    bm_col = bmesh.new()
    collar_pts_outer = [
        Vector((0.0,   -0.114, 1.115)),  # front V tip (proud of chest)
        Vector((0.072, -0.104, 1.198)),
        Vector((0.156, -0.048, 1.262)),  # L shoulder
        Vector((0.162,  0.048, 1.248)),
        Vector((0.152,  0.104, 1.160)),
        Vector((0.146,  0.112, 1.078)),  # L back corner
        Vector((0.000,  0.114, 1.078)),  # back center bottom
        Vector((-0.146, 0.112, 1.078)),  # R back corner
        Vector((-0.152, 0.104, 1.160)),
        Vector((-0.162, 0.048, 1.248)),
        Vector((-0.156,-0.048, 1.262)),  # R shoulder
        Vector((-0.072,-0.104, 1.198)),
    ]
    collar_pts_inner = [
        Vector((0.0,   -0.095, 1.148)),
        Vector((0.038, -0.078, 1.234)),
        Vector((0.068, -0.025, 1.296)),
        Vector((0.070,  0.035, 1.296)),
        Vector((0.058,  0.068, 1.294)),
        Vector((0.042,  0.078, 1.292)),
        Vector((0.000,  0.080, 1.292)),
        Vector((-0.042, 0.078, 1.292)),
        Vector((-0.058, 0.068, 1.294)),
        Vector((-0.070, 0.035, 1.296)),
        Vector((-0.068,-0.025, 1.296)),
        Vector((-0.038,-0.078, 1.234)),
    ]
    n_c = len(collar_pts_outer)
    v_out = [bm_col.verts.new(p) for p in collar_pts_outer]
    v_in = [bm_col.verts.new(p) for p in collar_pts_inner]
    for i in range(n_c):
        ni = (i + 1) % n_c
        bm_col.faces.new((v_out[i], v_out[ni], v_in[ni], v_in[i]))
    bmesh.ops.solidify(bm_col, geom=bm_col.faces[:], thickness=0.006)
    create_mesh_object("Sailor_Collar", bm_col, col, mats["collar_navy"], subsurf=2)

    # White Stripes on Sailor Collar (2 parallel crisp white stripes along outer edge)
    for stripe_idx, inset in enumerate([0.012, 0.025]):
        s_pts = []
        for i in range(n_c + 1):
            p_o = collar_pts_outer[i % n_c]
            p_i = collar_pts_inner[i % n_c]
            p = p_o.lerp(p_i, inset / 0.11) + Vector((0, -0.003 if p_o.y < 0 else 0.003, 0.004))
            s_pts.append(p)
        create_curve_tube(f"Collar_Stripe_{stripe_idx}", s_pts, [0.0024] * len(s_pts), col, mats["stripe_white"], bevel_res=3, res_u=6)

    # 4. Light Blue Neckerchief / Ribbon (Pañuelo azul claro)
    # Knot at V-neck bottom
    bm_k = bmesh.new()
    bmesh.ops.create_uvsphere(bm_k, u_segments=14, v_segments=10, radius=0.019)
    for v in bm_k.verts:
        v.co.x *= 1.15
        v.co.y *= 0.65
        v.co.z *= 0.85
    knot = create_mesh_object("Ribbon_Knot", bm_k, col, mats["ribbon_blue"], subsurf=1)
    knot.location = (0, -0.116, 1.112)

    # Two hanging ribbon tails
    for side, ang_x in [(-1, -0.052), (1, 0.044)]:
        tail_pts = [
            (0.0, -0.115, 1.106),
            (ang_x * 0.55, -0.118, 1.055),
            (ang_x * 0.90, -0.116, 0.995),
            (ang_x * 1.12, -0.110, 0.942),
        ]
        create_curve_tube(f"Ribbon_Tail_{'L' if side > 0 else 'R'}", tail_pts, [0.011, 0.019, 0.016, 0.003], col, mats["ribbon_blue"], bevel_res=4, res_u=8)

    # 5. Dark Navy Pleated Skirt (Falda plisada) - narrower top inside blouse hem so zero clipping
    bm_sk = bmesh.new()
    pleats = 20
    pts_per_pleat = 4
    total_pts = pleats * pts_per_pleat
    z_top = 0.895
    z_bot = 0.580

    top_verts = []
    bot_verts = []
    for i in range(total_pts):
        ang = 2.0 * math.pi * i / total_pts
        pleat_phase = (i % pts_per_pleat) / pts_per_pleat
        pleat_depth = 0.018 if pleat_phase in (0.25, 0.5) else -0.006
        r_top_x = 0.125 + 0.003 * (1 if pleat_phase < 0.5 else -1)
        r_top_y = 0.086 + 0.003 * (1 if pleat_phase < 0.5 else -1)
        r_bot_x = 0.228 + pleat_depth
        r_bot_y = 0.188 + pleat_depth

        top_verts.append(bm_sk.verts.new((r_top_x * math.cos(ang), r_top_y * math.sin(ang), z_top)))
        bot_verts.append(bm_sk.verts.new((r_bot_x * math.cos(ang), r_bot_y * math.sin(ang), z_bot)))

    for i in range(total_pts):
        ni = (i + 1) % total_pts
        bm_sk.faces.new((top_verts[i], top_verts[ni], bot_verts[ni], bot_verts[i]))

    bmesh.ops.solidify(bm_sk, geom=bm_sk.faces[:], thickness=0.004)
    create_mesh_object("Pleated_Skirt", bm_sk, col, mats["skirt_navy"], subsurf=1)


# ---------------------------------------------------------------------------
# Navy School Bag (Held in Right Hand)
# ---------------------------------------------------------------------------

def build_school_bag(col, mats):
    bm_b = bmesh.new()
    bmesh.ops.create_cube(bm_b, size=1.0)
    for v in bm_b.verts:
        v.co.x *= 0.12   # thickness
        v.co.y *= 0.34   # width front-back
        v.co.z *= 0.24   # height
    bmesh.ops.bevel(bm_b, geom=bm_b.edges[:], offset=0.015, segments=3, affect='EDGES')
    bag = create_mesh_object("School_Bag", bm_b, col, mats["bag_navy"], subsurf=1)
    bag.location = (-0.28, -0.07, 0.87)
    bag.rotation_euler = (math.radians(8), math.radians(-10), math.radians(-12))

    # Front pocket
    bm_p = bmesh.new()
    bmesh.ops.create_cube(bm_p, size=1.0)
    for v in bm_p.verts:
        v.co.x *= 0.025
        v.co.y *= 0.22
        v.co.z *= 0.15
    bmesh.ops.bevel(bm_p, geom=bm_p.edges[:], offset=0.008, segments=2, affect='EDGES')
    pocket = create_mesh_object("School_Bag_Pocket", bm_p, col, mats["bag_navy"], subsurf=1)
    pocket.parent = bag
    pocket.location = (-0.062, 0.0, -0.025)

    # Two long straps up to the right hand
    for sy in (-0.075, 0.075):
        s_pts = [
            (-0.02, sy, 0.11),
            (-0.01, sy * 0.65, 0.21),
            (0.0, sy * 0.15, 0.30),
            (0.01, -sy * 0.3, 0.28),
            (0.02, -sy * 0.6, 0.11),
        ]
        strap = create_curve_tube(f"Bag_Strap_{sy:.2f}", s_pts, [0.008] * len(s_pts), col, mats["bag_navy"])
        strap.parent = bag


# ---------------------------------------------------------------------------
# Studio Backdrop, Lighting & Cameras
# ---------------------------------------------------------------------------

def setup_studio_and_cameras(col):
    # Soft studio floor / backdrop
    bm_f = bmesh.new()
    bmesh.ops.create_grid(bm_f, x_segments=10, y_segments=10, size=3.0)
    floor_mat = make_material("Studio_Backdrop", (0.86, 0.88, 0.92), roughness=0.85, specular=0.05)
    floor = create_mesh_object("Studio_Floor", bm_f, col, floor_mat, subsurf=0)
    floor.location = (0, 0, 0)

    # World background
    world = bpy.data.worlds.new("Studio_World")
    bpy.context.scene.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes.get("Background")
    if bg:
        bg.inputs[0].default_value = (0.78, 0.84, 0.92, 1.0)
        bg.inputs[1].default_value = 0.7

    # 3-Point Lighting
    def add_light(name, ltype, loc, rot_deg, energy, size=1.5, color=(1, 1, 1)):
        ldata = bpy.data.lights.new(name=name, type=ltype)
        ldata.energy = energy
        ldata.color = color
        if ltype == 'AREA':
            ldata.size = size
        lobj = bpy.data.objects.new(name, ldata)
        link_to_collection(lobj, col)
        lobj.location = loc
        lobj.rotation_euler = tuple(math.radians(a) for a in rot_deg)
        return lobj

    add_light("Key_Light", 'AREA', (1.8, -2.2, 2.3), (58, 0, 38), energy=185, size=1.8, color=(1.0, 0.97, 0.93))
    add_light("Fill_Light", 'AREA', (-2.0, -1.8, 1.5), (72, 0, -48), energy=80, size=2.2, color=(0.88, 0.93, 1.0))
    add_light("Rim_Light", 'AREA', (0.4, 2.2, 2.2), (-60, 0, 180), energy=140, size=1.5, color=(1.0, 0.98, 0.95))

    # Helper to create aimed camera
    def add_camera(name, loc, target, lens=50):
        cdata = bpy.data.cameras.new(name)
        cdata.lens = lens
        cobj = bpy.data.objects.new(name, cdata)
        link_to_collection(cobj, col)
        cobj.location = loc
        direction = Vector(target) - Vector(loc)
        cobj.rotation_euler = direction.to_track_quat('-Z', 'Y').to_euler()
        return cobj

    cam_front = add_camera("Cam_Front", (0.0, -3.1, 0.95), (0.0, 0.0, 0.82), lens=50)
    cam_closeup = add_camera("Cam_Closeup", (0.28, -1.15, 1.32), (0.0, 0.0, 1.24), lens=55)
    cam_back = add_camera("Cam_Back34", (1.6, 2.1, 1.25), (0.0, 0.0, 1.05), lens=50)

    return cam_front, cam_closeup, cam_back


def render_views(cam_front, cam_closeup, cam_back):
    scene = bpy.context.scene
    scene.render.engine = 'BLENDER_EEVEE'
    scene.render.resolution_x = 900
    scene.render.resolution_y = 1200
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = 'PNG'

    for cam, fname in [
        (cam_front, "render_front.png"),
        (cam_closeup, "render_closeup.png"),
        (cam_back, "render_back.png"),
    ]:
        scene.camera = cam
        scene.render.filepath = os.path.join(OUT_DIR, fname)
        bpy.ops.render.render(write_still=True)


# ---------------------------------------------------------------------------
# Main
# ---------------------------------------------------------------------------

def main():
    clear_scene()
    col_char = get_or_create_collection("AnimeStudent")
    col_studio = get_or_create_collection("Studio")

    mats = build_materials()
    head = build_head_and_face(col_char, mats)
    build_hair(head, col_char, mats)
    build_body_and_limbs(col_char, mats)
    build_sailor_uniform(col_char, mats)
    build_school_bag(col_char, mats)

    cam_front, cam_closeup, cam_back = setup_studio_and_cameras(col_studio)

    bpy.context.scene.camera = cam_front
    bpy.ops.wm.save_as_mainfile(filepath=BLEND_PATH)
    render_views(cam_front, cam_closeup, cam_back)
    print("DONE! Saved:", BLEND_PATH)


if __name__ == "__main__":
    main()
