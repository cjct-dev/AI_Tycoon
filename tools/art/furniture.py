"""Front-of-house upgrades. All miniatures share the campus camera and scale."""
from studio import *
from room import book, plant, mug
from hardware import fan, glow, louvers, MINT, CERAMIC, CHROME, SLATE


def globe(at):
    with group(at):
        cyl((0, 0, .021), .121, .041, NAVY, .014)
        cyl((0, 0, .061), .027, .078, GOLD)
        with group((0, 0, .219), rx=-15, ry=25):
            ring((0, 0, 0), .164, .014, 'db862f', (90, 0, 0))
            cyl((0, 0, 0), .012, .385, GOLD)
            ball((0, 0, 0), .137, BLUE, n=36)
            for lng, lat, w, h in [(12, 31, .061, .046), (22, 13, .044, .04),
                                  (20, -17, .053, .039), (26, -35, .032, .046),
                                  (87, 20, .057, .035), (84, -7, .052, .054),
                                  (109, 22, .054, .045), (135, 28, .057, .044)]:
                with group(rz=lng):
                    with group(rx=-lat):
                        ball((0, -.129, 0), (w, .021, h), '7cde9e', (0, 24, 0))


def library():
    for x in [-.55, .55]:
        for y in [-.21, .21]:
            cyl((x, y, .062), .051, .124, NAVY)
    box((0, .227, .569), (1.197, .084, .912), '9c583d', .026)
    for s in [-1, 1]:
        box((s*.604, 0, .563), (.102, .527, .898), WOOD, .032)
    for z in [.141, .572, 1.005]:
        box((0, 0, z), (1.327, .573, .077), OAK, .028)
    for row, shades in enumerate([[1, 0, 4, 6, 5, 2, 1, 9], [2, 4, 8, 3, 0, 1]]):
        bottom = .18 + row*.43
        x = -.525
        for i, color in enumerate(shades):
            width = [.091, .13, .101][(i+row)%3]
            height = [.306, .337, .274, .319][(i+row*2)%4]
            x += width/2
            tilt = 15 if i == len(shades)-1 else 0
            with group((x, -.048, bottom), ry=tilt):
                box((0, 0, height/2), (width-.005, .343, height), BOOKS[color], .011)
                for z in [.066, height-.069]:
                    box((0, -.171, z), (width*.61, .013, .027), WHITE, .005)
            x += width/2
    for i, color in enumerate([3, 9, 0]):
        book(.345, -.058, .61 + i*.065, color, (i-1)*4, 1.13)
    globe((-.405, -.018, 1.044))
    book(.228, .006, 1.044, 5, 5, 1.19)
    book(.246, 0, 1.112, 2, -10, 1.12)
    mug(.279, -.045, 1.176, 'ffcc64', 1.12)


def chiller():
    blue, blue_dark = '3caddf', '225793'
    for x in [-.488, .488]:
        for y in [-.361, .361]:
            box((x, y, .073), (.193, .204, .146), NAVY, .042)
    box((0, 0, .562), (1.278, 1., .922), CERAMIC, .087, segs=5)
    box((0, 0, .194), (1.319, 1.048, .123), blue, .057)
    box((0, 0, 1.011), (1.301, 1.04, .118), blue_dark, .057)
    box((-.179, -.485, .61), (.763, .067, .678), blue, .033)
    fan((-.179, -.512, .612), .315, glow('6ce4ff'))
    box((.384, -.502, .602), (.264, .049, .595), NAVY, .024)
    for z in [.5, .733]:
        cyl((.384, -.527, z), .095, .043, SILVER, .012, (90, 0, 0))
        cyl((.384, -.553, z), .077, .015, WHITE, .007, (90, 0, 0))
        pipe((.384, -.565, z), (.349 if z>.6 else .418, -.565, z+.041), .011, APRICOT)
        ball((.384, -.571, z), .015, NAVY)
    with group((.632, 0, 0), rz=90):
        box((0, 0, .59), (.829, .065, .59), blue_dark, .032)
        # A white snowflake over the removable side panel.
        for j in range(6):
            with group((-.162, -.045, .59), ry=j*60):
                pipe((0, 0, 0), (0, 0, .215), .019, WHITE)
                for side in [-.055, .055]:
                    pipe((0, 0, .106), (side, 0, .16), .014, WHITE)
        louvers((.208, -.035, .59), .199, 6, .081, '173867')
    # Two U-bends at the top feed the radiator.
    for y, color in [(-.186, '4edbd6'), (.186, blue)]:
        for x in [-.42, .42]:
            cyl((x, y, 1.108), .092, .103, CHROME, .016)
        thread([(-.42, y, 1.116), (-.42, y, 1.239), (-.339, y, 1.317),
                (.339, y, 1.317), (.42, y, 1.239), (.42, y, 1.116)], .057, color)
        for x in [-.204, .204]:
            cyl((x, y, 1.335), .068, .075, CERAMIC, .012, (0, 90, 0))


def prototype_bot():
    # A friendly, unfinished test platform. The blue face is a display.
    for s in [-1, 1]:
        box((s*.107, -.021, .045), (.166, .204, .089), NAVY, .039)
        cyl((s*.107, 0, .108), .052, .086, CHROME)
    box((0, 0, .215), (.361, .225, .192), CERAMIC, .069, segs=5)
    box((0, -.112, .213), (.156, .026, .084), 'ea792f', .013)
    box((0, -.127, .213), (.101, .017, .033), glow('ffe35a'))
    for s in [-1, 1]:
        hinge = (s*.196, 0, .22)
        claw = (s*.294, -.051, .156+s*.099)
        ball(hinge, .06, GOLD)
        pipe(hinge, claw, .04, NAVY)
        ball(claw, .056, WHITE)
    cyl((0, 0, .32), .084, .1, NAVY)
    box((0, 0, .446), (.497, .295, .258), CERAMIC, .09, segs=6)
    box((0, -.137, .45), (.383, .096, .17), DARK, .047, segs=5)
    for s in [-1, 1]:
        ball((s*.094, -.185, .45), (.026, .011, .046), glow(MINT))
        cyl((s*.246, 0, .446), .072, .052, 'ff8a3f', .023, (0, 90, 0))
    pipe((.107, 0, .545), (.145, 0, .639), .011, NAVY)
    ball((.145, 0, .639), .034, 'ff7149')


def bench():
    for x in [-.542, .542]:
        for y in [-.33, .33]:
            box((x, y, .36), (.088, .088, .711), NAVY, .018)
            box((x, y, .048), (.117, .117, .094), SLATE, .017)
    box((0, 0, .189), (1.209, .721, .076), WOOD, .027)
    box((0, 0, .674), (1.31, .849, .114), OAK, .041)
    # Parts drawers occupy one side of the lower shelf.
    for i, tint in enumerate(['ed7841', 'ffa340']):
        z = .308 + i*.176
        box((-.216, -.038, z), (.538, .558, .163), tint, .029)
        box((-.216, -.321, z), (.174, .034, .043), NAVY, .015)
    for i in range(3):
        book(.241, -.085, .23+i*.066, [1, 0, 2][i], i*4, 1.1)
    box((-.18, 0, .739), (.807, .669, .017), '388581', .008)
    with group((-.16, -.024, .75), rz=24):
        prototype_bot()
    # A controller with a soldered chip, a probe and a spool of wire.
    with group((.396, -.194, .735), rz=-14):
        box((0, 0, .016), (.318, .216, .033), '178761')
        box((0, 0, .042), (.129, .138, .039), BLACK)
        for s in [-1, 1]:
            for j in range(4):
                box((s*.095, (j-1.5)*.045, .037), (.061, .023, .017), GOLD)
    cyl((.452, .14, .818), .097, .162, 'e67442')
    for z in [.745, .891]:
        cyl((.452, .14, z), .117, .033, SLATE)
    pipe((.206, .251, .764), (.255, .087, .764), .036, GOLD)
    pipe((.255, .087, .764), (.287, -.017, .764), .014, CHROME)


def audit_station():
    # A lockable records cabinet, coupled to a separate review console.
    purple, lavender = '6353a4', 'c6beff'
    box((0, 0, .088), (1.083, .746, .176), NAVY, .049)
    box((0, 0, .424), (1.188, .819, .621), purple, .061)
    for z in [.309, .57]:
        box((-.15, -.417, z), (.741, .059, .211), lavender, .027)
        box((-.15, -.448, z), (.246, .034, .047), NAVY, .016)
    box((.374, -.416, .441), (.213, .053, .461), NAVY, .026)
    cyl((.374, -.45, .506), .063, .038, GOLD, .012, (90, 0, 0))
    box((.374, -.472, .506), (.019, .011, .057), NAVY)
    box((.374, -.454, .342), (.117, .018, .043), glow())
    with group((.591, 0, .416), rz=90):
        cyl((0, 0, 0), .207, .034, NAVY, .012, (90, 0, 0))
        thread([(-.11, -.028, 0), (-.034, -.028, -.071), (.117, -.028, .079)],
               .031, MINT, smooth=False)
    box((0, 0, .731), (1.306, .945, .107), CERAMIC, .049)
    with group((-.076, .159, .786), rz=24):
        box((0, 0, .025), (.379, .247, .05), SLATE, .021)
        box((0, 0, .142), (.108, .09, .248), CHROME)
        box((0, 0, .408), (.873, .093, .497), NAVY, .044)
        box((0, -.047, .408), (.782, .024, .419), '254872')
        # The independent reviewer gets a green status for each checked item.
        for j in range(3):
            z = .52-j*.107
            ball((.076, -.065, z), .024, glow())
            box((.221, -.064, z), (.206, .016, .032), CERAMIC)
        ring((-.159, -.079, .465), .089, .024, CHROME, (90, 0, 0))
        box((-.159, -.084, .375), (.25, .034, .166), GOLD, .016)
        cyl((-.159, -.104, .392), .029, .011, NAVY, .005, (90, 0, 0))
        box((-.159, -.105, .367), (.029, .013, .059), NAVY)
    with group((-.215, -.234, .784), rz=19):
        box((0, 0, .021), (.579, .185, .041), SLATE, .018)
        for j in range(2):
            for i in range(8):
                box(((i-3.5)*.067, j*.071-.034, .042), (.055, .049, .019), CHROME, .006)
    # A clipboard and pencil lie to the right.
    with group((.396, -.116, .784), rz=-13):
        box((0, 0, .017), (.287, .376, .034), WOOD, .015)
        box((0, 0, .037), (.257, .341, .014), WHITE)
        box((0, .149, .054), (.139, .06, .031), NAVY)
        for i in range(3):
            box((-.025, .058-i*.061, .046), (.152, .022, .008), CHROME)
        pipe((.058, -.148, .059), (.109, .103, .059), .016, GOLD)


def carton(x, y, z, width, depth, color, angle):
    with group((x, y, 0), rz=angle):
        box((0, 0, z/2), (width, depth, z), color, .026)
        # Packing tape folds around the top edge.
        box((0, 0, z), (.148, depth, .012), 'ffdf99')
        box((0, -depth/2, z-.076), (.148, .012, .161), 'ffdf99')
        box((0, 0, z+.006), (.013, depth, .007), 'd6965f')
        ink = '834626'
        for j in [-1, 1]:
            dx = j*.086
            dz = z*.378
            box((dx, -depth/2, dz), (.043, .018, .171), ink)
            thread([(dx-.057, -depth/2-.009, dz+.037),
                    (dx, -depth/2-.009, dz+.097),
                    (dx+.057, -depth/2-.009, dz+.037)], .021, ink, smooth=False)
        box((0, -depth/2, z*.378-.097), (.327, .018, .029), ink)
        with group((width/2, 0, 0), rz=90):
            box((0, 0, .75*z), (.202, .011, .048), '6e3a25')
            box((0, 0, .332*z), (.262, .016, .173), WHITE)
            for i in range(5):
                box(((i-2)*.042, -.01, .332*z), (.012+.01*(i%2), .011, .105), NAVY)


def moving_boxes():
    carton(-.311, .116, .694, .724, .744, 'dc935b', -5)
    carton(.398, -.169, .516, .566, .61, 'eda967', 8)
    plant(-.33, .131, .702, .71, 2, 'eef9fa')


def fitout(k):
    camera((360, 380), 120, (0, 0, .88))
    lighting()
    shadow_ground()
    (library, chiller, bench, audit_station, moving_boxes)[k]()
