"""Blender mesh construction for the royal precinct and the lower town."""
import bpy, math, random, os
from math import sin,cos,pi,tau
from mathutils import Vector, Euler
bpy.ops.wm.read_factory_settings(use_empty=True)
random.seed(166)
verts,faces,colors=[],[],[]
oak=0x472b22
umber=0x251a19
brass=0xd6a259
slate=0x384051
cream=0xecd4aa
clay=0x96432d
linen=0xffecbd
ruby=0x982c29
jade=0x176161
ash=0x827b70

def tint(c,k):
    return tuple(min(1,((c>>i&255)/255)**2.2*k) for i in [16,8,0])+(1,)

tiles=[]
textures={ash:0,cream:0,0xb5a38c:0,0xb9a890:0,0xbfae90:0,clay:1,0x762e20:1,0x823820:1,0x653a2a:1,oak:2,0x93603c:2,0x9a704a:2,0xe7d2ab:3,0xc19265:3,0xa65d40:3,0xc2b7a4:3,0xffbc48:4}
materials=[bpy.data.materials.new(name) for name in ['Pigment','Masonry','Glazing']]
def shape(points,polys,c,fac=1):
    base=len(verts)
    verts.extend(points)
    tile=textures.get(c,-1)
    tiles.extend([tile]*len(polys))
    if tile==0: c=0xc4c2c2 if c==ash else 0xfffaff
    if tile==1: c=0xf5cace if c==clay else 0xcbbec0
    if tile==2: c=0xc9bac0
    if tile==3: c=0xfffafa if c==0xe7d2ab else 0xeecfba
    for p in points:
        contact=.52+.48*min(1,max(0,p[2])/1.1) if tile>=0 else 1
        colors.append(tint(c,fac*contact*random.uniform(.9,1.05)))
    faces.extend(tuple(base+i for i in f) for f in polys)

def block(x,y,z,w,d,h,c,rx=0,ry=0,rz=0,k=1):
    mat=Euler((rx,ry,rz)).to_matrix()
    p=Vector((x,y,z))
    shape([p+mat@Vector((i*w/2,j*d/2,l*h/2)) for l in [-1,1] for i,j in [(-1,-1),(1,-1),(1,1),(-1,1)]],
          [(3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)],c,k)

def drum(x,y,z,r,R,h,c,n=40):
    shape([(x+s*cos(i*tau/n),y+s*sin(i*tau/n),z+b) for s,b in [(r,0),(R,h)] for i in range(n)],
          [tuple(reversed(range(n))),tuple(range(n,2*n))]+[(i,(i+1)%n,n+(i+1)%n,n+i) for i in range(n)],c)

def arch(x,y,z,r,h,c,frame):
    block(x,y,z+h/2,2*r,.13,h,c)
    pts=[(x+r*cos(a*pi/16),y-.07,z+h+r*sin(a*pi/16)) for a in range(17)]
    shape(pts,[tuple(range(17))],c)
    for s in [-1,1]:
        block(x+s*(r+.09),y-.07,z+h/2,.19,.3,h,frame)
        block(x+s*(r+.09),y-.09,z+h,.32,.38,.16,frame)
    for i in range(13):
        a=(i+.5)*pi/13
        block(x+(r+.09)*cos(a),y-.07,z+h+(r+.09)*sin(a),.21,.32,(r+.12)*pi/13,frame,ry=-a,k=random.uniform(.7,1))
    block(x,y-.05,z,2*r+.55,.45,.17,frame)

def export(name):
    m=bpy.data.meshes.new(name)
    m.from_pydata(verts,[],faces)
    m.validate()
    attr=m.color_attributes.new(name="tint",type='FLOAT_COLOR',domain='POINT')
    for v,color in zip(attr.data,colors):v.color=color
    for material in materials:m.materials.append(material)
    uv=m.uv_layers.new()
    for f,t in zip(m.polygons,tiles):
        if t<0:continue
        if t==4:
            f.material_index=2
            continue
        f.material_index=1
        # Local facade coordinates keep courses level around the curved towers.
        horizontal=Vector((-f.normal.y,f.normal.x,0))
        if horizontal.length<.01:horizontal=Vector((1,0,0))
        horizontal.normalize()
        vertical=f.normal.cross(horizontal)
        xy=[(m.vertices[k].co.dot(horizontal),m.vertices[k].co.dot(vertical)) for k in f.vertices]
        x,y=map(min,zip(*xy))
        w,h=max(a for a,b in xy)-x,max(b for a,b in xy)-y
        if t==2 and h>w:
            xy=[(b,a) for a,b in xy]
            x,y,w,h=y,x,h,w
        scale=[6,4,3.8,6][t]
        for k,(a,b) in zip(f.loop_indices,xy):
            uv.data[k].uv=(.01+(t%2)*.5+.48*(a-x)/max(scale,w),.51-(t//2)*.5+.48*(b-y)/max(scale,h))
    tiles.clear()
    obj=bpy.data.objects.new(name,m)
    bpy.context.collection.objects.link(obj)
    bpy.ops.export_scene.gltf(filepath=os.path.abspath('assets/'+name+'.glb'),export_format='GLB',export_vertex_color='ACTIVE')
    bpy.data.objects.remove(obj,do_unlink=True)
    verts.clear();faces.clear();colors.clear()

def spire(x,y,r,h):
    drum(x,y,-1,r*1.1,r,h+1,0xb5a38c)
    for level in [1,h*.46,h*.76,h-.65,h]:
        drum(x,y,level,r*1.06,r*1.13,.32,cream)
    for i in range(12):
        a=tau*(i+.5)/12
        for z in [h*.57,h*.87]:
            block(x+r*cos(a),y+r*sin(a),z,.15,.23*r,2.5,umber,rz=a)
            for d in [-.15,0,.15]:
                block(x+1.025*r*cos(a+d),y+1.025*r*sin(a+d),z,.17,.08 if not d else .165,2.7,cream,rz=a+d)
            for e in [-1.25,1.25]:
                block(x+1.026*r*cos(a),y+1.026*r*sin(a),z+e,.24,.41*r,.17,cream,rz=a)
        block(x+1.04*r*cos(a),y+1.04*r*sin(a),h*.24,.44,.38,h*.51,ash,rz=a)
        drum(x+1.04*r*cos(a),y+1.04*r*sin(a),h*.49,.35,.04,1.15,clay,12)
        block(x+1.04*r*cos(a),y+1.04*r*sin(a),h-.82,.4,.32,.97,ash,rz=a)
    drum(x,y,h+.25,r*1.38,r*.86,r*.56,clay)
    drum(x,y,h+.5*r,r,.035,2.28*r,clay)
    for j in range(1,13):
        t=j/13
        drum(x,y,h+(.5+t*2.28)*r,r*(1.045-t),r*(1.01-t),.11,0x762e20)
    drum(x,y,h+2.55*r,.21,.03,2,brass)
    block(x+.88,y,h+2.55*r+1.4,1.77,.045,.58,ruby)

def cathedral():
    block(0,0,6.6,16,16,13.2,0xb9a890)
    for side in [-1,1]:
        spire(side*7,-6.8,2.56,16 if side<0 else 20)
        spire(side*7,5,3.2,23 if side<0 else 18)
        for i in range(5):
            y=i*2.7-5
            block(side*8.15,y,6,1,1,12,cream)
            block(side*8.5,y,3.3,1.2,1.45,7,ash)
            block(side*8.75,y,7.1,1.85,1.55,.43,cream,ry=side*.58)
        block(side*4,0,16.3,10.6,16.7,.45,clay,ry=side*.68)
    spire(1,3,3.8,28)
    for side in [-1,1]:
        shape([(-8,side*8,13),(8,side*8,13),(0,side*8,19.8)],[(0,1,2),(2,1,0)],cream)
        block(4*side,-8.4,16.45,10.9,.5,.5,cream,ry=side*.69)
        for j in range(3):
            block(side*(3.25+j*.36),-8.47,6.5,.4,.88,13,cream if j!=1 else ash)
        block(side*3.55,-9,8.35,1.4,.15,6.4,ruby)
        block(side*3.55,-9.12,9.3,.77,.1,.77,brass,ry=pi/4)
        block(side*3.55,-9.12,7.4,.12,.1,3.1,brass)
        for z in [1.5,5,12,13]:
            block(side*3.5,-8.8,z,1.64,1,.4,cream)
    for i in range(5):
        block(0,-11+i*.5,i*.2,7.6-i*.3,1.1,.38,ash)
    for i in range(4):
        arch(0,-8.25-i*.34,1,1.65+i*.31,3.78,oak if i==0 else umber,cream if i%2 else ash)
    # Recessed timber double door inside the carved arch.
    for i in range(16):
        block((i-7.5)*.198,-9.39,2.78,.185,.09,3.66,oak,k=random.uniform(.65,1))
    for z in [1.4,3.9]:block(0,-9.47,z,3.2,.09,.16,brass)
    for i in range(28):
        a=i*tau/28
        block(2.56*sin(a),-8.35,10.43+2.56*cos(a),.58,.65,.41,cream,ry=a)
        block(1.2*sin(a),-8.37,10.43+1.2*cos(a),.08,.14,2.42,brass,ry=a)
    block(0,-8.13,10.4,4.7,.16,4.7,slate)
    block(0,-8.47,10.43,1.25,.25,1.25,brass,ry=pi/4)
    for i in range(-2,3):
        arch(i*1.18,-8.21,13.7,.36,2.42-.61*abs(i),umber,ash)
    for side in [-1,1]:
        # Stone coursing along the stair, copper railings and lantern housings.
        for j in range(18):
            for i in range(3):
                block(side*(2.94+.59*i+.18*(j%2)),-9.018,.23+j*.448,.567,.085,.425,0xbfae90,k=random.uniform(.63,.98))
        for i in range(5):
            x=side*3.13
            y=-11.2+i*.5
            z=.2*i
            block(x,y,z+.74,.12,.12,1.3,umber)
            drum(x,y,z+1.32,.127,.067,.15,brass,8)
        block(side*3.13,-10.2,1.63,.18,2.42,.155,brass,rx=.38)
        for y in [-12,-9.4]:
            x=side*3.72
            drum(x,y,0,.49,.39,1.54,ash,8)
            drum(x,y,1.54,.49,.5,.16,cream,8)
            drum(x,y,1.7,.28,.36,.78,0xffbc48,8)
            drum(x,y,2.48,.46,.055,.44,oak,8)
            for k in range(8):
                a=tau*k/8
                block(x+.32*cos(a),y+.32*sin(a),2.09,.055,.055,.8,umber)
    # Elevated sanctuary with a stepped plinth and traceried side galleries.
    verts[:]=[Vector(v)+Vector((0,0,2.4)) for v in verts]
    block(0,0,1.12,20,19,2.55,ash)
    for j in range(12):
        block(0,-12.94+j*.32,.1+j*.1,9-j*.12,1,.21+j*.2,cream)
    for side in (-1,1):
        for y in (-12,-9.4):
            drum(side*3.72,y,0,.62,.54,2.4,ash,12)
            drum(side*3.72,y,2.26,.62,.65,.14,cream,12)
        block(side*3.13,-10.2,1.19,.4,2.61,2.42,ash)
        block(side*7,-9.6,1.25,5.9,1.6,2.52,ash)
        block(side*7,-9.6,2.42,6.1,1.85,.29,cream)
        for j in range(3):arch(side*(5.2+j*1.78),-10.43,.13,.53,1.23,umber,cream)
    export("temple")

def home(style):
    stucco=[0xe7d2ab,0xc19265,0xa65d40,0xc2b7a4][style]
    roof=[clay,slate,0x823820,0x653a2a][style]
    block(0,0,2.5,7,7,5,stucco)
    for j in range(4):
        for i in range(8):
            block((i-3.5)*.88,-3.53,.145+j*.29,.864,.24,.276,ash,k=random.uniform(.68,1.25))
    for side in [-1,1]:
        for z in [.93,2.73,4.96]:
            block(0,side*3.55,z,7.35,.2,.2,oak)
            block(side*3.55,0,z,.2,7.35,.2,oak)
        for a in [-3.45,-1.16,1.16,3.45]:
            block(a,3.55*side,2.57,.17,.22,4.95,oak)
            block(3.55*side,a,2.57,.22,.17,4.95,oak)
        for a in [-2.3,0,2.3]:
            for z in [1.77,3.83]:
                block(side*3.54,a,z,.14,1.1,1.21,umber)
                block(side*3.62,a,z,.08,.92,1.05,0xffbc48 if a else slate)
                block(side*3.7,a,z,.14,.08,1.2,oak)
                block(side*3.7,a,z,.14,1.2,.095,oak)
            block(a,side*3.58,3.8,1.17,.2,1.42,umber)
            block(a,side*3.7,3.8,.93,.1,1.22,brass if style%2 else slate)
            for s in [-1,1]:
                block(a+s*.17,side*3.78,3.8,.065,.09,1.21,oak)
                block(a+s*.85,side*3.69,3.8,.43,.15,1.27,jade if style%2 else oak)
            block(a,side*3.78,3.92,1.2,.12,.1,oak)
            block(a,side*3.74,3.06,1.38,.48,.13,oak)
        shape([(-3.55,side*3.51,5),(3.55,side*3.51,5),(0,side*3.51,8.55)],[(0,1,2),(2,1,0)],stucco)
        for i in range(-3,4):
            h=3.54-abs(i)*.9
            block(i*.9,side*3.6,5+h/2,.13,.17,h,oak)
        block(side*2,0,6.6,5.86,8.17,.21,roof,ry=side*pi/4)
        for y in [-4.06,4.06]:
            block(side*2,y,6.51,5.95,.22,.25,oak,ry=side*pi/4)
        block(side*2.34,-3.63,1.72,1.75,.22,1.24,umber)
        for i in range(5):block(side*2.34+(i-2)*.34,-3.77,1.72,.07,.08,1.29,oak)
    block(2,1.84,7.1,.83,.94,3.54,ash)
    block(2,1.84,8.91,1.04,1.13,.26,oak)
    arch(0,-3.74,.06,.77,1.69,oak,ash)
    if style in [1,2]:
        for i in range(14):
            block((i-6.5)*.47,-4.35,2.42,.47,1.86,.08,linen if i%2 else [jade,ruby][style-1],rx=.32)
            block((i-6.5)*.47,-5.22,2.04,.47,.09,.23,linen if i%2 else [jade,ruby][style-1])
        for s in [-1,1]:block(s*3.19,-5.15,1.04,.13,.13,2.08,oak)
        # Painted market counters, produce baskets and hanging shop boards.
        for s in [-1,1]:
            x=s*2.08
            block(x,-4.47,.45,1.88,.8,.86,oak)
            for i in range(8):
                block(x+(i-3.5)*.216,-4.91,.46,.203,.09,.76,0x93603c,k=random.uniform(.7,1.1))
            for z in [.14,.81]:
                block(x,-4.99,z,1.89,.1,.095,oak)
            for i in range(3):
                bx=x+(i-1)*.59
                drum(bx,-4.47,.87,.21,.29,.17,0xc59655,10)
                for j in range(7):
                    a=tau*j/7
                    drum(bx+.155*cos(a),-4.47+.155*sin(a),1,.076,.056,.12,[0xcf3921,0x92a437,0xe29b26][i],7)
        block(3.55,-4.42,3.54,.15,1.91,.17,oak)
        for z in [2.4,3.04]:block(3.55,-4.91,z,.23,.91,.095,brass)
        block(3.55,-4.91,2.72,.18,.84,.64,umber)
        block(3.55,-4.91,2.72,.2,.29,.29,brass,rx=.78)
    if style==3:
        # Open brick kiln with a hood and layered hearth.
        for i in range(5):
            block(-2.2,-4.25,.14+i*.23,2.4,1.34,.22,ash,k=random.uniform(.65,1))
        for s in [-1,1]:
            block(-2.2+s,-4.22,1.76,.36,1.26,1.47,ash)
        block(-2.2,-4.19,2.57,2.45,1.51,.35,oak)
        for i in range(7):
            drum(-2.86+i*.22,-4.12,1.18,.16,.012,random.uniform(.26,.65),0xe86221,6)
    if style==0:
        for i in range(3):
            block(-2.45+i*.67,-4.08,.44,.62,.68,.8,0x9a704a)
            for z in [.18,.67]:block(-2.45+i*.67,-4.08,z,.67,.73,.079,umber)
        for i in range(4):
            block(2.28,-3.88,1.22+i*.17,1.99,.41,.13,oak)
    export("house"+str(style))
cathedral()
for style in range(4):home(style)

def laboratory():
    # The central gallery intersects a perpendicular service corridor at 42 m.
    for i in range(-1,21):
        y=i*4
        block(0,y,-.26,14,4,.5,0x263244)
        block(0,y,8.2,15,4,.4,0x121820)
        for s in [-1,1]:
            block(2.2*s,y,.005,.12,3.8,.025,0x60def1)
            block(4*s,y,.012,3.1,3.9,.04,0x425164)
            if i in (10,11):continue
            block(s*7,y,4,.5,4,8,0x172837)
            block(s*6.66,y-1.86,4,.63,.4,8,0x475572)
            block(s*6.27,y-1.86,4,.14,.12,5,0x64e4ff)
            block(s*5.96,y,7.1,2.4,4,.45,slate,ry=-s*.78)
            if 1<i<9 or 12<i<17:
                for z in [0,4.2]: drum(s*5.1,y,z,1.26,1.26,.55,0x162134)
                drum(s*5.1,y,.55,1.08,1.08,3.65,0x317585 if i<9 else 0xb04c35)
                for k in range(6):
                    a=tau*k/6
                    block(s*5.1+1.08*cos(a),y+1.08*sin(a),2.3,.14,.14,3.8,ash)
            block(s*3,y,7.89,.38,3.6,.18,0x9addff)
    for s in [-1,1]:
        for i in range(6):
            x=s*(9+i*4)
            block(x,42,-.26,4,8,.5,slate)
            block(x,42,7.88,4,8,.25,umber)
            for y in [38,46]:
                block(x,y,4,4,.46,8,0x234052)
                block(x,y,2,.22,.71,4,0x60d6eb)
        block(s*31,42,4,.5,8,8,0x132331)
    for y in [-6,82]:block(0,y,4,14,.4,8,0x192132)
    for x,y in [(0,13),(-27,42),(27,42),(0,79)]:
        block(x,y,.8,2,1.1,1.6,0x263443)
        block(x,y,1.68,1.95,1.1,.12,0x68f7fb,rx=.27)
        for j in range(6):block(x,y+.51,2+j*.2,1.7-j*.16,.08,.063,0x74ffbd)
    export("laboratory")
laboratory()

for s in [-1,1]:
    block(.49*s,0,.62,.65,.78,1.25,umber,ry=s*.1)
    block(s*1.16,.41,1.36,.71,1.05,2.46,0x342929,rx=.33,ry=-s*.32)
    block(s*1.55,1,.35,.85,.87,.7,umber)
    for j in range(4):block(s*(.87+.2*j),0,2.33,.43,.83,1.24-j*.15,oak,ry=-s*.48)
drum(0,0,.88,.68,1.23,1.69,0x493630)
block(0,.66,2.31,1.29,1,1.17,0x231e21)
for s in [-1,1]:
    block(s*.3,1.18,2.46,.28,.08,.092,0xff6823,ry=s*-.25)
    drum(s*.4,1.23,1.76,.13,.025,.5,cream)
export("brute")
for i in range(10):
    a=tau*i/10
    block(5.2*cos(a),0,5.2*sin(a),1.26,3.5,3.42,ash,ry=-a)
block(0,1.53,1.88,8.6,.4,6.32,umber)
export("cave")
for j in range(8):
    for i in range(10):
        block(i*2,j*2,.4,1.87,1.91,.85,0xc79945,k=random.uniform(.7,1.14))
for j in range(3):
    for i in range(6):
        block(3*i,-1,.6,.18,.18,1.4,oak)
    block(7.5,-1,j*.35+.48,15,.15,.13,oak)
export("farm")

# Outer district landmarks share the town's material atlas.
spire(0,0,3.8,12)
arch(0,-4.07,.08,.91,1.86,oak,cream)
for i in range(4):
    a=i*pi/2+.5
    def sail(u,v,y,w,h,d,c):
        block(u*cos(a)-v*sin(a),y,9+u*sin(a)+v*cos(a),w,d,h,c,ry=-a)
    sail(4,0,-5,8,.27,.25,oak)
    sail(5,.83,-5,5.9,1.45,.05,linen)
    for j in range(10):sail(2+j*.66,.86,-5.06,.07,1.79,.075,oak)
    for j in range(3):sail(5,.29+j*.63,-5.11,6.1,.07,.07,oak)
block(0,-5.11,9,.76,.58,.76,brass,ry=.65)
export("mill")
for s in [-1,1]:
    spire(s*7,0,4,16)
    block(s*29,0,3,38,4,12,ash)
    for i in range(20):
        block(s*(10+2*i),0,9.52,1.18,4,1.28,cream)
        if i%3==0:block(s*(10+2*i),-2,4,1.4,1.6,9,ash)
block(0,0,9,14,3,3,oak)
for i in range(14):block(i-6.5,0,10.7,.73,3,.8,ash)
export("gate")
for j in range(4):
    for i in range(16):
        a=(i+.5*(j%2))*pi/8
        block(1.3*sin(a),1.3*cos(a),.12+j*.24,.49,.4,.232,cream if j==3 else ash,rz=-a)
drum(0,0,.59,1.14,1.14,.07,jade)
for s in [-1,1]:
    block(1.32*s,0,1.74,.19,.2,2.4,oak)
    block(s*.9,0,3,2.31,2.94,.18,clay,ry=s*.61)
block(0,0,2.13,3.23,.14,.15,oak)
drum(0,0,1.49,.018,.018,.68,oak)
drum(0,0,1.16,.19,.25,.36,oak)
export("well")
