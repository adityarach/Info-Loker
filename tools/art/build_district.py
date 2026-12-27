"""Bake INFO LOKER's road fleet and streetscape in metres with Blender 5 (bpy).
Local Blender axes: right X, forward Y, up Z. glTF forward is -Z.
"""
import argparse
import math
from math import cos, sin, pi, tau
from pathlib import Path
from collections import defaultdict
import bpy
import bmesh
from mathutils import Vector, Euler

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--only", nargs="+", help="Only export these model names")
selection = parser.parse_args().only

OUT = Path(__file__).resolve().parents[2] / "apps/info_loker/assets/models/kota"
OUT.mkdir(parents=True, exist_ok=True)
bpy.ops.wm.read_factory_settings(use_empty=True)
palette = {}
parts = defaultdict(list)
black, tyre, steel, silver = "192025", "111419", "566171", "bdcbd0"
glass, lamp, brake, amber = "243c4b", "fff2c6", "bf2026", "ff981e"
white, dark, tan, wood = "f8f4e7", "313236", "ae7247", "724433"
car_glass = "car_glass"
interior, upholstery, upholstery_trim = "232830", "383e48", "505866"
group = "body"


def material(color):
    if color not in palette:
        if color == car_glass:
            m = bpy.data.materials.new("car_glass")
            m.diffuse_color = (0.24, 0.42, 0.56, 0.30)
            m.metallic = 0.16
            m.roughness = 0.06
            m.blend_method = 'BLEND'
            m.use_nodes = True
            shader = m.node_tree.nodes.get("Principled BSDF")
            shader.inputs["Base Color"].default_value = (0.24, 0.42, 0.56, 1.0)
            shader.inputs["Metallic"].default_value = 0.16
            shader.inputs["Roughness"].default_value = 0.06
            shader.inputs["Alpha"].default_value = 0.30
            palette[color] = m
            return m
        m = bpy.data.materials.new(color)
        m.diffuse_color = [((int(color[i:i+2], 16)/255)**2.2) for i in (0, 2, 4)] + [1]
        m.metallic = .78 if color in (silver, steel) else .04
        m.roughness = .19 if color in (glass, lamp, silver) else .38 if color in (steel, brake, amber) else .60
        m.use_nodes = True
        shader = m.node_tree.nodes.get("Principled BSDF")
        shader.inputs["Base Color"].default_value = m.diffuse_color
        shader.inputs["Metallic"].default_value = m.metallic
        shader.inputs["Roughness"].default_value = m.roughness
        palette[color] = m
    return palette[color]


def shape(points, faces, col, smooth=False, bevel=0):
    parts[group].append((points, faces, col, smooth, bevel))


def box(c, size, col, b=.018, rot=(0,0,0)):
    m = Euler(rot).to_matrix()
    p = [Vector(c) + m @ Vector((i*size[0]/2,j*size[1]/2,k*size[2]/2))
         for k in (-1,1) for i,j in [(-1,-1),(1,-1),(1,1),(-1,1)]]
    shape(p, [(3,2,1,0),(4,5,6,7)]+[(i,(i+1)%4,4+(i+1)%4,4+i) for i in range(4)],
          col, False, min(b,min(size)*.45))


def skin(rows, col, caps=True, smooth=True):
    n = len(rows[0])
    p = [v for row in rows for v in row]
    faces = [(j+i,j+(i+1)%n,j+n+(i+1)%n,j+n+i)
             for j in range(0,len(p)-n,n) for i in range(n)]
    if caps:
        faces += [tuple(reversed(range(n))),tuple(range(len(p)-n,len(p)))]
    shape(p, faces, col, smooth)


def tube(a, b, radius, color, n=12, tip=None):
    a,b = Vector(a),Vector(b)
    axis = (b-a).normalized()
    u = axis.orthogonal().normalized()
    v = axis.cross(u)
    skin([[c+(u*cos(i*tau/n)+v*sin(i*tau/n))*r for i in range(n)]
          for c,r in [(a,radius),(b,tip or radius)]],color)


def arc(x,y,z, radius, thickness, color, start=0, end=tau, n=36, width=1):
    skin([[(x+thickness*width*sin(j*tau/12),y+(radius+thickness*cos(j*tau/12))*cos(a),
            z+(radius+thickness*cos(j*tau/12))*sin(a)) for j in range(12)]
          for a in (start+(end-start)*i/n for i in range(n+1))],color,end-start<tau)


def hull(profile, color, n=20, power=.7, x=0):
    def signed(a):
        return math.copysign(abs(a)**power,a)
    # (distance along frame, centre height, half-width, half-height)
    skin([[(x+w*signed(cos(i*tau/n)),y,z+h*signed(sin(i*tau/n))) for i in range(n)]
          for y,z,w,h in profile],color)


def oval(c, size, col):
    x,y,z = c
    w,d,h = size
    hull([(y+d*sin(a), z, w*cos(a), h*cos(a)) for a in
          (-1.55+3.1*i/12 for i in range(13))], col, 20, 1, x)


def bake(name):
    if selection and name not in selection:
        parts.clear()
        return
    bpy.ops.object.select_all(action='SELECT')
    bpy.ops.object.delete(use_global=False)
    low = 10.
    for label, solids in parts.items():
        bm = bmesh.new()
        colors = []
        for pts,faces,col,smooth,b in solids:
            vs = [bm.verts.new(v) for v in pts]
            if col not in colors:
                colors.append(col)
            for row in faces:
                f = bm.faces.new([vs[k] for k in row])
                f.material_index = colors.index(col)
                f.smooth = smooth and len(row)<=4
            if b:
                edges = {e for v in vs for e in v.link_edges}
                result = bmesh.ops.bevel(bm,geom=list(edges)+vs,offset=b,segments=3,affect='EDGES')
                for f in result['faces']:
                    f.smooth=True
                    f.material_index=colors.index(col)
        bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces))
        center = Vector((0,0,0))
        if label == "DriverDoor":
            center = Vector((.87, .98, 1.01))
        if label == "Stand":
            center = Vector((0,-.223,.32))
        if label.startswith("Wheel"):
            center = Vector([float(k) for k in label.split("_")[1:]])
        for v in bm.verts:
            low = min(low, v.co.z)
            v.co -= center
        mesh = bpy.data.meshes.new(label)
        bm.to_mesh(mesh)
        bm.free()
        for c in colors:
            mesh.materials.append(material(c))
        obj = bpy.data.objects.new(label,mesh)
        bpy.context.collection.objects.link(obj)
        obj.location = center
    assert abs(low)<.006, (name,low)
    bpy.ops.export_scene.gltf(filepath=str(OUT/(name+".glb")),export_format="GLB",
                              export_animations=False,export_yup=True,export_cameras=False)
    parts.clear()


def wheel(y,r,w,spokes,car=False,x=0):
    global group
    group = f"Wheel_{x}_{y}_{r}"
    t = .092 if car else min(.064,w*.84)
    rim = r-1.68*t
    arc(x,y,r,r-t,t,tyre,n=48,width=w/t)
    arc(x,y,r,rim,.017,silver,n=40,width=w/.018)
    for s in (-1,1):
        arc(x+s*w*.88,y,r,r-t,.004,"36393f",n=40)
    def disc(radius,half,color):
        tube((x-half,y,r),(x+half,y,r),radius,color,32)
    disc(rim*.82,w*.24,steel)
    disc(rim*.33,w*1.05,silver)
    for i in range(spokes):
        a = i*tau/spokes
        for s in (-1,1):
            tube((x+s*w*.82,y,r),(x+s*w*.68,y+rim*cos(a),r+rim*sin(a)),
                 .017 if spokes<=10 else .0035, silver if spokes>10 or car else black,8)
            if car:
                tube((x+s*w,y+.036*cos(a),r+.036*sin(a)),
                     (x+s*w*1.14,y+.036*cos(a),r+.036*sin(a)),.009,black,6)
    group="body"


def bike(kind,paint):
    cruiser = kind=="cruiser"
    electric = kind=="listrik"
    classic = kind=="klasik"
    step = classic or kind=="bebek"
    scooter = not step and not cruiser
    wb = .80 if cruiser else .615 if step else .645
    r = .345 if cruiser else .298 if step else .255
    w = .092 if cruiser else .049 if step else .064
    chrome = silver if classic or cruiser else steel
    for s in (-1,1):
        y=s*wb
        wheel(y,r,w,24 if classic or cruiser else 6)
        arc(0,y,r,r+.054,.023,paint if s==1 else black,.26,2.78,22,4.1 if cruiser else 3.35)
        for side in (-1,1):
            x=side*(w+.029)
            tube((x,y,r),(x,.385,.965) if s==1 else (x,.07,.33),.026,chrome)
            if s==1:
                tube((x,y,r),(x,(wb+.385)/2,(r+.965)/2),.032,steel)
            else:
                tube((x,y,r),(x,-.50,.676),.029,silver)
                for i in range(7):
                    f=.32+i*.065
                    oval((x,y+(.50*-1-y)*f,r+(.676-r)*f),(.036,.036,.012),black)
    # Frame, saddle (authentic ~0.785m seat height), grips and rear-view mirrors
    tube((0,-.66,.685),(0,.20,.30),.061,black)
    tube((0,.20,.30),(0,.398,.985),.059,steel)
    hull([(-wb-.14,.765,.032,.018),(-wb,.795,.148,.058),(-.39,.785,.158,.064),
          (-.18,.745,.134,.054),(-.08,.745,.083,.034)],"603a2d" if electric else "202024")
    for side in (-1,1):
        tube((0,.39,1.005),(side*.29,.33,1.115),.017,chrome)
        tube((side*.246,.34,1.109),(side*.377,.309,1.108),.024,black)
        tube((side*.236,.34,1.111),(side*.332,.39,1.300),.008,chrome)
        oval((side*.341,.385,1.300),(.069,.022,.042),black)
        oval((side*.341,.375,1.300),(.06,.018,.033),silver)
        # Widened footrest bar aligned under Ride clip boots (z=0.26, y=-0.04, |x|=0.273)
        tube((0,-.04,.255),(side*.305,-.04,.255),.022,black)
        box((side*.255,-.04,.258),(.11,.13,.022),dark,.006)
        oval((side*.118,.485,.940),(.026,.036,.020),amber)
        oval((side*.116,-wb-.130,.645),(.025,.038,.022),amber)
    if cruiser:
        hull([(-.85,.64,.09,.02),(-.62,.65,.168,.063),(-.18,.61,.115,.05)],paint)
        hull([(-.137,.705,.055,.062),(.06,.756,.171,.131),(.245,.789,.178,.155),(.366,.778,.051,.061)],paint)
        for s in (-1,1):
            for i in range(9):
                f=i/9
                box((0,.065+s*(.056+.076*f),.382+.199*f),(.32,.126,.019),chrome if i%2 else black,.006,(s*-.35,0,0))
            tube((s*.13,.02,.36),(s*.19,.02,.36),.117,chrome,28)
            tube((s*.188,.14,.49),(s*.19,.02,.22),.032,silver)
            tube((s*.19,.02,.22),(s*.19,-.85,.246),.039,silver)
        tube((0,.42,.904),(0,.57,.904),.111,black,32)
        tube((0,.56,.904),(0,.581,.904),.096,lamp,32)
    else:
        hull([(-wb-.16,.63,.05,.044),(-wb,.638,.159,.078),(-.35,.564,.179,.125),
              (-.165,.507,.147,.16),(-.048,.394,.072,.055)],paint)
        for side in (-1,1):
            tube((side*.153,-.64,.66),(side*.174,-.284,.586),.013,"ffcd65" if step else silver)
        if step:
            tube((0,-.134,.49),(0,.22,.36),.102,paint)
            hull([(.09,.406,.081,.062),(.269,.556,.159,.229),(.387,.709,.147,.151),(.46,.766,.081,.081)],white if classic else paint)
            tube((-.17,-.083,.355),(.17,-.083,.355),.115,steel,32)
            box((0,-.48,.439),(.196,.39,.088),black)
        else:
            # Lower scooter floorboard so Ride boots rest cleanly on top without clipping
            box((.0,.053,.215),(.365,.538,.090),paint,.036)
            box((.0,.047,.255),(.316,.489,.022),black)
            hull([(.14,.359,.135,.084),(.225,.498,.186,.225),(.364,.658,.213,.235),(.49,.8,.139,.086)],paint)
            box((-.085,-.446,.307),(.144,.47,.195),black,.064)
            if electric:
                tube((-.088,-wb,r),(.088,-wb,r),.13,steel,32)
                arc(.09,-wb,r,.106,.007,"49efdb")
        oval((0,.394,.999),(.189,.119,.092),paint)
        if electric:
            tube((0,.438,1),(0,.526,1),.092,chrome,32)
            tube((0,.516,1),(0,.537,1),.08,lamp,32)
        else:
            box((0,.491,.999),(.22,.068,.105),lamp,.032)
        if not electric:
            tube((.142,.018,.293),(.169,-.39,.19),.022,chrome)
            tube((.169,-.337,.209),(.169,-.778,.327),.058,black,20)
            tube((.176,-.38,.24),(.176,-.732,.341),.048,chrome,20)
            tube((.169,-.771,.326),(.169,-.795,.332),.034,steel)
    box((0,-wb-.151,.651),(.17,.042,.068),brake)
    box((0,-wb-.154,.539),(.218,.02,.097),black,.007,(.18,0,0))
    for i in range(-3,4):
        box((i*.023,-wb-.168,.546),(.012,.005,.036),white,.001)
    # Underbody centre stand. Animated independently by the runtime.
    global group
    group="Stand"
    for side in (-1,1):
        tube((side*.116,-.223,.32),(side*.15,-.285,.013),.014,steel)
        tube((side*.15,-.307,.014),(side*.15,-.236,.014),.014,black)
    group="body"
    if not cruiser:
        box((0,.515,.81),(.225,.019,.087),black,.008,(-.17,0,0))
        for i in range(-3,4):
            box((.025*i,.527,.81),(.011,.004,.041),white,.001)
        for s in (-1,1):
            tube((s*.132,.47,.895),(s*.132,.517,.895),.029,amber)
            tube((s*.142,.286,.70),(s*.11,.18,.445),.012,silver if classic else steel)
    bake(kind)


for model,col in [('klasik','672538'),('cruiser','272531'),('bebek','2260aa'),
                  ('matic','c7312a'),('listrik','45b8ab')]:
    bike(model,col)


def steering_wheel(cx, cy, cz, r, tilt=-0.42):
    # Right-hand-drive steering wheel angled back toward the driver's hands.
    m = Euler((tilt, 0, 0)).to_matrix()
    center = Vector((cx, cy, cz))
    pts_n = 16
    ring = [center + m @ Vector((r * cos(i * tau / pts_n), 0, r * sin(i * tau / pts_n)))
            for i in range(pts_n)]
    for i in range(pts_n):
        tube(ring[i], ring[(i + 1) % pts_n], 0.017, black, 8)
    tube(center, center + m @ Vector((0, 0.24, -0.05)), 0.028, dark, 10)
    oval(center, (0.055, 0.032, 0.055), upholstery_trim)
    for a in (0, pi, -pi / 2):
        tube(center, center + m @ Vector((r * cos(a), 0, r * sin(a))), 0.013, steel, 8)


def van(medical):
    paint = "f6f4ed" if medical else "1389ab"
    trim = "cd3e36" if medical else "ffc93f"
    top = 2.25 if medical else 1.98
    def pane(corners):
        shape(corners, [(0, 1, 2, 3)], car_glass)
    for x in [-.78, .78]:
        for y in [-1.32, 1.32]:
            wheel(y, .316, .112, 8, True, x)
    # Hollow cab-over van: floor pan (top z=0.35), lower side walls, nose, roof, pillars
    box((0, -0.02, 0.315), (1.66, 4.16, 0.07), black, 0.018)
    # Dark interior carpet slab
    box((0, -0.02, 0.355), (1.56, 4.02, 0.015), interior, 0.005)
    # Front nose / lower cowl below windscreen (flush with bumper and side waist walls)
    box((0, 1.88, 0.695), (1.76, 0.52, 0.69), paint, 0.065)
    box((0, 1.90, 1.065), (1.74, 0.48, 0.09), paint, 0.038)
    # Rear lower door / tailgate wall (below rear window)
    box((0, -2.06, 0.695), (1.74, 0.14, 0.69), paint, 0.05)
    # Roof shell
    box((0, -0.26, top - 0.045), (1.72, 3.68, 0.11), white if not medical else paint, 0.055)
    # Front windscreen bezel + translucent single-pane glass
    pane([(-0.80, 1.91, 1.08), (0.80, 1.91, 1.08), (0.76, 1.48, top - 0.09), (-0.76, 1.48, top - 0.09)])
    tube((-0.82, 1.91, 1.08), (0.82, 1.91, 1.08), 0.024, black, 10)
    tube((-0.78, 1.48, top - 0.09), (0.78, 1.48, top - 0.09), 0.024, black, 10)
    for x in (-.43, .23):
        tube((x, 1.90, 1.11), (x + .27, 1.79, 1.29), 0.011, black)
    # Dashboard + RHD steering wheel (driver sits at glTF (0.43, 0.31, -1.06) -> Bl (0.43, 1.06, 0.31))
    box((0, 1.66, 0.90), (1.56, 0.36, 0.34), interior, 0.04)
    box((0.43, 1.62, 1.10), (0.36, 0.24, 0.11), upholstery_trim, 0.025)
    steering_wheel(0.43, 1.35, 1.26, 0.185, -0.52)
    # Front driver & co-driver seats (cushion top z=0.75)
    for sx in (-0.43, 0.43):
        box((sx, 1.04, 0.52), (0.44, 0.42, 0.34), dark, 0.02)
        box((sx, 1.04, 0.70), (0.48, 0.48, 0.11), upholstery, 0.035)
        box((sx, 0.80, 1.02), (0.46, 0.11, 0.56), upholstery, 0.035, (0.14, 0, 0))
        box((sx, 0.75, 1.38), (0.24, 0.09, 0.16), upholstery_trim, 0.03)
    if medical:
        # Bulkhead with clear interior window + medical stretcher + left attendant bench
        box((0, 0.42, 0.72), (1.60, 0.06, 0.74), white, 0.015)
        for sx in (-0.70, 0.70):
            box((sx, 0.42, 1.56), (0.20, 0.06, 1.02), white, 0.015)
        box((0, 0.42, top - 0.18), (1.60, 0.06, 0.24), white, 0.015)
        pane([(-0.60, 0.42, 1.10), (0.60, 0.42, 1.10), (0.60, 0.42, 1.88), (-0.60, 0.42, 1.88)])
        # Rear stretcher frame + white mattress + teal blanket + pillow
        for sx in (-0.06, 0.46):
            for sy in (-1.45, -0.15):
                tube((sx, sy, 0.36), (sx, sy, 0.72), 0.022, silver, 8)
            tube((sx, -1.55, 0.72), (sx, -0.05, 0.72), 0.024, silver, 8)
        box((0.20, -0.80, 0.80), (0.62, 1.72, 0.12), white, 0.035)
        box((0.20, -1.04, 0.87), (0.60, 1.08, 0.04), "2a8580", 0.015)
        box((0.20, -0.14, 0.88), (0.42, 0.28, 0.08), "dce8eb", 0.025)
        # Attendant bench along left wall
        box((-0.62, -0.86, 0.56), (0.36, 1.76, 0.38), "2c4558", 0.03)
        box((-0.76, -0.86, 0.94), (0.09, 1.76, 0.44), "2c4558", 0.025)
    else:
        # Authentic Indonesian angkot: opposing side-facing vinyl benches + overhead grab rails
        for s in (-1, 1):
            box((s * 0.62, -0.80, 0.56), (0.38, 2.02, 0.34), upholstery, 0.035)
            box((s * 0.62, -0.80, 0.74), (0.40, 2.02, 0.07), "4e2f34", 0.025)
            box((s * 0.77, -0.80, 0.98), (0.08, 2.02, 0.42), "4e2f34", 0.025)
            tube((s * 0.52, -1.72, top - 0.22), (s * 0.52, 0.34, top - 0.22), 0.016, silver, 8)
    for side in [-1, 1]:
        # Thin lower body waist wall (leaves interior wide open!)
        box((side * 0.845, -0.18, 0.695), (0.075, 3.84, 0.69), paint, 0.025)
        # Inner trim band
        box((side * 0.802, -0.18, 0.72), (0.02, 3.80, 0.62), interior, 0.008)
        for y in (-1.32, 1.32):
            arc(side * .866, y, .316, .346, .026, black, .04, 3.10, 24)
        # Pillars connecting beltline (1.04) to roof (top - 0.09)
        tube((side * 0.83, 1.92, 1.04), (side * 0.78, 1.48, top - 0.09), 0.044, paint, 10)
        for py in (0.42, -0.78, -2.02):
            tube((side * 0.83, py, 1.04), (side * 0.82, py, top - 0.09), 0.045, paint, 10)
        # Front cab window (translucent car_glass on BOTH angkot & ambulans!)
        pane([(side * 0.835, 0.46, 1.06), (side * 0.835, 1.88, 1.06),
              (side * 0.79, 1.47, top - 0.11), (side * 0.825, 0.46, top - 0.11)])
        # Top/bottom slim rubber window trim on front cab
        tube((side * 0.84, 0.45, 1.055), (side * 0.84, 1.88, 1.055), 0.018, black, 8)
        # Rear side body: solid medical panel with red cross on ambulans, translucent windows on angkot
        if medical:
            box((side * 0.84, -0.80, (1.04 + top - 0.07) * 0.5), (0.07, 2.50, top - 1.11), paint, 0.02)
            box((side * 0.881, -0.52, 1.492), (.034, .621, .166), trim)
            box((side * 0.881, -0.52, 1.492), (.032, .17, .629), trim)
        else:
            for ya, yb in [(-0.74, 0.38), (-1.98, -0.82)]:
                pane([(side * 0.835, ya, 1.06), (side * 0.835, yb, 1.06),
                      (side * 0.825, yb, top - 0.11), (side * 0.825, ya, top - 0.11)])
                tube((side * 0.84, ya, 1.055), (side * 0.84, yb, 1.055), 0.018, black, 8)
            # Angkot side sliding door track and passenger step
            box((side * .909, -.155, .343), (.162, 1.06, .064), black)
            box((side * .906, -.78, 1.045), (.022, 1.26, .028), steel)
        # Door handles & livery stripes
        box((side * .888, 0.72, 0.94), (.029, .173, .044), black)
        box((side * .888, -0.45, 0.94), (.029, .173, .044), black)
        box((side * .886, 0, .816), (.021, 4.117, .162), trim)
        box((side * .888, 0, .696), (.02, 4.105, .035), white)
        # Side mirrors anchored cleanly to lower A-pillar corner (never blocking cab glass!)
        tube((side * 0.84, 1.72, 1.08), (side * 1.01, 1.76, 1.20), 0.020, black)
        box((side * 1.02, 1.77, 1.26), (0.13, 0.11, 0.22), black, 0.04)
        box((side * 1.02, 1.71, 1.26), (0.10, 0.02, 0.18), silver)
        # Headlights & taillights (coords synced with effects.rs!)
        box((side * .658, 2.125, .884), (.371, .056, .168), lamp)
        box((side * .808, 2.147, .89), (.059, .039, .147), amber)
        box((side * .752, -2.122, .805), (.146, .064, .348), brake)
        box((side * .752, -2.159, .868), (.135, .018, .072), amber)
    # Rear upper panel: solid shell for ambulance red-cross decal, translucent glass for angkot
    if medical:
        box((0, -2.06, (1.04 + top - 0.07) * 0.5), (1.72, 0.08, top - 1.11), paint, 0.025)
    else:
        pane([(-0.76, -2.04, 1.06), (0.76, -2.04, 1.06), (0.76, -2.04, top - 0.11), (-0.76, -2.04, top - 0.11)])
        tube((-0.78, -2.05, 1.055), (0.78, -2.05, 1.055), 0.024, black, 8)
    for y in (-2.13, 2.13):
        box((0, y, .484), (1.823, .186, .193), black, .067)
        box((0, y * 1.049, .492), (.436, .021, .121), trim if not medical else white)
    box((0, 2.138, .864), (.931, .052, .327), black)
    for i in range(4):
        box((0, 2.172, .76 + i * .069), (.865, .024, .018), silver)
    if medical:
        box((0, 1.02, top + .072), (1.25, .323, .084), black)
        for s, col in [(-1, brake), (1, "285fee")]:
            box((s * .304, 1.02, top + .156), (.596, .28, .117), col, .049)
    else:
        box((0, 1.219, top + .118), (.80, .30, .211), white, .071)
        box((0, 1.374, top + .12), (.68, .02, .119), trim)
    tube((.61, -1.71, .25), (.61, -2.18, .235), .036, steel, 18)
    bake("ambulans" if medical else "angkot")


van(False)
van(True)


def roof(w,d,h,peak):
    a,b=w/2,d/2
    ridge=max(.17,a-b*.72)
    p=[(-a,-b,h),(a,-b,h),(a,b,h),(-a,b,h),(-ridge,0,h+peak),(ridge,0,h+peak)]
    shape(p,[(0,1,5,4),(1,2,5),(2,3,4,5),(3,0,4),(0,3,2,1)],"a4492f")
    for i in range(4):
        tube(p[i],p[4 if i in (0,3) else 5],.078,"cf7545")
        tube(p[i],p[(i+1)%4],.072,"763723")
    tube(p[4],p[5],.094,"df8053")
    for i in range(1,10):
        t=i/10
        for s in (-1,1):
            x=a+(ridge-a)*t
            z=h+peak*t
            tube((-x,s*b*(1-t),z),(x,s*b*(1-t),z),.032,"bc5536",7)
            tube((s*a*(1-t)+s*ridge*t,-b*(1-t),z),(s*a*(1-t)+s*ridge*t,b*(1-t),z),.032,"b05238",7)
    box((0,0,h-.114),(w-.04,d-.04,.174),white,.04)


def window(x,y,z,w,h,frame):
    box((x,y,z),(w,.133,h),frame)
    box((x,y-.073,z),(w-.132,.062,h-.154),"385460")
    box((x,y-.114,z),(.047,.052,h-.02),frame)
    box((x,y-.114,z+h*.195),(w,.051,.05),frame)
    box((x,y-.072,z-h*.51),(w+.162,.225,.086),white)


def house(shop, tone, name):
    # Shop fronts and houses face -Y (+Z in Bevy).
    w = 5.86 if shop else 6.78
    d = 7.8 if shop else 5.8
    h = 6.95 if shop else 3.34
    y = -d/2
    box((0,0,h/2),(w,d,h),tone,.054)
    box((0,0,.18),(w+.08,d+.086,.36),"7b7d74",.025)
    for i in [-1,1]:
        for j in (-1,1):
            box((i*(w*.5-.132),j*(d*.5-.111),h/2),(.32,.308,h),white,.032)
        for z in ([1.66,5.113] if shop else [1.52]):
            for dy in [-1.55,1.55]:
                box((i*(w/2+.018),dy,z),(.062,1.418,1.52),wood)
                box((i*(w/2+.056),dy,z),(.023,1.27,1.38),glass)
                box((i*(w/2+.071),dy,z),(.041,.067,1.43),wood)
    if shop:
        box((0,y-.128,1.387),(.065,.23,2.75),black)
        for s in (-1,1):
            tube((s*.107,y-.194,1.06),(s*.107,y-.194,1.545),.017,silver)
        for x in [-1.886,-.672,.672,1.886]:
            window(x,y,1.50,1.21,2.74,black)
        for i in range(-6,7):
            box((.39*i,y-.069,2.944),(.269,.101,.131),"695849")
        box((0,y-.072,3.615),(5.40,.15,1.058),"fdf0ce")
        for x in (-1.58,0,1.58):
            window(x,y,5.25,1.39,1.934,wood)
        box((0,y-.423,4.186),(5.957,.979,.176),white)
        box((0,y-.856,5.188),(5.727,.101,.076),black)
        for i in range(-14,15):
            box((i*.20,y-.856,4.716),(.023,.03,.924),steel,.003)
        box((0,y-.293,6.601),(6.04,.812,.236),white)
        for i in (-1,1):
            for x in (2.477,2.591):
                box((i*x,y-.13,5.341),(.065,.206,2.16),wood)
        roof(6.5,8.76,h+.181,1.17)
    else:
        for x in (-1.857,1.857):
            window(x,y,1.54,1.72,1.558,wood)
            for z in (2.51,2.646,2.782):
                box((x,y-.069,z),(1.55,.07,.064),wood)
        box((0,y-.046,1.257),(1.42,.118,2.494),"4e322a")
        for s in [-1,1]:
            box((s*.319,y-.124,1.314),(.594,.095,2.29),tan)
            box((s*.319,y-.196,1.776),(.439,.055,.894),glass)
            box((s*.319,y-.196,.702),(.449,.049,.784),wood)
            tube((s*.084,y-.248,1.036),(s*.084,y-.248,1.357),.022,silver)
        box((0,y-.322,.073),(2.20,.59,.146),"d9d0bd")
        for x in [-3,3]:
            box((x,y-.576,1.537),(.213,.203,3.074),white)
            box((x,y-.576,.368),(.305,.294,.736),"635951")
        box((0,y-.323,3.003),(6.634,.905,.162),wood)
        box((-1.35,y-.873,2.754),(2.18,.095,.935),wood,.032)
        roof(7.624,7.42,3.464,1.792)
    bake(name)


house(False,"f3dbad","rumah")
house(False,"9bc8b7","rumah_hijau")
for i,wall in enumerate(["f2c878","9bc7bc","df9874","edeade"]):
    house(True,wall,"ruko"+str(i))

# Food stall with counter, glass display, crockery and timber structure
box((0,.28,1.25),(4.32,2.32,2.5),"d2ae72")
for x in (-2.06,2.06):
    box((x,-1.406,1.37),(.124,.14,2.74),wood)
box((0,-1.232,.501),(4.182,.712,1.002),"147276")
for i in range(-10,11):
    box((i*.188,-1.6,.503),(.144,.04,.853),"238680")
box((0,-1.273,1.031),(4.34,.832,.092),wood)
box((-.953,-1.27,1.442),(1.319,.584,.763),silver)
for x in (.133,.579,1.026,1.47):
    tube((x,-1.29,1.069),(x,-1.29,1.428),.132,tan if x<1 else "d58036",20)
    tube((x,-1.29,1.428),(x,-1.29,1.462),.142,white,20)
for i in range(4):
    box((0,-.91,1.6+i*.197),(3.95,.083,.097),wood)
box((0,-1.514,2.871),(3.689,.137,.834),wood)
roof(4.922,3.33,2.729,1.018)
bake("warung")


def rider(jacket,helmet,name):
    # Left boot on the ground while manoeuvring. Right boot rests on a footpeg.
    jeans="29394c"
    oval((0,-.27,.849),(.17,.15,.105),jeans)
    for side in [-1,1]:
        thigh=(side*.112,-.256,.863)
        knee=(side*.22,.013,.497) if side<0 else (side*.219,.114,.658)
        foot=(side*.281,-.11,.093) if side<0 else (side*.215,-.062,.373)
        tube(thigh,knee,.092,jeans,18,.073)
        oval(knee,(.073,.074,.078),jeans)
        tube(knee,foot,.071,jeans,18,.048)
        x,y,z=foot
        box((x,y+.043,z-.034),(.114,.231,.106),black,.046)
        box((x,y+.043,z-.08),(.116,.240,.026),"645e54",.012)
    skin([[(w*cos(i*tau/24),y+d*sin(i*tau/24),z) for i in range(24)]
          for y,z,w,d in [(-.26,.865,.156,.134),(-.26,.92,.165,.147),(-.24,1.08,.152,.139),
                          (-.19,1.276,.193,.133),(-.176,1.36,.187,.105),(-.163,1.40,.084,.072)]],jacket)
    tube((0,-.17,1.37),(0,-.136,1.481),.082,black,18)
    for s in (-1,1):
        shoulder=(s*.17,-.176,1.29)
        elbow=(s*.274,.001,1.065)
        hand=(s*.308,.307,1.064)
        oval(shoulder,(.081,.089,.096),jacket)
        tube(shoulder,elbow,.079,jacket,20,.059)
        oval(elbow,(.061,.063,.063),jacket)
        tube(elbow,hand,.061,jacket,20,.046)
        tube((s*.297,.225,1.064),(s*.302,.264,1.064),.051,black)
        oval(hand,(.048,.064,.041),"52392a")
    oval((0,-.127,1.547),(.154,.18,.174),helmet)
    oval((0,-.05,1.535),(.149,.13,.116),"202b33")
    oval((0,-.042,1.587),(.147,.124,.071),"405968")
    oval((0,-.055,1.628),(.153,.16,.024),black)
    for s in (-1,1):
        tube((s*.134,-.111,1.538),(s*.159,-.111,1.538),.032,steel,20)
    box((0,-.367,1.195),(.302,.148,.353),black,.065,(-.185,0,0))
    box((0,-.45,1.191),(.244,.055,.149),jeans,.022,(-.185,0,0))
    bake(name)

rider("157758","29303a","rider0")
rider("315783","fae4bb","rider1")
rider("74372f","eec053","rider2")

# Layered tropical foliage: multi-level irregular leaf clusters + hanging banyan aerial roots!
def crown(x, y, z, r, seed):
    tones = ["6c9844", "5f8c3d", "4d7b36", "3f6d31", "315b2c"]
    for j in range(16):
        a = j * 2.399 + seed
        rad_xy = r * (0.28 + 0.56 * ((j % 5) / 4.0))
        pz = z + r * (0.58 - 0.065 * j)
        sx = r * (0.36 + 0.14 * ((j * 7) % 3))
        sy = r * (0.34 + 0.12 * ((j * 5) % 3))
        sz = r * (0.24 + 0.08 * (j % 3))
        oval((x + cos(a) * rad_xy, y + sin(a) * rad_xy, pz), (sx, sy, sz), tones[j % len(tones)])
    # Feathery outer leaf cards for airy broken silhouettes instead of solid round balls!
    for j in range(18):
        a = j * 1.97 + seed * 1.3
        lift = 0.05 + 0.55 * ((j % 6) / 5.0)
        cx = x + cos(a) * r * 0.92
        cy = y + sin(a) * r * 0.92
        cz = z + r * lift
        box((cx, cy, cz), (r * 0.42, r * 0.06, r * 0.28), tones[j % 4], 0.012, (0.35 * sin(j), 0.25 * cos(j), a))

tube((0, 0, .009), (.12, 0, 2.42), .185, wood, 18, .092)
for i in range(6):
    a = i * 2.399
    end = (cos(a) * 1.32, sin(a) * 1.32, 2.55 + .16 * (i % 3))
    tube((.084, 0, 1.25 + .14 * (i % 3)), end, .085, wood, 12, .036)
    crown(*end, .94, i)
    # Iconic Indonesian banyan hanging aerial roots (akar gantung)!
    if i % 2 == 0:
        rx, ry = cos(a) * 0.85, sin(a) * 0.85
        tube((rx, ry, 2.50), (rx + 0.04, ry - 0.03, 0.35), 0.022, "5a4332", 6, 0.010)
crown(0, 0, 3.78, 1.22, 2)
bake("beringin")
crown(0, 0, .517, .64, 3)
tube((0, 0, 0), (0, 0, .4), .042, wood)
bake("semak")
for i in range(15):
    tube((.27 * (i / 15) ** 2, 0, .343 * i), (.27 * ((i + 1) / 15) ** 2, 0, .343 * (i + 1)),
         .155 - i * .003, "836349", 12, .140 - i * .003)
for i in range(17):
    a = i * 2.399
    dx, dy = cos(a), sin(a)
    span = 2.30 - (i % 5) * .11
    def leaf(t, k):
        w = .28 * math.sin(t * pi) ** .58 * k
        return (.27 + dx * t * span - dy * w, dy * t * span + dx * w,
                5.15 + t * (1.50 + (i % 4) * .16) - t * t * 2.48 - abs(w) * .52)
    pts = [leaf(j / 15, k) for j in range(16) for k in (-1, 0, 1)]
    faces = [(n, n + 1, n + 4, n + 3) for n in range(45) if n % 3 != 2]
    shape(pts, faces, ["35642e", "4f8538", "73a341"][i % 3], True)
    for j in range(5):
        tube(leaf(j / 5, 0), leaf((j + 1) / 5, 0), .022, "7a8f34", 6)
for s in (-1, 1):
    oval((.26 + s * .125, .031, 4.918), (.135, .131, .159), "829137")
bake("kelapa")


# A movable helmet, from head to handlebar and back. Origin at the shell base.
oval((0,0,.18),(.168,.194,.18),"293745")
oval((0,.088,.17),(.155,.137,.115),"19232a")
oval((0,.10,.202),(.159,.132,.078),"486172")
oval((0,.078,.273),(.158,.175,.022),black)
for s in (-1,1):
    tube((s*.155,.03,.18),(s*.17,.03,.18),.032,steel,20)
bake("helm")

def family_car(name, paint, taller):
    global group
    # Compact MPV, 2.64 m wheelbase, hollow cabin + full RHD interior + translucent glass.
    # Coordinates of lenses, pipe and hubs match effects.rs and motion.rs.
    roof_z = 1.76 if taller else 1.74
    rear = -1.72 if taller else -1.58
    front = 0.76 if taller else 0.66
    def panel(corners, col):
        shape(corners, [(0, 1, 2, 3)], col)
    for x in (-.78, .78):
        for y in (-1.32, 1.32):
            wheel(y, .316, .102, 7, True, x)
    # Recessed floor pan (bottom z=0.18, carpet top z=0.23 -> feet rest on 0.232!)
    box((0, -0.05, 0.205), (1.56, 3.84, 0.05), black, 0.015)
    box((0, -0.08, 0.232), (1.46, 3.20, 0.014), interior, 0.005)
    # Solid front engine bay / firewall + cowl + sculpted bonnet (flush with door width!)
    box((0, 1.52, 0.60), (1.72, 1.18, 0.68), paint, 0.075)
    box((0, 1.00, 0.96), (1.70, 0.18, 0.12), paint, 0.03)
    hull([(0.92, 0.99, 0.845, 0.055), (1.35, 0.98, 0.845, 0.055),
          (1.88, 0.93, 0.825, 0.050), (2.10, 0.86, 0.72, 0.042)], paint, 28, 0.30)
    # Solid rear lower cargo body / tailgate below rear glass (flush with quarter walls!)
    box((0, -1.66, 0.63), (1.74, 0.90, 0.74), paint, 0.075)
    box((0, -1.64, 0.62), (1.56, 0.64, 0.56), interior, 0.02)
    # Interior dashboard + instrument cluster hood + center console + RHD steering wheel
    box((0, 0.86, 0.85), (1.56, 0.42, 0.28), interior, 0.04)
    box((0.41, 0.83, 1.01), (0.36, 0.24, 0.11), upholstery_trim, 0.028)
    box((0, 0.30, 0.40), (0.24, 0.94, 0.32), interior, 0.03)
    tube((0, 0.36, 0.56), (0, 0.30, 0.74), 0.014, steel, 8)
    oval((0, 0.30, 0.75), (0.028, 0.028, 0.036), silver)
    steering_wheel(0.41, 0.56, 1.12, 0.175, -0.45)
    # Two front bucket seats (cushion top z=0.615, matching driver butt z=0.636)
    for sx in (-0.41, 0.41):
        box((sx, 0.18, 0.38), (0.42, 0.40, 0.26), dark, 0.02)
        box((sx, 0.20, 0.55), (0.48, 0.48, 0.13), upholstery, 0.04)
        box((sx, -0.04, 0.86), (0.46, 0.12, 0.58), upholstery, 0.04, (0.20, 0, 0))
        box((sx, -0.11, 1.24), (0.24, 0.10, 0.17), upholstery_trim, 0.035)
    # Rear bench seat
    box((0, -0.78, 0.42), (1.38, 0.44, 0.24), dark, 0.02)
    box((0, -0.78, 0.56), (1.42, 0.46, 0.13), upholstery, 0.04)
    box((0, -1.03, 0.88), (1.42, 0.12, 0.56), upholstery, 0.04, (0.18, 0, 0))
    for sx in (-0.42, 0.42):
        box((sx, -1.09, 1.24), (0.24, 0.09, 0.16), upholstery_trim, 0.03)
    # Side sills, door walls (thin!), pillars, glazing, trim, mirrors & flush lights
    bottom = [-1.992, -1.29, -0.351, 1.45]
    top_y = [rear, -1.193, -0.32, front]
    for s in [-1, 1]:
        for y in (-1.32, 1.32):
            arc(s * .865, y, .316, .35, .023, black, 0, pi, 28, 1.13)
            arc(s * .86, y, .316, .369, .015, paint, 0, pi, 28)
        # Side skirt rocker sill
        box((s * 0.83, 0.0, 0.265), (0.12, 2.02, 0.11), black, 0.025)
        # Thin rear quarter + rear door wall (z=0.31..0.99)
        box((s * 0.84, -0.80, 0.65), (0.072, 0.94, 0.68), paint, 0.022)
        box((s * 0.798, -0.80, 0.66), (0.018, 0.90, 0.60), interior, 0.008)
        # Left front door stays on body; right front door moves to DriverDoor node!
        if s == 1:
            group = "DriverDoor"
            box((0.842, 0.315, 0.65), (0.068, 1.33, 0.68), paint, 0.022)
            box((0.802, 0.315, 0.66), (0.022, 1.28, 0.60), interior, 0.008)
            box((0.778, 0.28, 0.72), (0.045, 0.56, 0.07), upholstery_trim, 0.018)
            box((0.885, -0.20, 0.88), (0.031, 0.17, 0.036), silver, 0.015)
            # Door window frame + translucent pane (hinge at y=0.98 so nothing clips into bonnet!)
            tube((0.85, -0.35, 0.99), (0.73, -0.32, roof_z - 0.056), 0.022, black, 10)
            tube((0.85, 0.98, 0.99), (0.73, front, roof_z - 0.056), 0.022, black, 10)
            tube((0.85, -0.35, 0.99), (0.85, 0.98, 0.99), 0.022, black, 10)
            tube((0.73, -0.32, roof_z - 0.056), (0.73, front, roof_z - 0.056), 0.020, black, 10)
            panel([(0.845, -0.34, 1.00), (0.845, 0.98, 1.00),
                   (0.73, front, roof_z - 0.056), (0.73, -0.32, roof_z - 0.056)], car_glass)
            group = "body"
            # Small fixed front mirror triangle ahead of door hinge
            shape([(0.845, 0.98, 1.00), (0.845, 1.43, 1.00), (0.73, front, roof_z - 0.056)],
                  [(0, 1, 2)], car_glass)
        else:
            box((-0.842, 0.315, 0.65), (0.068, 1.33, 0.68), paint, 0.022)
            box((-0.802, 0.315, 0.66), (0.022, 1.28, 0.60), interior, 0.008)
            box((-0.885, -0.20, 0.88), (0.031, 0.17, 0.036), silver, 0.015)
            panel([(-0.845, -0.34, 1.00), (-0.845, 0.98, 1.00),
                   (-0.73, front, roof_z - 0.056), (-0.73, -0.32, roof_z - 0.056)], car_glass)
            shape([(-0.845, 0.98, 1.00), (-0.845, 1.43, 1.00), (-0.73, front, roof_z - 0.056)],
                  [(0, 1, 2)], car_glass)
        # Rear door handle + chrome beltline
        box((s * 0.885, -1.16, 0.89), (0.031, 0.17, 0.036), silver, 0.015)
        tube((s * 0.876, -1.94, 0.97), (s * 0.876, 1.48, 0.96), 0.010, silver, 8)
        # Quarter & rear side translucent windows
        for k in (0, 1):
            panel([(s * 0.845, bottom[k], 1.00), (s * 0.845, bottom[k + 1], 1.00),
                   (s * 0.73, top_y[k + 1], roof_z - 0.056), (s * 0.73, top_y[k], roof_z - 0.056)], car_glass)
        # Structural A/B/C/D pillars (slimmer, tucked cleanly into corners)
        for k, (a, b) in enumerate(zip(bottom, top_y)):
            tube((s * 0.838, a, 1.00), (s * 0.73, b, roof_z - 0.055),
                 [0.044, 0.028, 0.034, 0.032][k], paint if k in (0, 3) else black, 14)
        tube((s * 0.73, rear, roof_z - 0.052), (s * 0.73, front, roof_z - 0.052), 0.036, paint)
        # Side mirrors mounted cleanly on outer front door corner (never inside glass triangle!)
        tube((s * 0.86, 0.88, 0.99), (s * 0.98, 0.87, 1.08), 0.020, black)
        oval((s * 1.01, 0.87, 1.10), (0.105, 0.072, 0.056), paint)
        oval((s * 1.01, 0.825, 1.10), (0.085, 0.032, 0.044), silver)
        if taller:
            tube((s * 0.628, -1.386, roof_z + 0.041), (s * 0.628, 0.467, roof_z + 0.041), 0.026, black)
        # Sleeker flush recessed headlights & rear taillights
        box((s * 0.64, 2.04, 0.855), (0.34, 0.11, 0.135), black, 0.032)
        box((s * 0.64, 2.085, 0.855), (0.30, 0.045, 0.115), lamp, 0.02)
        box((s * 0.79, 2.076, 0.857), (0.05, 0.048, 0.095), amber, 0.015)
        box((s * 0.70, -2.065, 0.855), (0.26, 0.10, 0.28), brake, 0.036)
        box((s * 0.70, -2.112, 0.905), (0.22, 0.018, 0.06), amber, 0.008)
    # Roof panel + spoiler lip + translucent windshield & rear hatch glass
    box((0, (front + rear) * 0.5, roof_z - 0.039), (1.506, front - rear + 0.113, 0.115), paint, 0.055)
    for low, high in [(1.451, front), (-1.998, rear)]:
        panel([(-0.845, low, 0.995), (0.845, low, 0.995), (0.73, high, roof_z - 0.05),
               (-0.73, high, roof_z - 0.05)], car_glass)
        tube((-0.845, low, 1.00), (0.845, low, 1.00), 0.028, black)
    box((0, rear - 0.068, roof_z - 0.012), (1.492, 0.185, 0.073), paint, 0.034)
    box((0, rear - 0.16, roof_z - 0.028), (0.605, 0.023, 0.033), brake, 0.01)
    # Bumpers, license plates, grille, rear chrome garnish & exhaust pipe
    for sign in (-1, 1):
        box((0, sign * 2.09, 0.52), (1.744, 0.217, 0.278), paint, 0.105)
        box((0, sign * 2.173, 0.45), (1.538, 0.08, 0.105), black, 0.036)
        box((0, sign * 2.203, 0.568), (0.449, 0.024, 0.132), black, 0.01)
        for i in range(-5, 6):
            box((0.034 * i, sign * 2.217, 0.577), (0.015, 0.004, 0.059), white, 0.002)
    box((0, 2.123, 0.806), (0.926, 0.067, 0.258), black, 0.029)
    for i in range(3):
        box((0, 2.159, 0.757 + 0.059 * i), (0.843, 0.018, 0.014), silver, 0.006)
    box((0, -2.11, 0.94), (1.16, 0.028, 0.04), silver, 0.01)
    tube((0.61, -1.68, 0.25), (0.61, -2.18, 0.235), 0.036, steel, 18)
    bake(name)


family_car("mobil_city_silver","b6c2ce",True)
family_car("mobil_city_burgundy","882534",False)


def cooperative():
    global group
    # Front step ends flush with the parking apron, facing local +Z in glTF.
    burgundy="772738"
    cream="f4d8a4"
    # Recessed vestibule with a return on either side, clear until z=29.45.
    box((0,.93,2.43),(16,5.76,4.86),cream,.063)
    box((0,-2.91,3.92),(16,1.85,1.88),cream,.03)
    box((0,-3.18,.065),(14.1,2.44,.13),"b9b7ac",.028)
    box((0,-1.96,1.6),(6.62,.04,3.05),"544136")
    for x in (-2.0,-1.2,-.4,.4,1.2,2.0):
        for h in (.65,1.16,1.67,2.18):
            box((x,-2.03,h),(.79,.19,.041),wood)
            for k in range(4):
                box((x-.3+.20*k,-2.03,h+.18),(.153,.15,.307),[cream,"954039","336157","dda332"][k],.015)
    for s in (-1,1):
        box((5.675*s,-2.88,1.55),(4.65,1.86,3.10),cream,.023)
        box((5.695*s,-2.88,.267),(4.73,1.89,.534),burgundy,.015)
        box((3.875*s,-3.87,1.57),(5.25,.192,2.93),black,.02)
        box((1.25*s,-3.97,1.51),(.055,.09,2.82),black)
    for i in range(-5,5):
        x=(i+.5)*1.25
        door=i in (-1,0)
        if door:
            group="ShopL" if x<0 else "ShopR"
        box((x,-4.11 if door else -4.,1.47),(1.194,.062,2.51),"304551" if door else "426474",.019)
        box((x,-4.157 if door else -4.047,.866),(1.21,.026,.107),burgundy)
        box((x,-4.154 if door else -4.044,.957),(1.21,.026,.034),"e5b153")
        if door:
            tube((x*.22,-4.194,1.04),(x*.22,-4.194,1.75),.019,silver)
            for z in (1.04,1.75):
                tube((x*.22,-4.125,z),(x*.22,-4.194,z),.016,silver)
        else:
            box((x,-4.036,.367),(1.203,.056,.31),"b49a71")
        group="body"
        box((x,-4.009,2.893),(1.187,.058,.221),glass,.011)
    for side in (-1,1):
        for x in (3.75,6.51,7.78):
            box((x*side,-3.94,1.576),(.241,.336,3.15),white,.036)
            box((x*side,-3.94,.409),(.312,.357,.79),burgundy)
        for j in range(9):
            box((7.14*side,-3.896,.838+.225*j),(.80,.125,.096),wood,.02,(.23,0,0))
        for z in [1.37,2.73]:
            for y in [-2.27,0,2.27]:
                box((8.015*side,y,z),(.083,1.58,1.22),wood)
                box((8.066*side,y,z),(.047,1.44,1.075),glass)
                box((8.093*side,y,z),(.053,.044,1.12),silver)
    box((0,-4.29,3.186),(16.44,1.657,.208),burgundy,.069)
    box((0,-5.112,3.168),(16.34,.05,.068),"ffcd77")
    for x in (-6,-3,0,3,6):
        tube((x,-4.573,3.064),(x,-4.573,3.09),.102,lamp,18)
    box((0,-3.892,4.18),(16.11,.305,1.687),burgundy,.06)
    box((0,-4.315,4.66),(11.64,.267,2.57),"79442c",.051)
    for z in [3.483,4.983]:
        box((0,-4.046,z),(16.15,.04,.041),"e0ae65")
    for x in (-4.,0.,4.):
        tube((x,-3.81,4.14),(x,-4.31,4.14),.075,steel)
    roof(16.775,8.37,5.10,1.846)
    bake("kopdus")


cooperative()


# Glazed terracotta pot with long arching leaves.
tube((0,0,0),(0,0,.372),.154,"ad5434",32,.222)
tube((0,0,.33),(0,0,.389),.239,"ce7850",32)
tube((0,0,.388),(0,0,.395),.207,"4d382e",32)
for i in range(19):
    a=i*2.4
    reach=.115+.014*i
    h=.642-.017*i
    def point(t,k):
        delta=.049*k*sin(pi*t)**.7
        length=.032+reach*t**1.35
        return (cos(a)*length-sin(a)*delta,sin(a)*length+cos(a)*delta,
                .38+h*t+.16*sin(pi*t)-abs(delta)*.36)
    skin([[point(t/10,k) for k in (-1,0,1)] for t in range(11)],
         ["507734","4b893f","6b9a47","3a693c"][i%4],False)
bake("pot")


# Roadside gerobak with spoked wheels, stock pot, sauce bottles and a display.
def cart(paint,trim,name):
    for side in (-1,1):
        y=.423*side
        for r,w,col in ((.288,.023,tyre),(.263,.009,silver)):
            skin([[(-.246+(r+w*cos(j*tau/8))*cos(a), y+w*sin(j*tau/8),
                    .311+(r+w*cos(j*tau/8))*sin(a)) for j in range(8)]
                  for a in (tau*i/40 for i in range(41))],col,False)
        for i in range(16):
            a=i*tau/16
            tube((-.246,y,.31),(-.246+.26*cos(a),y,.31+.26*sin(a)),.004,silver,6)
        tube((-.246,y-.05,.31),(-.246,y+.05,.31),.037,steel)
        tube((.52,.298*side,.38),(.52,.298*side,0),.025,steel)
        tube((.44,.294*side,.76),(1.015,.294*side,.85),.026,wood)
        tube((.89,.294*side,.836),(1.035,.294*side,.854),.031,dark)
    box((0,0,.598),(1.38,.75,.583),paint,.034)
    box((0,0,.881),(1.49,.836,.068),silver,.016)
    for z in (.352,.796):
        box((0,0,z),(1.405,.763,.05),trim,.01)
    for x in (-.647,.644):
        for y in (-.34,.34):
            box((x,y,1.316),(.042,.042,1.39),wood,.009)
    # Striped awning with short scalloped edge.
    for i in range(11):
        x=(i-5)*.168
        col=trim if i%2 else paint
        for s in (-1,1):
            box((x,s*.315,2.008),(.17,.656,.044),col,.01,(-s*.253,0,0))
            box((x,s*.63,1.882),(.17,.026,.139),col)
            oval((x,s*.63,1.814),(.084,.014,.054),col)
    for z in (1.22,1.558):
        box((-.257,0,z),(.813,.664,.034),wood,.009)
    for y in (-.312,.312):
        box((.132,y,1.24),(.033,.036,.644),wood)
    for h in (.947,1.284):
        for i in range(5):
            for j in (-1,1):
                oval((-.54+i*.129,j*.205,h+.023),(.066,.079,.059),["d68731","efb054","eab76d"][i%3])
    tube((.432,.059,.916),(.432,.059,1.21),.209,silver,32)
    tube((.432,.059,1.207),(.432,.059,1.255),.222,silver,32,.055)
    tube((.432,.059,1.247),(.432,.059,1.293),.036,black)
    for i,col in enumerate(["b5271e","52281e","df9226"]):
        x=.259+.107*i
        tube((x,-.265,.915),(x,-.265,1.096),.043,col)
        tube((x,-.265,1.092),(x,-.265,1.175),.042,white,12,.009)
    bake(name)


cart("19545b","f6d88e","gerobak_bakso")
cart("a43323","f9e9cb","gerobak_gorengan")

# Flag cloth has a small sag and alternating folds across its width.
tube((0,0,0),(0,0,3.86),.034,silver)
tube((0,0,0),(0,0,.28),.151,steel,24,.122)
oval((0,0,3.87),(.061,.061,.061),"eec05e")
for stripe,col in enumerate(("db222d",white)):
    row=[]
    for i in range(29):
        t=i/28
        z=3.78-.156*t*t+.052*sin(t*8)*t-.328*stripe
        y=.098*sin(11*t)
        row.append([(.024+1.024*t,y+k*.007,z-h*.328) for k,h in ((-1,0),(1,0),(1,1),(-1,1))])
    skin(row,col)
bake("merah_putih")


# Landmark frontage is -Y (+Z in Bevy). The signs are real extruded glyphs
# packed into the same mesh as the facade, including counters and trim.
def lettering(text, y, z, width, height, color):
    font=bpy.data.curves.new("Papan", "FONT")
    font.font=bpy.data.fonts.load(str(OUT.parents[1]/"fonts/Poppins-Bold.ttf"),check_existing=True)
    font.body=text
    font.align_x='CENTER'
    font.align_y='CENTER'
    font.resolution_u=4
    font.extrude=.012
    obj=bpy.data.objects.new("Papan",font)
    bpy.context.collection.objects.link(obj)
    bpy.context.view_layer.update()
    mesh=bpy.data.meshes.new_from_object(obj.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    scale=min(width/obj.dimensions.x,height/obj.dimensions.y)
    pts=[(v.co.x*scale,y-v.co.z,z+v.co.y*scale) for v in mesh.vertices]
    shape(pts,[list(f.vertices) for f in mesh.polygons],color)
    bpy.data.objects.remove(obj,do_unlink=True)
    bpy.data.meshes.remove(mesh)


def corner_kiosk(kind,title,subtitle,paint):
    market=kind=='lapak_buah'
    watch=kind=='pos_ronda'
    ticket=kind=='loket_bus'
    wall='e6dec1' if watch or market else 'f4f0dc'
    box((0,0,.11),(5.4,3.6,.22),'978875',.052)
    box((0,0,.23),(5.32,3.53,.08),'e4d5bb',.022)
    for x in (-2.42,2.42):
        for y in (-1.45,1.45):
            box((x,y,1.66),(.17,.17,2.8),wood if watch else paint)
            box((x,y,.43),(.27,.27,.32),dark)
    box((0,1.47,1.61),(4.85,.15,2.70),wall)
    if watch or market:
        roof(5.95,4.08,3.19,1.12 if watch else .84)
    else:
        box((0,0,3.13),(5.86,4.06,.20),paint,.06)
        box((0,0,3.29),(5.72,3.90,.17),white,.05)
        for i in range(-9,10):
            box((i*.292,0,3.39),(.044,3.74,.06),silver,.012)
    for side in [-1,1]:
        x=side*2.42
        box((x,0,.66),(.15,2.92,.82),paint)
        if watch or market:
            for j in range(-5,6):
                box((x,j*.22,1.48),(.08,.07,.84),wood,.008)
            box((x,0,1.94),(.15,2.88,.10),tan)
        else:
            box((x,0,2.04),(.14,2.91,1.95),wall)
            for i in range(4):
                box((x+side*.084,.83,2.12+i*.13),(.038,.85,.072),steel)
    box((0,-1.61,2.78),(5.34,.19,.71),paint,.048)
    box((0,-1.718,2.50),(5.22,.036,.035),amber,.006)
    lettering(title,-1.723,2.86,4.84,.345,white)
    lettering(subtitle,-1.725,2.62,4.4,.104,'ffe4a0')
    box((0,-1.47,2.383),(2.65,.10,.06),lamp)
    # Stepped plinth, porch lamp and an outdoor planter, all inside the apron.
    for x in [-2.29,2.29]:
        tube((x,-1.52,2.30),(x,-1.81,2.30),.048,steel)
        tube((x,-1.8,2.16),(x,-1.8,2.32),.067,lamp)
        tube((x,-1.8,2.30),(x,-1.8,2.375),.151,dark,12,.061)
    if not market:
        x=2.12
        tube((x,-1.17,.27),(x,-1.17,.67),.151,"904827",16,.231)
        tube((x,-1.17,.61),(x,-1.17,.683),.246,"c5784f",16)
        for j in range(13):
            a=j*2.4
            b=(x+.28*cos(a),-1.17+.28*sin(a),.94+.18*sin(a*4))
            tube((x,-1.17,.66),b,.037,"538445",6,.007)
            oval(b,(.114,.079,.166),["477b3b","659543","7ba940"][j%3])
    if market:
        for i in range(-5,6):
            x=i*.48
            col='f4db96' if i%2==0 else 'c54b32'
            box((x,-1.89,2.435),(.48,.80,.045),col,.01,(-.19,0,0))
            box((x,-2.274,2.29),(.479,.045,.17),col,.02)
        for row in range(2):
            y=-1.23+row*.73
            for i,col in enumerate(['86a03a','ea8126','b83025','f4c248']):
                x=-1.8+i*1.2
                z=.83+row*.34
                box((x,y,(z+.27)/2),(1.10,.68,z-.27),wood)
                for h in range(3):
                    box((x,y-.356,z-.08-h*.145),(1.05,.04,.11),tan,.006)
                for a in range(5):
                    for b in range(3):
                        p=(x+(a-2)*.192, y+(b-1)*.19,z+.07+.019*sin(a+b))
                        # Short rings keep the crates cheap enough for the street scene.
                        skin([[(p[0]+r*cos(j*tau/8),p[1]+r*sin(j*tau/8),p[2]+h)
                               for j in range(8)] for h,r in [(-.079,.043),(-.02,.089),(.044,.078),(.081,.028)]],col)
    elif watch:
        for j in range(8):
            box((0,-.28+.204*j,.62),(4.65,.195,.74),wood if j%2 else tan,.01)
        for x in (-1.75,1.75):
            box((x,-.93,.50),(.89,.43,.43),tan)
        box((-.9,1.345,1.98),(2.40,.12,1.38),wood)
        box((-.9,1.264,1.98),(2.25,.055,1.22),white)
        for i in range(6):
            box((-.9,1.23,1.54+i*.17),(2.17,.012,.012),dark,.003)
        for i in range(5):
            box((-1.93+i*.51,1.23,1.965),(.012,.012,.85),dark,.003)
        lettering("JADWAL",1.217,2.49,.78,.102,dark)
        # A rolled mat on the raised timber floor.
        tube((-.4,.82,1.12),(1.21,.82,1.12),.126,"697449",16)
        for x in (-.16,.95):
            tube((x,.82,1.12),(x+.06,.82,1.12),.134,tan)
        tube((1.95,-1.36,2.95),(1.95,-1.36,1.93),.012,black)
        tube((1.95,-1.36,1.93),(1.95,-1.36,1.23),.112,tan,18)
        box((1.95,-1.47,1.58),(.034,.017,.46),black,.006)
    else:
        box((0,-1.40,1.59),(4.84,.12,2.71),wall)
        for x in (-1.53,0,1.53):
            window(x,-1.52,1.74,1.38,1.29,paint)
            box((x,-1.61,.72),(1.38,.075,.54),paint)
        box((0,-1.74,1.077),(4.52,.39,.09),steel,.035)
        if ticket:
            for x in [-1.6,0,1.6]:
                box((x,-1.69,1.36),(.54,.06,.20),dark)
                for i in range(4):
                    box((x-.17+i*.11,-1.73,1.36),(.061,.03,.114),amber)
            lettering("KASIR",-1.656,1.91,.69,.157,white)
        else:
            for i in range(-3,4):
                box((i*.205,-1.70,1.28),(.15,.11,.30),white if i%2 else paint)
                box((i*.205,-1.76,1.342),(.14,.018,.052),paint if i%2 else white)
            for w,h in [(.82,.22),(.22,.82)]:
                box((0,-.99,3.88),(w,.19,h),paint)
            tube((0,-.99,3.33),(0,-.99,3.68),.046,steel)
    bake(kind)


corner_kiosk("lapak_buah","BUAH SEGAR","PASAR MANGGA MUDA    /    LOS 07","226043")
corner_kiosk("loket_bus","LOKET BUS","SIMPANG KEMAKMURAN    /    ANTARKOTA","184472")
corner_kiosk("pos_ronda","POS RONDA","RT 04    /    RW 09    HARAPAN","82422d")
corner_kiosk("apotek_jaga","APOTEK JAGA","ARTERI MEDIKA JAYA    /    24 JAM","15705c")

