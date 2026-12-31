//! Bake each animation directly from a lossless render to the three
//! display sizes. Run via pack.py. Rebuilding one person needs their set.
#![allow(dead_code)]
#[path = "../../src/draw.rs"]
mod draw;
mod qoi;
#[path = "../../src/art/sprite.rs"]
mod sprite;
use sprite::Sprite;
use std::{env, fs, io, path::Path};

const WIDTHS: [usize; 3] = [188, 235, 297];
const TOLERANCE: i32 = 2;

/// Compare the visible difference against black and white. These bound
/// every background. Never let compression change hit testing at alpha 198.
/// In delta frames zero takes the keyframe pixel and one clears it.
fn patch(color: u32, reference: u32) -> u32 {
    if color == reference {
        return 0;
    }
    let a = (color >> 24) as i32;
    let b = (reference >> 24) as i32;
    if (a >= 198) == (b >= 198)
        && (a - b).abs() <= TOLERANCE
        && [0, 8, 16].into_iter().all(|shift| {
            let black =
                ((color >> shift) & 255) as i32 * a - ((reference >> shift) & 255) as i32 * b;
            let white = black + 255 * (b - a);
            black.abs().max(white.abs()) <= 255 * TOLERANCE
        })
    {
        0
    } else if color == 0 {
        1
    } else {
        color
    }
}

fn bake(dir: &Path, out: &Path, name: &str, base: Option<&[Sprite; 3]>) -> io::Result<[Sprite; 3]> {
    let frame = Sprite::unpack(&fs::read(dir.join(format!("{name}.qoi")))?).feather(name);
    let mut sizes = WIDTHS.map(|w| frame.clone().resized(w));
    for (i, view) in sizes.iter_mut().enumerate() {
        let (w, h) = (view.width, view.height);
        assert_eq!(h, (412 * w + 204) / 408);
        if let Some(keys) = base {
            for (px, &other) in view.pixels.iter_mut().zip(&keys[i].pixels) {
                *px = patch(*px, other);
            }
        }
        qoi::store(&out.join(w.to_string()), name, w, h, &view.pixels)?;
    }
    Ok(sizes)
}

fn main() -> io::Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let source = Path::new(&args[0]);
    let dest = Path::new(&args[1]).join("desks");
    if source.join("desk09.qoi").exists() {
        bake(source, &dest, "desk09", None)?;
    }
    for who in &args[2..] {
        let who = who.to_str().unwrap().parse::<usize>().unwrap();
        let prefix = if who < 8 {
            format!("desk{who}")
        } else {
            format!("desk{who}_")
        };
        for anchor in [0, 18] {
            let set = if anchor == 0 { 1..14 } else { 14..22 };
            let keys = bake(source, &dest, &format!("{prefix}{anchor}"), None)?;
            for pose in set.filter(|p| *p != 9 && *p != anchor) {
                bake(source, &dest, &format!("{prefix}{pose}"), Some(&keys))?;
            }
        }
    }
    Ok(())
}
