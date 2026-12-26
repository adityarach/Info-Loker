"""Bake an independently modelled training corridor from a small OpenStreetMap extract.
© OpenStreetMap contributors, ODbL 1.0 https://www.openstreetmap.org/copyright
Source https://api.openstreetmap.org/api/0.6/map?bbox=106.7934,-6.2938,106.7990,-6.2902
Geometry only. No user metadata, addresses, business names or downloaded game assets.
"""
from pathlib import Path
import json
import sys
import xml.etree.ElementTree as T
from math import hypot
from collections import defaultdict
from shapely.geometry import Polygon, LineString, box
from shapely import constrained_delaunay_triangles
import bpy
import numpy as np

root=Path(__file__).resolve().parents[2]
# Store only the attributes used in the mesh, never the original XML/user fields.
extract=root/"tools/art/simatupang_osm.json"
if "--refresh" in sys.argv:
    data=T.parse(root/"target/simatupang.osm")
    nodes={n.get("id"):[round((float(n.get("lon"))-106.7953)*110642,4),
                       round((-6.29194-float(n.get("lat")))*110581,4)]
           for n in data.findall("node")}
    features=[]
    for w in data.findall("way"):
        tags={t.get("k"):t.get("v") for t in w.findall("tag")
              if t.get("k") in ("highway","building","building:levels","railway")}
        if tags:
            features.append([tags,[nodes[i.get("ref")] for i in w.findall("nd")]])
    extract.write_text(json.dumps(dict(
        source="© OpenStreetMap contributors, https://www.openstreetmap.org/copyright",
        license="ODbL-1.0",origin_lon_lat=[106.7953,-6.29194],units="metres east/south",
        ways=features),ensure_ascii=False,separators=(",",":"))+"\n",encoding="utf8",newline="\n")
ways=json.loads(extract.read_text(encoding="utf8"))["ways"]

bounds=box(-208,-175,409,189)
verts=[]
faces=[]
colors=defaultdict(list)


def surface(coords,color):
    start=len(verts)
    verts.extend((x,-z,y) for x,z,y in coords)
    faces.append(tuple(range(start,len(verts))))
    colors[color].append(len(faces)-1)


def roof(poly,y,color):
    for tri in constrained_delaunay_triangles(poly).geoms:
        coords=list(tri.exterior.coords)[:-1]
        if tri.exterior.is_ccw:
            coords.reverse()
        surface([(x,z,y) for x,z in coords],color)


def facade(a,b,bottom,top,color):
    surface([(*a,bottom),(*b,bottom),(*b,top),(*a,top)],color)


def stripe(a,b,r,y,color,offset=0.,height=0.):
    x,z=a
    u,v=b
    length=hypot(x-u,z-v)
    if length<.001:
        return
    dx,dz=(z-v)/length,(u-x)/length
    corners=[(p+dx*(offset+k*r),q+dz*(offset+k*r)) for p,q,k in
             [(x,z,-1),(x,z,1),(u,v,1),(u,v,-1)]]
    surface([(*p,y) for p in corners[::-1]],color)
    if height:
        for i,p in enumerate(corners):
            facade(p,corners[(i+1)%4],y-height,y,color)
        surface([(*p,y-height) for p in corners],color)


def post(x,z,h,w,col="9e9a8c"):
    stripe((x-w,z),(x+w,z),w,h,col,height=h)


def along(a,b,spacing):
    x,z=a
    u,v=b
    n=max(1,round(hypot(x-u,z-v)/spacing))
    return [(x+(u-x)*i/n,z+(v-z)*i/n) for i in range(n+1)]


surface([(-240,-220,-.11),(-240,230,-.11),(445,230,-.11),(445,-220,-.11)],"728653")
route=set()
stops=[-46,103,260]
for idx,(tags,pts) in enumerate(ways):
    if len(pts)<2:
        continue
    if "building" in tags and len(pts)>=4:
        poly=Polygon(pts).buffer(0).intersection(bounds)
        if poly.is_empty or poly.area<5 or poly.geom_type!="Polygon":
            continue
        levels=tags.get("building:levels","")
        n=min(32,int(levels)) if levels.isdigit() else (1+idx%2 if poly.area<210 else 3+idx%4)
        n=max(1,n)
        h=n*3.32+.4
        glass=poly.area>360 and n>=4
        wall=["ddcda9","b6bbb4","c1b6a8","d8d3c8","dbcda7"][idx%5]
        roof(poly,h,"afafb2" if n>2 else "b45432")
        edges=list(poly.exterior.coords)
        for a,b in zip(edges,edges[1:]):
            length=hypot(a[0]-b[0],a[1]-b[1])
            if length<2.6 or abs(a[1])>85:
                facade(a,b,-.11,h,wall)
                continue
            facade(a,b,-.11,.54,wall)
            panes=along(a,b,3.2)
            for floor in range(n):
                lo=floor*3.32
                facade(a,b,lo+.54,lo+.86,wall)
                facade(a,b,lo+2.83,min(h,lo+3.86),wall)
                for k,(p,q) in enumerate(zip(panes,panes[1:])):
                    def mix(r):
                        return (p[0]+(q[0]-p[0])*r,p[1]+(q[1]-p[1])*r)
                    left=mix(.045 if glass else .17)
                    right=mix(.955 if glass else .83)
                    facade(p,left,lo+.86,lo+2.83,wall)
                    facade(left,right,lo+.86,lo+2.83,["426376","364e59","5b7581"][(floor+k+idx)%3])
                    facade(right,q,lo+.86,lo+2.83,wall)
        continue
    road=tags.get("highway")
    rail=tags.get("railway")=="subway"
    if not rail and road not in ("trunk","trunk_link","primary","secondary","residential","service",
                                 "motorway","motorway_link","living_street","footway","unclassified"):
        continue
    main=road=="trunk" and pts[0][0]<pts[-1][0] and pts[0][1]<15
    if main:
        route.update(map(tuple,pts))
    path=LineString(pts).intersection(bounds)
    raised=rail or road=="motorway"
    zheight=14.2 if rail else 7.5 if raised else 0. if main else -.02 if road in ("trunk","primary") else -.043 if road.endswith("link") else -.06
    width=5.35 if main else 7.9 if road=="motorway" else 2.45 if rail else 5.35 if road in ("trunk","primary") else .85 if road=="footway" else 2.35
    if path.is_empty or path.geom_type!="LineString":
        continue
    shape=path.buffer(width,cap_style="flat")
    roof(shape,zheight,"73716a" if rail else "444749" if width>3 else "666763")
    for a,b in zip(list(path.coords),list(path.coords)[1:]):
        if width<3 and not rail:
            continue
        if raised:
            stripe(a,b,width,zheight-.014,"969289",height=1.28)
            for x,z in along(a,b,26.)[:-1]:
                if abs(x)>20 and not (rail and abs(z-7)<8):
                    post(x,z,zheight-1.,.92)
                    stripe((x,z-width*.78),(x,z+width*.78),1.14,zheight-1.18,"ada998",height=1.04)
            for side in [-1,1]:
                stripe(a,b,.17,zheight+.83,"b4b1aa",side*(width-.13),.91)
        if rail:
            continue
        for side in [-1,1]:
            stripe(a,b,.072,zheight+.01,"eee9d1",side*(width-.23))
            marks=along(a,b,6.)
            for u,v in zip(marks,marks[1:]):
                stripe(u,((u[0]+v[0])*.5,(u[1]+v[1])*.5),.066,zheight+.012,"eee9da",side*width/3)
        if main and (a[0]>25 or b[0]< -19):
            stripe(a,b,1.46,.147,"b9b6a6",-6.81,.23)
            for j,(u,v) in enumerate(zip(along(a,b,1.5),along(a,b,1.5)[1:])):
                stripe(u,v,.11,.17,"322f30" if j%2 else "eae7d3",-5.42,.22)
route=sorted(route)
assert len(route)>14
with (root/"apps/info_loker/src/corridor.rs").open("w",encoding="utf8",newline="\n") as out:
    print("// Generated by tools/art/simatupang.py. © OpenStreetMap contributors, ODbL 1.0",file=out)
    print("pub const EASTBOUND: &[(f32, f32)] = &[",file=out)
    for x,z in route:
        print(f"    ({x:.3f}, {z:.3f}),",file=out)
    print("];",file=out)

def centre(x):
    for (a,b),(u,v) in zip(route,route[1:]):
        if a<=x<=u:
            return b+(v-b)*(x-a)/(u-a)
    raise ValueError(x)


for i,x in enumerate(range(-175,380,22)):
    if -25<x<34:
        continue
    z=centre(x)-6.6
    post(x,z,7.2,.075,"5d6869")
    stripe((x,z),(x,z+2.45),.07,7.26,"626769",height=.11)
    stripe((x,z+1.85),(x,z+2.6),.17,7.2,"faf2d3",height=.16)

# Pedestrian railings, guide boards and planted verges. These details
# are scenic, not mapped OSM features.
for x in (-80,60,215):
    z=centre(x)
    post(x,z-6.18,7.01,.095,"5d6869")
    stripe((x,z-6.18),(x,z-.05),.085,6.83,"5d6869",height=.18)
    stripe((x,z-6.18),(x,z-.05),.085,5.28,"5d6869",height=.18)
    stripe((x,z-5.31),(x,z+.11),.093,6.95,"4e5757",height=1.97)
for x in range(-175,372,3):
    if -33<x<47 or any(abs(x-q)<9 for q in stops):
        continue
    a,b=centre(x),centre(x+3.)
    side=7.1
    stripe((x,a+side),(x+3.,b+side),.68,.48,"939384",height=.56)
    stripe((x,a+side),(x+3.,b+side),.53,.76 if x%2 else .82,"50743b" if x%2 else "426130",height=.34)
    z=a-8.12
    post(x,z,1.12,.047,"344b4b")
    for y in (.51,1.02):
        stripe((x,z),(x+3.,b-8.12),.036,y,"344b4b",height=.064)

for x in stops:
    z=centre(x)
    for d in [-2.55,2.55]:
        post(x+d,z-7.67,3.04,.085,"234e56")
        stripe((x+d,z-7.67),(x+d,z-5.72),.07,3.07,"244d51",height=.1)
    stripe((x-3.1,z-6.68),(x+3.1,z-6.68),1.13,3.17,"227879",height=.18)
    stripe((x-3.12,z-5.54),(x+3.12,z-5.54),.05,3.16,"fed566",height=.15)
    facade((x-2.58,z-7.67),(x+2.58,z-7.67),.68,2.75,"417078")
    stripe((x-2.24,z-7.1),(x+2.24,z-7.1),.29,.71,"b0804e",height=.13)
    for d in (-1.85,1.85):
        post(x+d,z-7.15,.62,.08)
    for d in [-5.,5.]:
        stripe((x+d,z-5.),(x+d,z-1.65),.08,.025,"ffd052")
    stripe((x-5.,z-1.65),(x+5.,z-1.65),.08,.025,"ffd052")
for x in [-23,12]:
    for j in range(-4,5):
        z=centre(x)+j*1.07
        stripe((x-1.8,z),(x+1.8,z),.29,.023,"e9e7db")

bpy.ops.wm.read_factory_settings(use_empty=True)
mesh=bpy.data.meshes.new("Jakarta")
mesh.from_pydata(verts,[],faces)
uv=mesh.uv_layers.new(name="Meters")
for loop in mesh.loops:
    x,y,_=verts[loop.vertex_index]
    uv.data[loop.index].uv=(x/5.,y/5.)

def pavement(col):
    tex=bpy.data.images.new("Jakarta_"+col,width=512,height=512,alpha=False)
    yy,xx=np.mgrid[0:512,0:512]
    grain=np.random.default_rng(817).normal(size=(512,512))
    if col=="b9b6a6":
        edge=((xx+(yy//32%2)*32)%64<2)|(yy%32<2)
        mult=np.where(edge,.59,1.)+.042*grain
    else:
        wear=.058*np.sin(xx*np.pi/64)*np.cos(yy*np.pi/128)+.028*np.cos((xx+yy)*np.pi/32)
        mult=1.+.154*grain+wear
    rgba=np.ones((512,512,4),dtype=np.float32)
    rgba[:,:,:3]=np.clip(mult[:,:,None]*np.array([int(col[k:k+2],16)/255 for k in (0,2,4)]),0.,1.)
    tex.pixels.foreach_set(rgba.ravel())
    tex.pack()
    return tex

for n,(col,indices) in enumerate(colors.items()):
    m=bpy.data.materials.new(col)
    m.diffuse_color=[(int(col[k:k+2],16)/255)**2.2 for k in (0,2,4)]+[1]
    m.use_nodes=True
    shader=m.node_tree.nodes.get("Principled BSDF")
    shader.inputs["Base Color"].default_value=m.diffuse_color
    shader.inputs["Roughness"].default_value=.32 if col in ("426376","364e59","5b7581") else .82
    if col in ("444749","b9b6a6"):
        texture=m.node_tree.nodes.new("ShaderNodeTexImage")
        texture.image=pavement(col)
        m.node_tree.links.new(texture.outputs["Color"],shader.inputs["Base Color"])
    mesh.materials.append(m)
    for i in indices:
        mesh.polygons[i].material_index=n
obj=bpy.data.objects.new("Koridor",mesh)
bpy.context.collection.objects.link(obj)
obj["attribution"]="© OpenStreetMap contributors, ODbL 1.0, https://www.openstreetmap.org/copyright"
bpy.ops.export_scene.gltf(filepath=str(root/"apps/info_loker/assets/models/kota/simatupang.glb"),
    export_format="GLB",export_animations=False,export_extras=True,export_yup=True)
print(len(verts),len(faces))

# Original destination plates, with a bus pictogram and a straight arrow.
from PIL import Image,ImageDraw,ImageFont
assets=root/"apps/info_loker/assets"
for i in range(3):
    im=Image.new("RGB",(1080,382),"#126344")
    draw=ImageDraw.Draw(im)
    draw.rounded_rectangle((10,10,1069,371),24,outline="white",width=8)
    def write(x,y,text,size,color="white"):
        font=ImageFont.truetype(str(assets/"fonts/Poppins-Bold.ttf"),size)
        draw.text((x,y),text,font=font,fill=color,anchor="lm")
    write(64,108,"Jl. TB Simatupang",75)
    draw.line((65,183,820,183),fill="#a5cbbd",width=4)
    write(233,266,f"Halte 0{i+1}",72,"#ffe394")
    draw.polygon([(950,80),(873,193),(925,193),(925,303),(975,303),(975,193),(1027,193)],fill="white")
    draw.rounded_rectangle((66,206,190,302),15,fill="white")
    draw.rounded_rectangle((76,219,180,264),8,fill="#126344")
    for x in [87,164]:
        draw.ellipse((x-8,275,x+8,291),fill="#126344")
        draw.rectangle((x-8,298,x+8,316),fill="white")
    im.save(assets/f"textures/halte_{i}.png")
