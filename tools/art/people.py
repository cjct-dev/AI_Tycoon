"""The team. Small stylized characters with articulated arms, gazes and hair silhouettes."""
from studio import *
from room import mug, book
import team

# skin, blush, hair, hoodie, accents
STYLES=[
    ('eeaa74','c85c40','4a2926','ed6537','0a606a'),
    ('f5bb86','d07b60','1d2134','417dd6','f29a35'),
    ('904a30','673231','291f29','349d80','ffd977'),
    ('e89a62','dc7248','9c4321','e6a62e','204a62'),
    ('f6c294','ec7757','bf802c','7254c5','62d6bc'),
    ('a8603d','823f35','2e232e','c54262','fff1c0'),
    ('b66644','a24528','2d2125','348bbd','202e50'),
    ('f0b285','cb6853','3d3751','2c977f','f0976e'),
] + team.STYLES

def head(k,pose,rot,anchor=(0,0,0),scale=1):
    skin,pink,hair,shirt,accent=STYLES[k]
    eye='302334'
    with group(anchor,scale=scale,rz=rot[2],rx=rot[0],ry=rot[1]):
        # Face, jaw and ears.
        if k>=8:
            team.face(skin)
        else:
            ball((0,0,.015),(.348,.36,.38),skin,n=48)
            ball((.044,0,-.083),(.309,.327,.274),skin,n=40)
        for direction in (-1,1):
            s=direction
            ball((-.012,s*.338,-.065),(.079,.072,.111),skin)
            ball((.009,s*.378,-.065),(.044,.035,.067),pink)
            with group((.320,s*.143,-.042),rz=s*20):
                if pose==8:
                    thread([(.011,-.041,.004),(.015,0,-.012),(.011,.041,.004)],.011,eye)
                else:
                    ball((.009,0,0),(.021,.034,.056),eye)
                    ball((.027,.006,.022),.011,'fff8e9')
                thread([(-.006,-.055,.095),(.013,-.014,.115),(.009,.017,.114),(-.011,.053,.102)],.012,team.BROWS.get(k,hair))
                if k in (3,6,7):
                    ring((.031,0,.008),.099,.014,NAVY,(0,90,0))
                    pipe((.014,.081*s,.023),(-.193,.115*s,.025),.012,NAVY)
        if k in (3,6,7):
            thread([(.369,-.046,-.02),(.38,0,-.012),(.369,.046,-.02)],.012,NAVY)
        ball((.354,0,-.099),(.043,.041,.04),skin)
        mouth='4f202a' if k in (9,11,12,14,17,19,22) else '813f37'
        thread([(.326,-.066,-.182),(.326,-.022,-.201),(.326,.026,-.2),(.326,.071,-.178)],.01,mouth)
        for s in (-1,1):
            for j in range(3):
                ball((.293-.016*j,s*(.183+.019*j),-.118+j%2*.018),.008,pink)
        # Shaped fringe, part and sideburns.
        if k>=8:
            team.style_head(k,hair,accent,pose)
            return
        ball((-.086,0,.067),(.338,.403,.395),hair,n=40)
        ball((.011,0,.212),(.359,.382,.29),hair,n=36)
        if k in (0,3):
            for j in range(4):
                ball((.164+.046*j,.215-.123*j,.34-.018*j),(.15,.166,.152),hair,(0,26,17*j))
            ball((.217,-.23,.179),(.157,.128,.099),hair,(0,-23,-24))
            ball((.205,.209,.207),(.175,.142,.108),hair,(0,-18,24))
            ball((.013,-.301,.138),(.216,.102,.177),hair,(14,16,-6))
        elif k==1:
            ball((-.27,.03,.415),(.222,.234,.231),hair)
            ring((-.195,0,.31),.177,.043,accent,(0,-34,0))
            for s in (-1,1):
                ball((.176,s*.313,-.004),(.081,.061,.25),hair,(0,-7,0))
                ball((.223,s*.155,.219),(.15,.195,.128),hair,(0,0,s*25))
        elif k in (2,5):
            for j in range(28):
                a=2*pi*j/14
                r=.291 if j<14 else .208
                ball((-.015+r*cos(a),r*sin(a),.246+(j//14)*.14),.135+.014*sin(3*j),hair,n=20)
            if k==5:
                for s in (-1,1):
                    ball((-.203,.341*s,.256),.226,hair)
        elif k in (4,7):
            ball((-.265,0,-.15),(.211,.386,.407),hair)
            for s in (-1,1):
                ball((.174,.234*s,.198),(.142,.165,.188),hair,(0,-27,12*s))
                ball((.035,.321*s,-.167),(.118,.087,.356),hair,(0,-12,0))
        else:
            for j in range(3):
                ball((.265,.17-.111*j,.297),(.11,.201,.116),hair,(0,17,-14))
            ball((.192,0,-.241),(.148,.26,.15),hair)
        if k in (0,2,4):
            # Padded over-ear headphones.
            thread([(-.04,.422*sin(q*pi/14),.044+.466*cos(q*pi/14))for q in range(-7,8)],.043,BLACK)
            for s in (-1,1):
                cyl((-.039,s*.392,-.028),.166,.119,BLACK,.027,(90,0,0))
                cyl((-.039,s*.454,-.028),.137,.067,accent,.025,(90,0,0))
                ring((-.039,s*.491,-.028),.089,.013,'81ede1',(90,0,0))

def chair():
    for j in range(5):
        with group(rz=72*j):
            pipe((0,0,.18),(.389,0,.108),.035,'364559')
            cyl((.401,0,.074),.068,.062,DARK,.016,(90,0,0))
            cyl((.401,0,.074),.034,.068,SILVER,.007,(90,0,0))
    cyl((0,0,.278),.078,.308,NAVY)
    cyl((0,0,.411),.115,.123,SILVER)
    box((0,0,.511),(.73,.725,.166),'24354a',.08,segs=6)
    box((.021,0,.561),(.726,.721,.127),'526a80',.055,segs=6)
    box((-.38,0,.892),(.132,.636,.85),'24394e',.066,(0,-9,0),6)
    box((-.321,0,.922),(.136,.584,.717),'45647d',.062,(0,-9,0),6)
    for s in (-1,1):
        box((-.049,.384*s,.812),(.435,.068,.059),NAVY,.029)
        pipe((-.079,.356*s,.548),(-.079,.378*s,.791),.037,NAVY)
    box((-.436,0,1.284),(.164,.463,.203),NAVY,.076,(0,-5,0),5)

def character(k,pose):
    skin,pink,hair,shirt,accent=STYLES[k]
    cheer=max(0,pose-13)/8
    look=min(1,max(0,pose-9)*.25) if not cheer else cheer*.78
    phase=pose*pi/4 if pose<8 else 0
    # Feet and seated legs.
    for s in (-1,1):
        pipe((0,.137*s,.668),(.433,.201*s,.593),.115,'253652',.106)
        ball((.43,.202*s,.584),.112,'253652')
        pipe((.43,.201*s,.581),(.471,.213*s,.183),.11,'253652',.089)
        box((.546,.213*s,.113),(.397,.201,.152),accent,.075,segs=6)
        box((.556,.213*s,.052),(.41,.217,.065),WHITE,.031)
        for j in range(3):
            pipe((.561+.044*j,.213*s-.052,.19),(.561+.044*j,.213*s+.052,.19),.013,WHITE)
    # Tops and collars move with the torso.
    with group((0,0,.624),ry=3+sin(phase)*1.4-10*cheer):
        ball((0,0,.325),(.225,.279,.4),shirt)
        ball((0,0,.491),(.21,.288,.199),shirt)
        if k<8 or k in team.HOODIES:
            ball((-.07,0,.607),(.239,.251,.147),shirt)
        cyl((.039,0,.67),.136,.24,skin)
        if k>=8:
            team.collar(k,shirt,accent)
        else:
            ring((0,0,.59),.182,.063,shirt,(0,14,0))
            for s in (-1,1):
                pipe((.194,s*.064,.555),(.237,s*.059,.396),.013,'fff5d3')
                ball((.237,s*.059,.396),.018,OAK)
        head(k,pose,(sin(phase)*1.3+look*4,3+cos(phase)*1.85-look*17,-6+cos(phase)*4-look*43),(.062,0,1.034))
    # Arms follow alternating key groups with a hinged elbow.
    for s in (-1,1):
        tip=(.643,s*.155+.036*sin(phase),.944+.039*(.5+s*sin(phase*2)*.5))
        elbow=(.173,.342*s,.918-.019*cos(phase))
        shoulder=(.038,.235*s,1.121)
        if cheer:
            # Swing each arm away from the face and then up into a fist pump.
            # Model the shoulder and elbow in polar coordinates.
            shoulder=(.038-.095*cheer,.235*s,1.121)
            pitch=radians(-46+83*cheer)
            yaw=radians(29+44*cheer)
            elbow=Vector(shoulder)+.322*Vector((cos(yaw)*cos(pitch),s*sin(yaw)*cos(pitch),sin(pitch)))
            front=radians(45+33*cheer)
            lift=radians(1+74*cheer)
            tip=elbow+.376*Vector((cos(front)*cos(lift),s*sin(front)*cos(lift),sin(lift)))
        pipe(shoulder,elbow,.122,shirt,.092)
        ball(shoulder,.127,shirt)
        ball(elbow,.094,shirt)
        wrist=Vector(elbow).lerp(Vector(tip),.754)
        pipe(elbow,wrist,.093,shirt,.073)
        if k>=8:
            pipe(Vector(elbow).lerp(wrist,.815),wrist,.081,accent,.078)
        pipe(wrist,tip,.058,skin,.047)
        if cheer:
            ball(tip,(.111,.088,.096),skin)
            ball(Vector(tip)+Vector((.06,-.046*s,-.015)),(.049,.044,.048),skin)
            continue
        ball(tip,(.099,.078,.048),skin)
        for j in range(3):
            ball((tip[0]+.058,tip[1]+(j-1)*.039,tip[2]-.007),(.068,.022,.027),skin,n=14)

def table(k,pose):
    for s in (-1,1):
        y=s*.894
        box((.237,y,.431),(.151,.105,.758),'36536a',.027)
        box((.252,y,.057),(.91,.125,.114),'263a50',.041)
        for t in (-1,1):
            cyl((.253+t*.308,y,.057),.083,.114,'2b455a')
        box((.22,y,.791),(.819,.091,.084),'364459',.019)
    box((.384,0,.67),(.072,1.886,.126),NAVY)
    box((.235,0,.846),(1.043,2.061,.101),WOOD,.042)
    box((.235,0,.892),(1.066,2.08,.069),'efad75',.032)
    box((.128,.017,.934),(.572,1.26,.015),'2a485c')
    # Mechanical keyboard.
    box((.049,0,.954),(.231,.715,.037),'162438',.02)
    for row in range(4):
        for j in range(13):
            if row==0 and 4<=j<9:continue
            box((-.025+row*.051,(j-6)*.053,.977),(.04,.042,.021),SILVER if row>0 else '7896b1',.006)
    box((-.025,0,.976),(.042,.254,.02),SILVER)
    ball((.089,-.495,.957),(.113,.067,.035),'c5d3da')
    box((.557,.365,.951),(.314,.42,.047),'172737')
    box((.59,.395,1.185),(.068,.084,.49),NAVY)
    # Slightly tilted display, always facing the chair.
    with group((.511,.37,1.487),rz=-29,rx=-6):
        box((0,0,0),(1.131,.088,.81),'16263b',.041,segs=5)
        box((0,-.048,.02),(1.05,.018,.696),mat('143d60',emit=.37),.007)
        box((0,-.06,.323),(1.03,.012,.074),mat('2d6188',emit=.33))
        for j in range(3):
            cyl((-.463+j*.052,-.069,.321),.016,.011,mat([APRICOT,GOLD,LEAF][j],emit=.59),.004,(90,0,0))
        for j in range(10):
            l=.08+((j*4+pose)%7)*.026
            box((-.47+l/2,-.071,.23-j*.051),(l,.01,.021),mat([TEAL,'f5feff','ffb96f','73f4c0'][j%4],emit=1),.004)
        for j in range(8):
            h=.058+(.081*(sin(pose*pi/4+j)+1))+.032*j
            box((-.145+j*.084,-.07,-.241+h/2),(.054,.011,h),mat('34e1d0' if j<6 else GOLD,emit=.62))
        cyl((0,-.062,-.362),.024,.018,'79a0ad',.004,(90,0,0))
    mug(.337,-.792,.923,WHITE,1.05)
    book(.541,-.66,.93,k%len(BOOKS),-4,1)

def workstation(k,pose):
    lighting(.89)
    camera((408,412),120,(0,0,.863))
    shadow_ground()
    with group(rz=9):
        table(k,0 if pose>=8 else pose)
        with group((-.631,-.084,0)):
            chair()
            if pose!=9:character(k,pose)

def portrait(k):
    lighting(.94)
    # Allow headroom for Mei's high bun in the profile and hiring cards.
    if k==1:
        camera((256,256),183,(0,0,.013),7,64)
    elif k>=8:
        ppm,z=team.FRAMING.get(k,(196,-.079))
        camera((256,256),ppm,(0,0,z),7,64)
    else:
        camera((256,256),196,(0,0,-.079),7,64)
    skin,pink,hair,shirt,accent=STYLES[k]
    head(k,0,(0,0,-14))
    cyl((0,0,-.405),.142,.395,skin)
    ball((-.066,0,-.672),(.343,.436,.281),shirt)
    if k>=8:
        team.collar(k,shirt,accent,portrait=True)
    else:
        ring((-.028,0,-.45),.211,.094,shirt,(0,12,0))
        for s in (-1,1):
            pipe((.215,s*.075,-.478),(.272,s*.086,-.681),.017,WHITE)
