"""Modular GPU boards and the two raised-floor equipment rooms.

Dimensions are in the same cutaway scale as the offices. Coordinate changes
to rack centres with Scene::anchor in src/scene.rs. Movable servers, bay
indicators and cable activity are composited by the Rust renderer.
"""
from studio import *
from room import floor
from hardware import fan, louvers, glow, SLATE, CERAMIC, MINT, ICE, CHROME, MANGO, LILAC

EDGE = '1b395b'
STEEL = '436883'
CYAN = '17a6c6'
SKY = '82c4ea'
HONEY = 'ffad30'
VIOLET = '855baa'
SNOW = 'd6e6ed'
ROOM_SIZE = [0, 7.8, 10.4]


def board(kind):
    camera((384, 230), 124, (0, 0, .035), height=31, azimuth=26)
    lighting()
    # Give each board its own silhouette, shroud, trim and fan count.
    trim = [TEAL, BLUE, 'eb763d'][kind]
    led = [MINT, ICE, MANGO][kind]
    n = kind+1
    length = [1.46, 1.99, 2.42][kind]
    left = -length/2
    radius = [.382, .371, .333][kind]
    spacing = [0, .895, .745][kind]
    with group(ry=-6):
        # Edge connector, notched fingers and steel I/O bracket
        box((0, 0, 0), (length, .95, .09), '20404c', .025)
        for i in range(2):
            x = left+.319+i*.532
            width = .21+i*.569
            box((x, -.52, 0), (width, .17, .055), '095763', .011)
            for j in range(round(width/.035)):
                box((x-width/2+.023+j*.035, -.525, .027),
                    (.026, .134, .013), 'ffcd58', .001)
        box((left-.02, -.005, .07), (.044, 1.16, .379), SILVER, .013)
        box((left-.105, .52, .07), (.205, .067, .376), CHROME)
        for j in range(3):
            box((left-.06, -.35+.27*j, .024), (.118, .161, .112), SLATE)
        # Heatsink and longitudinal heat pipes
        for i in range(round((length-.087)/.055)):
            box((left+.055+i*.055, 0, .144), (.028, .862, .18), CHROME, .007)
        for y in [-.426, .404]:
            pipe((left+.118, y, .151), (-left-.12, y, .151), .048, 'bd673e')
        box((0, 0, .237), (length-.04, .94, .15), EDGE, .062)
        for d in [-1, 1]:
            box((0, d*.424, .277), (length-.073, .111, .134), trim, .041)
            box((d*.19, d*.481, .292), (length-.6, .019, .031), glow(led))
            box((d*(length/2-.095), 0, .28), (.138, .883, .134), trim, .043)
            for i in [-1, 1]:
                cyl((d*(length/2-.096), .39*i, .35), .021, .025, DARK)
        for i in range(n):
            fan(((i-(n-1)*.5)*spacing, 0, .316), radius, glow(led), True)
        if kind == 0:
            for sign in [-1, 1]:
                for j in range(-2, 3):
                    box((sign*.48, j*.1, .319), (.11, .045, .028), SLATE, .009, (0,0,20))
        for i in range(kind):
            box((length*.5-.325-i*.312, .46, .152), (.272, .095, .181), DARK, .025)
            for j in range(3):
                box((length*.5-.4-i*.312+j*.076, .5, .159), (.042, .045, .065), HONEY)


def air_handler(x, y, i):
    # Return grills, fan housings and a plenum under the raised floor.
    with group((x, y, 0), scale=1 if i == 1 else 1.22):
        box((0, 0, .091), (1.06, .74, .18), EDGE, .032)
        box((0, 0, 1.01), (1.01, .687, 1.826), SNOW, .055)
        box((0, -.34, 1.01), (.909, .103, 1.674), SLATE, .045)
        for z in [.786, 1.456]:
            fan((0, -.414, z), .338, glow(ICE))
        louvers((0, -.396, .337), .764, 4, .045, DARK)
        box((0, 0, 1.96), (1.083, .722, .118), CYAN, .042)
        for k in range(6):
            box((0, -.243+.096*k, 2.024), (.871, .055, .016), NAVY)
        for x1 in [-.45,.45]:
            box((x1, -.365, .986), (.04, .053, 1.686), WHITE)
        cyl((.336, -.412, .519), .036, .045, glow(MINT), rot=(90,0,0))


def switchboard(at, scale):
    with group(at, scale=scale):
        box((0, 0, .11), (2.06, .627, .206), STEEL, .042)
        for d in [-1, 1]:
            with group((d*.498, 0, 0)):
                box((0, 0, 1.012), (.996, .557, 1.854), EDGE, .047)
                box((0, -.269, 1.024), (.958, .068, 1.773), SNOW, .028)
                box((0, -.305, 1.72), (.927, .038, .272), 'e78841')
                box((0, -.345, 1.732), (.625, .03, .139), NAVY)
                for x in [-.20, -.07, .07, .20]:
                    cyl((x, -.368, 1.737), .037, .027, glow(MINT if x<.2 else MANGO), rot=(90,0,0))
                box((0, -.317, 1.162), (.597, .068, .572), SLATE)
                for x in [-.196,0,.196]:
                    box((x, -.352, 1.165), (.137, .075, .359), DARK)
                    box((x, -.399, 1.233), (.114, .074, .09), HONEY)
                box((.382, -.334, .97), (.041, .074, .317), EDGE)
                louvers((0, -.315, .364), .74, 5)
        for x in [-.53,-.18,.18,.53]:
            pipe((x, 0, 1.91), (x, 0, 2.242), .067, STEEL)
            cyl((x, 0, 2.091), .072, .08, HONEY)


def access_door(x, y, scale):
    with group((x, y, 0), scale=scale):
        box((0, 0, 1.079), (1.924, .188, 2.158), EDGE, .044)
        for d in [-1,1]:
            box((d*.386, -.102, .986), (.745, .068, 1.914), STEEL, .016)
            box((d*.386, -.139, 1.296), (.592, .039, .858), DARK, .041)
            box((d*.386, -.164, 1.296), (.505, .022, .77), mat('3987ae',metal=.25), .023)
            for j in [0,.114]:
                box((d*.386, -.182, 1.192+j), (.519, .018, .039), '88cde4', .006, (0,-16,0))
            for j in range(4):
                box((d*.386+(j-1.5)*.141, -.145, .248), (.084, .017, .161), HONEY, .009, (0,-23,0))
        box((0, -.133, 2.052), (1.1, .028, .065), glow(MINT))
        box((1.146, -.053, 1.102), (.234, .091, .411), SNOW, .027)
        box((1.146, -.11, 1.138), (.174, .049, .194), DARK)
        cyl((1.146, -.136, 1.151), .049, .021, glow(MINT), rot=(90,0,0))
        box((0, -.259, .034), (1.95, .567, .059), SLATE, .018)


def service_wall(side, power, i):
    h=side*.312
    with group((0,side/2+.028,0)):
        box((0,0,h/2),(side+.218,.148,h),STEEL,.041)
        # Acoustic panels and structural columns
        for j in range(8):
            x=side*((j+.5)/8-.5)
            box((x,-.08,h*.482),(side*.124-.014,.064,h*.888),['2a5875','264a67'][power],.018)
        for x in [-side/2,0,side/2]:
            box((x,-.046,h/2),(.186,.267,h+.056),EDGE,.035)
        # The top rails of the two walls meet here. A separate raised
        # corner cap hides the coplanar seam in both lighting conditions.
        box((0,0,h+.026+(.002 if power else 0)),(side+.295,.286,.132),SNOW,.038)
        if power:
            box((-side/2-.012,0,h+.065),(.31,.31,.106),SNOW,.025)
        box((0,-.074,.081),(side+.162,.138,.162),EDGE,.017)
        # Cold supply and warm return are colour coded, with a cable tray below.
        for j,color in enumerate([CYAN,'ee8345']):
            z=h-.128-.13*j
            pipe((-side/2,-.196,z),(side/2,-.196,z),.063,color)
            for x in range(-3,4):
                with group((side*x/7,-.196,z)):
                    cyl((0,0,0),.079,.091,CHROME,rot=(0,90,0))
        box((0,-.138,h-.39),(side+.087,.165,.12),EDGE)
        box((0,-.234,h-.376),(side-.167,.04,.051),glow('a9f9ff'))
        k=side/7.8
        if power:
            # Entry to the office and main distribution boards
            access_door(-side*.31,-.133,1 if i==1 else 1.21)
            switchboard((side*.027,-.438,0),.913 if i==1 else 1.19)
            # Wall telemetry
            with group((side*.307,-.177,1.354*k), scale=k):
                box((0,0,0),(2.132,.181,1.13),CHROME,.068)
                box((0,-.09,0),(2.015,.086,1.022),DARK,.04)
                for q in range(11):
                    n=.143+.366*abs(sin(q*.54+.3))+.107*sin(q*1.1)
                    box((-.806+.156*q,-.145,n*.5-.352),(.099,.028,n),glow(ICE if q<8 else MINT))
                for j,col in enumerate([MINT,ICE,MANGO]):
                    box((-.795+.554*j,-.144,.374),(.293,.024,.05),glow(col))
                box((0,-.17,-.718),(2.043,.48,.095),SNOW)
                box((.305,-.307,-.65),(.843,.245,.071),SLATE)
                box((-.364,-.275,-.65),(.183,.179,.089),CYAN,.024)
                for j in [-1,1]:box((.752*j,-.106,-.999),(.091,.202,.542),NAVY)
        else:
            for x in [-.336,-.187,.181,.33]:
                air_handler(x*side,-.483 if i==1 else -.573,i)
            # A copper and aqua manifold links to the underfloor loop.
            for j,x in enumerate([-.359,0,.359]):
                col=[CYAN,CHROME,'e4833b'][j]
                pipe((x*k,-.37,.04),(x*k,-.37,h-.315),.117*k,col)
                for z in [.26,1.347]:
                    cyl((x*k,-.37,z*k),.139*k,.131*k,SNOW)
                cyl((x*k,-.482,.918*k),.157*k,.106,EDGE,rot=(90,0,0))
                ring((x*k,-.555,.918*k),.136*k,.021,HONEY,(90,0,0))
                for a in [0,60,120]:
                    box((x*k,-.565,.918*k),(.253*k,.027,.032),HONEY,.005,(0,a,0))


def rack_bay(x,y):
    with group((x,y,.002)):
        box((0,0,.017),(1.827,1.836,.037),EDGE,.037)
        box((0,0,.035),(1.744,1.745,.029),'64819a',.026)
        box((0,0,.052),(1.597,1.583,.023),SLATE)
        for j in range(4):
            with group(rz=j*90):
                box((-.713,-.838,.063),(.332,.052,.014),glow(MINT))
                box((-.837,-.713,.063),(.053,.297,.014),glow(MINT))
        for x in [-.582,.582]:
            for q in range(10):
                box((x,(q-4.5)*.115,.067),(.248,.063,.016),EDGE)
        for x in [-.12,.12]:
            box((x,.574,.077),(.161,.233,.039),DARK)
            cyl((x,.574,.102),.049,.02,ICE if x<0 else MANGO)
        for j in [-1,1]:
            box((.228*j,0,.068),(.094,.083,.019),CHROME)


def equipment_room(i, evening):
    side=ROOM_SIZE[i]
    ppm=664/side
    camera((1060,672),ppm,(0,0,72/ppm/cos(D(CAM_HEIGHT))))
    S.world.use_nodes=True
    bg=S.world.node_tree.nodes.get('Background')
    bg.inputs[0].default_value=(*rgb('6683d7' if evening else 'c1deff'),1)
    bg.inputs[1].default_value=.44 if evening else .68
    k=side/7.8
    lamp('AREA',(0,0,5.75*k),(0,0,0),(241 if evening else 496)*k*k,
         '89c3ff' if evening else 'edf9ff',4.62*k)
    lamp('AREA',(5*k,-4.3*k,3.2*k),(0,0,1),(140 if evening else 397)*k*k,
         'c4d3ff' if evening else 'ffe1c8',4*k)
    lamp('AREA',(-2.35*k,2.46*k,3.6*k),(0,0,1),224*k*k,'49d5ff',3*k)
    lamp('AREA',(1.22*k,3.2*k,2.15*k),(1,0,0),87*k*k,'ffab4e',2*k)
    if evening:
        lamp('POINT',(-2.69*k,-.135*k,1.828*k),(-1,0,0),39*k*k,'40baff',.53*k)
        lamp('POINT',(1.951*k,2.042*k,1.408*k),(1,0,0),51*k*k,'ff9c4f',.66*k)
    floor(side,2)
    service_wall(side,True,i)
    with group(rz=90):service_wall(side,False,i)
    # A walkable cool aisle with metal grates around dedicated rack pads.
    box((0,-.192,.009),(side-.129,1.048,.023),STEEL,.016)
    for s in [-1,1]:
        box((0,-.192+s*.481,.022),(side-.142,.044,.018),glow(ICE))
        for j in range(round(side/.22)-1):
            x=-side/2+.224+j*.22
            box((x,-.192+s*.254,.021),(.112,.287,.014),EDGE,.004)
    for j in range(2):
        with group(rz=j*90):
            for x in [-.262*side,.262*side]:
                box((x,-side/2+.144,.006),(side*.217,.17,.02),NAVY)
                for q in range(9):
                    box((x+(q-4)*side*.022,-side/2+.144,.019),
                        (side*.011,.156,.013),HONEY,.003,(0,0,23))
            # The conduit is also visible in section below floor level.
            for offset,col in [(-.16,CYAN),(-.27,'f48749')]:
                pipe((-side/2+.21,-side/2-.152,offset),(side/2-.21,-side/2-.152,offset),.043,col)
                for x in range(-3,4):
                    box((side*x/7,-side/2-.16,offset),(.082,.15,.106),EDGE)
    for x in ([-1.578,1.441] if i==1 else [-2.827,.076,2.979]):
        for y in ([1.711,-2.086] if i==1 else [2.237,-2.621]):
            rack_bay(x,y)
