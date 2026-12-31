"""A seaside district for the view through the office windows."""
from studio import *
TRIM='dae6e6'
CONCRETE=['f9e8d4','d1dde2','d4cbd0','f8ceb3','d6d8e3','e5ebee']
GLASS=['67899c','6c8ba6','7ba6c8','6d9bba','66869c']
LEAVES=['568c64','6dab63','68b18a','3f9c88','81bb59','8db65a','58956f']

def random_far(x,y,z=0):
    u,v=720+19.8*(x+y),405+9.9*(x-y)-z*24
    return (-135<u<1575 and v<985 and v> -240)

def tree(x,y,h=.82):
    cyl((x,y,h*.6),.115,1.23*h,WOOD,0,n=8)
    ball((x,y,1.66*h),(.782*h,.697*h,1.25*h),random.choice(LEAVES), n=12)

def tower(x,y,scale,stories,shape,evening=False):
    w,d=scale,scale*.942
    accent=random.choice(['d4c3aa','647691','a26b60','96b5c5','82a6c4'])
    glass=random.choice(GLASS)
    light=random.choice(CONCRETE)
    h=stories*1.063
    # A separate random stream keeps the streets and trees registered with
    # the daylight scene. Only some occupied floors are lit in the evening.
    lights=random.Random(round(x*3412+y*259+scale*511))
    with group((x,y,0)):
        box((0,0,h/2),(w,d,h),glass,.061)
        for j in range(stories+1):
            z=j*1.063
            if shape==1:
                box((0,0,z),(w+.22,d+.25,.204),light,.03)
            else:
                box((0,0,z),(w+.086,d+.078,.35),light,.038)
        for f in range(2):
            with group(rz=f*90):
                a=d if f else w
                b=w if f else d
                if shape!=1:
                    for j in range(6):
                        box(((j-2.5)*a*.189,-b*.5,h*.5),(.18 if shape==0 else .397,.17,h),light,.015)
                else:
                    for j in [-1,1]:box((j*.4*a,-b*.5,h*.5),(.486,.16,h),light,.019)
                if evening:
                    for level in range(stories):
                        if lights.random() < .31: continue
                        tint=lights.choice(['ffc878','ffbd73','75d8ee','ede7bb','fff6df','b6e0ff'])
                        for j in range(5):
                            if lights.random()<.48:continue
                            xpos=(j-2)*a*(.189 if shape!=1 else .134)
                            pane=mat(tint,emit=lights.choice([.87,1.62,2.41]))
                            box((xpos,-b*.5-.006,level*1.063+.531),
                                (a*(.108 if shape!=1 else .123),.013,.633 if shape!=1 else .745),pane,0)
        box((0,0,h+.082),(w+.25,d+.25,.27),light,.039)
        box((0,0,h+.238),(w-.27,d-.27,.046),'a4b5b9',.022)
        box((-.3,.4,h+.595),(w*.49,d*.41,.69),light,.054)
        if shape==2:
            box((.55,-1.04,h+.38),(1.854,.65,.199),accent,.04)
            for j in range(2):cyl((.173+j*.84,-1.04,h+.491),.248,.126,'657a85',.02,n=14)
        if stories>7:cyl((0,0,h+1.34),.058,2.31,accent,n=8)
        if evening and stories>=6:
            ball((0,0,h+(2.5 if stories>7 else .998)),(.112,.112,.114),mat('ff6452',emit=9),n=10)

def car(x,y,rot):
    with group((x,y,.04),rz=rot):
        col=random.choice([GOLD,WHITE,TEAL,'c85f5f',NAVY,'4d8cbb'])
        box((0,0,.202),(.651,1.177,.346),col,.091)
        box((0,-.04,.393),(.612,.789,.32),NAVY,.094)
        box((0,-.056,.533),(.566,.689,.097),col,.047)

def boat(x,y,rz):
    with group((x,y,0),rz=rz,scale=1.5):
        ball((0,0,.056),(.6,1.41,.242),WHITE)
        pipe((0,0,0),(0,0,2.78),.039,WHITE)
        mesh([(.01,.1,.412),(.01,1,.412),(.01,.1,2.616)],[(0,1,2)],(0,0,0),WHITE)
        mesh([(.01,-.1,.412),(.01,-1.15,.412),(.01,-.1,2.236)],[(0,1,2)],(0,0,0),'ff905d')

def skyline(evening=False):
    camera((1440,810),28,height=30)
    if evening:
        S.world.use_nodes=True
        bg=S.world.node_tree.nodes.get('Background')
        bg.inputs[0].default_value=(*rgb('718adf'),1)
        bg.inputs[1].default_value=.24
        lamp('SUN',(-7,3,5),(0,0,0),.56,'8699ff',12)
        lamp('SUN',(8,-9,5),(0,0,0),.27,'706ade',18)
    else:
        lighting(.89,True)
    box((0,0,-1.38),(160,160,1.89),'77c8d1',0)
    for i in range(100):
        x=random.randrange(-43,9);y=random.randrange(-25,45)
        if x<-22 or y>19:
            if random_far(x,y):
                box((x+.8*random.random(),y,-.434),(.38+random.random()*1.78,.17,.004),'c0dbdc',0)
    for xy in [(-29,6,35),(-21,24,35),(-32,-12,0),(-29,-1,35),(-15,28,45),(-5,37,90),(10,24,85)]:boat(*xy)
    # Shoreline and long streets.
    box((9,-10,-.393),(64,64,.674),'8295a7',.24)
    box((-22.,-10,-.087),(1.692,64,.273),TRIM,.083)
    box((9.,21.,-.116),(64,1.72,.271),TRIM,.085)
    # island
    box((-37,22,-.614),(10,78,1.164),'87c991',.41)
    for i in range(17):
        x=-36
        y=-32+i*4
        if random_far(x,y):
            tower(x,y,3.57,random.randrange(2,7),0,evening)
    random.seed(94)
    for i in range(-2,4):
        for j in range(-4,3):
            x,y=i*7.8-1,j*7.8
            if not random_far(x,y):continue
            park=random.random()<.25
            box((x,y,-.045),(5.931,5.971,.259),'83be87' if park else TRIM,.116)
            if not park:
                stories=random.randrange(2,9)
                tower(x-.27,y+.34,random.uniform(3.34,4.56),stories,random.randrange(3),evening)
            for k in range(6):
                a,b=random.random()*5.1-2.55,random.random()*5.1-2.55
                if not park:
                    if k<3:a=2.44
                    else:b=-2.56
                tree(x+a,y+b,.47+random.random()*.46)
            for k in range(5):
                box((x+3.92,y-3.39+1.53*k,-.04),(.103,.65,.021),WHITE,0)
                box((x-3.39+1.53*k,y+3.92,-.04),(.65,.103,.021),WHITE,0)
            if random.random()<.52:car(x+3.55,y+random.uniform(-2,2),0)
            if random.random()<.74:car(x+random.uniform(-2,2),y+3.57,90)
            if evening:
                for dx,dy in [(3,3),(-3,1)]:
                    cyl((x+dx,y+dy,.52),.038,1.11,'40526b',n=8)
                    ball((x+dx,y+dy,1.08),(.196,.196,.152),mat('ffb445',emit=7),n=10)
                    lamp('POINT',(x+dx,y+dy,.88),(0,0,0),9,'ff9456',.44)
    for j in range(-5,4):
        tree(-21.55,j*5,.95)
        tree(j*4.5,20.45,1.28)
