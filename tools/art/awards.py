"""Model and bake the company showcase miniatures.

From the project root, bake at the same quality as the bundled miniatures with
    LAB_SAMPLES=36 blender -b --factory-startup --python-exit-code 1 -P tools/art/awards.py --
Pass IDs 0..7 after -- to render a subset. Add --preview for PNGs only.
LAB_RENDER_DIR and LAB_SAMPLES apply as in studio.py. Packing needs ImageMagick.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from studio import *
from symbols import AZURE, CRIMSON, MANGO, MIDNIGHT, PURPLE, RED, SKY, TURQUOISE, polygon

BRASS = mat("f19723", .29, .32)
HONEY = mat("ffcc30", .31, .22)
GILT = mat("ffe78a", .27, .32)
COPPER = mat("bd5710", .34, .28)
ENAMEL = mat("283762", .32)
VIOLET = mat("572fb5", .34)
MINT = mat("30ffbc", .49, emit=.22)
FACE = (90, 0, 0)


def relief(at, points, depth, color, edge=.025):
    with group(at):
        polygon(points, depth, color, edge)


def disk(at, radius, depth, color, edge=.018):
    cyl(at, radius, depth, color, edge, FACE, n=64)


def plinth():
    # Three lacquered steps with brass inlay and a riveted nameplate.
    cyl((0, 0, .057), .754, .114, DARK, .033, n=64)
    cyl((0, 0, .113), .747, .054, BRASS, .016, n=64)
    cyl((0, 0, .194), .697, .164, ENAMEL, .031, r2=.652, n=64)
    cyl((0, 0, .281), .685, .071, MIDNIGHT, .023, n=64)
    ring((0, 0, .28), .678, .023, HONEY)
    cyl((0, 0, .317), .593, .017, NAVY, n=64)
    with group(rz=17):
        box((0, -.677, .197), (.608, .069, .161), BRASS, .029)
        box((0, -.708, .197), (.556, .039, .117), HONEY, .018)
        for s in [-1, 1]:
            disk((s*.222, -.734, .197), .022, .018, COPPER)


def paid():
    # A minted coin on a graduated stack. The face leans back on the rim.
    with group(rz=1):
        for (x, y, r, count) in [(-.378, .049, .33, 5), (.296, .063, .368, 3)]:
            for i in range(count):
                z = .397+i*.148
                cyl((x, y, z), r, .141, BRASS, .024, n=48)
                cyl((x, y, z+.045), r+.005, .038, HONEY, .011, n=48)
                cyl((x, y, z+.067), r*.795, .026, HONEY, n=48)
    with group((.206, -.126, 1.323), rz=-6, rx=-15):
        disk((0, 0, 0), .607, .214, BRASS, .04)
        disk((0, -.106, 0), .537, .066, HONEY)
        ring((0, -.106, 0), .552, .046, GILT, FACE)
        ring((0, -.145, 0), .474, .016, BRASS, FACE)
        text((0, -.159, .035), "$", .892, COPPER, FACE, .031)


def opened():
    # A source listing springs from a box with four splayed flaps.
    with group(rz=-3):
        for side in [-1, 1]:
            box((side*.531, 0, .665), (.089, .833, .687), TEAL, .039)
            box((0, side*.377, .665), (1.144, .081, .687), TURQUOISE, .032)
            box((side*.731, 0, 1.067), (.492, .846, .079), "27e2ba", .031,
                (0, -side*18, 0))
            box((0, side*.542, .913), (1.155, .39, .071), "24ccae", .031,
                (-side*28, 0, 0))
        box((0, -.424, .601), (.224, .031, .539), HONEY)
        box((0, -.56, .942), (.224, .407, .048), HONEY, .018, (28, 0, 0))
    with group((0, .04, 1.443), rz=9, rx=-6, ry=-8):
        box((0, 0, 0), (1.193, .204, .934), AZURE, .101, segs=5)
        box((0, -.077, -.035), (1.095, .139, .77), ENAMEL, .067)
        for side in [-1, 1]:
            mark = [(side*.251, -.176, .123), (side*.4, -.176, -.034),
                    (side*.251, -.176, -.2)]
            thread(mark, .054, MINT, False)
            for p in mark:
                ball(p, .054, MINT)
        pipe((-.08, -.179, -.264), (.088, -.179, .181), .051, WHITE, bevel_r=.018)


def trained():
    # Bound books, a mortarboard, a braided cord and a gold tassel.
    for j, color in enumerate([CRIMSON, TURQUOISE]):
        with group((0, 0, .478+j*.29), rz=-7+j*22):
            box((0, 0, 0), (1.187, .846, .232), PAPER, .047)
            box((-.572, 0, 0), (.173, .941, .278), color, .077)
            for side in [-1, 1]:
                box((0, 0, side*.119), (1.274, .938, .066), color, .027)
            box((.287, -.44, .011), (.166, .058, .221), HONEY)
    with group((-.024, .016, 1.172), rz=7, rx=7):
        cyl((0, 0, 0), .467, .563, VIOLET, .062, r2=.568, n=48)
        ring((0, 0, -.173), .494, .035, PURPLE)
        box((0, 0, .291), (1.317, 1.317, .175), VIOLET, .073, (0, 0, -33), 6)
        box((0, 0, .365), (1.309, 1.309, .076), PURPLE, .033, (0, 0, -33))
        thread([(0, 0, .419), (.454, -.115, .438), (.75, -.171, .392),
                (.847, -.181, .289), (.867, -.182, -.008)], .039, HONEY)
        ball((0, 0, .411), (.111, .111, .065), HONEY)
        ball((.867, -.182, -.025), .087, HONEY)
        cyl((.867, -.182, -.185), .114, .285, HONEY, .028, r2=.047)
        ring((.867, -.182, -.073), .064, .02, BRASS)


def serving():
    # A miniature cloud perched on two running inference servers.
    for j in range(2):
        z = .5+j*.349
        box((0, 0, z), (1.34, .891, .336), AZURE if j else ENAMEL, .084, segs=5)
        box((0, -.424, z), (1.158, .122, .232), DARK, .053)
        disk((-.421, -.497, z), .077, .048, MINT)
        for i in range(4):
            box((-.045+i*.14, -.493, z), (.082, .043, .129), SKY, .013)
    with group((-.021, 0, 1.39), rz=9):
        cloud = mat("29b5ff", .36)
        box((0, 0, -.156), (1.249, .475, .475), cloud, .214, segs=8)
        for x, z, r in [(-.48, -.093, .317), (-.11, .132, .426), (.42, -.02, .353)]:
            ball((x, 0, z), (r, r*.827, r), cloud, n=40)
        relief((.018, -.318, .014), [(-.26, .049), (0, .323), (.26, .049),
               (.11, .049), (.11, -.261), (-.11, -.261), (-.11, .049)], .133, WHITE, .034)


def research():
    # The three orbits are inclined circles, each carrying an enamel bead.
    cyl((0, 0, .369), .307, .102, BRASS, .028, r2=.237)
    cyl((0, 0, .453), .163, .11, HONEY, .029)
    cyl((0, 0, .691), .076, .499, BRASS, .017, r2=.049)
    with group((0, .014, 1.147), rz=17, rx=-19):
        for angle, position, hue in [(0, 14, TURQUOISE), (60, -156, RED), (120, -21, HONEY)]:
            with group(ry=angle):
                def orbit(t):
                    return .816*cos(t), .751*sin(t), .318*sin(t)
                thread([orbit(i*pi/12) for i in range(24)], .039, AZURE, True, True)
                ball(orbit(D(position)), .143, hue, n=32)
        ball((0, 0, 0), .271, mat("fc5491", .275), n=44)


def race():
    # A red enamel rocket climbing out of a little plume of ceramic smoke.
    for x, y, z, r in [(-.379, -.026, .522, .257), (.122, -.028, .459, .198),
                        (-.144, -.262, .447, .203), (-.162, .174, .473, .213)]:
        ball((x, y, z), r, "c9ecff", n=32)
    with group((.004, 0, 1.224), rz=11, ry=29):
        lathe((0, 0, 0), [(-.919, .036), (-.807, .141), (-.694, .181),
              (-.596, .136), (-.54, .063)], MANGO, n=40)
        cyl((0, 0, -.576), .214, .162, ENAMEL, .025, r2=.172)
        for side in [-1, 1]:
            with group((0, .029, 0)):
                polygon([(side*x, z) for x, z in [(.165, -.48), (.243, -.486), (.52, -.649),
                         (.596, -.608), (.544, -.272), (.236, -.024)]], .191, AZURE, .047)
        lathe((0, 0, 0), [(-.551, .178), (-.507, .224), (-.324, .32), (-.063, .396),
              (.135, .398), (.305, .359), (.469, .302), (.648, .211),
              (.777, .119), (.843, .044), (.845, .015)], mat("ef363e", .31), n=48)
        ring((0, 0, -.433), .264, .038, HONEY)
        ring((0, 0, .456), .307, .037, PAPER)
        disk((0, -.37, .076), .248, .08, ENAMEL)
        disk((0, -.419, .076), .182, .046, SKY)
        ring((0, -.421, .076), .201, .032, WHITE, FACE)
        ball((-.051, -.444, .128), (.058, .021, .037), PAPER, (0, 24, 0))


def cup():
    # Handles curl behind the turned bowl and return to the stem.
    with group(rz=10):
        cyl((0, 0, .368), .397, .101, BRASS, .025)
        lathe((0, 0, 0), [(.415, .337), (.472, .331), (.532, .211),
              (.618, .118), (.785, .118), (.928, .274)], HONEY, n=48)
        ring((0, 0, .623), .144, .054, AZURE)
        for s in [-1, 1]:
            thread([(s*.459, .018, 1.526), (s*.846, .018, 1.527),
                    (s*.842, .018, 1.285), (s*.616, .018, 1.029),
                    (s*.271, .018, .941)], .074, BRASS)
        bowl = lathe((0, 0, 0), [(.826, .098), (.86, .242), (.932, .369), (1.091, .492),
                     (1.283, .558), (1.759, .632), (1.766, .554), (1.39, .489),
                     (1.236, .38), (1.15, .086)], HONEY, n=64)
        bowl.data.materials.append(BRASS)
        for face in bowl.data.polygons:
            if face.index >= 6*64:
                face.material_index = 1
        ring((0, 0, 1.742), .589, .062, BRASS)
        ring((0, 0, 1.654), .614, .018, GILT)
        with group((0, -.526, 1.337), rx=9):
            pts = [((-1)**i*.226+.664) for i in range(10)]
            with group(scale=.437):
                polygon([(-r*sin(i*pi/5), r*cos(i*pi/5)) for i, r in enumerate(pts)],
                        .466, GILT, .082)
            with group((0, -.055, 0), scale=.368):
                polygon([(-r*sin(i*pi/5), r*cos(i*pi/5)) for i, r in enumerate(pts)],
                        .398, AZURE, .084)


def crowned():
    # Two branches with paired embossed laurel leaves flank the royal seal.
    with group((0, 0, 1.207), rz=14, rx=-8):
        for s in [-1, 1]:
            def branch(t):
                return s*.848*sin(t), -.006, -.744*cos(t)
            thread([branch(.1+i*.179) for i in range(12)], .034, BRASS)
            for i in range(6):
                t = .307+i*.314
                with group(branch(t), ry=s*(pi/2-t)*180/pi):
                    for k in [-1, 1]:
                        lathe((s*k*.073, 0, .111),
                              [(-.166, .017), (-.084, .074), (-.024, .082),
                               (.051, .077), (.117, .047), (.193, .004)],
                              HONEY if k==1 else BRASS, (0, s*k*35, 0))
        disk((0, 0, 0), .654, .248, BRASS, .052)
        disk((0, -.109, 0), .565, .101, VIOLET, .049)
        ring((0, -.12, 0), .591, .046, HONEY, FACE)
        ring((0, -.159, 0), .479, .012, PURPLE, FACE)
        crown = [(-.278, -.156), (-.374, .211), (-.187, .075), (0, .314),
                 (.187, .075), (.374, .211), (.278, -.156)]
        relief((0, -.2, .016), crown, .134, HONEY, .032)
        for x, z in [(-.37, .229), (0, .356), (.37, .229)]:
            ball((x, -.214, z), .061, HONEY)
        box((0, -.222, -.214), (.601, .145, .096), HONEY, .041)
        relief((0, -.275, .024), [(0, .112), (.076, 0), (0, -.097), (-.076, 0)], .047, RED)
    cyl((0, 0, .361), .317, .093, BRASS, .029, r2=.234)
    cyl((0, 0, .5), .172, .222, HONEY, .029, r2=.118)


AWARDS = (paid, opened, trained, serving, research, race, cup, crowned)


def setup():
    lighting(.903)
    # Floor contact at (0.50, 0.86). No external shadows in the UI sprite.
    camera((192, 192), 82.5, (0, 0, .893), 20, 17)
    plinth()


if __name__ == "__main__":
    render_set("award", AWARDS, setup)
