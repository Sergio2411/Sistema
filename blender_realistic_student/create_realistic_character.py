"""
Realistic 3D Character in Blender 5.3+ using CC0 MPFB2 (MakeHuman) base human,
anatomical rig posing, shrinkwrapped/fitted sailor fuku uniform, realistic hair
with bangs and two long braids, leather loafers, school bag, and Cycles/EEVEE rendering.

Run headless:
    blender -b --python create_realistic_character.py
"""

import math
import os
import bpy
import bmesh
from mathutils import Vector, Euler, Matrix

from bl_ext.user_default.mpfb.services.humanservice import HumanService
from bl_ext.user_default.mpfb.services.targetservice import TargetService
from bl_ext.user_default.mpfb.services.materialservice import MaterialService

OUT_DIR = os.path.dirname(os.path.abspath(__file__))
BLEND_PATH = os.path.join(OUT_DIR, "realistic_student.blend")


# ---------------------------------------------------------------------------
# Scene & Material Helpers
# ---------------------------------------------------------------------------

def clear_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def get_or_create_collection(name):
    if name in bpy.data.collections:
        return bpy.data.collections[name]
    col = bpy.data.collections.new(name)
    bpy.context.scene.collection.children.link(col)
    return col


def link_to_collection(obj, col):
    for c in list(obj.users_collection):
        c.objects.unlink(obj)
    col.objects.link(obj)


def set_smooth(obj, subsurf=0):
    if obj.type != 'MESH':
        return
    for p in obj.data.polygons:
        p.use_smooth = True
    if subsurf > 0:
        mod = obj.modifiers.new("Subsurf", 'SUBSURF')
        mod.levels = subsurf
        mod.render_levels = subsurf


def make_skin_material(name="Skin_Realistic"):
    mat = bpy.data.materials.new(name)
    nodes = mat.node_tree.nodes
    links = mat.node_tree.links
    nodes.clear()

    out = nodes.new('ShaderNodeOutputMaterial')
    out.location = (450, 0)

    bsdf = nodes.new('ShaderNodeBsdfPrincipled')
    bsdf.location = (150, 0)
    bsdf.inputs['Base Color'].default_value = (0.86, 0.62, 0.50, 1.0)
    bsdf.inputs['Roughness'].default_value = 0.48
    if 'Specular IOR Level' in bsdf.inputs:
        bsdf.inputs['Specular IOR Level'].default_value = 0.35
    if 'Subsurface Weight' in bsdf.inputs:
        bsdf.inputs['Subsurface Weight'].default_value = 0.20
        bsdf.inputs['Subsurface Scale'].default_value = 0.012

    tex_coord = nodes.new('ShaderNodeTexCoord')
    tex_coord.location = (-450, -150)
    noise = nodes.new('ShaderNodeTexNoise')
    noise.location = (-250, -150)
    noise.inputs['Scale'].default_value = 350.0
    noise.inputs['Detail'].default_value = 4.0
    bump = nodes.new('ShaderNodeBump')
    bump.location = (-40, -150)
    bump.inputs['Strength'].default_value = 0.025
    bump.inputs['Distance'].default_value = 0.001

    links.new(tex_coord.outputs['Object'], noise.inputs['Vector'])
    links.new(noise.outputs['Fac'], bump.inputs['Height'])
    links.new(bump.outputs['Normal'], bsdf.inputs['Normal'])
    links.new(bsdf.outputs['BSDF'], out.inputs['Surface'])
    return mat


def make_fabric_material(name, color, roughness=0.78, sheen=0.45, bump_scale=220.0, bump_strength=0.04):
    mat = bpy.data.materials.new(name)
    nodes = mat.node_tree.nodes
    links = mat.node_tree.links
    nodes.clear()

    out = nodes.new('ShaderNodeOutputMaterial')
    out.location = (450, 0)

    bsdf = nodes.new('ShaderNodeBsdfPrincipled')
    bsdf.location = (150, 0)
    bsdf.inputs['Base Color'].default_value = (*color, 1.0)
    bsdf.inputs['Roughness'].default_value = roughness
    if 'Specular IOR Level' in bsdf.inputs:
        bsdf.inputs['Specular IOR Level'].default_value = 0.25
    if 'Sheen Weight' in bsdf.inputs:
        bsdf.inputs['Sheen Weight'].default_value = sheen
    if 'Sheen Roughness' in bsdf.inputs:
        bsdf.inputs['Sheen Roughness'].default_value = 0.6

    # Micro fabric weave bump
    tex_coord = nodes.new('ShaderNodeTexCoord')
    tex_coord.location = (-450, -150)
    noise = nodes.new('ShaderNodeTexNoise')
    noise.location = (-250, -150)
    noise.inputs['Scale'].default_value = bump_scale
    noise.inputs['Detail'].default_value = 6.0
    bump = nodes.new('ShaderNodeBump')
    bump.location = (-40, -150)
    bump.inputs['Strength'].default_value = bump_strength
    bump.inputs['Distance'].default_value = 0.002

    links.new(tex_coord.outputs['Object'], noise.inputs['Vector'])
    links.new(noise.outputs['Fac'], bump.inputs['Height'])
    links.new(bump.outputs['Normal'], bsdf.inputs['Normal'])
    links.new(bsdf.outputs['BSDF'], out.inputs['Surface'])
    return mat


def make_hair_material(name="Hair_Dark_Realistic"):
    mat = bpy.data.materials.new(name)
    nodes = mat.node_tree.nodes
    links = mat.node_tree.links
    nodes.clear()

    out = nodes.new('ShaderNodeOutputMaterial')
    out.location = (450, 0)

    bsdf = nodes.new('ShaderNodeBsdfPrincipled')
    bsdf.location = (150, 0)
    bsdf.inputs['Base Color'].default_value = (0.018, 0.013, 0.011, 1.0)
    bsdf.inputs['Roughness'].default_value = 0.28
    if 'Specular IOR Level' in bsdf.inputs:
        bsdf.inputs['Specular IOR Level'].default_value = 0.55
    if 'Coat Weight' in bsdf.inputs:
        bsdf.inputs['Coat Weight'].default_value = 0.25
        bsdf.inputs['Coat Roughness'].default_value = 0.22

    # Stretched hair strand micro-bump
    tex_coord = nodes.new('ShaderNodeTexCoord')
    tex_coord.location = (-600, -150)
    mapping = nodes.new('ShaderNodeMapping')
    mapping.location = (-420, -150)
    mapping.inputs['Scale'].default_value = (35.0, 35.0, 2.5)
    noise = nodes.new('ShaderNodeTexNoise')
    noise.location = (-220, -150)
    noise.inputs['Scale'].default_value = 8.0
    noise.inputs['Detail'].default_value = 8.0
    bump = nodes.new('ShaderNodeBump')
    bump.location = (-20, -150)
    bump.inputs['Strength'].default_value = 0.14
    bump.inputs['Distance'].default_value = 0.002

    links.new(tex_coord.outputs['Object'], mapping.inputs['Vector'])
    links.new(mapping.outputs['Vector'], noise.inputs['Vector'])
    links.new(noise.outputs['Fac'], bump.inputs['Height'])
    links.new(bump.outputs['Normal'], bsdf.inputs['Normal'])
    links.new(bsdf.outputs['BSDF'], out.inputs['Surface'])
    return mat


def make_simple_material(name, color, roughness=0.4, metallic=0.0, coat=0.0):
    mat = bpy.data.materials.new(name)
    nodes = mat.node_tree.nodes
    links = mat.node_tree.links
    nodes.clear()
    out = nodes.new('ShaderNodeOutputMaterial')
    bsdf = nodes.new('ShaderNodeBsdfPrincipled')
    bsdf.inputs['Base Color'].default_value = (*color, 1.0)
    bsdf.inputs['Roughness'].default_value = roughness
    bsdf.inputs['Metallic'].default_value = metallic
    if coat > 0 and 'Coat Weight' in bsdf.inputs:
        bsdf.inputs['Coat Weight'].default_value = coat
        bsdf.inputs['Coat Roughness'].default_value = 0.15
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
    set_smooth(obj, subsurf=subsurf)
    return obj


def create_curve_tube(name, points, radii, col, mat=None, bevel_res=5, res_u=10):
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


def get_vgroup_world_center(obj_eval, orig_obj, vgroup_name):
    vg = orig_obj.vertex_groups.get(vgroup_name)
    if not vg:
        return None
    idx = vg.index
    pts = []
    mw = obj_eval.matrix_world
    for v in orig_obj.data.vertices:
        for g in v.groups:
            if g.group == idx and g.weight > 0.5:
                pts.append(mw @ obj_eval.data.vertices[v.index].co)
                break
    if not pts:
        return None
    center = sum(pts, Vector((0, 0, 0))) / len(pts)
    return center


# ---------------------------------------------------------------------------
# 1. Create & Pose Realistic MPFB2 Human
# ---------------------------------------------------------------------------

def create_and_pose_human(col):
    macro = TargetService.get_default_macro_info_dict()
    macro['gender'] = 0.0
    macro['age'] = 0.44  # young adult
    macro['weight'] = 0.42
    macro['muscle'] = 0.35
    macro['height'] = 0.45
    macro['cupsize'] = 0.42
    macro['firmness'] = 0.65
    macro['race'] = {'asian': 0.85, 'caucasian': 0.15, 'african': 0.0}

    human = HumanService.create_human(
        mask_helpers=False,
        detailed_helpers=True,
        extra_vertex_groups=True,
        feet_on_ground=True,
        scale=0.108,
        macro_detail_dict=macro,
    )
    link_to_collection(human, col)

    # Apply fast realistic SSS skin shader
    mat_skin = make_skin_material("Skin_Realistic")
    assign_material(human, mat_skin)

    # Add default rig & pose her cheerfully
    rig = HumanService.add_builtin_rig(human, 'default', import_weights=True)
    link_to_collection(rig, col)

    bpy.context.view_layer.objects.active = rig
    bpy.ops.object.mode_set(mode='POSE')

    def rot_bone(name, rx=0.0, ry=0.0, rz=0.0):
        pb = rig.pose.bones.get(name)
        if pb:
            pb.rotation_mode = 'XYZ'
            pb.rotation_euler = (math.radians(rx), math.radians(ry), math.radians(rz))

    # Cheerful natural standing pose
    rot_bone('head', rx=-4, ry=2, rz=4)
    rot_bone('neck01', rx=-2, ry=1, rz=2)
    rot_bone('jaw', rx=4, ry=0, rz=0)  # slight open smile

    # Left arm (+X): raised outward & slightly forward
    rot_bone('clavicle.L', rx=0, ry=0, rz=6)
    rot_bone('upperarm01.L', rx=-12, ry=0, rz=22)
    rot_bone('lowerarm01.L', rx=-22, ry=0, rz=8)

    # Right arm (-X): bent forward/upward at elbow to hold school bag
    rot_bone('clavicle.R', rx=0, ry=0, rz=-4)
    rot_bone('upperarm01.R', rx=-18, ry=0, rz=-14)
    rot_bone('lowerarm01.R', rx=-82, ry=0, rz=-10)

    # Subtle natural leg stance
    rot_bone('upperleg01.L', rx=-2, ry=0, rz=3)
    rot_bone('upperleg01.R', rx=2, ry=0, rz=-3)
    rot_bone('foot.L', rx=0, ry=0, rz=-6)
    rot_bone('foot.R', rx=0, ry=0, rz=6)

    bpy.ops.object.mode_set(mode='OBJECT')
    bpy.context.view_layer.update()
    return human, rig


# ---------------------------------------------------------------------------
# 2. Realistic Eyes, Eyelashes & Eyebrows Fitted to Posed Head
# ---------------------------------------------------------------------------

def add_facial_details(human, col):
    depsgraph = bpy.context.evaluated_depsgraph_get()
    human_eval = human.evaluated_get(depsgraph)

    mat_sclera = make_simple_material("Eye_Sclera", (0.96, 0.95, 0.94), roughness=0.08, coat=0.9)
    mat_iris = make_simple_material("Eye_Iris_Dark", (0.045, 0.028, 0.020), roughness=0.05, coat=1.0)
    mat_pupil = make_simple_material("Eye_Pupil", (0.005, 0.005, 0.005), roughness=0.05)
    mat_hair = make_hair_material("Brow_Lash_Dark")
    mat_teeth = make_simple_material("Teeth_Natural", (0.94, 0.92, 0.88), roughness=0.22, coat=0.4)

    for side_char, sx, vg_name in [("L", 1, "helper-l-eye"), ("R", -1, "helper-r-eye")]:
        c = get_vgroup_world_center(human_eval, human, vg_name)
        if not c:
            continue
        # Eyeball sphere
        bm_e = bmesh.new()
        bmesh.ops.create_uvsphere(bm_e, u_segments=24, v_segments=16, radius=0.0138)
        eye = create_mesh_object(f"Eye_{side_char}", bm_e, col, mat_sclera, subsurf=1)
        eye.location = c

        # Dark brown iris disc at front (-Y)
        bm_i = bmesh.new()
        bmesh.ops.create_uvsphere(bm_i, u_segments=20, v_segments=14, radius=0.0075)
        for v in bm_i.verts:
            v.co.y *= 0.35
        iris = create_mesh_object(f"Iris_{side_char}", bm_i, col, mat_iris, subsurf=1)
        iris.location = c + Vector((0, -0.0122, 0))

        # Pupil
        bm_p = bmesh.new()
        bmesh.ops.create_uvsphere(bm_p, u_segments=14, v_segments=10, radius=0.0036)
        for v in bm_p.verts:
            v.co.y *= 0.3
        pupil = create_mesh_object(f"Pupil_{side_char}", bm_p, col, mat_pupil, subsurf=0)
        pupil.location = c + Vector((0, -0.0135, 0))

        # 3D Upper Eyelash & Natural Eyebrow
        lash_pts = [
            c + Vector((-sx * 0.014, -0.011, 0.000)),
            c + Vector((0.0,         -0.015, 0.007)),
            c + Vector((sx * 0.014,  -0.010, 0.001)),
        ]
        create_curve_tube(f"Eyelash_{side_char}", lash_pts, [0.0012, 0.0022, 0.0012], col, mat_hair, bevel_res=3, res_u=6)

        brow_pts = [
            c + Vector((-sx * 0.016, -0.014, 0.019)),
            c + Vector((0.0,         -0.018, 0.022)),
            c + Vector((sx * 0.018,  -0.012, 0.018)),
        ]
        create_curve_tube(f"Eyebrow_{side_char}", brow_pts, [0.0015, 0.0022, 0.0012], col, mat_hair, bevel_res=3, res_u=6)

    # Teeth inside mouth
    c_teeth = get_vgroup_world_center(human_eval, human, "helper-upper-teeth")
    if c_teeth:
        bm_t = bmesh.new()
        bmesh.ops.create_uvsphere(bm_t, u_segments=16, v_segments=10, radius=0.016)
        for v in bm_t.verts:
            v.co.x *= 1.3
            v.co.y *= 0.65
            v.co.z *= 0.45
        teeth = create_mesh_object("Upper_Teeth", bm_t, col, mat_teeth, subsurf=1)
        teeth.location = c_teeth

    return human_eval


# ---------------------------------------------------------------------------
# 3. Extract Posed Body Surface for Fitted Clothing (Blouse & Socks)
# ---------------------------------------------------------------------------

def create_fitted_garment_from_human(human_eval, orig_human, name, z_min, z_max, x_max, offset, col, mat, include_arms=True, z_arm_min=0.0):
    """Copies polygons from the posed human body within a region and solidifies them cleanly."""
    bm = bmesh.new()
    bm.from_mesh(human_eval.data)
    bm.transform(human_eval.matrix_world)

    body_vg = orig_human.vertex_groups.get("body")
    body_idx = body_vg.index if body_vg else -1

    # Keep vertices belonging to 'body' and inside region
    keep_verts = set()
    for v in bm.verts:
        orig_v = orig_human.data.vertices[v.index] if v.index < len(orig_human.data.vertices) else None
        in_body = True
        if orig_v and body_idx >= 0:
            in_body = any(g.group == body_idx and g.weight > 0.5 for g in orig_v.groups)
        if not in_body:
            continue
        p = v.co
        if z_min <= p.z <= z_max and abs(p.x) <= x_max:
            if include_arms or abs(p.x) <= 0.16:
                keep_verts.add(v)

    del_verts = [v for v in bm.verts if v not in keep_verts]
    bmesh.ops.delete(bm, geom=del_verts, context='VERTS')

    # Clean loose verts
    loose = [v for v in bm.verts if not v.link_faces]
    bmesh.ops.delete(bm, geom=loose, context='VERTS')

    # Displace along vertex normals for clean clearance above skin
    bm.normal_update()
    for v in bm.verts:
        v.co += v.normal * offset

    obj = create_mesh_object(name, bm, col, mat, subsurf=1)
    sol = obj.modifiers.new("Solidify", 'SOLIDIFY')
    sol.thickness = 0.004
    sol.offset = 1.0
    return obj


def mask_human_under_clothes(human, human_eval, z_waist, z_neck, z_knee, z_ankle):
    """Hides human body vertices underneath blouse, skirt, socks, and shoes so skin never pokes through."""
    vg = human.vertex_groups.new(name="VisibleSkin")
    body_vg = human.vertex_groups.get("body")
    body_idx = body_vg.index if body_vg else -1
    mw = human_eval.matrix_world

    for v in human.data.vertices:
        in_body = False
        if body_idx >= 0:
            in_body = any(g.group == body_idx and g.weight > 0.5 for g in v.groups)
        if not in_body:
            continue
        p = mw @ human_eval.data.vertices[v.index].co
        hide = False
        # Hide torso & upper arms under blouse (keep hands/wrists and neck/head)
        if (z_waist - 0.03) <= p.z <= (z_neck + 0.035) and abs(p.x) <= 0.42:
            hide = True
        # Hide pelvis/upper thighs under skirt
        elif (z_knee + 0.16) <= p.z <= (z_waist + 0.02):
            hide = True
        # Hide lower legs & feet under socks and loafers
        elif p.z <= (z_knee - 0.04):
            hide = True
        if not hide:
            vg.add([v.index], 1.0, 'REPLACE')

    mask = human.modifiers.new("MaskUnderClothes", 'MASK')
    mask.vertex_group = "VisibleSkin"
    set_smooth(human, subsurf=1)


# ---------------------------------------------------------------------------
# 4. Build Sailor Collar, Stripes, Ribbon, Pleated Skirt, Loafers, Bag & Hair
# ---------------------------------------------------------------------------

def build_clothing_and_hair(human, human_eval, rig, col):
    mat_blouse = make_fabric_material("Uniform_Blouse_White", (0.93, 0.94, 0.96), roughness=0.76, sheen=0.5)
    mat_navy = make_fabric_material("Uniform_Collar_Navy", (0.020, 0.036, 0.095), roughness=0.72, sheen=0.45)
    mat_stripe = make_fabric_material("Uniform_Stripe_White", (0.96, 0.97, 0.99), roughness=0.60)
    mat_ribbon = make_fabric_material("Uniform_Ribbon_LightBlue", (0.32, 0.68, 0.92), roughness=0.52, sheen=0.6)
    mat_skirt = make_fabric_material("Uniform_Skirt_Navy", (0.018, 0.032, 0.085), roughness=0.74, sheen=0.45)
    mat_socks = make_fabric_material("Socks_White", (0.94, 0.94, 0.95), roughness=0.82, sheen=0.55)
    mat_shoe = make_simple_material("Loafer_Black_Leather", (0.015, 0.015, 0.018), roughness=0.22, coat=0.45)
    mat_bag = make_fabric_material("School_Bag_Navy", (0.030, 0.052, 0.125), roughness=0.52, sheen=0.2, bump_scale=120, bump_strength=0.05)
    mat_hair = make_hair_material("Hair_Dark_Realistic")
    mat_tie = make_simple_material("Hair_Tie_Navy", (0.04, 0.06, 0.14), roughness=0.6)

    # Measure key landmarks from posed rig
    mw = rig.matrix_world
    def bone_pos(bname, head=True):
        pb = rig.pose.bones.get(bname)
        return mw @ (pb.head if head else pb.tail)

    p_neck = bone_pos('neck01', True)
    p_head = bone_pos('head', True)
    p_head_top = bone_pos('head', False)
    p_waist = bone_pos('spine03', True)
    p_chest = bone_pos('spine01', True)
    p_knee_l = bone_pos('lowerleg01.L', True)
    p_foot_l = bone_pos('foot.L', True)
    p_foot_r = bone_pos('foot.R', True)
    p_hand_r = bone_pos('lowerarm02.R', False)

    # 1. White Sailor Blouse (fitted from waist up to neck & along arms to wrists)
    blouse = create_fitted_garment_from_human(
        human_eval, human, "Sailor_Blouse",
        z_min=p_waist.z - 0.04,
        z_max=p_neck.z + 0.045,
        x_max=0.44,
        offset=0.006,
        col=col,
        mat=mat_blouse,
        include_arms=True,
    )

    # 2. Navy Sailor Collar (shrinkwrapped onto blouse shoulders/chest/back!)
    bm_col = bmesh.new()
    # Build collar ring around neck/chest/back
    cz_top = p_neck.z + 0.045
    cz_front_v = p_chest.z - 0.02
    cz_back_bot = p_chest.z - 0.04
    collar_out = [
        Vector((0.0,   -0.135, cz_front_v)),
        Vector((0.075, -0.125, cz_front_v + 0.075)),
        Vector((0.155, -0.055, p_neck.z + 0.01)),
        Vector((0.165,  0.045, p_neck.z + 0.00)),
        Vector((0.150,  0.115, cz_back_bot + 0.07)),
        Vector((0.140,  0.125, cz_back_bot)),
        Vector((0.000,  0.128, cz_back_bot)),
        Vector((-0.140, 0.125, cz_back_bot)),
        Vector((-0.150, 0.115, cz_back_bot + 0.07)),
        Vector((-0.165, 0.045, p_neck.z + 0.00)),
        Vector((-0.155,-0.055, p_neck.z + 0.01)),
        Vector((-0.075,-0.125, cz_front_v + 0.075)),
    ]
    collar_in = [
        Vector((0.0,   -0.110, cz_front_v + 0.035)),
        Vector((0.040, -0.088, p_neck.z - 0.015)),
        Vector((0.068, -0.030, cz_top)),
        Vector((0.070,  0.030, cz_top)),
        Vector((0.058,  0.068, cz_top)),
        Vector((0.042,  0.078, cz_top)),
        Vector((0.000,  0.080, cz_top)),
        Vector((-0.042, 0.078, cz_top)),
        Vector((-0.058, 0.068, cz_top)),
        Vector((-0.070, 0.030, cz_top)),
        Vector((-0.068,-0.030, cz_top)),
        Vector((-0.040,-0.088, p_neck.z - 0.015)),
    ]
    n_c = len(collar_out)
    vo = [bm_col.verts.new(p) for p in collar_out]
    vi = [bm_col.verts.new(p) for p in collar_in]
    for i in range(n_c):
        ni = (i + 1) % n_c
        bm_col.faces.new((vo[i], vo[ni], vi[ni], vi[i]))
    # Subdivide collar for smooth shrinkwrap
    bmesh.ops.subdivide_edges(bm_col, edges=bm_col.edges[:], cuts=2, use_grid_fill=True)
    collar = create_mesh_object("Sailor_Collar", bm_col, col, mat_navy, subsurf=1)
    sw = collar.modifiers.new("Shrinkwrap", 'SHRINKWRAP')
    sw.target = blouse
    sw.wrap_method = 'NEAREST_SURFACEPOINT'
    sw.offset = 0.006
    sol_c = collar.modifiers.new("Solidify", 'SOLIDIFY')
    sol_c.thickness = 0.0035
    sol_c.offset = 1.0

    # Two White Parallel Stripes on Collar
    for idx, inset in enumerate([0.012, 0.025]):
        s_pts = [collar_out[i % n_c].lerp(collar_in[i % n_c], inset / 0.11) for i in range(n_c + 1)]
        st = create_curve_tube(f"Collar_Stripe_{idx}", s_pts, [0.0022] * len(s_pts), col, mat_stripe, bevel_res=3, res_u=6)
        sw_s = st.modifiers.new("Shrinkwrap", 'SHRINKWRAP')
        sw_s.target = collar
        sw_s.wrap_method = 'NEAREST_SURFACEPOINT'
        sw_s.offset = 0.004

    # 3. Light Blue Ribbon / Neckerchief at V-neck
    bm_k = bmesh.new()
    bmesh.ops.create_uvsphere(bm_k, u_segments=16, v_segments=12, radius=0.018)
    for v in bm_k.verts:
        v.co.x *= 1.15
        v.co.y *= 0.60
        v.co.z *= 0.85
    knot = create_mesh_object("Ribbon_Knot", bm_k, col, mat_ribbon, subsurf=1)
    knot.location = (0.0, -0.125, cz_front_v + 0.005)
    for side, dx in [(-1, -0.048), (1, 0.042)]:
        t_pts = [
            (0.0, -0.125, cz_front_v),
            (dx * 0.55, -0.132, cz_front_v - 0.055),
            (dx * 0.90, -0.132, cz_front_v - 0.115),
            (dx * 1.10, -0.128, cz_front_v - 0.170),
        ]
        create_curve_tube(f"Ribbon_Tail_{side}", t_pts, [0.010, 0.018, 0.015, 0.003], col, mat_ribbon, bevel_res=4, res_u=8)

    # 4. Dark Navy Pleated Skirt (from waist down to mid-thigh)
    bm_sk = bmesh.new()
    pleats = 22
    pts_per_pleat = 4
    total_pts = pleats * pts_per_pleat
    z_top = p_waist.z + 0.015
    z_bot = p_knee_l.z + 0.14
    top_v, bot_v = [], []
    for i in range(total_pts):
        ang = 2.0 * math.pi * i / total_pts
        ph = (i % pts_per_pleat) / pts_per_pleat
        depth = 0.018 if ph in (0.25, 0.5) else -0.006
        rx_t = 0.135 + 0.003 * (1 if ph < 0.5 else -1)
        ry_t = 0.095 + 0.003 * (1 if ph < 0.5 else -1)
        rx_b = 0.235 + depth
        ry_b = 0.195 + depth
        top_v.append(bm_sk.verts.new((rx_t * math.cos(ang), ry_t * math.sin(ang) - 0.012, z_top)))
        bot_v.append(bm_sk.verts.new((rx_b * math.cos(ang), ry_b * math.sin(ang) - 0.012, z_bot)))
    for i in range(total_pts):
        ni = (i + 1) % total_pts
        bm_sk.faces.new((top_v[i], top_v[ni], bot_v[ni], bot_v[i]))
    bmesh.ops.solidify(bm_sk, geom=bm_sk.faces[:], thickness=0.0035)
    create_mesh_object("Pleated_Skirt", bm_sk, col, mat_skirt, subsurf=1)

    # 5. White Calf-High Socks (extracted directly from posed lower legs)
    create_fitted_garment_from_human(
        human_eval, human, "White_Socks",
        z_min=p_foot_l.z - 0.02,
        z_max=p_knee_l.z - 0.03,
        x_max=0.30,
        offset=0.003,
        col=col,
        mat=mat_socks,
        include_arms=False,
    )

    # 6. Black Leather Loafers fitted to posed feet
    for side_char, p_foot, rot_z in [("L", p_foot_l, -6), ("R", p_foot_r, 6)]:
        bm_s = bmesh.new()
        bmesh.ops.create_uvsphere(bm_s, u_segments=20, v_segments=14, radius=0.064)
        for v in bm_s.verts:
            v.co.x *= 0.72
            v.co.y *= 1.95
            v.co.z *= 0.58
            if v.co.z < -0.012:
                v.co.z = -0.012
        shoe = create_mesh_object(f"Loafer_{side_char}", bm_s, col, mat_shoe, subsurf=1)
        shoe.location = (p_foot.x, p_foot.y - 0.068, 0.032)
        shoe.rotation_euler = (0, 0, math.radians(rot_z))

    # Mask human body vertices covered by blouse, skirt, socks, and loafers
    mask_human_under_clothes(human, human_eval, p_waist.z, p_neck.z, p_knee_l.z, p_foot_l.z)

    # 7. Navy School Bag held in posed Right Hand
    bm_b = bmesh.new()
    bmesh.ops.create_cube(bm_b, size=1.0)
    for v in bm_b.verts:
        v.co.x *= 0.12
        v.co.y *= 0.34
        v.co.z *= 0.24
    bmesh.ops.bevel(bm_b, geom=bm_b.edges[:], offset=0.016, segments=3, affect='EDGES')
    bag = create_mesh_object("School_Bag", bm_b, col, mat_bag, subsurf=1)
    bag.location = (p_hand_r.x - 0.02, p_hand_r.y - 0.01, p_hand_r.z - 0.28)
    bag.rotation_euler = (math.radians(6), math.radians(-8), math.radians(-10))
    for sy in (-0.075, 0.075):
        s_pts = [
            (-0.02, sy, 0.11),
            (-0.01, sy * 0.65, 0.21),
            (0.0, sy * 0.15, 0.29),
            (0.01, -sy * 0.3, 0.26),
            (0.02, -sy * 0.6, 0.11),
        ]
        strap = create_curve_tube(f"Bag_Strap_{sy:.2f}", s_pts, [0.008] * len(s_pts), col, mat_bag)
        strap.parent = bag

    # 8. Realistic Dark Hair: Fitted Skull Cap + Layered Bangs + 2 Long Braids
    hc = Vector((p_head.x, p_head.y - 0.008, p_head.z + 0.065))
    bm_cap = bmesh.new()
    bmesh.ops.create_uvsphere(bm_cap, u_segments=32, v_segments=24, radius=0.108)
    to_del = [v for v in bm_cap.verts if (v.co.y < -0.015 and v.co.z < 0.035) or (v.co.z < -0.05 and v.co.y < 0.04)]
    bmesh.ops.delete(bm_cap, geom=to_del, context='VERTS')
    for v in bm_cap.verts:
        v.co.x *= 0.88
        v.co.y *= 1.02
    cap = create_mesh_object("Hair_Cap", bm_cap, col, mat_hair, subsurf=2)
    cap.location = hc

    # Layered natural bangs (11 overlapping soft tapered strands)
    for idx in range(11):
        t = (idx - 5) / 5.0
        xt = t * 0.075
        pts = [
            hc + Vector((xt * 0.5, -0.03, 0.105)),
            hc + Vector((xt * 0.95, -0.088, 0.068)),
            hc + Vector((xt * 1.05, -0.102, 0.036)),
            hc + Vector((xt * 1.08, -0.098, 0.012 + 0.004 * math.cos(t * 2.5))),
        ]
        create_curve_tube(f"Hair_Bang_{idx}", pts, [0.010, 0.015, 0.013, 0.0015], col, mat_hair, bevel_res=3, res_u=8)

    # Side face-framing strands
    for side in (-1, 1):
        pts = [
            hc + Vector((side * 0.072, -0.025, 0.055)),
            hc + Vector((side * 0.088, -0.045, 0.005)),
            hc + Vector((side * 0.082, -0.055, -0.050)),
            hc + Vector((side * 0.072, -0.055, -0.105)),
        ]
        create_curve_tube(f"Hair_Side_{side}", pts, [0.008, 0.011, 0.008, 0.0015], col, mat_hair)

    # Two Detailed Long 3-Strand Braids
    for side_char, sx in [("L", 1), ("R", -1)]:
        p0 = hc + Vector((sx * 0.086, 0.012, -0.025))
        p1 = hc + Vector((sx * 0.125, -0.060, -0.175))
        p2 = hc + Vector((sx * 0.115, -0.105, -0.345))
        def bez(t):
            return ((1 - t) ** 2) * p0 + 2 * (1 - t) * t * p1 + (t ** 2) * p2

        steps = 44
        for s_idx in range(3):
            phase = s_idx * (2.0 * math.pi / 3.0)
            pts, rads = [], []
            for i in range(steps + 1):
                t = i / steps
                c = bez(t)
                tang = (bez(min(1.0, t + 0.01)) - bez(max(0.0, t - 0.01))).normalized()
                ref = Vector((0, -1, 0)) if abs(tang.y) < 0.9 else Vector((1, 0, 0))
                right = tang.cross(ref).normalized()
                fwd = right.cross(tang).normalized()
                freq = 10.0 * 2.0 * math.pi
                off = right * (0.0095 * (1 - 0.35 * t) * math.sin(freq * t + phase)) + fwd * (0.005 * (1 - 0.35 * t) * math.cos(freq * t + phase))
                pts.append(c + off)
                rads.append(0.0078 * (1 - 0.42 * (t ** 1.2)))
            create_curve_tube(f"Braid_{side_char}_S{s_idx}", pts, rads, col, mat_hair, bevel_res=3, res_u=6)

        bm_tie = bmesh.new()
        bmesh.ops.create_uvsphere(bm_tie, u_segments=12, v_segments=8, radius=0.009)
        for v in bm_tie.verts:
            v.co.z *= 0.45
        tie = create_mesh_object(f"Braid_{side_char}_Tie", bm_tie, col, mat_tie, subsurf=1)
        tie.location = bez(0.86)
        create_curve_tube(f"Braid_{side_char}_Tip", [bez(0.86), bez(0.93), bez(1.02)], [0.007, 0.009, 0.0015], col, mat_hair)


# ---------------------------------------------------------------------------
# 5. Studio Lighting & Cycles Render
# ---------------------------------------------------------------------------

def setup_studio_and_render(col):
    bm_f = bmesh.new()
    bmesh.ops.create_grid(bm_f, x_segments=10, y_segments=10, size=4.0)
    mat_floor = make_simple_material("Studio_Floor", (0.82, 0.84, 0.87), roughness=0.88)
    create_mesh_object("Studio_Floor", bm_f, col, mat_floor, subsurf=0)

    world = bpy.data.worlds.new("Natural_World")
    bpy.context.scene.world = world
    bg = world.node_tree.nodes.get("Background")
    if bg:
        bg.inputs[0].default_value = (0.76, 0.83, 0.92, 1.0)
        bg.inputs[1].default_value = 0.75

    def add_light(name, loc, rot_deg, energy, size, color):
        ld = bpy.data.lights.new(name, type='AREA')
        ld.energy = energy
        ld.size = size
        ld.color = color
        lo = bpy.data.objects.new(name, ld)
        link_to_collection(lo, col)
        lo.location = loc
        lo.rotation_euler = tuple(math.radians(a) for a in rot_deg)

    add_light("Key_Sun", (2.0, -2.5, 2.6), (55, 0, 38), 240, 1.8, (1.0, 0.97, 0.92))
    add_light("Fill_Soft", (-2.2, -1.8, 1.6), (72, 0, -48), 95, 2.5, (0.86, 0.92, 1.0))
    add_light("Rim_Back", (0.2, 2.2, 2.2), (-60, 0, 180), 160, 1.5, (1.0, 0.98, 0.94))

    def add_cam(name, loc, target, lens=55):
        cd = bpy.data.cameras.new(name)
        cd.lens = lens
        co = bpy.data.objects.new(name, cd)
        link_to_collection(co, col)
        co.location = loc
        co.rotation_euler = (Vector(target) - Vector(loc)).to_track_quat('-Z', 'Y').to_euler()
        return co

    cam_front = add_cam("Cam_Front", (0.0, -3.1, 0.95), (0.0, 0.0, 0.80), lens=55)
    cam_closeup = add_cam("Cam_Closeup", (0.22, -1.05, 1.32), (0.0, -0.02, 1.24), lens=65)

    scene = bpy.context.scene
    scene.render.engine = 'CYCLES'
    scene.cycles.device = 'CPU'
    scene.cycles.samples = 28
    scene.cycles.use_denoising = True
    scene.render.resolution_x = 768
    scene.render.resolution_y = 1024
    scene.render.image_settings.file_format = 'PNG'

    scene.camera = cam_front
    bpy.ops.wm.save_as_mainfile(filepath=BLEND_PATH)

    for cam, fname in [(cam_front, "render_front.png"), (cam_closeup, "render_closeup.png")]:
        scene.camera = cam
        scene.render.filepath = os.path.join(OUT_DIR, fname)
        bpy.ops.render.render(write_still=True)


def main():
    clear_scene()
    col_char = get_or_create_collection("RealisticStudent")
    col_studio = get_or_create_collection("Studio")

    human, rig = create_and_pose_human(col_char)
    human_eval = add_facial_details(human, col_char)
    build_clothing_and_hair(human, human_eval, rig, col_char)
    setup_studio_and_render(col_studio)
    print("DONE! Saved:", BLEND_PATH)


if __name__ == "__main__":
    main()
