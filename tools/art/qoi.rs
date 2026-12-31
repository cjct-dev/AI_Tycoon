use super::{Path, Sprite, fs, io};

/// Lossless 8-bit QOI for the binary's ARGB u32 sprite format. Use the
/// original decoder below to verify every emitted file, including alpha.
fn encode(w: usize, h: usize, pixels: &[u32]) -> Vec<u8> {
    assert_eq!(w * h, pixels.len());
    let mut out = Vec::with_capacity(w * h * 2);
    out.extend_from_slice(b"qoif");
    out.extend_from_slice(&(w as u32).to_be_bytes());
    out.extend_from_slice(&(h as u32).to_be_bytes());
    out.extend_from_slice(&[4, 0]);
    let mut previous = 0xff000000u32;
    let mut index = [0u32; 64];
    let mut run = 0u8;
    for &color in pixels {
        if previous == color {
            run += 1;
            if run == 62 {
                out.push(0xfd);
                run = 0;
            }
            continue;
        }
        if run != 0 {
            out.push(0xc0 | (run - 1));
            run = 0;
        }
        let [a, r, g, b] = color.to_be_bytes();
        let hash = (3 * r as usize + 5 * g as usize + 7 * b as usize + 11 * a as usize) % 64;
        if index[hash] == color {
            out.push(hash as u8);
        } else {
            index[hash] = color;
            let [pa, pr, pg, pb] = previous.to_be_bytes();
            if a != pa {
                out.extend_from_slice(&[255, r, g, b, a]);
            } else {
                let dr = r.wrapping_sub(pr);
                let dg = g.wrapping_sub(pg);
                let db = b.wrapping_sub(pb);
                let (x, y, z) = (dr.wrapping_add(2), dg.wrapping_add(2), db.wrapping_add(2));
                let (u, v, t) = (
                    dr.wrapping_sub(dg).wrapping_add(8),
                    db.wrapping_sub(dg).wrapping_add(8),
                    dg.wrapping_add(32),
                );
                if x < 4 && y < 4 && z < 4 {
                    out.push(0x40 | x << 4 | y << 2 | z);
                } else if t < 64 && u < 16 && v < 16 {
                    out.extend_from_slice(&[0x80 | t, u << 4 | v]);
                } else {
                    out.extend_from_slice(&[254, r, g, b]);
                }
            }
        }
        previous = color;
    }
    if run != 0 {
        out.push(0xc0 | (run - 1));
    }
    out.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 1]);
    out
}

pub(super) fn store(dir: &Path, name: &str, w: usize, h: usize, pixels: &[u32]) -> io::Result<()> {
    let bytes = encode(w, h, pixels);
    let test = Sprite::unpack(&bytes);
    assert_eq!((test.width, test.height), (w, h));
    assert!(test.pixels == pixels, "QOI integrity mismatch in {name}");
    fs::create_dir_all(dir)?;
    let dest = dir.join(format!("{name}.qoi"));
    println!("{} {w}x{h} {}", dest.display(), bytes.len());
    fs::write(dest, bytes)
}
