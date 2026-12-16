"""Fractured volcanic rock groups and the processional lamps."""
import sys,os
sys.path.insert(0,os.path.dirname(__file__))
from meshkit import *
from random import uniform as rand

# Stack offset rings with shared fractures across the height of each column.
for j in range(9):
    a=j*2.4
    x,y=1.6*j**.5*cos(a),1.6*j**.5*sin(a)
    h=rand(6,10)-.43*j
    n=14
    radii=[rand(.74,1.24) for i in range(n)]
    rise=[rand(-.6,.6) for i in range(n)]
    for k,(t,w) in enumerate([(-.9,2.4),(.03,2.25),(.44,2.04),(.49,1.78),(.53,1.92),(.89,1.73),(.98,1.38),(1,.53)]):
        row=[]
        for i in range(n+1):
            b=a+tau*i/n
            r=w*radii[i%n]*(1+.045*sin(i%n*5+k))
            z=h*t+rise[i%n]*.67+.33*sin(b)
            c=0x9ca5b0 if k<6 else 0xb7af8c
            row.append(point((x+r*cos(b)+t*.65,y+r*sin(b),z),c,[.28,.45,.77,.42,.71,.96,1.1,.95][k]*rand(.77,1.1),(i/n,(t+1)*.32+.127*sin(b*2)+.042*cos(5*b+k))))
        if k:join(last,row,False,'Basalt')
        last=row
    face(row[:-1],'Basalt')
bake('Columns')
save('basalt')

iron=0x352826
brass=0xc58642
def turn(rows,c,slot='Body'):
    start=len(faces)
    loft([(0,0,z,r,r) for z,r in rows],c,20)
    slots[start:]=[slot]*(len(faces)-start)
turn([(-.2,.27),(.12,.27),(.15,.23),(.25,.205),(.38,.19),(.43,.11),(1.72,.071),(1.81,.12),(1.94,.09),(2.04,.22),(2.1,.23)],iron)
for z,r in [(.15,.27),(.4,.17),(1.76,.126),(1.97,.135),(2.08,.24),(2.65,.295)]:
    turn([(z-.018,r*.96),(z,r),(z+.026,r*.96)],brass,'Gilt')
turn([(2.11,.135),(2.16,.155),(2.57,.196),(2.63,.18)],0xffcc66,'Flame')
for j in range(8):
    a=j*pi/4
    limb([(.19*cos(a),.19*sin(a),2.08),(.235*cos(a),.235*sin(a),2.65)],[.017,.02],iron)
    for s in (-1,1):
        limb([(.19*cos(a),.19*sin(a),2.12),(.222*cos(a+s*pi/8),.222*sin(a+s*pi/8),2.24)],[.009,.008],iron,5)
turn([(2.64,.32),(2.68,.322),(2.74,.22),(2.87,.08),(2.92,.05)],iron)
turn([(2.89,.025),(2.94,.066),(3.06,.008)],brass,'Gilt')
bake('Lamp')
save('lantern')

# Tufts, scattered scree, wild heather and ferns for the sheltered valley.
up=V((0,0,1))
def direction(a):return V((cos(a),sin(a),0))
for i in range(430):
    p=V((rand(-1.85,1.85),rand(-2.2,2.2),-.04))
    a=rand(0,tau)
    r=rand(.16,.54)*(.77+.35*sin(p.y*3+p.x))
    for j in range(5):
        a+=2.4
        d=direction(a)
        w=direction(a+pi/2)*r*rand(.038,.085)
        h=r*rand(.65,1.29)
        q=p+d*r*.23+up*h*.73
        c=random.choice([0xb4a044,0x939041,0xc3b565,0x7b8727])
        base=[point(p-w,c,.15),point(p+w,c,.15)]
        mid=[point(q-w*.73,c,.85),point(q+w*.73,c,.85)]
        join(base,mid,False,'Grass')
        face((*mid,point(p+up*h+d*r*.63,c,1.25)),'Grass')
    if i%4==0:
        q=p+up*r*1.25
        limb([p,q],[.007,.003],0x746e2b,3)
        for j in range(6):
            a+=2.4
            d=direction(a)*.047
            b=q+up*j*.018
            w=direction(a+pi/2)*.022
            face([point(v,0xbf8fb0 if i%8 else 0xffdf8f) for v in [b,b+d+w,b+d+up*.055,b+d-w]],'Grass')
for i in range(8):
    p=V((rand(-1.55,1.55),rand(-2.,2.),-.05))
    for j in range(6):
        a=j*2.4
        r=rand(.45,.99)
        def frond(t):return p+r*(direction(a)*t+up*(1.9*t-1.42*t*t))
        limb([frond(t/6) for t in range(7)],[.009]*7,0x645c23,4)
        for k in range(8):
            t=.23+k*.096
            for sign in [-1,1]:
                d=direction(a+sign*1.1)*(.27-.17*t)*r
                b=frond(t)
                face([point(v,0x799032,.55+t) for v in [b,b+.52*d,frond(t+.095)+d-up*.026,frond(t+.073)]],'Grass')
bake('Bracken')
save('bracken')
