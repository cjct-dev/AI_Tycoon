"""Original Blender miniatures keyed by BRIEFS id, independent of play order.

From the project root, render and pack every miniature with
    blender -b --factory-startup --python-exit-code 1 -P tools/art/brief_icons.py --
Append one or more IDs after -- for a subset, e.g. 0 1 8. Add --preview
after -- for PNGs only. LAB_RENDER_DIR and LAB_SAMPLES override defaults.
The final QOI conversion uses ImageMagick, as in pack.py.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from studio import *
from symbols import AZURE, CRIMSON, MANGO, MIDNIGHT, PURPLE, RED, SKY, SUN, TURQUOISE, polygon

INDIGO = '463785'
MINT = '36e0b4'
PINK = 'ff627b'
GREEN = '6fd750'
LILAC = 'bc96ff'
FRONT = (90, 0, 0)


def plate(at, points, depth, color, edge=.035, tilt=0):
    """An extruded silhouette in the camera-facing XZ plane."""
    with group(at, ry=tilt):
        polygon(points, depth, color, edge)


def mark(points, y, radius, color):
    path = [(x, y, z) for x, z in points]
    thread(path, radius, color, False)
    for p in path:
        ball(p, radius, color)


def dot(at, radius, color, depth=.07):
    cyl(at, radius, depth, color, depth*.4, FRONT, n=40)


def inbox():
    with group((-.055, 0, .093), ry=-9):
        box((0, 0, 0), (1.736, .358, 1.234), AZURE, .143, segs=7)
        plate((0, -.168, .009), [(-.77, -.45), (.77, -.45), (.771, .365),
              (0, -.104), (-.77, .365)], .082, '61c3ff')
        plate((0, -.226, 0), [(-.795, .53), (.795, .53), (.795, .391),
              (.087, -.196), (-.047, -.205), (-.795, .364)], .12, WHITE, .05)
    with group((.574, -.394, -.345), ry=10):
        shield = [(0, .496), (-.477, .348), (-.409, -.115), (-.282, -.303),
                  (0, -.509), (.28, -.3), (.409, -.116), (.477, .351)]
        polygon(shield, .242, TEAL, .06)
        with group((0, -.118, .009), scale=.862):
            polygon(shield, .126, TURQUOISE, .047)
        mark([(-.203, .027), (-.061, -.095), (.196, .154)], -.2, .061, WHITE)


def demand():
    # A market trolley loaded with a fresh apple and a couple of groceries.
    for x in [-.346, .612]:
        dot((x, -.152, -.68), .175, MIDNIGHT, .148)
        dot((x, -.236, -.68), .082, SKY)
    box((.093, 0, -.484), (1.334, .332, .145), AZURE, .067)
    mark([(-.465, -.474), (-.731, .588), (-.931, .588)], .026, .083, MIDNIGHT)
    box((-.864, 0, .621), (.24, .425, .184), AZURE, .083)
    with group((.511, .068, .51), ry=12):
        box((0, 0, .0), (.379, .366, .632), TURQUOISE, .047)
        box((0, 0, .278), (.399, .39, .087), WHITE, .024)
        box((0, -.181, .076), (.2, .034, .14), MINT)
    for x in [-.28, -.049]:
        ball((x, -.018, .404), (.224, .238, .275), RED)
    pipe((-.194, -.014, .591), (-.133, -.022, .809), .038, WOOD)
    ball((-.327, -.023, .763), (.157, .082, .069), GREEN, (0, 21, 0))
    plate((.131, -.003, -.02), [(-.742, .371), (.746, .371), (.608, -.345),
          (-.591, -.345)], .604, MANGO, .071)
    box((.134, -.01, .318), (1.611, .681, .183), SUN, .071)
    for i in range(4):
        box((-.233+.249*i, -.31, -.036), (.107, .054, .345), 'be5222', .038)


def vision():
    # The lens singles out a small crack in a glazed ceramic vase.
    with group((-.292, .068, .026)):
        lathe((0, 0, 0), [(-.693, .385), (-.64, .445), (-.38, .582),
              (-.237, .591), (.025, .508), (.222, .324), (.315, .255),
              (.591, .277), (.65, .344), (.688, .333), (.688, .247),
              (.331, .224)], 'f47743', n=48)
        ring((0, 0, .633), .311, .065, MANGO)
        ring((0, 0, .265), .296, .042, SUN)
        ring((0, 0, -.54), .49, .049, MANGO)
        cyl((0, 0, .575), .243, .015, '984424')
    with group((.387, -.524, .163)):
        pipe((.205, 0, -.287), (.596, 0, -.798), .123, MIDNIGHT, .136, bevel_r=.049)
        pipe((.282, 0, -.387), (.374, 0, -.506), .131, SUN)
        dot((0, 0, 0), .474, AZURE, .229)
        dot((0, -.104, 0), .367, SKY, .109)
        ring((0, -.115, 0), .41, .044, MIDNIGHT, FRONT)
        mark([(-.082, .328), (.087, .086), (-.096, -.028), (.05, -.291)], -.179, .036, NAVY)
        mark([(-.096, -.028), (-.22, -.054), (-.28, -.14)], -.179, .033, NAVY)
        ball((-.207, -.167, .157), (.049, .019, .105), WHITE, (0, 35, 0))


def speech():
    with group((-.132, 0, -.008)):
        cyl((0, 0, -.8), .392, .135, INDIGO, .057)
        cyl((0, 0, -.554), .084, .456, MIDNIGHT)
        thread([(-.573, 0, .246), (-.57, 0, -.144), (-.375, 0, -.392),
                (0, 0, -.477), (.375, 0, -.392), (.57, 0, -.144),
                (.573, 0, .246)], .078, MANGO)
        box((0, 0, .307), (.859, .718, 1.225), PURPLE, .34, segs=9)
        for side in [-1, 1]:
            dot((side*.565, -.012, .209), .109, SUN, .208)
        for i, width in enumerate([.334, .531, .531, .336]):
            box((0, -.342, .116+i*.156), (width, .066, .075), INDIGO, .033)
    with group((.525, -.547, -.283), ry=-6):
        box((0, 0, .004), (.953, .251, .635), '299bd9', .117, segs=6)
        plate((0, 0, -.26), [(-.291, .12), (.105, .12), (-.271, -.212)],
              .213, '299bd9', .033)
        for i in range(2):
            box((-.041*i, -.133, .106-i*.182), (.632-.099*i, .055, .077), WHITE, .026)


def copilot():
    # A speaking bubble wears a call-centre headset.
    box((0, 0, -.09), (1.406, .735, 1.139), TURQUOISE, .298, segs=8)
    plate((-.147, 0, -.541), [(-.304, .161), (.284, .161), (-.312, -.4)],
          .39, TURQUOISE, .075)
    thread([(.791*cos(i*pi/16), .02, .005+.875*sin(i*pi/16)) for i in range(17)],
           .089, MIDNIGHT)
    for side in [-1, 1]:
        x = side*.763
        box((x, 0, -.074), (.263, .495, .668), MIDNIGHT, .126, segs=6)
        box((x+side*.087, 0, -.074), (.208, .513, .49), AZURE, .101)
        ball((side*.216, -.369, .03), (.072, .035, .125), WHITE)
    thread([(-.126, -.385, -.177), (0, -.394, -.244), (.119, -.391, -.177)],
           .036, MIDNIGHT)
    thread([(.783, -.132, -.282), (.702, -.344, -.427), (.379, -.455, -.467),
            (.218, -.463, -.467)], .041, MIDNIGHT)
    box((.171, -.482, -.455), (.289, .157, .155), SUN, .072, segs=6)


def code():
    with group(ry=-6):
        box((0, 0, 0), (1.831, .398, 1.517), AZURE, .172, segs=6)
        box((0, -.166, -.132), (1.671, .181, 1.066), '20325c', .087, segs=5)
        for i, color in enumerate([RED, SUN, MINT]):
            dot((-.583+i*.212, -.204, .551), .078, color)
        for side in [-1, 1]:
            x = side*.384
            mark([(x, .102), (x+side*.243, -.123), (x, -.351)], -.287, .075, MINT)
        mark([(-.127, -.479), (.124, .212)], -.287, .065, SUN)


def scene():
    with group((0, 0, -.193), ry=-5):
        box((0, 0, 0), (1.746, .304, 1.188), MIDNIGHT, .13, segs=6)
        box((0, -.142, -.05), (1.518, .117, .883), '47cafa', .056)
        dot((.347, -.212, .122), .171, SUN)
        plate((0, -.227, 0), [(-.74, -.321), (-.352, .229), (.12, -.387),
              (.12, -.45), (-.74, -.45)], .094, TEAL)
        plate((0, -.266, 0), [(-.674, -.431), (.214, -.018), (.729, -.33),
              (.729, -.448), (-.674, -.448)], .09, '79d85f')
        box((0, -.039, .456), (1.745, .335, .232), DARK, .041)
        for closed in [True, False]:
            with group((-.844, -.046, .464 if closed else .663), ry=0 if closed else -13):
                if not closed:
                    box((.848, 0, .0), (1.706, .331, .21), MIDNIGHT, .055)
                for i in range(4):
                    box((.207+i*.414, -.171, .0), (.201, .035, .209), WHITE, .011, (0, 26, 0))
        dot((-.735, -.215, .531), .112, MANGO)


def frontier():
    # A central router connected to three specialist modules.
    with group((.077, 0, 0), ry=12):
        modules = [(0, .655, PURPLE), (-.711, -.499, TURQUOISE), (.711, -.499, MANGO)]
        for i, (x, z, color) in enumerate(modules):
            ex, ez, _ = modules[(i+1) % 3]
            pipe((x, .085, z), (ex, .085, ez), .068, '91abfc')
            pipe((x, .025, z), (0, -.12, -.094), .098, MIDNIGHT)
            ball((x, .025, z), .274, color, n=36)
        with group((0, -.151, -.088)):
            hexagon = [(cos(i*pi/3), sin(i*pi/3)) for i in range(6)]
            with group(scale=.441):
                polygon(hexagon, .673, AZURE, .144)
            with group((0, -.127, 0), scale=.331):
                polygon(hexagon, .327, SKY, .113)
            dot((0, -.182, 0), .166, WHITE, .104)


def dispatch():
    # Three panels of a folded map. A short dotted path leads up to the pin.
    with group((-.054, .071, -.141), ry=6):
        for i, color in enumerate(['77d897', '40b897', '80d891']):
            s = 1 if i % 2 == 0 else -1
            x = (i-1)*.557
            plate((x, 0, 0), [(-.298, -.617-s*.085), (.298, -.617+s*.085),
                  (.298, .617+s*.085), (-.298, .617-s*.085)], .189, WHITE, .032)
            plate((x, -.087, 0), [(-.272, -.547-s*.085), (.272, -.547+s*.085),
                  (.272, .547+s*.085), (-.272, .547-s*.085)], .068, color, .021)
        mark([(-.759, -.138), (-.298, .19), (.289, .271), (.769, .406)], -.114, .072, SKY)
        dot((-.546, -.112, -.349), .13, SUN)
        for x, z in [(-.339, -.314), (-.247, -.139), (-.044, -.112), (.143, -.162)]:
            dot((x, -.143, z), .053, MIDNIGHT)
    with group((.408, -.186, .532), ry=7):
        plate((0, 0, -.214), [(-.427, .104), (.426, .104), (.036, -.528),
              (-.021, -.53)], .296, RED, .049)
        dot((0, 0, .012), .446, RED, .306)
        dot((0, -.148, .032), .224, WHITE, .077)
        dot((0, -.187, .032), .119, CRIMSON, .063)


def hybrid():
    # Two kinds of computing layer with a branched circuit on the top die.
    with group((0, 0, -.04), rz=-12, rx=17):
        for j, color in enumerate([AZURE, TURQUOISE, PURPLE]):
            z = -.384+j*.384
            box((0, 0, z), (1.349, 1.345, .223), color, .097, segs=5)
            if j < 2:
                box((0, 0, z+.178), (.981, .981, .196), MIDNIGHT, .047)
                for k in range(4):
                    with group(rz=k*90):
                        for x in [-.396, 0, .396]:
                            cyl((x, -.49, z+.199), .061, .196, SUN)
        box((0, 0, .509), (1., .989, .062), INDIGO, .03)
        for side in [-1, 1]:
            q = side*.292
            thread([(q, q, .569), (q, 0, .569), (-q, 0, .569)], .045, WHITE, False)
            cyl((q, q, .578), .112, .094, SUN, .028)
        cyl((0, 0, .595), .123, .112, MINT, .029)


def research_agent():
    # The client is Lighthouse. The lantern projects a warm guidance beam.
    plate((.369, .056, .426), [(-.317, .078), (.532, .276),
          (.532, -.229), (-.317, -.061)], .123, SUN, .047)
    with group((-.162, 0, 0)):
        for i in range(3):
            cyl((0, 0, -.558+i*.302), .445-i*.058, .326, RED if i != 1 else WHITE,
                .023, r2=.385-i*.058)
        cyl((0, 0, .224), .411, .137, MIDNIGHT, .05)
        cyl((0, 0, .451), .278, .392, mat('ffcb45', emit=.49), .047)
        for x in [-.222, .18]:
            cyl((x, -.144, .452), .039, .382, MIDNIGHT)
        cyl((0, 0, .719), .409, .243, RED, .032, r2=.114)
        ball((0, 0, .864), .091, MIDNIGHT)
        box((0, -.422, -.561), (.231, .136, .289), MIDNIGHT, .061)
    for j, color in enumerate([AZURE, SKY]):
        y = -.111-j*.211
        thread([(-.836, y, -.713), (-.529, y, -.777), (-.167, y, -.71),
                (.157, y, -.804), (.498, y, -.727), (.8, y, -.78)], .125-j*.043,
               color)


def recursive():
    # Two broad arrows following the same orbit around a small cog.
    def at(a, r):
        return r*cos(D(a)), r*sin(D(a))

    with group(rx=-7):
        for angle, color in [(0, PURPLE), (180, TURQUOISE)]:
            with group(ry=angle):
                end = 149
                arc = [17+i*(end-17)/22 for i in range(23)]
                points = [at(a, .88) for a in arc]
                points += [at(end, 1.055), at(end+32, .748), at(end, .423)]
                points += [at(a, .613) for a in reversed(arc)]
                polygon(points, .276, color, .037)
        with group((0, -.111, 0), ry=8):
            dot((0, 0, 0), .34, MANGO, .287)
            for i in range(8):
                with group(ry=i*45):
                    box((0, 0, .327), (.148, .239, .207), MANGO, .042)
            dot((0, -.121, 0), .235, SUN, .077)
            dot((0, -.157, 0), .131, MIDNIGHT, .09)


def general():
    # Paired lobes, one organic, one showing a neural circuit.
    with group(rz=9, rx=-7, scale=.97):
        box((0, .083, 0), (.477, .381, 1.086), INDIGO, .18, segs=6)
        for side, color in [(-1, PINK), (1, PURPLE)]:
            with group((side*.351, 0, 0)):
                box((0, 0, -.028), (.648, .754, 1.414), color, .248, segs=7)
                for x, y, z, radius in [
                    (-.018, 0, .625, .287), (.248, 0, .408, .31),
                    (.333, 0, .009, .32), (.254, 0, -.362, .282),
                    (.016, 0, -.594, .27),
                ]:
                    ball((x*side, y, z), (radius, radius*1.19, radius), color)
        for i, z in enumerate([.421, .047, -.342]):
            a = .306+i%2*.081
            thread([(-.129, -.371, z+.104), (-a, -.406, z+.097),
                    (-a-.078, -.424, z-.047), (-.578, -.343, z-.075)],
                   .071, 'ff90a3')
        for x, z in [(.278, .544), (.674, .104), (.284, -.517)]:
            mark([(.28, 0), (x, 0), (x, z)] if x>.4 else [(.28, 0), (x, z)],
                 -.398, .043, WHITE)
            dot((x, -.425, z), .102, MINT, .096)
        dot((.281, -.414, 0), .151, SKY, .113)


def superintelligence():
    # Solstice Council's many-pointed sun, inlaid with a stellar core.
    with group(rz=7, rx=-8):
        for i in range(12):
            with group(ry=i*30):
                plate((0, .02, .563), [(-.195, -.147), (0, .452 if i%2==0 else .337),
                      (.195, -.147)], .276, SUN if i%2==0 else MANGO, .053)
        dot((0, -.043, 0), .683, MANGO, .369)
        dot((0, -.217, 0), .597, INDIGO, .186)
        ring((0, -.265, 0), .588, .047, SUN, FRONT)
        ball((0, -.276, 0), (.443, .115, .443), PURPLE)
        star = [(0, .585), (.146, .146), (.499, 0), (.146, -.143),
                (0, -.555), (-.146, -.143), (-.499, 0), (-.146, .146)]
        plate((0, -.399, 0), star, .128, mat('fff4be', emit=.267), .041)


def voice():
    # A loudspeaker with two outward-moving pressure waves.
    with group((-.474, 0, 0)):
        box((-.147, 0, 0), (.523, .649, .746), MIDNIGHT, .151, segs=6)
        plate((.138, 0, 0), [(-.324, .335), (.384, .828), (.49, .828),
              (.49, -.828), (.385, -.828), (-.324, -.335)], .742, MANGO, .103)
        box((.52, 0, 0), (.189, .85, 1.711), SUN, .092, segs=6)
        ball((.618, 0, 0), (.105, .331, .684), MIDNIGHT)
    for i, color in enumerate([TURQUOISE, AZURE]):
        for j in [0, 1]:
            t = (-1+2*j)
            ball((.399+i*.25, 0, t*(.336+.282*i)), .082, color)
        thread([(.399+.25*i, 0, -.336-.282*i), (.517+.344*i, 0, 0),
                (.399+.25*i, 0, .336+.282*i)], .082, color)


def document():
    with group(ry=5):
        box((0, 0, 0), (1.295, .286, 1.644), '73baef', .121, segs=6)
        box((0, -.092, .022), (1.201, .2, 1.544), WHITE, .088)
        for i, width in enumerate([.473, .903, .797, .558]):
            box((-.43+width/2, -.21, [.484, .23, -.213, -.426][i]),
                (width, .056, .107), MIDNIGHT if not i else '6a80a9', .027)
        box((0, -.212, .017), (1.492, .086, .132),
            mat('00d9a9', emit=.29), .042)
    for s in [-1, 1]:
        for t in [-1, 1]:
            mark([(s*.528, t*.837), (s*.842, t*.837), (s*.842, t*.565)], -.003, .081, PURPLE)


def search():
    # A vector index with a matching point picked out by the lens.
    with group((-.282, .053, .091)):
        for i, shade in enumerate([AZURE, '497efb', '589bff']):
            z = -.476+.446*i
            cyl((0, 0, z), .663, .397, shade, .076, n=44)
            if i < 2:
                cyl((0, 0, z+.218), .538, .096, MIDNIGHT)
            dot((-.137, -.659, z), .075, MINT)
    with group((.403, -.625, .145)):
        pipe((.239, 0, -.243), (.712, 0, -.71), .129, INDIGO, bevel_r=.048)
        pipe((.305, 0, -.314), (.396, 0, -.404), .138, LILAC)
        dot((0, 0, 0), .465, PURPLE, .246)
        dot((0, -.119, 0), .361, MIDNIGHT, .122)
        for x, z in [(-.166, .128), (.146, -.101), (-.114, -.181)]:
            ball((x, -.188, z), .049, SKY)
        dot((.085, -.202, .106), .117, SUN, .082)


def image_studio():
    # A tiny sunset print, two glints of light and a chunky drawing pencil.
    with group((-.105, .031, -.071), ry=-8):
        box((0, 0, 0), (1.546, .352, 1.343), INDIGO, .12, segs=6)
        box((0, -.152, 0), (1.365, .165, 1.167), LILAC, .081)
        dot((-.309, -.264, .245), .198, SUN)
        plate((0, -.245, 0), [(-.673, -.269), (-.123, .118), (.372, -.337),
              (.555, -.397), (.555, -.54), (-.673, -.54)], .087, PINK)
        plate((0, -.291, 0), [(-.674, -.431), (.348, -.085), (.612, -.234),
              (.612, -.543), (-.674, -.543)], .095, PURPLE)
    with group((.65, -.442, -.071), ry=29):
        cyl((0, 0, -.044), .157, .984, SUN, .018, n=8)
        cyl((0, 0, .476), .16, .13, MIDNIGHT, .012)
        cyl((0, 0, .618), .151, .183, RED, .044)
        cyl((0, 0, -.653), .056, .244, 'ffe4b7', r2=.153)
        cyl((0, 0, -.803), .021, .116, DARK, r2=.071)
    for x, z, size in [(.197, .639, .288), (.55, .847, .149)]:
        with group((x, -.322, z), scale=size):
            polygon([(0, 1.), (.307, .307), (1., 0), (.307, -.307),
                    (0, -1.), (-.307, -.307), (-1., 0), (-.307, .307)], .407, SUN, .065)


JOBS = (
    inbox, demand, vision, speech, copilot, code, scene, frontier, dispatch,
    hybrid, research_agent, recursive, general, superintelligence, voice, document,
    search, image_studio,
)


def setup():
    lighting(.894)
    camera((160, 160), 75, (0, 0, 0), 17, 16)


if __name__ == "__main__":
    render_set("job", JOBS, setup)
