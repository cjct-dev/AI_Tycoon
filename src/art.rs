//! Read the original Blender sprites compiled into the executable.
//! No runtime asset IO, image codec libraries or platform-specific graphics.
use crate::draw::Canvas;
use std::{cell::RefCell, collections::HashMap};

static FILES: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/sprites.rs"));

mod sprite;
use sprite::Sprite;
/// Move the room straight into its lighting cache. Avoid a second large copy
/// in the sprite cache and strip opaque alpha for the software canvas.
pub fn background(name: &str) -> Canvas {
    let id = FILES
        .binary_search_by_key(&name, |s| s.0)
        .expect("Missing room background");
    let mut sprite = Sprite::unpack(FILES[id].1);
    for pixel in &mut sprite.pixels {
        *pixel &= 0xffffff;
    }
    let mut c = Canvas::new(0, 0);
    c.w = sprite.width as i32;
    c.h = sprite.height as i32;
    c.buf = sprite.pixels;
    c
}
/// Pixels for the native launcher's square, alpha-aware window icon.
pub fn window_icon() -> Vec<u32> {
    let id = FILES.binary_search_by_key(&"icon12", |row| row.0).unwrap();
    let icon = Sprite::unpack(FILES[id].1).resized(128);
    assert_eq!((icon.width, icon.height), (128, 128));
    icon.pixels
}

// A busy campaign can visit several offices and cycle through the whole
// applicant pool. Bound growth without evicting the active animation set.
const CACHE_BYTES: usize = 112 * 1024 * 1024;
#[derive(Default)]
struct Cache {
    sprites: HashMap<(usize, i32), (u64, Sprite)>,
    clock: u64,
    bytes: usize,
}
impl Cache {
    fn insert(&mut self, key: (usize, i32), sprite: Sprite) {
        let size = sprite.pixels.len() * 4;
        while self.bytes + size > CACHE_BYTES {
            let Some((&old, _)) = self.sprites.iter().min_by_key(|(_, v)| v.0) else {
                break;
            };
            self.bytes -= self.sprites.remove(&old).unwrap().1.pixels.len() * 4;
        }
        self.sprites.insert(key, (self.clock, sprite));
        self.bytes += size;
    }
    /// Desks are baked at each office's display size. Two poses are full
    /// keyframes per character. Every other pose borrows unchanged pixels.
    fn load(&mut self, id: usize, width: i32) -> Sprite {
        let (name, bytes) = FILES[id];
        let mut frame = Sprite::unpack(bytes);
        let Some((stem, size)) = name.split_once('@') else {
            return frame.feather(name).resized(width as usize);
        };
        assert_eq!(frame.width, width as usize);
        let suffix = stem.strip_prefix("desk").unwrap();
        let prefix = stem.len() - suffix.len() + suffix.find('_').map_or(1, |k| k + 1);
        let pose = stem[prefix..].parse::<u8>().expect("Invalid desk pose");
        if matches!(pose, 0 | 9 | 18) {
            return frame;
        }
        let anchor = if pose < 14 { 0 } else { 18 };
        let base = format!("{}{anchor}@{size}", &stem[..prefix]);
        let key = FILES.binary_search_by_key(&base.as_str(), |s| s.0).unwrap();
        let reference = self.sprite(key, width);
        assert_eq!(frame.height, reference.height);
        for (p, &b) in frame.pixels.iter_mut().zip(&reference.pixels) {
            *p = match *p {
                0 => b,
                1 => 0,
                x => x,
            };
        }
        frame
    }
    fn sprite(&mut self, id: usize, w: i32) -> &Sprite {
        self.clock += 1;
        let key = (id, w);
        if !self.sprites.contains_key(&key) {
            let image = self.load(id, w);
            self.insert(key, image);
        }
        let (stamp, image) = self.sprites.get_mut(&key).unwrap();
        *stamp = self.clock;
        image
    }
}
thread_local! {
    static CACHE:RefCell<Cache>=RefCell::new(Cache::default());
}

pub fn paint(c: &mut Canvas, name: &str, x: i32, y: i32, w: i32) {
    facing(c, name, x, y, w, false)
}
pub fn facing(c: &mut Canvas, name: &str, x: i32, y: i32, w: i32, flip: bool) {
    with_sprite(name, w, |s| s.blit(c, x, y, flip));
}

/// Direct overhead light in the loft is warm. On campus the blue glow from
/// the night skyline is stronger. Keep the alpha used for picking unchanged.
pub struct Ambient([[u32; 256]; 3]);

impl Ambient {
    pub fn dusk(amount: i32, cool: bool) -> Option<Self> {
        if amount == 0 {
            return None;
        }
        let tones = if cool {
            [(9, 201), (10, 218), (18, 233)]
        } else {
            [(10, 231), (8, 216), (16, 206)]
        };
        let mut colors = [[0; 256]; 3];
        for (lane, (bias, multiplier)) in tones.into_iter().enumerate() {
            for (input, output) in colors[lane].iter_mut().enumerate() {
                let n = input as i32;
                let night = bias + (n * multiplier + 128) / 256;
                let lerp = (n * (256 - amount) + night * amount + 128) / 256;
                *output = (lerp as u32) << (16 - 8 * lane);
            }
        }
        Some(Self(colors))
    }

    #[inline]
    fn color(&self, c: u32) -> u32 {
        let [_, r, g, b] = c.to_be_bytes();
        self.0[0][r as usize] | self.0[1][g as usize] | self.0[2][b as usize]
    }

    pub fn paint(&self, c: &mut Canvas, name: &str, x: i32, y: i32, w: i32, flip: bool) {
        with_sprite(name, w, |s| {
            s.blit_shaded(c, x, y, flip, |px| self.color(px))
        });
    }
}

/// Pick the same scaled, oriented pixels that the player sees. The translucent
/// contact shadow must leave the equipment behind a desk selectable.
pub fn hit(name: &str, x: i32, y: i32, w: i32, flip: bool, mouse: (i32, i32)) -> bool {
    let (dx, dy) = (mouse.0 - x, mouse.1 - y);
    if !(0..w).contains(&dx) || dy < 0 {
        return false;
    }
    with_sprite(name, w, |s| {
        let col = if flip { w - 1 - dx } else { dx } as usize;
        (dy as usize) < s.height && s.pixels[dy as usize * s.width + col] >> 24 >= 198
    })
    .unwrap_or(false)
}

fn with_sprite<T>(name: &str, w: i32, f: impl FnOnce(&Sprite) -> T) -> Option<T> {
    if w <= 0 {
        return None;
    }
    let id = FILES.binary_search_by_key(&name, |row| row.0).ok()?;
    CACHE.with_borrow_mut(|cache| Some(f(cache.sprite(id, w))))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mirrored_and_clipped_blits_match_per_pixel_alpha() {
        let image = Sprite {
            width: 61,
            height: 13,
            pixels: (0u32..61 * 13)
                .map(|i| {
                    let x = i % 61;
                    let alpha = if !(11..50).contains(&x) || i < 61 {
                        0
                    } else {
                        (i * 73) & 255
                    };
                    (alpha << 24) | (i.wrapping_mul(0x5d21e3) & 0xffffff)
                })
                .collect(),
        };
        for (x, y) in [
            (-65, 0),
            (-37, -2),
            (-8, 1),
            (0, 0),
            (5, 3),
            (62, 4),
            (81, 0),
        ] {
            for flip in [false, true] {
                for shaded in [false, true] {
                    let mut c = Canvas::new(79, 11);
                    c.buf.fill(0x7ac8ff01);
                    let mut expected = c.buf.clone();
                    let shade = |px| (px ^ 0xf01f77) & 0xffffff;
                    for (i, &px) in image.pixels.iter().enumerate() {
                        let dx = (i % image.width) as i32;
                        let sx = x + if flip {
                            image.width as i32 - 1 - dx
                        } else {
                            dx
                        };
                        let sy = y + (i / image.width) as i32;
                        if (0..c.w).contains(&sx) && (0..c.h).contains(&sy) {
                            let dst = &mut expected[(sy * c.w + sx) as usize];
                            let src = if shaded { shade(px) } else { px & 0xffffff };
                            *dst = match px >> 24 {
                                0 => *dst,
                                255 => src,
                                alpha => crate::draw::mix(*dst, src, alpha as i32),
                            };
                        }
                    }
                    if shaded {
                        image.blit_shaded(&mut c, x, y, flip, shade);
                    } else {
                        image.blit(&mut c, x, y, flip);
                    }
                    assert!(
                        c.buf == expected,
                        "offset ({x}, {y}), flip {flip}, shaded {shaded}"
                    );
                }
            }
        }
    }

    /// Optional verification against conventional lossless QOI originals.
    #[test]
    #[ignore]
    fn verify_frame_deltas() {
        let Ok(root) = std::env::var("FRONTIER_DESK_REFERENCE") else {
            return;
        };
        let mut cache = Cache::default();
        let mut max = 0;
        let mut count = 0;
        let mut squares = 0u64;
        let mut channels = 0u64;
        for (id, &(name, _)) in FILES.iter().enumerate() {
            if !name.starts_with("desk") {
                continue;
            }
            let (stem, width) = name.split_once('@').unwrap();
            let w = width.parse().unwrap();
            let raw = std::fs::read(format!("{root}/{stem}.qoi")).expect("Missing original pose");
            let expected = Sprite::unpack(&raw).feather(stem).resized(w);
            let actual = cache.load(id, w as i32);
            assert_eq!(
                (actual.width, actual.height),
                (expected.width, expected.height)
            );
            for (&a, &b) in actual.pixels.iter().zip(&expected.pixels) {
                assert_eq!(
                    a >> 24 >= 198,
                    b >> 24 >= 198,
                    "Opacity threshold changed in {name}"
                );
                for bg in [0, 0xffffff] {
                    let visible = |px| crate::draw::mix(bg, px, (px >> 24) as i32);
                    for (left, right) in visible(a).to_be_bytes()[1..]
                        .iter()
                        .zip(&visible(b).to_be_bytes()[1..])
                    {
                        let diff = left.abs_diff(*right);
                        max = max.max(diff);
                        squares += u64::from(diff).pow(2);
                        channels += 1;
                    }
                }
            }
            count += 1;
        }
        let rms = (squares as f64 / channels as f64).sqrt();
        println!("{count} poses, max error {max}, RMS {rms:.4}/255");
        assert_eq!(count, 3 * (21 * frontier_lab::catalog::NAMES.len() + 1));
        assert!(rms < 1. && max <= 4);
    }
    #[test]
    fn all_recruits_have_portraits_and_complete_animation_sets() {
        let required = |name: &str, w: u32, h: u32| {
            let id = FILES
                .binary_search_by_key(&name, |a| a.0)
                .unwrap_or_else(|_| panic!("Missing {name}"));
            let data = FILES[id].1;
            assert_eq!(&data[..4], b"qoif");
            assert_eq!(&data[4..8], &w.to_be_bytes(), "{name}");
            assert_eq!(&data[8..12], &h.to_be_bytes(), "{name}");
        };
        for w in [188, 235, 297] {
            let h = (412 * w + 204) / 408;
            required(&format!("desk09@{w}"), w, h);
            for person in 0..frontier_lab::catalog::NAMES.len() {
                required(&format!("portrait{person}"), 256, 256);
                let sep = if person >= 8 { "_" } else { "" };
                for pose in (0..=8).chain(10..=21) {
                    required(&format!("desk{person}{sep}{pose}@{w}"), w, h);
                }
            }
        }
    }

    #[test]
    fn qoi_opcode_boundaries_preserve_channels_and_repeat_counts() {
        fn row(expected: &[u32], stream: &[u8]) {
            let mut bytes = b"qoif".to_vec();
            bytes.extend_from_slice(&(expected.len() as u32).to_be_bytes());
            bytes.extend_from_slice(&[0, 0, 0, 1, 4, 0]);
            bytes.extend_from_slice(stream);
            bytes.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 1]);
            let sprite = Sprite::unpack(&bytes);
            assert_eq!((sprite.width, sprite.height), (expected.len(), 1));
            assert_eq!(sprite.pixels, expected);
        }
        row(
            &[
                0xff000000, 0xfe0002ff, 0xfefe00fd, 0xfeff01fe, 0xfed7e1d6, 0xfefd00fc, 0xfeaabbcc,
                0xfe0002ff,
            ],
            &[
                0xc0, // One opaque black pixel.
                0xff, 0, 2, 255, 254, // RGBA, hash slot 45.
                0x40, 0x7f, // DIFF min and max, with wrap.
                0x80, 0, 0xbf, 0xff, // LUMA min and max.
                0xfe, 0xaa, 0xbb, 0xcc, // RGB retains alpha.
                45,   // Recover all four channels.
            ],
        );
        row(&[0xff000000; 62], &[0xfd]);
        row(&[0xff010203], &[0xfe, 1, 2, 3]);
        row(&[0xff00ff01], &[0x67]); // Independent green and blue deltas.
        row(&[0xfff80007], &[0xa0, 0x0f]); // Signed red and blue residuals.
        row(
            &[0, 0x00150000, 0, 0x00150000],
            &[0xff, 0, 0, 0, 0, 0xff, 21, 0, 0, 0, 0, 63],
        );
    }

    #[test]
    fn decode_and_scale() {
        let (_, d) = FILES.iter().find(|r| r.0 == "portrait0").unwrap();
        let s = Sprite::unpack(d).resized(64);
        assert_eq!((s.width, s.height), (64, 64));
        assert_eq!(s.pixels[0], 0);
        assert_eq!(s.pixels[32 * 64 + 32] >> 24, 255);
    }

    #[test]
    fn picking_follows_rendered_silhouettes_and_ignores_shadows() {
        // An opaque pixel hides both backgrounds. Shadows still let most of
        // the background through. Check both orientations against the blit.
        for (name, w) in [("desk05@188", 188), ("gpu3", 166), ("add0", 166)] {
            for flip in [false, true] {
                let mut dark = Canvas::new(220, 222);
                let mut light = Canvas::new(220, 222);
                light.buf.fill(0xffffff);
                for c in [&mut dark, &mut light] {
                    facing(c, name, 13, 9, w, flip);
                }
                let (mut solid, mut shadow) = (0, 0);
                for (i, (&b, &a)) in light.buf.iter().zip(&dark.buf).enumerate() {
                    let point = (i as i32 % light.w, i as i32 / light.w);
                    let selected = hit(name, 13, 9, w, flip, point);
                    let through = (b & 255) - (a & 255);
                    if through <= 15 {
                        assert!(selected, "{name} missed at {point:?}");
                        solid += 1;
                    } else if through >= 128 {
                        assert!(!selected, "{name} shadow picked at {point:?}");
                        shadow += usize::from(through < 255);
                    }
                }
                assert!(solid > 1_000 && shadow > 100);
            }
        }
    }
}
