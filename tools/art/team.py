"""Additional staff styles for the shared head, blink and seated animation rig."""
from studio import *

# Skin, blush, hair, top, contrasting trim and shoes.
STYLES = [
    ('e7a371','c66348','65372c','294f78','f4b954'),  #  8  Knit cap
    ('80412d','612834','341f2c','f2ab38','964849'),  #  9  High puff
    ('f2bd98','d77e6d','c5c6cc','197e88','224065'),  # 10  Silver quiff
    ('b46b48','903432','3d2731','f17863','ffe1a9'),  # 11  Draped scarf
    ('985136','71332a','1e2031','88ba45','146b93'),  # 12  High fade
    ('f7c49f','e67367','b63655','3b70be','ffc662'),  # 13  Berry bob
    ('ae5c39','8b3531','2e1e24','3554a5','e8a137'),  # 14  Pleated turban
    ('f8b889','d5694b','a74721','298366','f8d690'),  # 15  Twin braids
    ('c7794b','9f4432','262337','e8b353','2b567c'),  # 16  Baseball cap
    ('77402e','522124','2d202a','e97034','57d0bd'),  # 17  Beaded twists
    ('e7a885','cb674e','282539','344360','ff824c'),  # 18  Mint undercut
    ('9b533c','73342c','ccc3cb','703e84','eadaba'),  # 19  Short silver curls
    ('f1b184','cf654a','cf873f','d6533d','ffce62'),  # 20  Bucket hat
    ('efb986','d1744d','232944','239b92','f16354'),  # 21  Double buns
    ('bf7751','a64333','4c302a','7656bd','ffbd4e'),  # 22  Pompadour
    ('f1b792','cc684d','7568c8','304873','a5dbef'),  # 23  Long ponytail
]

BROWS = {10:'605565',13:'783344',19:'614558',20:'885332',23:'4e3d72'}
HOODIES = (12,15,17,20,23)

# Pixels per unit and vertical center for taller hairstyles in the square crop.
FRAMING = {
    8:(194,-.042), 9:(179,.033), 10:(194,-.057), 11:(200,-.113),
    12:(193,-.043), 13:(198,-.103), 14:(191,-.028), 15:(198,-.103),
    16:(194,-.057), 18:(194,-.059), 19:(193,-.054), 20:(196,-.085),
    21:(187,-.015), 22:(194,-.066), 23:(193,-.059),
}


def face(skin):
    # Wrap the head and cheek ellipsoids in one surface. Blend the two
    # horizontal radii where they meet to avoid a crease across the eyes.
    head=ball((0,0,.015),(.348,.36,.38),skin,n=64)
    for v in head.data.vertices:
        x,y,z=v.co
        a=(x/.309)**2+(y/.327)**2
        b=x*.044/.309**2
        c=(.044/.309)**2+((z+.098)/.274)**2-1
        if a<1e-6 or b*b<a*c:
            continue
        t=(b+sqrt(b*b-a*c))/a
        radius=max(1,t)+.014*max(0,1-abs(1-t)/.056)**2
        v.co=(x*radius,y*radius,z)
    head.data.update()


def collar(k,shirt,accent,portrait=False):
    # Match the larger shoulders of the profile bust.
    with group((-.028,0,-.45),scale=1.24) if portrait else group((0,0,.59)):
        if k in (9,11,13,19,21):
            # Folded ribbed collar, contrast welt.
            cyl((0,0,.017),.197,.124,shirt,.033,(0,10,0))
            ring((.004,0,.055),.181,.018,accent,(0,10,0))
        elif k not in HOODIES:
            # Baseball jacket, piping and pull tab.
            ring((0,0,0),.167,.052,shirt,(0,14,0))
            ring((.009,0,.031),.206,.015,accent,(0,14,0))
            zip_x=.251 if portrait else .225
            thread([(.215,0,-.046),(.228,0,-.102),(zip_x,0,-.181),
                    (zip_x,0,-.242)],.011,WHITE)
            box((.235,0,-.092),(.022,.031,.053),accent,.008)
        else:
            ring((0,0,0),.182,.065,shirt,(0,14,0))
            for s in (-1,1):
                pipe((.194,s*.064,-.035),(.237,s*.059,-.194),.014,WHITE)
                ball((.237,s*.059,-.194),.02,accent)


def curl(points,radii,color):
    """Taper a curved strand at its root or tip."""
    strand=thread(points,1,color)
    for point,radius in zip(strand.data.splines[0].bezier_points,radii):
        point.radius=radius
    for i in (0,-1):
        ball(points[i],radii[i],color,n=16)


def crop(hair):
    ball((-.086,0,.067),(.335,.391,.395),hair,n=40)
    ball((-.011,0,.214),(.355,.369,.255),hair,n=36)


def glasses(color,shape='round'):
    for s in (-1,1):
        with group((.32,s*.143,-.042),rz=s*20):
            if shape=='round':
                ring((.031,0,.008),.099,.012,color,(0,90,0))
            else:
                rim=[(-.099,.052),(-.08,.082),(.065,.086),(.098,.073),
                     (.102,.032),(.086,-.054),(.045,-.073),(-.062,-.071),
                     (-.096,-.043)]
                if shape=='wing':
                    rim[3]=(.12,.106)
                    rim[4]=(.109,.053)
                thread([(.031,y*s,z) for y,z in rim],.014,color,cyclic=True)
            pipe((.024,.092*s,.044),(-.195,.121*s,.028),.012,color)
            ball((.041,.094*s,.049),.012,GOLD)
    thread([(.369,-.046,-.02),(.38,0,-.012),(.369,.046,-.02)],.011,color)


def earrings(metal,drop=None):
    for s in (-1,1):
        ball((.043,.367*s,-.135),.023,metal)
        if drop:
            pipe((.043,.367*s,-.14),(.043,.367*s,-.185),.009,metal)
            ball((.043,.367*s,-.196),(.027,.027,.033),drop)
        else:
            ring((.043,.367*s,-.187),.046,.011,metal,(0,90,-18*s))


def headset(band,case,inlay):
    thread([(-.043,.429*sin(q*pi/14),.045+.447*cos(q*pi/14))
            for q in range(-7,8)],.046,band)
    for s in (-1,1):
        cyl((-.039,s*.393,-.028),.168,.112,band,.029,(90,0,0))
        cyl((-.039,s*.453,-.028),.143,.063,case,.024,(90,0,0))
        ring((-.039,s*.486,-.028),.091,.011,inlay,(90,0,0))
        for i,h in enumerate((.044,.083,.063)):
            box((-.071+i*.033,s*.487,-.028),(.016,.01,h),inlay,.005)


def flower(at,angle,shade=WHITE):
    with group(at,rz=angle):
        for i in range(5):
            with group(rx=i*72):
                ball((0,0,.04),(.016,.028,.04),shade)
        ball((.014,0,0),.028,GOLD)


def knit_cap(hair,accent):
    crop(hair)
    for s in (-1,1):
        ball((.137,s*.312,.105),(.107,.064,.146),hair,(0,8,-18*s))
    curl([(.209,.205,.165),(.259,.163,.135),(.321,.066,.125)],
         [.048,.057,.01],hair)
    with group((-.027,0,0),ry=-6):
        lathe((0,0,0),[(.115,.38),(.16,.396),(.25,.391),(.312,.38),(.373,.358),
                        (.416,.336),(.454,.304),(.488,.266),(.516,.22),(.536,.164),
                        (.549,.10),(.551,.01)],'167a75',n=48)
        lathe((0,0,0),[(.11,.38),(.112,.413),(.129,.426),(.232,.426),
                        (.245,.413),(.243,.38)],'208e84',n=48)
        for i in range(44):
            with group(rz=i*360/44):
                pipe((.425,0,.133),(.425,0,.227),.006,'299a8b')
        with group(rz=-43):
            box((.428,0,.177),(.019,.133,.098),accent,.009)
            thread([(.439,-.043,.157),(.439,-.008,.197),(.439,.024,.157)],
                   .008,'1e5f62',False)


def high_puff(hair,accent):
    crop(hair)
    with group((-.126,-.034,.465),ry=-12):
        ring((0,0,-.075),.226,.033,GOLD)
        ball((0,0,.018),(.256,.252,.187),hair)
        for j in range(17):
            a=j*2*pi/10
            r=.204 if j<10 else .125
            p=(r*cos(a),r*sin(a),.036*(j%2)+.09*(j//10))
            ball(p,.095+.012*cos(j*5),hair,n=16)
    earrings(GOLD)


def silver_quiff(hair,accent):
    crop('a19daa')
    for s in (-1,1):
        ball((.096,.323*s,.107),(.108,.063,.178),hair,(0,-8,-24*s))
        curl([(.358,s*.016,-.144),(.356,s*.078,-.144),(.318,s*.142,-.121)],
             [.018,.03,.005],'dad4d2')
    for i in range(4):
        x=.257-.077*i
        curl([(x-.104,-.294,.169+.009*i),(x,-.146,.302+.036*i),
              (x,.052,.362+.024*i),(x-.071,.249,.283),(x-.24,.324,.177)],
             [.061,.115,.126,.122,.04],hair)
    glasses('643d39','square')


def scarf(hair,accent):
    # A swept fabric shell with a turned-in edge following the face.
    outer='66448e'
    inner='9964b1'
    # Fore/aft position, side and vertical radii, drape and seam material.
    profile=[(-.495,.01,.01,0,outer),(-.46,.195,.24,0,outer),
             (-.346,.334,.396,0,outer),(-.169,.427,.471,.01,outer),
             (.025,.439,.493,.03,outer),(.103,.421,.474,.066,outer),
             (.159,.402,.432,.084,outer),(.191,.372,.385,.089,outer),
             (.199,.351,.357,.087,inner),(.201,.336,.335,.091,inner),
             (.188,.303,.285,.104,inner),(.119,.271,.246,.094,inner)]
    n=48
    vertices=[]
    faces=[]
    for i,(x,w,h,d,shade) in enumerate(profile):
        for j in range(n):
            a=j*2*pi/n
            t=sin(a)
            crown=.042*max(0,t)**2 if i<8 else 0
            vertices.append((x+d*(.55*t+.54*t*t),w*cos(a),-.068+h*t+crown))
            if i:
                a0=(i-1)*n+j
                b0=(i-1)*n+(j+1)%n
                faces.append((a0,b0,b0+n,a0+n))
    shell=mesh(vertices,faces,(0,0,0),outer,smooth=True)
    shell.data.materials.append(mat(inner))
    for p in shell.data.polygons:
        p.material_index=int(profile[1+p.index//n][-1]==inner)
    ball((-.102,0,-.394),(.326,.346,.209),outer,(10,0,0))
    curl([(-.102,.309,-.118),(.088,.335,-.237),(.173,.198,-.345),
          (.231,-.064,-.402),(.099,-.258,-.46)],
         [.054,.066,.073,.064,.027],outer)
    for i,shade in enumerate((outer,'80549e')):
        curl([(-.133,-.312,-.164),(.188,-.259,-.316-i*.081),
              (.226,.046,-.42-i*.084),(.025,.304,-.462-i*.058)],
             [.068,.085,.067,.038],shade)
    flower((.201,-.334,-.16),-54,'ffcc74')


def high_fade(hair,accent):
    ball((-.067,0,.042),(.308,.368,.324),'403342',n=36)
    cyl((-.012,0,.271),.354,.311,hair,.095,r2=.375,n=36)
    for i in range(3):
        n=20-i*5
        for j in range(n):
            a=2*pi*(j+.38*i)/n
            r=.326-.122*i
            ball((-.01+r*cos(a),r*sin(a),.366+.043*i+.014*cos(j*2.2)),
                 (.078,.078,.083),hair,n=16)
    headset(BLACK,accent,'62eee6')


def berry_bob(hair,accent):
    crop(hair)
    ball((-.178,0,-.063),(.292,.429,.361),hair,n=40)
    for s in (-1,1):
        curl([(-.049,.269*s,.207),(.045,.337*s,-.059),(.19,.326*s,-.348)],
             [.115,.105,.028],hair)
        ball((-.086,.309*s,-.073),(.167,.129,.302),hair,(0,-19,0))
    curl([(.123,.226,.28),(.251,.046,.309),(.221,-.208,.189),
          (.164,-.315,-.097)],[.055,.126,.121,.017],'cc405c')
    for i in range(2):
        thread([(.234,-.358,.15-i*.058),(.303,-.301,.182-i*.058),
                (.342,-.216,.203-i*.058)],.012,accent)


def turban(hair,accent):
    ball((.151,0,-.239),(.169,.268,.187),hair)
    for s in (-1,1):
        curl([(.04,.328*s,.071),(.113,.298*s,-.176),(.198,.16*s,-.295)],
             [.034,.061,.095],hair)
        curl([(.35,.012*s,-.145),(.346,.092*s,-.146),(.279,.185*s,-.224)],
             [.013,.029,.017],hair)
    ball((-.054,0,.167),(.383,.405,.343),'b85621',n=36)
    ball((-.038,0,.448),(.212,.192,.141),'f8a942')
    for i,shade in enumerate(('c96321','e48127','f5a23b','f8ae45')):
        for s in (-1,1):
            shift=.029 if s==1 else 0
            curl([(.16,.161*s,.31+i*.03),(.298-.011*i,.024*s,.236+i*.068+shift),
                  (.27-.008*i,-.143*s,.168+i*.077+shift),(.113,-.289*s,.146+i*.088),
                  (-.093,-.339*s,.176+i*.074),(-.31,-.235*s,.189+i*.063),
                  (-.395,-.015*s,.219+i*.046)],
                 [.024,.063,.069,.087,.079,.08,.068],shade)
    glasses('3f2c39')


def braids(hair,accent,lift):
    crop(hair)
    for s in (-1,1):
        curl([(.237,.018*s,.313),(.244,.219*s,.238),(.117,.326*s,.073)],
             [.077,.115,.041],hair)
        # Swing from the root as the nearer sleeve rises past the ear.
        swing=sin(min(1,lift*1.5)*pi/2)
        rx,ry=(-20*swing,24*swing) if s<0 else (0,-13*sin(lift*pi))
        with group((0,.362*s,0),rx=rx,ry=ry):
            for i in range(6):
                y=s*.026*sin(i*pi/2)
                ball((-.024+.023*i,y,-.086*i),(.082,.076,.096),hair,(s*(18-36*(i%2)),0,0))
            ring((.098,.007*s,-.444),.068,.018,accent)
            ball((.11,.007*s,-.515),(.065,.067,.082),hair)
        flower((.175,.357*s,.125),s*48)


def baseball_cap(hair,accent):
    crop(hair)
    ball((-.334,-.128,-.143),(.17,.223,.207),hair)
    for s in (-1,1):
        curl([(.026,.298*s,.132),(.133,.321*s,.011),(.142,.292*s,-.137)],
             [.084,.057,.016],hair)
        ball((.044,.373*s,-.132),.022,WHITE)
    blue='3154ad'
    with group((-.016,0,0),ry=-5):
        profile=[(.103,.38),(.108,.403),(.123,.409),(.204,.41),(.275,.402),
                 (.341,.38),(.404,.339),(.458,.279),(.494,.192),(.518,.098),(.526,.01)]
        lathe((0,0,0),profile,blue,n=48)
        for i in range(6):
            with group(rz=i*60+30):
                thread([(r,0,z) for z,r in profile[2:]],.006,'5375c6')
        cyl((0,0,.521),.042,.029,accent,.009)
        # Curved bill and contrasting edge.
        ball((.339,0,.114),(.23,.351,.029),accent,n=36)
        ball((.336,0,.126),(.225,.349,.023),blue,n=36)
        with group((.407,0,.253),ry=-10):
            cyl((0,0,0),.061,.013,'ffcd65',.004,(0,90,0))
            box((.008,0,-.023),(.019,.17,.018),WHITE,.007)


def twists(hair,accent,lift):
    crop(hair)
    ball((-.269,0,-.122),(.224,.349,.326),hair,n=36)
    for s in (-1,1):
        for j in range(5):
            x=.158-.107*j
            y=.278+.055*cos((j-1)*.74)
            end=-.447-.055*cos(j*2.8)
            # The front twist swings over the shoulder, the others behind it.
            # Pivot the cuffs with the strand so the beads stay attached.
            rx,ry=((22,-35),(-30,24),(-43,12),(0,0),(0,0))[j]
            swing=lift if s<0 else 0
            pivot=Vector((x+.008,y*s,-.133))
            rot=Euler((D(rx*swing),D(ry*swing),0))
            tip=pivot+rot.to_matrix()@Vector((.067,0,end+.133))
            curl([(x-.068,.026*s,.401), (x,.235*s,.314),
                  (x,(y+.019)*s,.127), pivot, tip],
                 [.083,.096,.077,.067,.053],hair)
            if j in (0,2):
                with group(pivot,rx=rx*swing,ry=ry*swing):
                    for i,shade in enumerate((GOLD,accent)):
                        cyl((.041-.011*i,0,end+.243+.047*i),.068,.043,
                            shade,.008,(0,-11,0))
    # A swept lock crossing the hairline.
    curl([(.227,.224,.282),(.315,-.019,.218),(.197,-.266,.236)],
         [.07,.078,.048],hair)
    curl([(.169,.208,.36),(.261,-.019,.342),(.164,-.214,.354)],
         [.058,.083,.046],hair)
    glasses('166366','square')


def undercut(hair,accent):
    ball((-.052,0,.081),(.338,.383,.358),'41384a',n=40)
    ball((.037,.047,.233),(.304,.325,.202),hair,n=36)
    for i,shade in enumerate(('3baf9d','4dc8b2','62dbc2','80e1c3')):
        x=.238-.106*i
        curl([(x-.054,-.227,.187),(x,-.115,.328+.019*i),
              (x,.093,.36+.014*i),(x-.011,.287,.232),(x-.025,.343,.081)],
             [.061,.112,.125,.094,.018],shade)
    headset(BLACK,accent,'ffe884')


def silver_curls(hair,accent):
    crop('a69da9')
    for level,(r,h,n) in enumerate(((.313,.179,14),(.284,.281,13),(.215,.371,10),
                                    (.126,.426,6),(0,.448,1))):
        for j in range(n):
            a=2*pi*(j+.4*level)/n
            x=-.038+r*cos(a)
            z=h+.033*cos(a)+.018*sin(j*5.7)
            ball((x,r*sin(a),z),.099+.011*cos(j*4.2),hair,n=20)
    for s in (-1,1):
        ball((-.025,.328*s,.083),(.141,.091,.131),hair)
    earrings(GOLD,WHITE)
    glasses('722e54','wing')


def bucket_hat(hair,accent):
    crop(hair)
    for s in (-1,1):
        for j in range(4):
            a=.91+.512*j
            ball((.321*cos(a)-.011,s*.334*sin(a),.082),
                 (.095,.074,.116+.056*(j%2)),hair,(0,-12,0))
    with group((-.019,0,0),ry=-5):
        lathe((0,0,0),[(.154,.364),(.097,.497),(.11,.516),(.185,.454),
                        (.219,.399),(.431,.363),(.466,.346),(.481,.323),
                        (.488,.303),(.489,.023)],'42836c',n=48)
        lathe((0,0,0),[(.218,.409),(.286,.396)],'245852',n=48)
        ring((0,0,.135),.494,.006,'8fc69d')
        with group(rz=-47):
            cyl((.403,0,.254),.051,.025,accent,.008,(0,80,0))
            ball((.415,0,.255),.026,'c97445')


def double_buns(hair,accent):
    crop(hair)
    for s in (-1,1):
        with group((-.15,.304*s,.352),rx=-s*42):
            ring((0,0,-.048),.193,.028,accent)
            ball((0,0,.062),(.202,.19,.192),hair)
            ring((0,0,.086),.176,.024,hair)
            flower((.204,.096*s,.054),26*s)
        curl([(.066,.287*s,.213),(.155,.31*s,-.005),(.139,.307*s,-.224)],
             [.084,.061,.021],hair)
    # Rounded, scalloped bangs.
    for i in range(-2,3):
        ball((.265-.02*i*i,.096*i,.242),(.111,.115,.115),hair,(0,-16,24*i))


def pompadour(hair,accent):
    crop(hair)
    for s in (-1,1):
        ball((.084,.326*s,.061),(.081,.052,.153),hair,(0,5,-11*s))
        curl([(.357,s*.018,-.137),(.355,s*.089,-.143),(.32,s*.157,-.113)],
             [.016,.024,.007],hair)
    ball((.225,0,-.287),(.074,.149,.083),hair,(0,-26,0))
    for i in range(4):
        y=.161-.118*i
        curl([(-.249,y,.244),(-.013,y,.359),(.154,y+.056,.417),
              (.259,y+.092,.367),(.194,y+.157,.264)],
             [.043,.108,.126,.111,.024],hair)
    glasses('402435','square')


def ponytail(hair,accent,lift):
    crop(hair)
    # Flick outwards over the backrest as the head tips back.
    curl([(-.22,-.197,.282),(-.332,-.321,.157),
          (-.356-.084*lift,-.375-.12*lift,-.131+.125*lift),
          (-.289-.04*lift,-.441-.23*lift,-.363+.125*lift),
          (-.214-.05*lift,-.537-.194*lift,-.4+.166*lift)],
         [.084,.164,.148,.081,.011],hair)
    ring((-.243,-.262,.264),.159,.032,GOLD,(-47,0,34))
    for i,shade in enumerate((hair,'8b7bdd','a38bea')):
        curl([(.101,.252,.241),(.246,.083,.292+.028*i),
              (.219,-.166,.207+.065*i),(.104,-.302,.031+.069*i)],
             [.06,.095,.081,.021],shade)
    headset('e7ebfc',accent,'5677ac')
    flower((.268,-.308,.193),-48,'fff2bc')


def style_head(k,hair,accent,pose):
    models=(knit_cap,high_puff,silver_quiff,scarf,high_fade,berry_bob,turban,braids,
            baseball_cap,twists,undercut,silver_curls,bucket_hat,double_buns,pompadour,ponytail)
    model=models[k-8]
    if model in (braids,twists,ponytail):
        model(hair,accent,max(0,pose-13)/8)
    else:
        model(hair,accent)
