"""Seven generations of accelerator hardware for the campus and the exchange."""
from studio import *
from room import plant, book

SLATE = '304464'
CERAMIC = 'e8f2ff'
MINT = '55efce'
ICE = '3acff5'
CHROME = '9ab4ce'
MANGO = 'ff9f30'
LILAC = 'a97aea'


def glow(col=MINT):
    return mat(col, rough=.3, emit=1.15)


def fan(at, size, trim, upward=False):
    """A seven-bladed axial fan inside a cushioned circular bezel."""
    with group(at, rx=0 if upward else 90, scale=size/.2):
        cyl((0, 0, .008), .20, .045, NAVY, .016)
        cyl((0, 0, .029), .164, .016, BLACK)
        ring((0, 0, .031), .166, .014, trim)
        for i in range(7):
            with group(rz=i*360/7):
                ball((.085, 0, .041), (.061, .028, .013), SLATE, (0, -7, 25), 16)
        cyl((0, 0, .047), .054, .04, DARK)
        cyl((0, 0, .067), .029, .01, trim)


def louvers(at, width, count, spacing=.05, col=NAVY):
    for i in range(count):
        z = at[2] + (i-(count-1)/2)*spacing
        box((*at[:2], z), (width, .027, spacing*.5), col, .012)


def plinth(w, d, col):
    for x in [-1, 1]:
        for y in [-1, 1]:
            cyl((x*(w/2-.14), y*(d/2-.14), .048), .085, .096, BLACK, .014)
    box((0, 0, .11), (w-.06, d-.06, .11), NAVY, .05)
    box((0, 0, .19), (w, d, .125), col, .055)


def desktop(count=1):
    # A small rolling cart. The notebook and succulent stay beside the PC.
    for x in [-.41, .41]:
        for y in [-.28, .28]:
            cyl((x, y, .071), .071, .064, NAVY, .014, (0, 90, 0))
            cyl((x+.032, y, .071), .035, .012, CHROME, .004, (0, 90, 0))
            box((x, y, .141), (.055, .055, .11), SILVER)
    box((0, 0, .27), (.99, .71, .224), WOOD, .045)
    box((0, -.355, .265), (.92, .04, .15), 'ec995b', .02)
    box((0, -.38, .285), (.22, .041, .044), NAVY, .02)
    box((0, 0, .405), (1.05, .80, .092), OAK, .036)
    box((-.203, 0, .47), (.4, .51, .055), NAVY)
    box((-.203, 0, .765), (.475, .595, .574), WHITE, .046, segs=5)
    box((-.203, -.299, .758), (.382, .03, .49), SLATE, .015)
    fan((-.203, -.313, .689), .168, glow())
    louvers((-.246, -.313, .915), .214, 2, .057, BLACK)
    cyl((-.083, -.318, .942), .029, .025, glow(MANGO), rot=(90, 0, 0))
    with group((.036, -.024, .846), rz=90):
        box((0, -.019, -.054), (.47,.043,.386), DARK, .023)
        louvers((0,-.05,.051), .353, 2, .052, '6d829d')
        for j in range(2):
            z=-.16+.088*j
            box((0, -.044, z), (.371, .031, .077 if j<count else .032),
                TEAL if j<count else SLATE)
            if j<count:
                box((-.038, -.066, z), (.236, .014, .038), glow(MINT if not j else MANGO))
    thread([(-.076, .29, .693), (-.018, .365, .62), (.093, .31, .503),
            (.13, .124, .465), (.14, -.14, .451)], .015, NAVY)
    book(.272, -.173, .451, 0, -12)
    book(.265, -.166, .506, 1, 0, .9)
    plant(.25, .15, .451, .47, 2, 'ea7044')


def tower(count=1):
    plinth(.68, .92, TEAL)
    box((0, 0, .746), (.65, .87, 1.057), CERAMIC, .055)
    box((0, -.427, .728), (.556, .085, .971), NAVY, .042)
    for z in [.509, .937]:
        fan((0, -.463, z), .216, glow())
    box((0, 0, 1.267), (.693, .93, .107), TEAL, .046)
    for i in range(6):
        box((0, -.125+i*.077, 1.317), (.505, .044, .019), DARK, .009)
    cyl((.214, -.315, 1.325), .053, .016, NAVY)
    cyl((.214, -.315, 1.334), .027, .009, glow('ff8641'))
    # Open the side to show the stacked cards and the two cooling lines.
    with group((.325, 0, 0), rz=90):
        box((0, .005, .733), (.735, .068, .889), SLATE, .032)
        box((0, -.029, .733), (.639, .024, .8), DARK, .01)
        fan((-.127, -.038, .917), .14, glow(ICE))
        for j,z in enumerate([.706, .584, .462]):
            box((-.03, -.047, z), (.51, .064, .091 if j<count else .043), '4e6f91' if j<count else SLATE, .023)
            if j<count:
                box((-.091, -.079, z), (.296, .012, .041), glow([MINT,MANGO,ICE][j]))
        for j, color in enumerate([MANGO, APRICOT]):
            dx = j*.064
            thread([(.02+dx, -.044, 1.02), (.084+dx, -.083, 1.02),
                    (.169+dx, -.09, .936), (.169+dx, -.09, .776),
                    (.133+dx, -.09, .723), (.11+dx, -.086, .708)], .024, color)


def rack():
    plinth(.897, 1., SLATE)
    box((0, 0, .915), (.85, .964, 1.378), '316cbe', .047)
    box((0, -.481, .897), (.722, .046, 1.28), BLACK, .021)
    for x in [-.37, .37]:
        box((x, -.491, .90), (.05, .084, 1.31), CHROME, .021)
    for i in range(6):
        z = .388 + i*.187
        box((0, -.507, z), (.636, .064, .154), '5d9ee1', .021)
        louvers((-.079, -.54, z), .318, 2, .058)
        for j in [-1, 1]:
            box((.163+j*.034, -.547, z), (.047, .023, .041), glow(MINT))
        box((.278, -.547, z), (.05, .037, .095), MANGO, .016)
    box((0, -.51, 1.47), (.636, .057, .083), NAVY)
    box((-.14, -.545, 1.47), (.26, .022, .038), glow(ICE))
    with group((.424, .02, 0), rz=90):
        box((0, 0, .909), (.789, .044, 1.2), BLUE, .022)
        louvers((.15, -.021, .51), .323, 4)
        for i in range(3):
            h = .138 + .094*i
            box((-.195 + .112*i, -.028, .907+h/2), (.082, .018, h), WHITE)
        box((.15, -.034, 1.29), (.073, .027, .078), glow(ICE))
    box((0, 0, 1.592), (.898, .998, .123), SLATE, .052)
    for x in [-.172, .172]:
        for i in range(7):
            box((x, (i-3)*.092, 1.651), (.272, .052, .015), BLACK)


def pod():
    plinth(1.103, 1.095, 'eb6c36')
    box((0, 0, .965), (1.027, 1.037, 1.523), CERAMIC, .076)
    box((0, -.507, .99), (.896, .082, 1.37), DARK, .041)
    for x in [-.214, .214]:
        for i in range(5):
            z = .47+i*.232
            box((x, -.557, z), (.386, .059, .193), SLATE, .025)
            box((x-.126, -.591, z), (.06, .027, .126), 'fb782b', .013)
            box((x+.039, -.59, z+.035), (.191, .018, .041), CHROME)
            for j in range(3):
                box((x-.021+j*.064, -.59, z-.041), (.039, .023, .035),
                    glow(MINT) if i != j else NAVY)
    box((0, -.565, 1.547), (.746, .063, .09), NAVY)
    box((0, -.598, 1.547), (.39, .019, .034), glow('ff9c38'))
    for x in [-.485, .485]:
        box((x, -.481, .98), (.104, .124, 1.548), 'f97639', .042)
    with group((.511, 0, 0), rz=90):
        box((.013, .007, .979), (.721, .049, 1.175), 'a7bdd5', .02)
        box((.013, -.009, .979), (.615, .066, 1.077), NAVY, .032)
        for i in range(3):
            x = -.136 + i*.151
            thread([(x, -.031, 1.379), (x, -.112, 1.31), (x, -.113, 1.16),
                    (x, -.113, .79), (x, -.112, .65), (x, -.031, .576)], .046,
                   [APRICOT, MANGO, APRICOT][i])
            for z in [.737, 1.235]:
                cyl((x, -.113, z), .056, .062, CHROME)
    box((0, 0, 1.728), (1.104, 1.079, .124), 'f67837', .049)
    for x in [-.238, .238]:
        fan((x, 0, 1.79), .218, 'd1dff2', True)


def photon():
    # The first optical machine switches to vertical blade modules. Loops
    # above the modules and the diagram on its side are fiber connections.
    aqua, deep = '12beba', '166b85'
    plinth(1.16, 1.16, deep)
    box((0, 0, 1.015), (1.08, 1.08, 1.578), deep, .135, segs=6)
    box((0, 0, .279), (1.166, 1.166, .077), aqua, .037)
    box((0, -.517, 1.014), (.943, .092, 1.338), DARK, .044)
    for i in range(5):
        x = (i-2)*.16
        box((x, -.559, .932), (.132, .089, 1.027), TEAL, .032)
        box((x, -.613, .927), (.067, .03, .743), NAVY, .014)
        box((x, -.631, .945), (.032, .014, .643), glow(MINT))
        box((x, -.602, .478), (.08, .037, .069), WHITE)
        box((x, -.608, 1.374), (.082, .031, .068), glow(MANGO))
    for i in range(4):
        x = (i-2)*.16
        thread([(x, -.604, 1.396), (x, -.614, 1.472), (x+.08, -.625, 1.565),
                (x+.16, -.616, 1.476), (x+.16, -.604, 1.401)], .017,
               glow(MINT if i%2 else ICE))
    for x in [-.477, .477]:
        box((x, -.514, 1.), (.111, .133, 1.439), WHITE, .05)
        box((x, -.581, 1.), (.044, .025, .969), '6bdbcc')
    with group((.54, 0, 0), rz=90):
        box((.042, .013, 1.021), (.865, .13, 1.382), CERAMIC, .062)
        box((.042, -.052, 1.021), (.765, .041, 1.243), aqua, .02)
        cyl((.042, -.06, 1.118), .308, .067, deep, .027, (90, 0, 0))
        for a in [-43, 43]:
            thread([(.042+.233*cos(i*pi/8)*cos(D(a))-.107*sin(i*pi/8)*sin(D(a)),
                     -.097, 1.118+.233*cos(i*pi/8)*sin(D(a))+.107*sin(i*pi/8)*cos(D(a)))
                    for i in range(16)], .017, glow(MINT), cyclic=True)
        ball((.042, -.096, 1.118), .051, glow(MANGO))
        louvers((.042, -.071, .617), .483, 4, .061, deep)
    box((0, 0, 1.775), (1.167, 1.167, .154), WHITE, .073)
    cyl((0, 0, 1.864), .486, .084, aqua, .038, n=48)
    cyl((0, 0, 1.905), .38, .045, NAVY, .02, n=48)
    ring((0, 0, 1.926), .332, .023, glow(MINT))
    for i in range(5):
        box((0, (i-2)*.085, 1.93), (.345, .043, .015), SLATE)


def tensor():
    # Purple graphite, stepped chassis, and a 3-dimensional link lattice.
    aubergine, lilac, violet = '322e5d', 'cbb5fb', '6259b2'
    plinth(1.292, 1.234, violet)
    box((0, 0, 1.096), (1.179, 1.113, 1.777), aubergine, .078)
    for x in [-.535, .535]:
        box((x, 0, 1.069), (.193, 1.212, 1.638), violet, .078)
        box((x, -.581, 1.069), (.124, .148, 1.304), lilac, .051)
        box((x, -.652, 1.069), (.054, .023, .942), LILAC, .011)
    box((0, -.562, 1.096), (.906, .077, 1.566), DARK, .037)
    for z in [.55, .907, 1.264, 1.621]:
        for x in [-.272, 0, .272]:
            box((x, -.603, z), (.225, .063, .3), '4e4583', .031)
            for j in range(3):
                box((x+(j-1)*.05, -.637, z+.035), (.023, .013, .143), NAVY)
            box((x, -.64, z-.086), (.138, .021, .046), glow('f397fa' if x else ICE))
    with group((.622, 0, 0), rz=90):
        box((0, -.006, 1.075), (.92, .074, 1.481), aubergine, .036)
        box((0, -.044, 1.075), (.84, .063, 1.383), BLACK, .03)
        # Project a cube of eight processors, linked along three axes.
        for i in range(8):
            x = .414*int(bool(i & 1)) + .197*int(bool(i & 4)) - .306
            z = .431*int(bool(i & 2)) + .212*int(bool(i & 4)) + .866
            for j, (dx, dz) in enumerate([(.414, 0), (0, .431), (.197, .212)]):
                if not i & (1 << j):
                    pipe((x, -.084, z), (x+dx, -.084, z+dz), .018, LILAC)
            ball((x, -.091, z), .052, glow(LILAC if i & 4 else ICE))
        louvers((0, -.075, .635), .606, 3, .07, violet)
    box((0, 0, 1.929), (1.288, 1.245, .163), violet, .077)
    box((0, 0, 2.007), (.936, .976, .094), DARK, .042)
    for i in range(6):
        box((0, (i-2.5)*.136, 2.052), (.816, .069, .068), LILAC, .031)
    for x in [-.518, .518]:
        box((x, 0, 2.008), (.08, .924, .038), glow('d89bf9'))


def helix():
    # A decorative double spiral runs behind the curved cooling columns.
    ivory, trim, oled = 'f9f4dc', 'ed9635', '123257'
    plinth(1.4, 1.357, trim)
    box((0, 0, 1.086), (1.308, 1.18, 1.746), oled, .116, segs=6)
    for x in [-.506, .506]:
        box((x, 0, 1.094), (.282, 1.325, 1.661), ivory, .131, segs=6)
        box((x, -.63, 1.092), (.195, .127, 1.416), trim, .062)
        box((x, -.671, 1.092), (.13, .089, 1.3), NAVY, .044)
        for i in range(6):
            box((x, -.711, .592+i*.198), (.059, .022, .131), glow(MANGO))
    box((0, -.576, 1.085), (.747, .071, 1.534), DARK, .033)
    for z in [.32, 1.837]:
        box((0, -.617, z), (.753, .155, .11), trim, .052)
    for phase, color in [(0, MINT), (pi, 'ffab39')]:
        thread([(.261*cos(i*pi/12+phase), -.666+.049*sin(i*pi/12+phase),
                 .37+i*.0395) for i in range(37)], .034, glow(color))
    for i in range(2, 36, 3):
        v = Vector((.261*cos(i*pi/12), .049*sin(i*pi/12), 0))
        p = Vector((0, -.665, .37+i*.0395))
        pipe(p-v, p+v, .016, '6c99b1')
    with group((.641, 0, 0), rz=90):
        box((0, 0, 1.091), (.923, .069, 1.518), trim, .034)
        box((0, -.034, 1.091), (.823, .06, 1.406), NAVY, .03)
        for i in range(4):
            z = .573+i*.109
            thread([(-.273, -.068, z+.071), (0, -.068, z), (.273, -.068, z+.071)],
                   .025, glow(MINT), smooth=False)
        cyl((0, -.051, 1.353), .312, .069, ivory, .028, (90, 0, 0))
        cyl((0, -.084, 1.353), .255, .026, trim, .011, (90, 0, 0))
        # Four-point star set into the ceramic side panel.
        for a in [0, 90]:
            ball((0, -.105, 1.353), (.057, .021, .203), ivory, (0, a, 0))
        ball((0, -.123, 1.353), .073, ivory)
    box((0, 0, 1.954), (1.376, 1.339, .184), ivory, .09, segs=5)
    cyl((0, 0, 2.054), .576, .079, trim, .036, n=48)
    cyl((0, 0, 2.114), .496, .091, NAVY, .043, n=48)
    cyl((0, 0, 2.173), .411, .073, TEAL, .036, n=48)
    cyl((0, 0, 2.211), .355, .06, DARK, .027, n=48)
    ring((0, 0, 2.236), .313, .029, glow(MINT))
    cyl((0, 0, 2.242), .234, .043, ivory, .018, n=48)
    cyl((0, 0, 2.263), .136, .046, trim, .019)
    cyl((0, 0, 2.281), .069, .038, glow(MANGO))


def server(k,count=1):
    camera((360, 380), 120, (0, 0, .88))
    lighting()
    shadow_ground()
    if k<2:(desktop, tower)[k](count)
    else:(rack, pod, photon, tensor, helix)[k-2]()
