"""Generate the three human costumes with articulated limb pivots."""
import os,sys
sys.path.insert(0,os.path.dirname(__file__))
from meshkit import *
from random import uniform as rand,choice
leather=0x532e21
welt=0x98603f
gold=0xe6b25d
cloth=0xe8d8b8
red=0xac3022
def band(x,y,z,w,d,h,c):
    loft([(x,y,z+a*h,w*k,d*k) for a,k in [(0,.975),(.12,1),(.88,1),(1,.97)]],c,28)
def embroidery(path,width):
    start=len(faces)
    limb(path,[width]*len(path),gold,6)
    slots[start:]=['Gilt']*(len(faces)-start)

def person(name):
    hero=name=='hero'
    priest=name=='priest'
    skin=0xb8724d if priest else 0xd89566
    hair=0xbba990 if priest else 0x41231b
    coat=0x254557 if hero else cloth if priest else 0x813729
    for s in [-1,1]:
        X=.105*s
        loft([(X,0,z,w,d) for z,w,d in [(.42,.063,.078),(.49,.071,.074),(.56,.072,.076),(.61,.089,.092),(.78,.099,.111),(.94,.11,.115),(1.01,.092,.094)]],0x383137,18,.024)
        thigh=bake('StrideLeg'+str(s) if hero else 'Thigh'+str(s),(X,0,.93))
        loft([(X,y,z,w,d) for z,y,w,d in [(0,.05,.067,.135),(.031,.05,.071,.143),(.074,.05,.07,.143),(.093,.044,.069,.132),(.139,.012,.059,.088),(.18,0,.057,.073),(.22,0,.065,.076),(.27,-.01,.07,.08),(.35,-.01,.077,.089),(.397,0,.074,.081)]],leather)
        band(X,.05,.009,.073,.144,.029,0x231917)
        band(X,0,.381,.081,.09,.047,welt)
        for i in range(3):band(X,0,.159+.036*i,.067,.08,.019,welt)
        for i in range(2):band(X,0,.435+.03*i,.075,.08,.024,0x443637)
        if hero:
            # Lapped seams, boot buckles and a turned leather cuff.
            limb([(X,-.071,.11),(X,-.072,.2),(X,-.1,.35),(X,-.09,.401)],[.006,.007,.007,.005],welt)
            for z in [.183,.247,.395]:
                oval((X+s*.052,-.057,z),(.021,.014,.017),gold,8)
            for j in range(6):
                a=j*.49-1.24
                embroidery([(X+.081*sin(a+t),-.093*cos(a+t),.412) for t in (0,.26)],.0024)
        bake('Knee'+str(s) if hero else 'Boot'+str(s),(X,0,.51),thigh)
        x=.296*s
        loft([(x*slope,-.022,z,w,w*1.12) for z,slope,w in [(1.118,1,.063),(1.17,1,.072),(1.19,.99,.085),(1.24,.975,.078),(1.3,.958,.09),(1.403,.88,.097),(1.46,.805,.091),(1.5,.78,.062),(1.508,.74,.02)]],cloth,24,.04)
        if hero:
            for i in range(3):
                loft([(s*(.28-.016*i),-.01,1.31+i*.062+h,w,w*1.26) for h,w in [(0,.105),(.02,.112),(.074,.103),(.109,.074),(.12,.03)]],leather if i!=1 else welt)
                band(s*(.28-.016*i),-.01,1.314+i*.062,.112,.14,.009,gold)
                for j in range(6):
                    a=j*pi/5
                    oval((s*(.28-.016*i+.11*sin(a)),-.01-.139*cos(a),1.346+i*.062),(.008,.009,.008),gold,6)
            for j in range(6):
                t=j/6
                limb([(x+s*.031*(-1)**k,.022-.096*t, .956+.158*t+k*.022) for k in (0,1)],[.004,.004],welt,6)
        limb([(x,-.022,1.18),(x,.018,1.079),(x,.067,.918)],[.066,.068,.042],leather if hero else cloth,16)
        for i in range(4):
            t=i/3
            band(x,.067-.084*t,.925+.203*t,.049+.026*t,.05+.026*t,.022,welt if hero else coat)
        glove=0x472722 if hero else skin
        oval((x,.074,.867),(.041,.052,.082),glove)
        for i in range(4):
            y=.039+i*.021
            limb([(x,y,.856),(x,y+.008,.79),(x-s*.021,y+.01,.763+.005*abs(i-2))],[.014,.012,.008],glove)
        limb([(x,.09,.889),(x-.023*s,.127,.852),(x-.031*s,.13,.81)],[.024,.018,.012],glove)
        bake('StrideArm'+str(s) if hero else 'Arm'+str(s),(.23*s,0,1.43))
    loft([(0,0,z,w,d) for z,w,d in [(.74,.246,.176),(.88,.211,.157),(1.04,.177,.127),(1.12,.169,.125),(1.17,.184,.128),(1.36,.231,.155),(1.435,.247,.133),(1.483,.219,.114),(1.544,.077,.081)]],coat,48,.025)
    if not hero:
        loft([(0,0,z,w,d) for z,w,d in [(.075,.35,.318),(.15,.339,.309),(.9,.219,.185),(1.13,.185,.146)]],coat,48,.058)
        band(0,0,.12,.362,.329,.037,gold)
        for i in range(12):
            z=.13+i*.087
            r=.34-.155*z
            row=[point((r*sin(a*.1),r*cos(a*.1)*.97+.019,z),red if priest else cloth) for a in range(-4,5)]
            if i:join(row,last,False)
            last=row
    band(0,0,1.016,.199,.161,.085,leather)
    for z in [1.021,1.087]:band(0,0,z,.201,.163,.007,welt)
    oval((0,.166,1.06),(.058,.013,.043),gold)
    if hero:
        for s in [-1,1]:
            oval((s*.208,-.02,.985),(.068,.095,.104),welt)
            oval((s*.213,-.026,1.029),(.071,.098,.064),leather)
            oval((s*.22,-.12,1.023),(.012,.009,.012),gold)
    band(0,0,1.462,.075,.076,.187,skin)
    loft([(0,y,z,w,d) for z,y,w,d in [(1.55,.058,.032,.054),(1.57,.026,.067,.09),(1.608,.017,.081,.101),(1.659,.004,.098,.12),(1.709,.002,.095,.116),(1.753,0,.096,.112),(1.797,-.005,.074,.083),(1.82,-.006,.012,.033)]],skin,32)
    for s in [-1,1]:
        oval((s*.096,0,1.655),(.019,.024,.036),skin)
        oval((s*.039,.113,1.683),(.021,.007,.0085),0xe3c4a4)
        oval((s*.039,.12,1.683),(.008,.003,.008),0x32463b)
        oval((s*.039,.123,1.683),(.004,.002,.005),0x211c19)
        oval((s*.037,.125,1.686),(.0017,.001,.0017),cloth,6)
        limb([(s*.018,.121,1.683),(s*.039,.122,1.691),(s*.06,.113,1.684)],[.001,.002,.001],hair,6)
        oval((s*.102,.019,1.652),(.008,.005,.014),0x904635)
        limb([(s*.012,.121,1.701),(s*.047,.111,1.709),(s*.071,.088,1.704)],[.004,.008,.003],hair)
    oval((0,.122,1.655),(.014,.019,.027),skin)
    oval((0,.12,1.607),(.025,.004,.005),0x874432)
    oval((0,-.027,1.731),(.111,.129,.114),hair,24)
    for i in range(52 if hero else 22):
        a=i*tau/(52 if hero else 22)
        end=1.648+.071*sin(a)+rand(-.03,.024)
        c=choice([0x4c281d,0x743c22,0x522714,0x351e1c,0x84472b]) if not priest else hair
        limb([(.031*cos(a),.024*sin(a)-.01,1.835),(.095*cos(a),.11*sin(a)-.016,1.791),(.108*cos(a-.2),.128*sin(a-.2)-.024,1.739),(.111*cos(a-.42),.134*sin(a-.42)-.028,end)],[.017,.026,.019,.0015],c,7)
    if priest:
        oval((0,.091,1.562),(.083,.068,.103),hair)
        band(0,0,1.725,.132,.156,.147,red)
        band(0,0,1.746,.138,.161,.026,gold)
        band(0,0,1.854,.134,.159,.023,gold)
    else:
        oval((0,-.152,1.699),(.06,.064,.062),hair)
        band(0,-.162,1.644,.048,.045,.032,gold)
        for j in range(9):
            oval((.019*cos(j*3),-.17-j*.009,1.631-j*.024),(.032-j*.0018,.032,.031),0x623720)
    if hero:
        # Individual strands run down the nape into a wrapped plait.
        for j in range(45):
            a=rand(-1.35,1.35)
            strand=[]
            for k in range(9):
                t=k/8
                b=a*(1-t*t)
                r=.04+.098*sin(.31+t*2.08)
                strand.append((r*sin(b),-.026-r*cos(b)-.049*t**4,1.856-.186*t*t-.046*abs(a)*t))
            limb(strand,[.003,.005,.006,.006,.006,.006,.005,.004,.001],choice([0x4d271b,0x95603c,0x7d4827,0x492619]),5)
        for i in range(3):
            tail=[]
            for j in range(30):
                t=j/29
                a=i*tau/3+13*t
                tail.append((.034*cos(a)*(1-.55*t),-.18-.103*t+.022*sin(a),1.661-.245*t))
            limb(tail,[.017-.007*k/29 for k in range(30)],0x854a27 if i else 0x5c311e,7)
        band(0,-.28,1.419,.029,.03,.021,gold)
    bake(name)
    if hero:
        # Pleated travelling cloak, edged braid and stitched solar device.
        def mantle(u,t):
            return V((u*(.21+.091*t)-.096*t*t,-.152-.173*t-.05*t*t+.06*u*u+.026*sin(14*u+3*t)+.014*cos(22*u-4*t),1.489-.878*t-.041*u*u+.05*t*sin(u*4)))
        for j in range(49):
            t=j/48
            row=[]
            for i in range(49):
                u=i/24-1
                c=gold if j in (44,47) or abs(i-24) in (21,23) else 0x285474
                row.append(point(mantle(u,t),c,rand(.85,1.08)*(.91-.29*sin(14*u+3*t))))
            if j:join(row,last,False)
            last=row
        def stitch(u,t):return mantle(u,t)-V((0,.007,0))
        for i in range(16):
            a=i*tau/16
            def ray(d):return stitch(d*cos(a),.391+.29*d*sin(a))
            limb([ray(.185),ray(.25),ray(.48 if i%2 else .35)],[.006,.009,.001],gold,6)
            limb([ray(.16),stitch(.16*cos(a+tau/16),.391+.046*sin(a+tau/16))],[.004,.004],gold,6)
        for s in (-1,1):
            # Two embroidered laurel boughs follow the drape of the cloth.
            def stem(t):
                return (s*.69*sin(2.42*t),.689-.485*t)
            embroidery([stitch(*stem(k/24)) for k in range(25)],.0036)
            for j in range(10):
                u,t=stem(.1+.081*j)
                for side in (-1,1):
                    limb([stitch(u,t),stitch(u+side*.044,t-.013),stitch(u+side*.09,t-.037)],[.002,.007,.0008],gold,6)
        for i in range(-5,6):
            u=i*.143
            embroidery([stitch(u+a,.867+b) for a,b in [(0,.019),(.058,0),(0,-.019),(-.058,0),(0,.019)]],.0032)
        bake('Cloak',(0,-.15,1.48))
        loft([(0,-.034,z,w,d) for z,w,d in [(1.409,.255,.165),(1.45,.273,.183),(1.488,.241,.179),(1.526,.179,.168),(1.563,.144,.123),(1.578,.122,.114)]],red,48,.032)
        # Multiple overlapping folds in the gathered cowl.
        for j in range(4):
            path=[]
            for i in range(33):
                a=i*pi/32
                path.append((.232*cos(a),-.074-(.15+j*.009)*sin(a),1.483+.022*j-(.103-.014*j)*sin(a)+.015*sin(5*a+j*.9)))
            limb(path,[.02]*len(path),[0x90231a,0xc34024,0xb32c1c,0xd64624][j],10)
            if j==0:embroidery([V(v)-V((0,.019,.004)) for v in path],.0035)
        for j in range(32):
            t=j/31
            row=[point((-.107-.339*t+u*.049,-.224-.272*t+.038*sin(9*t+u),1.51-.441*t+.079*sin(t*7)+u*.025),red if j!=29 else gold) for u in (-1,-.5,0,.5,1)]
            if j:join(row,last,False)
            last=row
        bake('Sash',(0,-.18,1.5))
    save(name)
for name in ['hero','priest','miller']:person(name)
