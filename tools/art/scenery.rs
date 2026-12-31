//! Offline background compositor. Launch through pack.py from the project root.
//! The sprites remain independent of the room lighting and movable props.
#![allow(dead_code)]
#[path = "../../src/draw.rs"]
mod draw;
#[path = "../../src/art/sprite.rs"]
mod sprite;
use draw::*;
use sprite::Sprite;
use std::{env, fs, io, path::Path};

const CENTER: (i32, i32) = (515, 484);
mod qoi;
use qoi::store;
fn surface(dir: &Path, name: &str, c: &draw::Canvas) -> io::Result<()> {
    let pixels = c.buf.iter().map(|rgb| rgb | 0xff000000).collect::<Vec<_>>();
    store(dir, name, c.w as usize, c.h as usize, &pixels)
}
fn blur(c: &mut Canvas) {
    let mut work = vec![0; c.buf.len()];
    for (w, h) in [(W, H), (H, W)] {
        for j in 0..h {
            let row = &c.buf[(j * w) as usize..][..w as usize];
            let radius = 3;
            let sample = |i: i32| {
                let col = row[i.clamp(0, w - 1) as usize];
                (col as u64 & 0xff0000) << 16 | (col as u64 & 0xff00) << 8 | (col as u64 & 255)
            };
            let mut sum = (0..=radius * 2).map(|i| sample(i - radius)).sum::<u64>();
            for k in 0..w {
                let field = |offset| ((sum >> offset) & 65535u64) / 7u64;
                work[(k * h + j) as usize] = (field(32) << 16 | field(16) << 8 | field(0)) as u32;
                sum += sample(k + radius + 1);
                sum -= sample(k - radius);
            }
        }
        std::mem::swap(&mut c.buf, &mut work);
    }
}
fn city(dusk: bool, image: Sprite) -> Canvas {
    let mut c = Canvas::new(W, H);
    c.buf.fill(0xade0ec);
    image.resized(W as usize).blit(&mut c, 0, 0, false);
    blur(&mut c);
    blur(&mut c);
    for y in 0..H {
        if dusk {
            let tint = mix(0x635a9e, 0x243e70, y * 240 / H);
            c.tint(Rect(0, y, W, 1), tint, 84 - 58 * y / H);
        } else {
            let tint = mix(0xc9e8ff, 0x8eb3df, y * 160 / H);
            c.tint(Rect(0, y, W, 1), tint, 154 - 90 * y / H);
        }
    }
    c
}

fn main() -> io::Result<()> {
    let folder = env::args_os().nth(1).expect("Missing render directory");
    let output = env::args_os().nth(2).expect("Missing output directory");
    let base = Path::new(&output);
    let read = |stem: &str| {
        fs::read(Path::new(&folder).join(format!("{stem}.qoi"))).map(|bytes| Sprite::unpack(&bytes))
    };
    for dusk in [false, true] {
        let suffix = if dusk { "Dusk" } else { "" };
        let mut bg = city(dusk, read(&format!("city{suffix}"))?);
        // Soft contact shadow below the beveled platform.
        for y in 250..790 {
            for x in 0..1060 {
                let d = ((x - CENTER.0).abs() as f32 * 0.415 + (y - CENTER.1 - 48).abs() as f32
                    - 197.)
                    / 51.;
                if d < 1. {
                    bg.blend(x, y, 0x203965, (131. * (1. - d.max(0.)).powi(2)) as i32)
                }
            }
        }

        for office in [0, 1, 2, 4, 5] {
            let prefix = if office >= 3 { "Data" } else { "" };
            let key = format!("{prefix}{suffix}{}", office % 3);
            let name = format!("room{key}");
            let room = read(&name)?;
            let widths: &[usize] = match (office, dusk) {
                (0..=2, _) => &[297],
                (4, false) => &[416, 565],
                (5, false) => &[416],
                _ => &[],
            };
            for &w in widths {
                let small = room.clone().resized(w);
                store(
                    base,
                    &format!("{name}_{w}"),
                    small.width,
                    small.height,
                    &small.pixels,
                )?;
            }
            let mut stage = Canvas::new(W, H);
            stage.buf.copy_from_slice(&bg.buf);
            room.resized(1060)
                .blit(&mut stage, CENTER.0 - 530, CENTER.1 - 408, false);
            surface(base, &format!("stage{key}"), &stage)?;
        }
    }
    Ok(())
}
