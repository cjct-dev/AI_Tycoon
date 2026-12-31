//! Shared between the game and the offline Blender scenery packer.
use crate::draw::Canvas;
#[derive(Clone)]
pub struct Sprite {
    pub width: usize,
    pub height: usize,
    pub(crate) pixels: Vec<u32>,
}
impl Sprite {
    /// QOI decoding for trusted, bundled images with the standard 8-byte end marker.
    pub(crate) fn unpack(data: &[u8]) -> Self {
        assert_eq!(&data[0..4], b"qoif");
        let width = u32::from_be_bytes(data[4..8].try_into().unwrap()) as usize;
        let height = u32::from_be_bytes(data[8..12].try_into().unwrap()) as usize;
        let mut pixels = vec![0; width * height];
        let mut output = &mut pixels[..];
        let mut index = [0u64; 64];
        let mut pos = 14;

        // One byte per 16-bit lane, ordered A G R B. Carries from a color
        // delta fit in that lane. The mask then wraps each channel to u8.
        // Folding at bit 24 gives the canvas's A R G B pixel in one step.
        const CHANNELS: u64 = 0x00ff_00ff_00ff_00ff;
        const ALPHA: u64 = 255 << 48;
        const DELTA: [u64; 256] = {
            let mut table = [0; 256];
            let mut op = 64;
            while op < 192 {
                // Bias negative deltas by 256. LUMA adds its two nibbles below.
                let (r, g, b) = if op < 128 {
                    (254 + ((op >> 4) & 3), 254 + ((op >> 2) & 3), 254 + (op & 3))
                } else {
                    let g = 224 + (op & 63);
                    (g - 8, g, g - 8)
                };
                table[op as usize] = (g << 32) | (r << 16) | b;
                op += 1;
            }
            table
        };

        let mut px = ALPHA;
        while !output.is_empty() {
            let op = data[pos];
            pos += 1;
            let mut count = 1;
            if op < 192 {
                // The QOI end marker pads the last opcode. Only LUMA consumes
                // this lookahead, so DIFF and LUMA share one arithmetic path.
                let luma = op >> 7;
                let extra = data[pos] & 0u8.wrapping_sub(luma);
                pos += luma as usize;
                let rb = ((extra as u64 >> 4) << 16) | (extra as u64 & 15);
                let updated = (px + DELTA[op as usize] + rb) & CHANNELS;
                px = if op < 64 { index[op as usize] } else { updated };
            } else if op >= 254 {
                let rgba = u32::from_be_bytes(data[pos..pos + 4].try_into().unwrap());
                let raw = u64::from(rgba.rotate_right(8));
                let channels = (raw | (raw << 24)) & CHANNELS;
                px = if op == 254 {
                    (px & ALPHA) | (channels & !ALPHA)
                } else {
                    channels
                };
                pos += 3 + usize::from(op & 1);
            } else {
                count += (op & 63) as usize;
            }
            // The top lane collects 7*B + 3*R + 5*G + 11*A, the QOI hash.
            const WEIGHTS: u64 = (7 << 48) | (3 << 32) | (5 << 16) | 11;
            let slot = (px.wrapping_mul(WEIGHTS) >> 48) as usize % 64;
            index[slot] = px;
            let color = (px | (px >> 24)) as u32;
            let (run, rest) = output.split_at_mut(count);
            if count == 1 {
                run[0] = color;
            } else {
                run.fill(color);
            }
            output = rest;
        }
        Self {
            width,
            height,
            pixels,
        }
    }

    // Contact shadows from the studio floor extend to the border of a
    // sprite. Feather their penumbra before compositing adjacent desks.
    pub(crate) fn feather(mut self, name: &str) -> Self {
        if !name.starts_with("desk") && !name.starts_with("gpu") && !name.starts_with("add") {
            return self;
        }
        let width = self.width;
        let height = self.height;
        // Each pose uses zero to indicate an unchanged source pixel. Its
        // reference has already passed through this per-pixel shadow filter.
        let columns = (0..width)
            .map(|x| {
                let dx = (x as f32 / width as f32 - 0.5).abs();
                ((0.49 - dx) / 0.19, (dx * 2.26).powi(2))
            })
            .collect::<Vec<_>>();
        for (y, row) in self.pixels.chunks_exact_mut(width).enumerate() {
            let fy = y as f32 / height as f32;
            let bottom = (0.965 - fy) / 0.123;
            let ry = ((fy - 0.74) * 4.23).powi(2);
            for (col, &(side, rx)) in row.iter_mut().zip(&columns) {
                let opacity = *col >> 24;
                if opacity == 0 || opacity >= 230 {
                    continue;
                }
                let edge = side.min(bottom).clamp(0., 1.);
                let taper = if opacity < 198 && fy > 0.5 {
                    let d = (rx + ry).sqrt();
                    let v = ((1. - d) * 2.8).clamp(0., 1.);
                    v * v * (3. - 2. * v)
                } else {
                    1.
                };
                let shadow = (opacity as f32 * taper * edge) as u32;
                *col = if shadow < 6 {
                    0
                } else {
                    (*col & 0xffffff) | (shadow << 24)
                };
            }
        }
        self
    }
    /// Area filtering in premultiplied color prevents halos around transparent
    /// props. The result is cached once per sprite and display size.
    pub(crate) fn resized(mut self, w: usize) -> Self {
        if self.width == w {
            return self;
        }
        // Each output pixel samples a short interval on either source axis.
        // Compute its exact overlap weights once per column and once per row.
        fn taps(input: usize, output: usize, stride: usize) -> (Vec<usize>, Vec<(usize, usize)>) {
            let mut spans = Vec::with_capacity(output + 1);
            let mut weights = Vec::with_capacity(input + output);
            for i in 0..output {
                spans.push(weights.len());
                let (a, b) = (i * input, (i + 1) * input);
                for j in a / output..b.div_ceil(output) {
                    let len = b.min((j + 1) * output) - a.max(j * output);
                    weights.push((j * stride, len));
                }
            }
            spans.push(weights.len());
            (spans, weights)
        }
        let h = (self.height * w + self.width / 2) / self.width;
        let (columns, widths) = taps(self.width, w, 1);
        let (rows, heights) = taps(self.height, h, self.width);
        let mut out = Vec::with_capacity(w * h);
        for pair in rows.windows(2) {
            let vertical = &heights[pair[0]..pair[1]];
            for span in columns.windows(2) {
                let horizontal = &widths[span[0]..span[1]];
                let (mut a, mut r, mut g, mut b) = (0usize, 0usize, 0usize, 0usize);
                for &(row, dy) in vertical {
                    for &(offset, dx) in horizontal {
                        let c = self.pixels[row + offset];
                        let opacity = (c >> 24) as usize * dx * dy;
                        a += opacity;
                        r += ((c >> 16) & 255) as usize * opacity;
                        g += ((c >> 8) & 255) as usize * opacity;
                        b += (c & 255) as usize * opacity;
                    }
                }
                let alpha = (a / (self.height * self.width)) as u8;
                out.push(if alpha == 0 {
                    0
                } else {
                    u32::from_be_bytes([alpha, (r / a) as u8, (g / a) as u8, (b / a) as u8])
                });
            }
        }
        self.width = w;
        self.height = h;
        self.pixels = out;
        self
    }

    pub(crate) fn blit(&self, c: &mut Canvas, x: i32, y: i32, flip: bool) {
        self.composite(c, x, y, flip, |dst, src| {
            let alpha = src >> 24;
            if alpha == 0 {
                return dst;
            }
            // Full opacity maps to 256. A straight-line blend lets the
            // compiler process adjacent unlit pixels together.
            let weight = alpha + u32::from(alpha == 255);
            crate::draw::mix(dst, src, weight as i32)
        })
    }
    pub(crate) fn blit_shaded(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        flip: bool,
        light: impl Fn(u32) -> u32,
    ) {
        self.composite(c, x, y, flip, |dst, src| match src >> 24 {
            0 => dst,
            255 => light(src),
            alpha => crate::draw::mix(dst, light(src), alpha as i32),
        })
    }

    fn composite(
        &self,
        c: &mut Canvas,
        x: i32,
        y: i32,
        flip: bool,
        blend: impl Fn(u32, u32) -> u32,
    ) {
        let left = (-x).max(0) as usize;
        let right = (c.w - x).clamp(0, self.width as i32) as usize;
        if left >= right {
            return;
        }
        // Clip in source space before trimming transparent sprite margins.
        let (from, to) = if flip {
            (self.width - right, self.width - left)
        } else {
            (left, right)
        };
        let clear = |block: &&[u32; 8]| block.iter().fold(0, |a, p| a | p) < 1 << 24;
        for j in (-y).max(0)..(c.h - y).min(self.height as i32) {
            let row = &self.pixels[j as usize * self.width..][from..to];
            let leading = row.as_chunks::<8>().0.iter().take_while(clear).count() * 8;
            if leading == row.len() {
                continue;
            }
            let trailing = row[leading..]
                .as_rchunks::<8>()
                .1
                .iter()
                .rev()
                .take_while(clear)
                .count()
                * 8;
            let src = &row[leading..row.len() - trailing];
            // On a mirrored row the trailing transparent pixels are on the left.
            let offset = if flip { trailing } else { leading };
            let start = ((j + y) * c.w + x + left as i32) as usize + offset;
            let dst = &mut c.buf[start..][..src.len()];
            let paint = |(d, p): (&mut u32, &u32)| *d = blend(*d, *p);
            if flip {
                dst.iter_mut().zip(src.iter().rev()).for_each(paint);
            } else {
                dst.iter_mut().zip(src).for_each(paint);
            }
        }
    }
}
