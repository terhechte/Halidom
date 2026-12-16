"""Run from the project root with blender -b -P tools/models.py."""
import bpy, math, random, os
from mathutils import Vector
from math import pi, sin, cos, tau
random.seed(14)
bpy.ops.wm.read_factory_settings(use_empty=True)
wood=0x422821
tile=0x9d3823
stone=0x948578
plaster=0xe0c598
gold=0xffac37
blue=0x14505f
hair=0x321f1d
skin=0xc48256

def finish(color,scale=(1,1,1),rotation=(0,0,0)):
    ob=bpy.context.object
    ob.scale=scale
    ob.rotation_euler=rotation
    # Bake linear pigment into a shared vertex-color material on export.
    attr=ob.data.color_attributes.new(name='tint',type='FLOAT_COLOR',domain='POINT')
    rgb=[((color>>i & 255)/255)**2.2 for i in [16,8,0]]
    for v in attr.data:
        k=random.uniform(.85,1.08)
        v.color=(*[x*k for x in rgb],1)
    return ob

def box(p,d,c,r=(0,0,0)):
    bpy.ops.mesh.primitive_cube_add(size=1,location=p)
    return finish(c,d,r)

def ball(p,d,c):
    bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=1 if d[0]>1 else 2,radius=1,location=p)
    ob=finish(c,d)
    for f in ob.data.polygons: f.use_smooth=True

def cone(p,a,b,h,c,n=12):
    bpy.ops.mesh.primitive_cone_add(vertices=n,radius1=a,radius2=b,depth=h,location=p)
    return finish(c)

def bar(a,b,w,c):
    a,b=Vector(a),Vector(b)
    v=b-a
    box((a+b)/2,(w,w,v.length),c,v.to_track_quat('Z','Y').to_euler())

def save(name):
    bpy.ops.object.select_all(action='SELECT')
    bpy.ops.object.join()
    bpy.ops.object.transform_apply(location=True,rotation=True,scale=True)
    bpy.ops.object.select_all(action='SELECT')
    bpy.ops.export_scene.gltf(filepath=os.path.abspath('assets/'+name+'.glb'),export_format='GLB',export_vertex_color='ACTIVE',export_materials='EXPORT')
    bpy.ops.object.delete()

def warden():
    color=0x253040
    for s in [-1,1]:
        x=s*.127
        bar((x,0,.38),(x,0,.94),.19,wood)
        ball((x,.035,.23),(.123,.14,.255),hair)
        ball((x,.09,.09),(.13,.21,.095),hair)
        bar((s*.245,0,1.4),(s*.35,.055,.92),.167,color)
        ball((s*.35,.055,.91),(.085,.096,.12),wood)
        ball((s*.25,0,1.37),(.15,.16,.15),gold)
    cone((0,0,1.13),.32,.26,.66,color)
    cone((0,0,1.035),.325,.325,.098,wood)
    ball((0,0,1.685),(.224,.219,.254),stone)
    ball((0,-.045,1.795),(.24,.24,.188),hair)
    box((0,.214,1.69),(.32,.08,.063),gold)
    cone((0,0,1.49),.335,.235,.156,gold)
    box((0,-.285,1.13),(.44,.07,.72),color,(-.17,0,0))
    bar((-.24,-.26,.78),(.32,-.32,1.65),.079,wood)
    bar((.11,-.32,1.57),(.33,-.32,1.427),.043,gold)
    metal=0x5b7482
    bronze=0xcb8942
    silk=0xb73722
    for i in range(6):
        box((0,.273,.99+.083*i),(.53-i*.035,.11,.058),metal)
    for s in [-1,1]:
        box((s*.34,.02,1.4),(.31,.53,.27),metal,(0,.42*s,0))
        box((s*.39,.27,1.4),(.08,.05,.22),0xfb5325,(0,.42*s,0))
        box((s*.355,.05,1.12),(.23,.31,.32),0x2d3e53)
        box((s*.13,.09,.43),(.23,.21,.56),metal)
        box((s*.2,.04,1.76),(.095,.28,.35),metal,(0,.28*s,0))
    box((0,.254,1.69),(.46,.057,.074),0xff470f)
    ball((0,.336,1.27),(.076,.056,.076),0xff4816)
    save("warden")
warden()
