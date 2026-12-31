//! Short, deterministic illustrations of a model's input, intermediate
//! representation and result. No recordings, external images or model files.
mod audio;
mod generation;
mod vision;

use super::*;
use std::f32::consts::{PI, TAU};

const TEXT: Color = 0xf2f9ff;
const CORAL: Color = 0xff8b77;

pub(super) fn render(c: &mut Canvas, kind: usize, arch: usize, t: f32) {
    let draw = |c: &mut Canvas, p, t| match kind {
        2 => vision::inspect(c, arch, p),
        15 => vision::receipt(c, arch, p),
        3 => audio::captions(c, arch, p),
        14 => audio::voice(c, arch, p),
        6 => generation::narrator(c, arch, t, p),
        17 => generation::diffusion(c, arch, p),
        _ => (),
    };
    super::loop_frame(c, t, |c, t| draw(c, (t / 0.74).min(1.), t));
}

fn gradient(c: &mut Canvas, Rect(x, y, w, h): Rect, a: Color, b: Color) {
    for j in 0..h {
        c.rect(x, y + j, w, 1, mix(a, b, j * 256 / h));
    }
}

fn hash(x: i32, y: i32) -> u32 {
    let n = (x as u32)
        .wrapping_mul(0x737bbd)
        .wrapping_add((y as u32).wrapping_mul(0x51633e2d));
    (n ^ (n >> 13)).wrapping_mul(0x1b873593)
}

fn focus(c: &mut Canvas, Rect(x, y, w, h): Rect, col: Color) {
    for (cx, dx) in [(x, 1), (x + w, -1)] {
        for (cy, dy) in [(y, 1), (y + h, -1)] {
            c.stroke(cx, cy, cx + dx * 14, cy, 3, col);
            c.stroke(cx, cy, cx, cy + dy * 14, 3, col);
        }
    }
}

fn pulse(c: &mut Canvas, x: i32, y: i32, color: Color) {
    for (radius, a) in [(11, 24), (8, 48), (6, 80)] {
        c.glass(
            Rect(x - radius, y - radius, radius * 2, radius * 2),
            radius,
            color,
            a,
        );
    }
    c.oval(x, y, 4, 4, color);
    c.oval(x, y, 2, 2, PAPER);
}

fn arrow(c: &mut Canvas, start: i32, end: i32, y: i32, p: f32) {
    let x = start + ((end - start) as f32 * p.clamp(0., 1.)) as i32;
    c.rect(start, y, end - start, 2, 0x436487);
    c.rect(start, y, x - start, 2, SEA);
    for dy in [-6, 6] {
        c.stroke(
            end - 7,
            y + dy,
            end,
            y + 1,
            3,
            if p >= 1. { SEA } else { SOFT },
        );
    }
    if x > start && x < end {
        pulse(c, x, y, SEA);
    }
}

fn legend(c: &mut Canvas, x: i32, title: &str, detail: &str, color: Color) {
    c.center(x, 515, 5, title, color);
    c.center(x, 546, 2, detail, SOFT);
}

#[cfg(test)]
#[test]
fn perception_loops_fit_the_panel_and_show_a_result_in_reduced_motion() {
    let mut c = Canvas::new(W, H);
    let outside = 0x1000000; // The renderer outputs 24-bit color.
    let rect = Rect(202, 250, 1036, 324);
    for (kind, outcome) in [
        (2, "Crack detected"),
        (3, "nine."),
        (6, "crosses a lake."),
        (14, "Generated speech"),
        (15, "$18.40"),
        (17, "Product mockup"),
    ] {
        for arch in 0..3 {
            let mut first = Vec::new();
            for t in [0., 0.37, 0.78, 0.95, 1.] {
                c.buf.fill(outside);
                c.labels.clear();
                c.rect(rect.0, rect.1, rect.2, rect.3, INK);
                render(&mut c, kind, arch, t);
                if kind == 17 {
                    let steps: Vec<u8> = c
                        .labels
                        .iter()
                        .filter_map(|(_, s)| {
                            s.strip_prefix("Step ")?
                                .split_whitespace()
                                .next()?
                                .parse()
                                .ok()
                        })
                        .collect();
                    assert!(steps.len() == 3 && steps.is_sorted());
                }
                for (y, row) in c.buf.as_chunks::<{ W as usize }>().0.iter().enumerate() {
                    let (left, right) = if (250..574).contains(&y) {
                        (202, 1238)
                    } else {
                        (0, 0)
                    };
                    assert!(
                        row[..left]
                            .iter()
                            .chain(&row[right..])
                            .all(|&v| v == outside),
                        "Demo {kind} at {t} escaped its panel on row {y}"
                    );
                }
                if t == 0. {
                    first = c.buf.clone();
                }
                if t == 0.78 {
                    assert!(c.buf != first);
                    assert!(
                        c.labels.iter().any(|(r, s)| r.0 > W / 2 && s == outcome),
                        "Missing demo {kind} result"
                    );
                }
                if t == 1. {
                    assert!(c.buf == first, "Demo {kind} did not loop");
                }
            }
        }
    }
}
