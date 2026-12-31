//! Small projected animations for the server-room air handlers.
use super::*;
use std::{
    f32::consts::{SQRT_2, TAU},
    sync::OnceLock,
};

const FRAMES: usize = 20;
struct Dot {
    dx: i8,
    dy: i8,
    opacity: u8,
    tint: Color,
}
pub(super) struct Fan([Box<[Dot]>; FRAMES + 1]);

pub(super) fn rotor(office: usize, radius: f32) -> &'static Fan {
    static FANS: [OnceLock<Fan>; 2] = [const { OnceLock::new() }; 2];
    FANS[office - 1].get_or_init(|| Fan(std::array::from_fn(|i| frame(radius, i))))
}
impl Fan {
    pub(super) fn paint(&self, c: &mut Canvas, x: i32, y: i32, phase: f32, fault: bool) {
        let i = if fault {
            FRAMES
        } else {
            ((phase * FRAMES as f32) as usize) % FRAMES
        };
        for p in &self.0[i] {
            c.blend(
                x + i32::from(p.dx),
                y + i32::from(p.dy),
                p.tint,
                i32::from(p.opacity),
            );
        }
    }
}
// The blade, hub and outer ring dimensions follow tools/art/hardware.py.
// The 20 frames span one blade. The last frame lights the stopped rim.
fn frame(radius: f32, index: usize) -> Box<[Dot]> {
    let mut pixels = Vec::new();
    let extent = radius.ceil() as i8;
    for dy in -extent..=extent {
        for dx in -extent..=extent {
            let u = f32::from(dx) * SQRT_2 / radius;
            let v = (-f32::from(dy) / radius - FLOOR_Y * u) / 0.90996;
            let r = (u * u + v * v).sqrt();
            let (tint, opacity) = if index == FRAMES {
                (0xff9251, (0.114 - (r - 0.83).abs()) * radius * 192.)
            } else {
                let hub = ((u - 0.18).powi(2) + v * v).sqrt();
                if !(0.1..0.79).contains(&r) || hub <= 0.18 {
                    continue;
                }
                // Make seven vanes by evaluating cos and sin of 7 times
                // the polar angle, then rotate the result by one step.
                let harmonic = |x: f32| {
                    let u = x * x;
                    x * (((64. * u - 112.) * u + 56.) * u - 7.)
                };
                let (sine, cosine) =
                    (4.8 * (r - 0.5) - TAU * index as f32 / FRAMES as f32).sin_cos();
                let x7 = harmonic(u / r);
                let y7 = harmonic(v / r);
                let crest = x7 * cosine + y7 * sine;
                let gradient = x7 * sine - y7 * cosine;
                let weight = ((crest + 0.16) * 1.75).clamp(0., 1.);
                let shine = (94. + 77. * u + 53. * v - 27. * gradient).clamp(0., 255.) as i32;
                let color = mix(
                    0x0d2540,
                    mix(0x203a5c, 0x6da6c9, shine),
                    (240. * weight) as i32,
                );
                (color, (0.79 - r).min(hub - 0.18) * radius * 108.)
            };
            if opacity > 0. {
                pixels.push(Dot {
                    dx,
                    dy,
                    tint,
                    opacity: opacity as u8,
                });
            }
        }
    }
    pixels.into_boxed_slice()
}
