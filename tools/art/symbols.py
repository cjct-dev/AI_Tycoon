"""Hand-modelled UI objects, designed to read at 40–64 logical pixels."""
from studio import *
from people import STYLES,head

TURQUOISE='05bba8'
AZURE='2864eb'
SKY='52d7fd'
PURPLE='8b56e2'
MANGO='ff9a0c'
SUN='ffcc23'
RED='f2594b'
CRIMSON='d43c42'
MIDNIGHT='283b64'
METAL=mat('f29425',.28,.18)

def star(at,s,outside=1,col=SUN):
    with group(at,scale=s):
        pts=[((-1)**i*.27+.615)for i in range(10)]
        polygon([(-r*sin(i*pi/5),r*cos(i*pi/5))for i,r in enumerate(pts)],.25,col,.053)

def polygon(points,d,col,b=.018):
    m=len(points)
    v=[(x,y,z)for y in [-d*.5,d*.5] for x,z in points]
    f=[tuple(range(m)),tuple(reversed(range(m,2*m)))]
    sign=sum(points[i][0]*points[(i+1)%m][1]-points[i][1]*points[(i+1)%m][0]for i in range(m))
    for i in range(m):
        j=(i+1)%m;f.append((i,i+m,j+m,j))
    if sign<0:f=[tuple(reversed(face))for face in f]
    return bevel(mesh(v,f,(0,0,0),col),b,4)

def coin(x,y,z,r,h):
    cyl((x,y,z),r,h,METAL,.029,n=48)
    cyl((x,y,z+h*.51),r*.822,h*.153,SUN,.009,n=48)
    ring((x,y,z+h*.55),r*.865,.022,'ffd553')

def clipboard():
    with group(ry=-9):
        box((0,0,0),(1.294,.204,1.611),AZURE,.095,segs=6)
        box((0,-.13,-.015),(1.067,.071,1.34),WHITE,.034)
        box((0,-.19,.677),(.628,.122,.252),MANGO,.056,segs=6)
        cyl((0,-.2,.791),.133,.09,MANGO,.02,(90,0,0))
        for j in range(3):
            box((-.093,-.187,.273-j*.251),(.683-j*.105,.044,.077),'709de4',.021)
    cyl((.394,-.26,-.426),.46,.141,'00b289',.057,(90,0,0),n=50)
    thread([(.139,-.357,-.39),(.316,-.357,-.551),(.635,-.357,-.24)],.065,WHITE,False)
    for x,z in [( .139,-.39),(.316,-.551),(.635,-.24)]:ball((x,-.357,z),.065,WHITE)

def tiny_bust(k):
    shirt=STYLES[k][3]
    ball((0,0,-.62),(.536,.401,.398),shirt)
    cyl((0,0,-.387),.18,.233,STYLES[k][0])
    head(k,1,(0,0,-82))
def team():
    with group((.382,.09,.281),scale=.958):tiny_bust(2)
    with group((-.31,-.25,.135),scale=1.054):tiny_bust(0)

def cluster():
    for j in range(3):
        z=-.548+j*.546
        box((0,0,z),(1.418,.883,.5),MIDNIGHT if j<2 else AZURE,.108,segs=5)
        box((0,-.44,z),(1.201,.067,.297),'17244f',.031)
        cyl((-.404,-.485,z),.088,.067,mat('52f09f',emit=.648),.021,(90,0,0))
        for i in range(4):
            box((-.149+.161*i,-.49,z),(.079,.055,.167),SKY,.022)
    for j in range(4):
        pipe((-.51+.326*j,-.235,.798),(-.51+.326*j,.239,.798),.036,SKY)

def science():
    lathe((0,0,0),[(-.817,.52),(-.782,.696),(-.67,.754),(-.585,.738),(.019,.376),(.226,.241),(.551,.241),(.643,.301),(.697,.294),(.73,.218)],'7cc9f8')
    lathe((0,0,0),[(-.831,.556),(-.771,.739),(-.668,.786),(-.532,.746),(-.108,.501),(-.088,.489)],PURPLE)
    ring((0,0,.638),.284,.087,'2d91ef')
    cyl((0,0,.72),.207,.02,'142f7d')
    for x,y,z,r in [(-.206,-.687,-.527,.104),(.072,-.601,-.346,.067),(.39,.04,.884,.14),(.635,.08,.511,.086),(-.451,-.17,.176,.081)]:
        ball((x,y,z),r,mat('cadeff',emit=.27) if y<-.5 else PURPLE)
    for j in range(3):box((.019,-.246,.169+j*.128),(.215 if j==0 else .155,.031,.051),PAPER)

def cloud():
    for x,z,r in [(-.51,-.133,.388),(-.12,.131,.552),(.466,-.051,.423)]:
        ball((x,0,z),(r,r*.662,r),'469afa')
    box((0,0,-.27),(1.348,.39,.492),'4090f1',.188,segs=8)
    with group((.04,-.342,-.111)):
        polygon([(-.45,.026),(0,.502),(.45,.026),(.162,.026),(.162,-.605),(-.162,-.605),(-.162,.026)],.16,WHITE,.043)

def billing():
    with group((-.328,.063,0)):
        for j in range(5):
            coin(0,0,-.622+j*.262,.505,.249)
    with group((.387,-.293,0)):
        for j in range(3):
            coin(0,0,-.622+j*.233,.456,.217)
        with group((.17,.082,.378),rz=17,rx=63):
            coin(0,0,0,.5,.176)
            text((0,0,.12),'$',.76,'d0740a',(0,0,0),.031)

def handbook():
    for i in range(2):
        with group((-.085+i*.155,-.25*i,-.037*i),ry=i*8-4,rz=11*i):
            col=['148c84','245db3'][i]
            box((0,0,0),(1.19,.26,1.458),col,.12,segs=6)
            box((.052,-.028,.021),(1.088,.259,1.379),PAPER,.113,segs=5)
            box((0,-.163,0),(1.186,.105,1.458),col,.048)
            box((-.405,-.221,0),(.069,.017,1.432),'44a7e5')
            if i:
                box((.082,-.234,.242),(.638,.049,.45),WHITE,.024)
                box((.082,-.266,.237),(.472,.041,.066),'72aad0',.018)
                box((.236,-.246,-.563),(.169,.066,.598),SUN,.023)

def logo():
    # A folded, two-color mark built from offset bands.
    for i,col in enumerate([AZURE,'18c8a9']):
        with group((0,-.184*i,-.448+i*.644)):
            polygon([(-.846,.064),(.0,.505),(.848,.064),(.848,-.433),(0,.013),(-.846,-.433)],.242,col,.072)

def tool():
    with group(ry=34):
        box((0,0,-.146),(.276,.225,1.617),MANGO,.101,segs=6)
        box((0,0,-.549),(.296,.246,.706),RED,.1,segs=5)
        box((0,0,.546),(1.138,.436,.418),'566c8b',.114)
        box((-.486,0,.539),(.246,.487,.498),'8299af',.078)
        box((.486,0,.539),(.238,.474,.475),'8299af',.078)

def award():
    for direction in (-1,1):
        ring((direction*.516,0,.318),.284,.067,MANGO,(90,0,0))
    lathe((0,0,0),[(-.617,.29),(-.566,.363),(-.448,.144),(-.286,.102),(-.133,.302),(.023,.476),(.649,.6),(.659,.531),(.23,.36),(.121,.226)],SUN)
    ring((0,0,.661),.575,.07,MANGO)
    box((0,0,-.689),(1.035,.62,.33),MIDNIGHT,.098)
    box((0,-.32,-.692),(.622,.035,.166),MANGO,.016)
    star((.022,-.516,.329),.335,col='ed8825')

def spark():
    polygon([(-.014,.851),(-.686,-.086),(-.117,-.086),(-.222,-.9),(.643,.204),(.118,.204),(.404,.851)],.304,SUN,.062)

def robot():
    white=mat('f8fbff',.3)
    for i in (-1,1):
        cyl((i*.686,0,0),.257,.191,AZURE,.063,(0,90,0))
        cyl((i*.773,0,0),.166,.106,TURQUOISE,.036,(0,90,0))
    box((0,0,0),(1.407,.954,1.102),white,.356,segs=9)
    box((0,-.375,0),(1.203,.335,.798),NAVY,.153,segs=8)
    for i in (-1,1):ball((i*.231,-.544,.064),(.067,.037,.119),mat('45e0ff',emit=.616))
    thread([(-.127,-.592,-.09),(0,-.597,-.16),(.127,-.592,-.09)],.027,mat('35e9ca',emit=.29))
    pipe((0,0,.508),(0,0,.772),.04,NAVY)
    ball((0,0,.782),.117,APRICOT)
    ball((0,0,-.612),(.341,.234,.186),AZURE)

def icon(k):
    lighting(.894)
    camera((160,160),75,(0,0,0),17 if k!=1 else 8,16 if k!=7 else 0)
    [clipboard,team,cluster,science,cloud,billing,handbook,logo,tool,award,
        lambda:star((0,0,0),1,col=SUN),spark,robot][k]()
