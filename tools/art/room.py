from studio import *

# Square loft, expanded lab and roof campus. Origin at the centre of the floor.
SIDES=[7.6,9.6,12.0]

def floor(side, i):
    base=['89654f','545d78','24435a'][i]
    box((0,0,-.225),(side+.34,side+.34,.38),base,.09)
    box((0,0,-.063),(side+.082,side+.082,.066),base,.02)
    box((0,0,-.32),(side+.21,side+.21,.24),NAVY,.07)
    box((0,0,-.068),(side+.36,side+.36,.105),['f5c589','f3e3c9','ade1ef'][i],.035)
    palettes=[['dd965f','e6a66f','dfa270','f0b180','e4a66e','e3a572'],
              ['e1b58b','efc099','e5b995','e8b789'],
              ['b4c9da','b8cddc','bcd2dc','b1cbda']]
    n=[26,27,15][i]
    h=side/n
    for j in range(n):
        start=-side/2
        dest=side/2
        while start<dest-.005:
            length=min(dest-start,h if i==2 else random.uniform(1.05,2.38))
            box((start+length/2,-side/2+h*(j+.5),-.021),(length-.004,h-.005,.042),random.choice(palettes[i]),.005, segs=2)
            start+=length
    for j in range(2):
        with group(rz=j*90):
            box((0,-side/2-.072,-.02),(side+.27,.145,.075),PINE if not i else WHITE,.018)
            for x in (-.43*side,.43*side):
                box((x,-side/2-.17,-.21),(.27,.04,.105),'edb975' if not i else SILVER,.015)
                for d in [-.086,.086]:cyl((x+d,-side/2-.195,-.21),.017,.012,NAVY,.003,(90,0,0))

def wall(side,i,left):
    wall_h=side*.317
    behind=side/2+.068
    if left:
        openings=[(-side*.238,side*.355),(.15*side,side*.24)] if i==0 else [(-.22*side,.42*side),(.213*side,.34*side)]
        paint=['9fd6d5','99cfd1','5497b5'][i]
    else:
        openings=[(side*.297,side*.23)] if i==0 else [(.301*side,.225*side)]
        paint=['fff1d5','f8eee4','e2ebf4'][i]
    with group((0,behind,0)):
        last=-side/2-.04
        cap=wall_h*.91
        sill=[.7,.53,.27][i]
        for center,w in openings:
            x=center-w/2
            box(((last+x)/2,0,wall_h/2),(x-last+.008,.17,wall_h),paint,.007)
            box((center,0,sill/2),(w+.01,.17,sill),paint,.007)
            box((center,0,(cap+wall_h)*.5),(w+.01,.17,wall_h-cap),paint,.007)
            frame='fff5d7' if i==0 else '273856'
            box((center,-.066,cap),(w+.12,.22,.108),frame,.013)
            box((center,-.119,sill),(w+.22,.35,.091),OAK if i==0 else WHITE,.013)
            parts=round(w/.85)
            for j in range(parts+1):
                end=j in (0,parts)
                box((x+w*j/parts,-.075,(sill+cap)*.5),(.105 if end else .058,.17 if end else .065,cap-sill+.02),frame,.012)
            box((center,-.075,sill+(cap-sill)*.75),(w,.064,.06),frame,.008)
            if i==0:
                for z in range(3):
                    box((center,-.18,cap-.057-z*.063),(w+.14,.092,.032),'efc17c',.006,(17,0,0))
                for s in (-1,1):
                    pipe((center+s*w*.37,-.177,cap),(center+s*w*.37,-.177,cap-.21),.009,'805443')
            last=x+w
        x=side*.5+.085
        box(((last+x)/2,0,wall_h/2),(x-last+.008,.17,wall_h),paint,.007)
        box((0,0,wall_h+.015),(side+.32,.245,.113),OAK if i==0 else WHITE,.027)
        box((0,-.092,.095),(side+.1,.055,.185),WHITE,.01)
        for x in [-side/2,side/2]:
            box((x,-.005,wall_h/2),(.166,.225,wall_h+.04),'f9d398' if not i else '588091',.025)
        if i:
            box((0,-.12,wall_h-.085),(side-.13,.075,.04),mat('b2faff',emit=1.5))
            box((0,-.12,wall_h-.025),(side-.13,.09,.04),NAVY)

def interior(i,evening=False):
    side=SIDES[i]
    ppm=664/side
    camera((1060,672),ppm,(0,0,72/ppm/cos(D(CAM_HEIGHT))))
    if evening:
        S.world.use_nodes=True
        bg=S.world.node_tree.nodes.get('Background')
        bg.inputs[0].default_value=(*rgb('7a94ff'),1)
        bg.inputs[1].default_value=.45
        d=side/7.6
        lamp('AREA',(0,0,5*d),(0,0,0),286*d*d,'ffcf8d' if i!=2 else 'e2ecff',3.9*d)
        lamp('AREA',(5*d,-4*d,3.2*d),(0,0,1),105*d*d,'a5a7ff',4*d)
        lamp('AREA',(-5*d,-.8*d,2.4*d),(0,0,1),202*d*d,'5a94ff',3*d)
        lamp('AREA',(2.7*d,4.52*d,2*d),(1,0,0),112*d*d,'9166ff',2*d)
        lamp('POINT',(-1.5*d,2.37*d,2.05*d),(0,0,0),47*d*d,'ffcd71',.55*d)
        lamp('POINT',(-2.27*d,-1.77*d,1.63*d),(0,0,0),38*d*d,'ff9564',.49*d)
        if i:
            lamp('POINT',(2.7*d,2.61*d,1.82*d),(0,0,0),32*d*d,'50d5ff',.43*d)
    else:
        lighting()
    floor(side,i)
    wall(side,i,False)
    with group(rz=90):wall(side,i,True)
    room_props(side,i)
    for s in (-1,1):
        box((s*(side/2+.066),-s*(side/2+.066),.023 if s==1 else side*.317+.067),(.21,.21,.048), (OAK if s<0 else PINE) if i==0 else WHITE,.018)


def plant(x,y,z=0,s=1,style=0,pot='f7eee4'):
    with group((x,y,z),scale=s):
        lathe((0,0,0),[(0,.165),(.02,.21),(.39,.25),(.415,.23),(.415,.214),(.356,.206)],pot)
        cyl((0,0,.368),.218,.04,'493027')
        if style==2:
            for a in range(13):
                b=a*137.5
                with group((0,0,.4),rz=b):
                    ball((.23,0,.18+.045*(a%4)),(.11,.082,.31),random.choice([TEAL,'82bf60','61b687','3e975c']),(0,22+(a%4)*10,0),18)
            return
        # Elliptical ribbed foliage bent over the stems.
        for j in range(12 if not style else 9):
            a=j*137.5
            shade=random.choice(['248559','389653','569e36','8ccf5b','3ca778','19734b','5cb34b'])
            with group((0,0,.395),rz=a):
                h=1.08-j*.075 if not style else .64-j*.03
                x=.11+random.random()*.2
                length=.33+random.random()*.24
                thread([(0,0,0),(x*.44,0,h*.78),(x,0,h)],.012,'447437')
                v=[];f=[];spine=[]
                for k in range(11):
                    t=k*.1
                    w=sin(pi*t)**.76*(.15 if not style else .09)
                    y0=h+(.43-j*.041)*t-.35*t*t
                    spine.append((x+t*length,0,y0+.007))
                    for q in (-1.,-.52,0.,.52,1.):
                        v.append((x+t*length,q*w,y0-.052*abs(q)*sin(pi*t)))
                    if k:
                        for b in range(4):
                            u=5*k+b
                            f.append((u-5,u,u+1,u-4))
                leaf=mesh(v,f,(0,0,0),shade,smooth=True)
                leaf.modifiers.new('Thickness','SOLIDIFY').thickness=.009
                thread(spine,.004,'a2c860')

def mug(x,y,z,col='f99245',scale=1):
    with group((x,y,z),scale=scale):
        cyl((0,0,.085),.074,.16,col,.015,r2=.081)
        ring((.078,0,.08),.045,.013,col,(90,0,0))
        cyl((0,0,.168),.068,.005,'6d3b25',.002)
        ring((0,0,.165),.074,.007,WHITE)

def book(x,y,z,index=0,spin=0,scale=1):
    with group((x,y,z),rz=spin,scale=scale):
        box((0,0,.029),(.35,.26,.053),BOOKS[index],.01)
        box((0,-.01,.03),(.334,.25,.033),'fff1cf',.005)

def couch(x,y,rotation,scale=1):
    with group((x,y,0),rz=rotation,scale=scale):
        for a in (-1.04,1.04):
            for b in (-.34,.34):cyl((a,b,.12),.047,.23,'844831',r2=.071)
        box((0,0,.295),(2.55,1.03,.31),'1a6f76',.14,segs=6)
        box((0,.38,.68),(2.38,.31,.84),'177780',.14,segs=6)
        for a in (-1,1):
            box((a*1.19,-.018,.524),(.23,1.065,.6),'23858e',.105,segs=6)
            box((a*.533,-.17,.48),(1.06,.797,.23),'43aab1',.11,segs=6)
            box((a*.525,.255,.816),(1.04,.29,.65),'359c9f',.122,(-9,0,0),6)
            for d in (-.16,.16):ball((a*.525+d,.098,.806),(.031,.016,.031),'268387')
        for a,col in [(-1,'ffb228'),(1,'fff2bb')]:
            box((a*.846,-.13,.817),(.55,.24,.51),col,.102,(-21,-a*13,-a*18),6)
        box((.42,-.28,.743),(.46,.23,.396),'df6342',.11,(-19,13,10),5)

def lounge(x,y,scale=1):
    with group((x,y,0),scale=scale):
        # Rug with woven border and tassels.
        for k,col in enumerate(['93423d','fcbc77','e76745','f5d2a1','cf543d']):
            box((0,0,.009+.004*k),(2.95-.12*k,2.99-.12*k,.012),col,.006)
        for a in (-1.,1.):
            for j in range(-13,14):
                box((j*.101,a*1.525,.014),(.055,.12,.024),'fed99f',.009)
            for j in range(-3,4):
                box((a*1.07,j*.299,.034),(.138,.138,.012),'ffac72',.004,(0,0,45))
        couch(-.94,0,90)
        for a in [0,120,240]:
            with group(rz=a):
                pipe((.42,0,.02),(.29,0,.43),.038,NAVY,.054)
        cyl((.11,0,.445),.65,.092,WOOD,.037,n=48)
        cyl((.11,0,.494),.65,.033,'f1b673',.015,n=48)
        mug(.36,.28,.51,WHITE,1.12)
        book(-.07,-.12,.512,0,30,1.2)
        book(-.1,-.08,.572,6,15,1.)
        plant(.26,-.25,.51,.315,2,'fdf5fb')

def storage(x,y,z=0,rot=0,rows=3,scale=1):
    with group((x,y,z),rz=rot,scale=scale):
        h=rows*.44
        box((0,.17,.09+h/2),(1.62,.065,h),'985841')
        for a in (-1,1):
            box((.78*a,0,.07+h/2),(.075,.43,h+.1),'b8774d')
        for j in range(rows+1):
            z=.11+j*.44
            box((0,0,z),(1.6,.46,.07),OAK)
            if j==rows:break
            k=0
            while k<.72:
                w=random.uniform(.078,.152)
                height=random.uniform(.248,.356)
                a=k-.704
                box((a,-.045,z+.035+height/2),(w-.005,.274,height),random.choice(BOOKS),.009)
                for b in [.10,.10+height*.46]:
                    box((a,-.186,z+b),(w*.67,.008,.027),WHITE,.003)
                k+=w
            box((.41,-.04,z+.19),(.555,.34,.3),'8c9db2' if j%2 else 'e0b783',.025)
            box((.41,-.04,z+.33),(.575,.37,.05),PAPER)
            box((.41,-.215,z+.192),(.14,.016,.054),'5e5c66')
        plant(.29,0,h+.147,.44,1,APRICOT)
        book(-.36,.014,h+.147,1)
        book(-.36,0,h+.20,2,-6)

def board(x,y,z,scale=1):
    with group((x,y,z),scale=scale):
        box((0,0,0),(2.47,.08,1.267),'666985',.04)
        box((0,-.044,0),(2.386,.026,1.16),PAPER,.012)
        box((0,-.104,-.64),(2.1,.133,.048),'d8e1e4')
        for i in range(3):
            pipe((-.82+i*.31,-.145,-.58),(-.6+i*.31,-.145,-.58),.022,[TEAL,NAVY,APRICOT][i])
        for i in range(4):
            for j in range(3):
                if i<3:
                    for k in range(3):
                        pipe((-1+.26*i,-.069,.29-.258*j),(-.74+.26*i,-.069,.29-.258*k),.006,'759aba')
                cyl((-1+.26*i,-.074,.29-.258*j),.064,.014,[TEAL,'5487d0',TEAL,APRICOT][i],.005,(90,0,0))
        for j,col in enumerate([BLUE,APRICOT]):
            thread([(.07+.079*k,-.07,-.14+ .48*math.exp(-k*.47)+j*.10+.053*j*max(0,k-5))for k in range(11)],.015,col)
        for j,col in enumerate(['ff856b','ffb13c','ffd77c','68dad4','8cb3cd']):
            box((.10+.212*j,-.081,-.375),(.18,.013,.17),col,.005,(0,(j%3-1)*8,0))
        for x in (-1.,1.):ball((x,-.087,.48),.039,TEAL if x>0 else APRICOT)

def wall_art(x,y,z,scale=1):
    with group((x,y,z),scale=scale):
        box((0,0,0),(.96,.075,1.32),PINE,.038)
        box((0,-.044,0),(.89,.024,1.25),WHITE,.011)
        box((0,-.061,0),(.768,.021,1.11),'193350',.007)
        cyl((.08,-.085,.156),.249,.022,'ff995e',.01,(90,0,0))
        for j in range(6):
            box((-.306+j*.12,-.1,-.4+.025*j*j),(.083,.017,.126+.022*j),['5fa8db',TEAL,LEAF,'9addca',TEAL,'19849c'][j],.006)
        for a,b in [(-.279,.29),(-.19,.381),(.26,.432)]:
            ball((a,-.085,b),.02,WHITE)


def wall_clock(x,y,z):
    with group((x,y,z)):
        cyl((0,0,0),.314,.096,NAVY,.022,(90,0,0))
        cyl((0,-.055,0),.279,.023,WHITE,.01,(90,0,0))
        for i in range(12):
            with group(ry=i*30):
                box((0,-.069,.229),(.018,.014,.038),NAVY)
        thread([(-.103,-.079,.092),(0,-.08,0),(.125,-.08,.136)],.018,NAVY,False)
        ball((0,-.082,0),.043,APRICOT)

def room_props(side,i):
    m=side/2
    if i==0:
        lounge(-2.15,-1.74,.943)
        plant(-3.22,.168,0,.96,0,'e26e43')
        storage(-3.39,2.41,0,90)
        board(-1.99,m-.08,1.416)
        storage(-2.23,3.405,0,0,1,1.03)
        wall_art(.175,m-.084,1.42)
        wall_clock(.973,m-.12,1.87)
        plant(3.31,-3.12,0,.921,0,WHITE)
        plant(3.12,-2.55,0,.56,1,TEAL)
        # Small planters in the windows.
        for j in (-2.75,-.84,1.27):
            plant(-3.641,j,.747,.358,2,random.choice(POTS))
        plant(2.9,3.622,.747,.38,2,'4fbbba')
    elif i==1:
        kitchen(-4.31,2.98,90)
        lounge(-3.356,-1.55,.84)
        board(-2.179,4.708,1.93,1.153)
        plant(-4.16,.257,0,1.09,0,WHITE)
        plant(-3.93,3.97,0,1.12,0,TEAL)
        plant(4.279,-4.270,0,.605,0,NAVY)
        wall_clock(.896,m-.11,2.169)
        storage(-2.641,4.396,0,0,1,1.06)
        art_panel(-.027,4.67,1.94,.93)
        for j in (1.97,2.6,3.36):plant(j,4.658,.58,.302,2,random.choice(POTS))
        carpet(3.48,side,4)
        for cx in [-1.35,1.85]:
            for cy in [.93,-1.93]:
                mat_under(cx,cy,2.44,2.06,'c68e62','e6bb88')
    else:
        screen_array(-.39,5.91,2.493)
        plant(-5.22,5.064,0,1.52,0,WHITE)
        kitchen(-5.41,3.261,90)
        plant(-5.26,-4.96,0,1.34,0,WHITE)
        plant(5.551,-5.552,0,.853,0,TEAL)
        wall_clock(-3.34,m-.128,2.685)
        carpet(4.52,side,6)
        for cx in [-2.18,3.07]:
            for cy in [1.44,-1.96]:
                mat_under(cx,cy,4.85,2.35,'8eaabf','a5bfcf')
        for j in range(5):
            box((-5.84,-4.06+j*1.86,.188),(.096,1.63,.049),mat('54d6ff',emit=1.3))
        # Seat a pair of pods near the glass.
        couch(-5.008,-1.787,90,.979)
        plant(-5.075,-.157,0,1.321,0,WHITE)

def mat_under(x,y,w,d,border,body):
    box((x,y,.009),(w,d,.018),border,.008)
    box((x,y,.021),(w-.096,d-.096,.009),body,.004)
    for s in (-1,1):
        box((x,y+s*(d/2-.111),.025),(w-.296,.019,.008),border,.003)

def carpet(y,side,count):
    # A light service rail for office workstations, separate from server power.
    x=side/2-.45-.854*count
    w=count*1.708
    box((x,y+.71,.042),(w,.246,.087),'6b849b',.036)
    box((x,y+.709,.086),(w-.036,.144,.028),'fff8e3',.016)
    for j in range(count):
        sx=x-1.708*(count*.5-.5-j)
        box((sx,y+.71,.097),(.46,.223,.068),NAVY,.02)
        for k in (-.123,0,.123):
            box((sx+k,y+.709,.133),(.071,.094,.012),'bacad4',.004)

def screen_array(x,y,z):
    with group((x,y,z)):
        for d in range(3):
            box(((d-1)*1.54,0,0),(1.505,.132,1.825),'0e2946',.067)
            box(((d-1)*1.54,-.075,0),(1.427,.042,1.722),mat('123153',emit=.33),.017)
        for i in range(16):
            h=.139+.061*i+.06*sin(i*1.5)
            box((-2.145+.08*i,-.105,-.706+h/2),(.05,.029,h),mat('33dcc1',emit=.66))
        text((-1.562,-.1,.536),'THROUGHPUT',.164,WHITE)
        text((1.543,-.1,.536),'VALIDATION',.164,WHITE)
        for i in range(3):
            thread([(.91+j*.08,-.105,(.82-.1*i)*math.exp(-j*.21)-.25-j*.025+i*.15)for j in range(16)],.022,mat([GOLD,LEAF,'72c6ee'][i],emit=.62))
        # Radial network schematic.
        for i in range(6):
            t=i*pi/3
            for a,tone in [(.416,LEAF),(.641,BLUE)]:
                px=a*sin(t);pz=a*cos(t)
                pipe((0,-.11,0),(px,-.11,pz),.021,'5aaaea')
                cyl((px,-.146,pz),.076,.036,mat(tone,emit=.83),.008,(90,0,0))
        cyl((0,-.15,0),.184,.042,mat(GOLD,emit=.79),.01,(90,0,0))

def kitchen(x,y,spin):
    with group((x,y,0),rz=spin):
        box((0,0,.43),(1.92,.731,.826),TEAL,.042)
        box((0,0,.873),(2.02,.803,.086),OAK,.032)
        for j in range(-1,2):
            box((j*.611,-.367,.451),(.586,.045,.693),'e2e4dc',.02)
            box((j*.611,-.404,.708),(.173,.032,.051),NAVY)
        box((-.431,0,1.293),(.654,.59,.749),NAVY,.076)
        box((-.431,-.293,1.523),(.579,.059,.182),SILVER,.028)
        box((-.431,-.354,1.373),(.245,.167,.12),DARK)
        for j in range(3):cyl((-.554+.127*j,-.337,1.532),.036,.025,mat([TEAL,NAVY,APRICOT][j],emit=.3),.005,(90,0,0))
        box((-.431,-.297,1.016),(.524,.256,.057),SILVER)
        mug(-.43,-.399,1.046,WHITE,1.23)
        for j in range(2):
            cyl((.164+j*.282,-.012,1.092),.117,.369,WHITE if j else SKY_BLUE)
            cyl((.164+j*.282,-.012,1.281),.119,.076,WOOD)
        plant(.737,.122,.916,.459,2,APRICOT)
SKY_BLUE='4c92bc'

def art_panel(x,y,z,scale):
    with group((x,y,z),scale=scale):
        box((0,0,0),(1.366,.077,1.681),NAVY,.051)
        for j in range(3):
            cyl((0,-.064,.067),.551-j*.16,.084+j*.045,['98e1d6',TEAL,'187b95'][j],.016,(90,0,0))
        box((0,-.15,-.131),(.64,.03,.485),NAVY)
        for j in range(3):box((-.174+j*.178,-.173,-.137+j*.061),(.08,.038,.223+j*.134),[TEAL,WHITE,GOLD][j])
