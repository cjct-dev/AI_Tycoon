use super::*;

// The photo, feature response and enlarged inspection share this fault line.
const FAULT: &[(i32, i32)] = &[
    (44, 0),
    (42, 13),
    (52, 21),
    (46, 32),
    (56, 41),
    (48, 49),
    (47, 56),
    (36, 65),
    (46, 71),
    (46, 79),
    (59, 87),
    (62, 99),
];

fn tile(c: &mut Canvas, x: i32, y: i32, size: i32, cracked: bool, reveal: f32) {
    let base = 0x8bd3cc;
    c.round(Rect(x, y + 4, size, size), 7, 0x385d6b);
    c.round(Rect(x, y, size, size), 6, 0xdcf9e6);
    gradient(
        c,
        Rect(x + 2, y + 3, size - 4, size - 5),
        0xabe1d4,
        0x54a8ac,
    );
    // A finely speckled glaze with a broad diagonal reflection.
    for j in 3..size - 2 {
        let left = x + 2 + ((size - j) / 2);
        c.tint(Rect(left, y + j, size / 6, 1), PAPER, 26);
        for k in 0..size / 6 {
            let bits = hash(k + x, j + y);
            c.blend(
                x + 4 + (bits % (size - 8) as u32) as i32,
                y + j,
                if bits & 128 == 0 { base } else { 0x206583 },
                22 + (bits >> 27) as i32,
            );
        }
    }
    if !cracked {
        return;
    }
    let branch = [(47, 56), (62, 57), (67, 63), (75, 63)];
    for line in [FAULT, &branch] {
        for pair in line.windows(2) {
            let pos = |(a, b)| (x + a * size / 100, y + b * size / 100);
            let (u, v) = pos(pair[0]);
            let (r, s) = pos(pair[1]);
            let hot = ease(pair[0].1 as f32 / 110., pair[1].1 as f32 / 100., reveal);
            if hot > 0. {
                c.stroke(u, v, r, s, 9, shade(base, 0xffb064, hot));
            }
            c.stroke(u + 1, v, r + 1, s, 3, 0xd1eee1);
            c.stroke(
                u,
                v,
                r,
                s,
                if size > 150 { 3 } else { 2 },
                shade(0x143949, 0xaa3628, hot),
            );
        }
    }
}

pub(super) fn inspect(c: &mut Canvas, arch: usize, p: f32) {
    c.round(Rect(216, 265, 326, 232), 14, 0x091b2e);
    let scan = ease(0., 0.48, p);
    for j in 0..2 {
        for i in 0..3 {
            tile(c, 229 + 102 * i, 278 + 103 * j, 96, i == 2 && j == 0, 0.);
        }
    }
    let sx = 223 + (310. * scan) as i32;
    if p < 0.48 {
        for i in 1..=25 {
            if sx - i > 222 {
                c.tint(Rect(sx - i, 274, 1, 211), SEA, 86 - 3 * i);
            }
        }
        c.rect(sx, 273, 3, 214, PAPER);
        pulse(c, sx + 1, 275, SEA);
    }
    focus(
        c,
        Rect(429, 274, 104, 105),
        shade(0x658f9d, AMBER, ease(0.28, 0.44, p)),
    );
    arrow(c, 557, 610, 380, ease(0.31, 0.53, p));

    let n = if arch == 1 { 10 } else { 14 };
    let cell = 210 / n;
    let sweep = ease(0.4, 0.79, p);
    c.round(Rect(622, 266, 228, 228), 13, 0x071b32);
    for row in 0..n {
        for col in 0..n {
            let (x, y) = (100 * col / n + 3, 100 * row / n + 3);
            let d = FAULT
                .windows(2)
                .find(|pair| pair[1].1 >= y)
                .map_or(100., |pair| {
                    let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
                    (x - x0 - (x1 - x0) * (y - y0) / (y1 - y0)).abs() as f32
                });
            let branch = ((y - 59).abs() + (x - x.clamp(47, 73)).abs()) as f32;
            let heat =
                (1. - d.min(branch) / 13.).max(0.) * ease(y as f32 / 130., y as f32 / 100., sweep);
            let tile = mix(0x133152, 0x246080, (hash(x, y) >> 25) as i32);
            let tint = shade(
                shade(tile, 0xef7556, heat * 1.7),
                0xffdf74,
                (heat - 0.5) * 2.,
            );
            c.round(
                Rect(631 + col * cell, 275 + row * cell, cell - 2, cell - 2),
                3,
                tint,
            );
        }
    }
    if sweep > 0. && sweep < 1. {
        let size = if arch == 2 { 210 } else { 3 * cell };
        focus(
            c,
            Rect(
                735 - size / 2,
                275 + ((210 - size) as f32 * sweep) as i32,
                size,
                size,
            ),
            TEXT,
        );
    }
    arrow(c, 865, 928, 380, ease(0.62, 0.8, p));
    let found = ease(0.72, 0.98, p);
    tile(c, 968, 275, 204, true, found);
    focus(c, Rect(960, 267, 220, 224), shade(0x436487, CORAL, found));
    legend(c, 379, "Factory camera", "Scan the tile surface", TEXT);
    legend(
        c,
        736,
        ["Edge response", "Compact feature map", "Patch attention"][arch.min(2)],
        "Bright cells mark strong edges",
        AMBER,
    );
    legend(
        c,
        1070,
        if found > 0.4 {
            "Crack detected"
        } else {
            "Inspecting tile"
        },
        if found > 0.4 {
            "Flag for manual review"
        } else {
            "Check the highlighted area"
        },
        shade(TEXT, CORAL, found),
    );
}

pub(super) fn receipt(c: &mut Canvas, arch: usize, p: f32) {
    let paper = 0xfff6de;
    c.round(Rect(250, 266, 310, 242), 10, 0x0a1a31);
    c.round(Rect(242, 258, 310, 232), 8, paper);
    for x in (242..552).step_by(10) {
        for y in 0..6 {
            c.rect(x + y, 488 + y, 10 - y * 2, 1, paper)
        }
    }
    c.text(264, 271, 5, "River Market", NAVY);
    c.text(264, 309, 2, "18 May 2026", MUTED);
    for y in [342, 407] {
        for x in (265..526).step_by(9) {
            c.rect(x, y, 5, 1, 0x9ba8ad);
        }
    }
    for (y, name, amount) in [(350, "2  Journals", "$15.00"), (376, "1  Map", "$3.40")] {
        c.text(265, y, 2, name, NAVY);
        c.right(528, y, 2, amount, NAVY);
    }
    c.text(265, 417, 4, "Total", NAVY);
    c.right(528, 415, 5, "$18.40", NAVY);
    for i in 0..70 {
        c.rect(292 + 3 * i, 457, 1 + (hash(i, 1) % 3) as i32, 19, MUTED);
    }
    if arch == 2 {
        c.rect(422, 344, 1, 101, 0xaab2b6);
        c.rect(263, 372, 268, 1, 0xaab2b6);
    }
    let scan = 266 + (216. * ease(0., 0.84, p)) as i32;
    if p < 0.84 {
        c.tint(Rect(245, scan - 7, 305, 15), 0x19beed, 80);
        c.rect(233, scan, 328, 2, 0x2de8ed);
        pulse(c, 556, scan, SEA);
    }
    for (i, (rect, col, key, value, badge)) in [
        (Rect(256, 267, 158, 34), SEA, "Store", "River Market", "Aa"),
        (Rect(256, 304, 117, 29), VIOLET, "Date", "18 May 2026", "18"),
        (Rect(430, 411, 108, 35), AMBER, "Total", "$18.40", "$"),
    ]
    .into_iter()
    .enumerate()
    {
        let row = 258 + i as i32 * 84;
        let Rect(x, y, w, h) = if arch == 1 {
            Rect(256, rect.1, 282, rect.3)
        } else {
            rect
        };
        let src = y + h / 2;
        let dst = row + 35;
        let offset = [0.14, 0.27, 0.60][i];
        let light = ease(offset, offset + 0.28, p);
        if light > 0. {
            c.glass(Rect(x, y, w, h), 5, col, (59. * light) as i32);
            focus(c, Rect(x, y, w, h), shade(paper, mix(col, INK, 94), light));
        }
        // The leader starts on the matching word and ends at the same field.
        let wire = |u: f32| {
            (
                564 + (268. * u) as i32,
                src + ((dst - src) as f32 * ease(0., 1., u)).round() as i32,
            )
        };
        let line = shade(0x385676, col, light);
        c.rect(
            x + w + 3,
            src,
            564 - x - w - 3,
            2,
            shade(0xc7c7b9, col, light),
        );
        for j in 0..34 {
            let (ax, ay) = wire(j as f32 / 34.);
            let (bx, by) = wire((j + 1) as f32 / 34.);
            c.stroke(
                ax,
                ay,
                bx,
                by,
                2,
                if j as f32 / 34. < light {
                    line
                } else {
                    0x385676
                },
            );
        }
        let (cx, cy) = wire(0.5);
        c.oval(cx, cy, 24, 24, line);
        c.oval(cx, cy, 22, 22, 0x213a59);
        c.center(cx, cy - 13, 5, badge, shade(SOFT, col, light));
        if light > 0. && light < 1. {
            let (u, v) = wire(light);
            pulse(c, u, v, col)
        }
        c.round(
            Rect(832, row, 365, 71),
            14,
            shade(0x1e3754, 0x244561, light),
        );
        c.round(Rect(832, row + 10, 5, 51), 2, line);
        c.text(858, row + 8, 2, key, shade(SOFT, col, light));
        let arrival = ease(0.72, 1., light);
        if arrival > 0. {
            c.text(858, row + 30, 6, value, shade(0x244561, TEXT, arrival));
            c.stroke(1147, dst, 1154, dst + 7, 3, line);
            c.stroke(1154, dst + 7, 1167, dst - 9, 3, line);
        } else {
            c.round(Rect(858, row + 40, 124, 7), 3, 0x34516e);
        }
    }
    c.center(397, 528, 4, "Scanned receipt", TEXT);
    c.center(
        698,
        528,
        4,
        ["Match positions", "Read each line", "Trace table cells"][arch.min(2)],
        SOFT,
    );
    c.center(1014, 528, 4, "Extracted fields", SEA);
}
