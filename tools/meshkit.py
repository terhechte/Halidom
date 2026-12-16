"""Small Blender mesh primitives for lofted forms and branching plants."""
import bpy, os, random
from math import tau, cos, sin, pi
from mathutils import Vector as V
bpy.ops.wm.read_factory_settings(use_empty=True)
random.seed(432)
points, faces, colors, uv, slots = [], [], [], [], []
def point(p,c,k=1,tex=(0,0)):
    points.append(V(p))
    colors.append(tuple(min(1,k*((c>>i&255)/255)**2.2) for i in [16,8,0])+(1,))
    uv.append(tex)
    return len(points)-1

def face(indices,slot='Body'):
    faces.append(indices)
    slots.append(slot)

def join(a,b,closed=True,slot='Body'):
    for i in range(0 if closed else 1,len(b)):
        face((a[i-1],a[i],b[i],b[i-1]),slot)

def loft(rows,c,n=16,fold=0):
    for j,(x,y,z,w,d) in enumerate(rows):
        ring=[]
        for i in range(n):
            a=i*tau/n
            f=sin(9*a+z*2)+.55*cos(13*a-z*6)
            k=1+fold*f
            ring.append(point((x+k*w*cos(a),y+k*d*sin(a),z),c,1+fold*f*4))
        if j: join(last,ring)
        else: face(tuple(reversed(ring)))
        last=ring
    face(ring)

def oval(p,r,c,n=12):
    x,y,z=p
    u,v,w=r
    loft([(x,y,z-w*cos(a*pi/8),max(.0001,u*sin(a*pi/8)),max(.0001,v*sin(a*pi/8))) for a in range(9)],c,n)

def limb(path,widths,c,n=8):
    path=list(map(V,path))
    axis=(path[1]-path[0]).orthogonal()
    for j,(p,r) in enumerate(zip(path,widths)):
        d=(path[min(len(path)-1,j+1)]-path[max(0,j-1)]).normalized()
        v=d.cross(axis).normalized()
        axis=v.cross(d)
        ring=[point(p+r*(axis*cos(i*tau/n)+v*sin(i*tau/n)),c,.82+.18*cos(i*tau/n)) for i in range(n)]
        if j: join(last,ring)
        else:face(tuple(reversed(ring)))
        last=ring
    face(ring)

def bake(name,pivot=(0,0,0),parent=None):
    m=bpy.data.meshes.new(name)
    m.from_pydata([p-V(pivot) for p in points],[],faces)
    attr=m.color_attributes.new(name="tint",type='FLOAT_COLOR',domain='POINT')
    for v,color in zip(attr.data,colors):v.color=color
    mapping=m.uv_layers.new()
    for k,l in enumerate(m.loops):mapping.data[k].uv=uv[l.vertex_index]
    names=sorted(set(slots))
    for label in names:m.materials.append(bpy.data.materials.get(label) or bpy.data.materials.new(label))
    for poly,label in zip(m.polygons,slots):
        poly.material_index=names.index(label)
        poly.use_smooth=True
    obj=bpy.data.objects.new(name,m)
    bpy.context.collection.objects.link(obj)
    obj.location=V(pivot)
    if parent:
        obj.parent=parent
        obj.location-=parent.location
    for buf in [points,faces,colors,uv,slots]:buf.clear()
    return obj

def save(name):
    bpy.ops.export_scene.gltf(filepath=os.path.abspath('assets/'+name+'.glb'),export_format='GLB',export_vertex_color='ACTIVE')
    for obj in list(bpy.context.scene.objects):bpy.data.objects.remove(obj,do_unlink=True)
