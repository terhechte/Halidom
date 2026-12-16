"""Branching oak, distant woodland clusters and roadside plantings."""
import sys,os
sys.path.insert(0,os.path.dirname(__file__))
from meshkit import *
from random import uniform as rand,choice
up=V((0,0,1))
def radial(a):return V((cos(a),sin(a),0))

def spray(p,a,pitch,r,k):
    side=radial(a+pi/2)
    d=radial(a)*cos(pitch)+up*sin(pitch)
    color=choice([0xffdb79,0xcac883,0xf6af48,0xbaba89,0xecc475])
    for j in range(3):
        row=[]
        for i in [-1,0,1]:
            q=p+r*(.52*i*side+j*.5*d+up*(.12*(1-i*i)-.06*(j-1)**2))
            row.append(point(q,color,k*(.42+.36*j),(.5+.5*i,.5*j)))
        if j:join(last,row,False,'Foliage')
        last=row

def tree(p,h,close):
    bark=0x5f4737
    path=[p+V((sin(i*1.67)*.018,cos(i*2)*.026,i*.125))*h for i in range(7)]
    path[0].z-=.45
    limb(path,[h*r for r in (.072,.047,.039,.034,.029,.019,.008)],bark,13 if close else 6)
    for i in range(16 if close else 8):
        a=i*2.4
        start=path[2+i//4]
        end=start+h*(radial(a)*rand(.23,.41)+up*rand(.12,.31))
        joint=start.lerp(end,.48)+up*h*rand(-.06,.06)
        limb([start,joint,end],[.026*h,.014*h,.005*h],bark,7 if close else 4)
        for j in range(6 if close else 2):
            b=a+rand(-1.6,1.6)
            q=joint.lerp(end,rand(.3,1))
            twig=q+(radial(b)*rand(.04,.18)+up*rand(.02,.15))*h
            if close:limb([q,twig],[.009*h,.002*h],bark,5)
            for l in range(4 if close else 2):
                spray(twig,b+l*2.4,rand(-.45,1.48),h*rand(.17,.31)*(1 if close else 1.65),rand(.64,1.26))
tree(V((0,0,0)),8.7,True)
bake('Orchard')
save('oak')
for i in range(4):tree(radial(i*2.4)*4,rand(9,15),False)
bake('Grove')
save('grove')

for s in [-1,1]:
    for j in range(12):
        y=-68+3*j
        x=6*s
        limb([(x,y,-.15),(x+.055,y,1.26)],[.117,.089],0x67452d)
        if j:
            for z in [.48,.98]:
                limb([(x,y-3,z),(x+.04,y-1.6,z-.045),(x,y,z)],[.065,.079,.065],0x77523c)
        if j%3:
            for i in range(26):
                spray(V((x+rand(-.6,.6),y+rand(-.95,.95),.02)),rand(0,tau),rand(.4,1.5),rand(.53,1.43),rand(.67,1.5))
    for i in range(6400):
        y=rand(-76,-13)
        x=s*(2.42+rand(0,2.52)**1.85+.22*sin(y*1.23))
        p=V((x,y,.024))
        h=rand(.07,.38)*min(1.0,abs(x)-1.96)*(.84+.34*cos(y*.94+x))
        a=rand(0,tau)
        c=choice([0xc3ac52,0xa0a736,0x709539,0xd4be78])
        for j in range(3):
            a+=2.4
            w=radial(a)*rand(.009,.027)
            bend=(radial(a+1.57)+V((.5,0,0)))*h*rand(.25,.87)
            q=p+up*h*.65+.26*bend
            tip=p+up*h+bend
            row=[point(p-w,c,.17),point(p+w,c,.17)]
            mid=[point(q-w*.59,c,.75),point(q+w*.59,c,.75)]
            join(row,mid,False,'Grass')
            face((*mid,point(tip,c,1.28)),'Grass')
        if i%16==0:
            q=p+up*h*1.28
            limb([p,q],[.006,.002],0x778326,3)
            for k in range(5):
                a=k*tau/5
                d=radial(a)*.046
                w=radial(a+1.57)*.022
                face([point(v,0xffbb27 if i%48 else 0xfff0cc) for v in [q,q+d-w,q+d*1.2+up*.02,q+d+w]],'Grass')
bake('Banks')
save('verge')
