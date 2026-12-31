//! Small illustrated examples. The chart, threshold, route, cosine scores
//! and test results come from the same numbers as their animated objects.
mod basics;
mod language;
mod routing;

use super::*;
use std::f32::consts::{PI, TAU};

const DEEP: Color = 0x0b1b32;
const PANEL_BLUE: Color = 0x1e3958;
const LINE: Color = 0x385777;
const SOFT: Color = 0xaec9e4;
const TEXT: Color = 0xf5faff;
const ICE: Color = 0x72c2fc;
const JADE: Color = 0x53e8c3;
const PEACH: Color = 0xff907a;
const MAUVE: Color = 0xc6a4ff;

pub(super) fn insight(kind: usize) -> &'static str {
    match kind {
        0 => {
            "Raising the cutoff saves this receipt. It can also let more junk through. The model's score stays the same."
        }
        1 => {
            "A boosted tree learns to correct earlier errors. Here two adjustments turn a baseline of 30 loaves into 36."
        }
        8 => {
            "A policy uses the current road conditions to choose a route. A shortcut can stop being useful when a road closes."
        }
        16 => {
            "An embedding represents meaning with numbers. Vectors pointing in similar directions can match different words."
        }
        4 => {
            "Each new token changes the next prediction. A likely continuation can still contradict the customer policy."
        }
        5 => {
            "Trying the exact price threshold exposes a bug that the examples just above and below it both miss."
        }
        _ => "",
    }
}

pub(super) fn render(c: &mut Canvas, kind: usize, arch: usize, t: f32) {
    let draw = |c: &mut Canvas, t| match kind {
        0 => basics::inbox(c, t),
        1 => basics::demand(c, t),
        8 => routing::dispatch(c, arch, t),
        16 => language::search(c, arch, t),
        4 => language::support(c, arch, t),
        5 => language::code(c, t),
        _ => (),
    };
    super::loop_frame(c, t, draw);
}

fn polar((x, y): Point, angle: f32, r: f32) -> Point {
    (
        x + (angle.cos() * r).round() as i32,
        y + (angle.sin() * r).round() as i32,
    )
}

fn line(c: &mut Canvas, a: Point, b: Point, w: i32, color: Color) {
    // Keep the software stroke's bounding box small for long diagonals.
    let n = 1 + (a.0 - b.0).abs().min((a.1 - b.1).abs()) / 14;
    let mut last = a;
    for i in 1..=n {
        let next = (a.0 + (b.0 - a.0) * i / n, a.1 + (b.1 - a.1) * i / n);
        c.stroke(last.0, last.1, next.0, next.1, w, color);
        last = next;
    }
}

fn slab(c: &mut Canvas, Rect(x, y, w, h): Rect, color: Color) {
    c.round(Rect(x, y + 5, w, h), 14, 0x09192d);
    c.round(Rect(x, y, w, h), 14, shade(color, PAPER, 0.13));
    c.round(Rect(x + 1, y + 2, w - 2, h - 3), 13, color);
}

fn glow(c: &mut Canvas, (x, y): Point, color: Color) {
    for (r, a) in [(12, 20), (8, 54), (5, 95)] {
        c.glass(Rect(x - r, y - r, r * 2, r * 2), r, color, a);
    }
    c.oval(x, y, 4, 4, color);
    c.oval(x, y, 2, 2, TEXT);
}

fn check(c: &mut Canvas, x: i32, y: i32, color: Color) {
    c.stroke(x - 6, y, x - 2, y + 4, 3, color);
    c.stroke(x - 2, y + 4, x + 6, y - 5, 3, color);
}

fn legend(c: &mut Canvas, x: i32, name: &str, detail: &str, color: Color) {
    c.center(x, 514, 5, name, color);
    c.center(x, 545, 2, detail, SOFT);
}

fn arrow(c: &mut Canvas, x0: i32, x1: i32, y: i32, p: f32) {
    let x = lerp(x0, x1, p);
    c.rect(x0, y - 1, x1 - x0, 2, LINE);
    let color = if p >= 1. { JADE } else { SOFT };
    c.rect(x0, y - 1, x - x0, 2, JADE);
    for dy in [-6, 6] {
        c.stroke(x1 - 7, y + dy, x1, y, 3, color);
    }
    if p > 0. && p < 1. {
        glow(c, (x, y), JADE)
    }
}
