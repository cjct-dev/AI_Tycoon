//! A small software canvas shared by the window and headless screen captures.
use std::sync::LazyLock;

pub type Color = u32;
pub const W: i32 = 1440;
pub const H: i32 = 810;
pub const INSET: Color = 0xeef3f8;
pub const PANEL: Color = 0xfdfdff;
pub const BOX: Color = 0xe7edf5;
pub const BORDER: Color = 0xd2dfeb;
pub const MUTED: Color = 0x50637a;
pub const GOLD: Color = 0xa85612;
pub const MINT: Color = 0x017165;
pub const SKY: Color = 0x2463ba;
pub const RED: Color = 0xc14047;
pub const LILAC: Color = 0x7353be;
pub const PAPER: Color = 0xffffff;
pub const NAVY: Color = 0x182943;
#[derive(Clone, Copy, Default)]
pub struct Rect(pub i32, pub i32, pub i32, pub i32);
impl Rect {
    pub fn has(self, (mx, my): (i32, i32)) -> bool {
        mx >= self.0 && my >= self.1 && mx < self.0 + self.2 && my < self.1 + self.3
    }
}
#[inline]
pub fn mix(a: Color, b: Color, v: i32) -> Color {
    let v = v as u32;
    // Compute a + (b - a) * v / 256 with one multiply per mask.
    // Wrapping allows negative deltas. Red and blue share one multiply
    // because a * (256 - v) + b * v fits each 16-bit lane.
    let blend = |mask: u32| {
        let start = a & mask;
        let delta = (b & mask).wrapping_sub(start);
        start.wrapping_add(delta.wrapping_mul(v) >> 8) & mask
    };
    blend(0xff00ff) | blend(0x00ff00)
}
pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub buf: Vec<u32>,
    #[cfg(test)]
    pub labels: Vec<(Rect, String)>,
}
impl Canvas {
    pub fn new(w: i32, h: i32) -> Self {
        Self {
            w,
            h,
            buf: vec![0; (w * h) as usize],
            #[cfg(test)]
            labels: Vec::new(),
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        let a = x.max(0);
        let b = (x + w).min(self.w);
        if a >= b {
            return;
        }
        for j in y.max(0)..(y + h).min(self.h) {
            let i = j * self.w;
            self.buf[(i + a) as usize..(i + b) as usize].fill(c)
        }
    }
    pub fn tint(&mut self, r: Rect, c: Color, a: i32) {
        let left = r.0.max(0);
        let right = (r.0 + r.2).min(self.w);
        if left >= right {
            return;
        }
        for y in r.1.max(0)..(r.1 + r.3).min(self.h) {
            let row = y * self.w;
            for p in &mut self.buf[(row + left) as usize..(row + right) as usize] {
                *p = mix(*p, c, a);
            }
        }
    }

    pub fn blend(&mut self, x: i32, y: i32, color: Color, opacity: i32) {
        if opacity > 0 && x >= 0 && x < self.w && y >= 0 && y < self.h {
            let p = &mut self.buf[(self.w * y + x) as usize];
            *p = if opacity >= 255 {
                color
            } else {
                mix(*p, color, opacity)
            };
        }
    }

    pub fn stroke(&mut self, x: i32, y: i32, xx: i32, yy: i32, thickness: i32, c: Color) {
        let dx = (xx - x) as f32;
        let dy = (yy - y) as f32;
        let len2 = (dx * dx + dy * dy).max(0.001);
        let r = thickness as f32 * 0.5;
        let k = thickness / 2 + 1;
        let left = (x.min(xx) - k).max(0);
        let right = (x.max(xx) + k).min(self.w - 1);
        // A pixel touching the segment also lies within its infinite strip.
        // Bound each row to that strip, allowing an extra pixel for rounding.
        let slanted = dx.abs() > 4. && dy.abs() > 4.;
        let slope = if slanted { dx / dy } else { 0. };
        let reach = if slanted {
            (r + 0.5) * len2.sqrt() / dy.abs() + 1.
        } else {
            0.
        };
        for sy in (y.min(yy) - k).max(0)..=(y.max(yy) + k).min(self.h - 1) {
            let b = (sy - y) as f32;
            let (start, end) = if slanted {
                let center = x as f32 + b * slope;
                (
                    left.max((center - reach) as i32),
                    right.min((center + reach) as i32),
                )
            } else {
                (left, right)
            };
            for sx in start..=end {
                let a = (sx - x) as f32;
                let t = ((dx * a + dy * b) / len2).clamp(0., 1.);
                let d = ((a - dx * t).powi(2) + (b - dy * t).powi(2)).sqrt();
                self.blend(sx, sy, c, ((r + 0.5 - d) * 256.) as i32);
            }
        }
    }
    pub fn oval(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        let h = h.max(1);
        for j in -h..=h {
            let dx = (1. - (j as f32 / (h as f32 + 0.35)).powi(2)).sqrt() * w as f32;
            let l = dx as i32;
            self.rect(x - l, y + j, l * 2 + 1, 1, c);
            let a = (dx.fract() * 256.) as i32;
            self.blend(x - l - 1, y + j, c, a);
            self.blend(x + l + 1, y + j, c, a)
        }
    }

    pub fn round(&mut self, r: Rect, radius: i32, col: Color) {
        self.glass(r, radius, col, 256)
    }
    pub fn glass(&mut self, r: Rect, radius: i32, col: Color, alpha: i32) {
        self.layer(r, radius, col, alpha, None)
    }
    fn layer(&mut self, r: Rect, radius: i32, col: Color, alpha: i32, cover: Option<Rect>) {
        let Rect(x, y, w, h) = r;
        if w <= 0 || h <= 0 {
            return;
        }
        let radius = radius.min(w / 2).min(h / 2).max(0);
        for j in 0..h {
            let dy = (radius - 1 - j.min(h - 1 - j)).max(-1) as f32 + 0.5;
            let inset = if dy > 0. {
                radius as f32 - ((radius * radius) as f32 - dy * dy).sqrt()
            } else {
                0.
            };
            let k = inset.ceil() as i32;
            if k > 0 {
                let a = ((k as f32 - inset) * alpha as f32) as i32;
                self.blend(x + k - 1, y + j, col, a);
                self.blend(x + w - k, y + j, col, a)
            }
            if alpha >= 256 {
                self.rect(x + k, y + j, w - 2 * k, 1, col)
            } else if let Some(Rect(cx, cy, cw, ch)) = cover
                && (cy..cy + ch).contains(&(y + j))
            {
                let left = x + k;
                let right = x + w - k;
                self.tint(Rect(left, y + j, cx.min(right) - left, 1), col, alpha);
                let start = (cx + cw).max(left);
                self.tint(Rect(start, y + j, right - start, 1), col, alpha)
            } else {
                self.tint(Rect(x + k, y + j, w - 2 * k, 1), col, alpha)
            }
        }
    }
    pub fn card(&mut self, r: Rect) {
        let Rect(x, y, w, h) = r;
        // Skip the four shadow blends under the opaque body. Leave the
        // rounded corners exposed so their antialiased edges stay unchanged.
        let cover = (w > 44).then_some(Rect(x + 22, y, w - 44, h));
        for (s, dy, a) in [(7, 7, 10), (4, 5, 15), (2, 4, 18), (0, 3, 30)] {
            self.layer(
                Rect(x - s, y + dy - s, w + 2 * s, h + 2 * s),
                22 + s,
                0x102b53,
                a,
                cover,
            )
        }
        self.round(r, 22, PAPER);
        self.round(Rect(x + 1, y + 1, w - 2, h - 2), 21, PANEL);
    }
    pub fn panel(&mut self, r: Rect, c: Color, b: Color) {
        self.round(r, 12, b);
        self.round(Rect(r.0 + 1, r.1 + 1, r.2 - 2, r.3 - 2), 11, c)
    }
    pub fn progress(&mut self, r: Rect, v: f32, c: Color) {
        self.round(r, r.3 / 2, BORDER);
        self.round(
            Rect(r.0, r.1, (r.2 as f32 * v.clamp(0., 1.)).round() as i32, r.3),
            r.3 / 2,
            c,
        );
    }
    pub fn ppm(&self, path: impl AsRef<std::path::Path>) -> std::io::Result<()> {
        let mut bytes = format!("P6\n{} {}\n255\n", self.w, self.h).into_bytes();
        bytes.reserve(self.buf.len() * 3);
        for p in &self.buf {
            bytes.extend_from_slice(&p.to_be_bytes()[1..])
        }
        std::fs::write(path, bytes)
    }
}
const GLYPHS: &[u8] = include_bytes!("../assets/glyphs.bin");
pub const SIZES: [i32; 10] = [13, 15, 16, 17, 19, 22, 28, 36, 46, 12];
fn glyph(f: usize, c: char) -> &'static [u8] {
    static START: LazyLock<[[usize; 95]; SIZES.len()]> = LazyLock::new(|| {
        let mut pos = 0;
        std::array::from_fn(|_| {
            std::array::from_fn(|_| {
                let i = pos;
                pos += 5 + GLYPHS[i + 3] as usize * GLYPHS[i + 4] as usize;
                i
            })
        })
    });
    &GLYPHS[START[f][if c.is_ascii_graphic() {
        c as usize - 32
    } else {
        0
    }]..]
}
pub fn width(f: usize, s: &str) -> i32 {
    s.chars().map(|c| glyph(f, c)[0] as i32).sum()
}

// Both text layouts collapse whitespace to one space. Measure each word once
// per font size and leave an oversized word intact for the caller to fit.
fn wrap_lines(f: usize, w: i32, s: &str, mut emit: impl FnMut(&str)) {
    let gap = width(f, " ");
    let mut used = 0;
    let mut line = String::new();
    for word in s.split_whitespace() {
        let size = width(f, word);
        if !line.is_empty() {
            if used + gap + size > w {
                emit(&line);
                line.clear();
                used = 0;
            } else {
                line.push(' ');
                used += gap;
            }
        }
        line.push_str(word);
        used += size;
    }
    if !line.is_empty() {
        emit(&line);
    }
}

impl Canvas {
    pub fn text(&mut self, mut x: i32, y: i32, f: usize, s: &str, col: Color) {
        #[cfg(test)]
        if !s.is_empty() {
            self.labels
                .push((Rect(x, y + 2, width(f, s), SIZES[f]), s.to_owned()));
        }
        for ch in s.chars() {
            let g = glyph(f, ch);
            let mut i = 5;
            let xx = x + g[1] as i32 - 10;
            let yy = y + g[2] as i32;
            for j in yy..yy + g[4] as i32 {
                for k in xx..xx + g[3] as i32 {
                    if g[i] > 0 && j >= 0 && j < self.h && k >= 0 && k < self.w {
                        let p = &mut self.buf[(j * self.w + k) as usize];
                        *p = mix(*p, col, g[i] as i32);
                    }
                    i += 1;
                }
            }
            x += g[0] as i32;
        }
    }
    pub fn right(&mut self, x: i32, y: i32, f: usize, s: &str, col: Color) {
        self.text(x - width(f, s), y, f, s, col)
    }
    pub fn center(&mut self, x: i32, y: i32, f: usize, s: &str, col: Color) {
        self.text(x - width(f, s) / 2, y, f, s, col)
    }
    pub fn fit(&mut self, x: i32, y: i32, w: i32, mut f: usize, s: &str, col: Color) {
        let mut measured = width(f, s);
        while f > 0 && measured > w {
            f -= 1;
            measured = width(f, s);
        }
        if measured <= w {
            return self.text(x, y, f, s, col);
        }
        let mut short = s.to_owned();
        measured += width(f, "...");
        while measured > w
            && let Some(ch) = short.pop()
        {
            measured -= glyph(f, ch)[0] as i32;
        }
        short.push_str("...");
        self.text(x, y, f, &short, col);
    }
    pub fn paragraph(&mut self, r: Rect, mut f: usize, s: &str, col: Color) {
        // Choose the largest legible type that fits this message in its card.
        loop {
            let mut lines = Vec::new();
            wrap_lines(f, r.2, s, |line| lines.push(line.to_owned()));
            let h = SIZES[f];
            let spacing = ((r.3 - h) / (lines.len() as i32 - 1).max(1)).min(h + 6);
            if spacing >= h + 3 || lines.len() <= 1 || f == 0 {
                for (i, line) in lines.iter().enumerate() {
                    self.fit(r.0, r.1 + spacing * i as i32, r.2, f, line, col);
                }
                break;
            }
            f -= 1;
        }
    }
    pub fn wrap(&mut self, x: i32, mut y: i32, w: i32, f: usize, s: &str, col: Color) -> i32 {
        wrap_lines(f, w, s, |line| {
            self.text(x, y, f, line, col);
            y += SIZES[f] + 6;
        });
        y
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrapping_fits_exact_widths_and_preserves_long_words_until_clipping() {
        let mut lines = Vec::new();
        wrap_lines(2, width(2, "One two"), "  One\ttwo\nextraordinary  ", |s| {
            lines.push(s.to_owned())
        });
        assert_eq!(lines, ["One two", "extraordinary"]);
        let mut c = Canvas::new(100, 100);
        assert_eq!(c.wrap(0, 5, 90, 2, "   ", NAVY), 5);
        c.fit(0, 0, width(0, "abc..."), 0, "abcdefghijk", NAVY);
        assert_eq!(c.labels[0].1, "abc...");
    }

    #[test]
    fn packed_blending_matches_each_channel_even_with_sprite_alpha() {
        for (a, b) in [(NAVY, 0xc4fff3fb), (PAPER, 0x80ff00ff), (0, PAPER)] {
            for v in 0u32..=256 {
                let channel = |shift| {
                    (((a >> shift) & 255u32) * (256 - v) + ((b >> shift) & 255u32) * v) >> 8
                };
                assert_eq!(
                    mix(a, b, v as i32),
                    channel(16) << 16 | channel(8) << 8 | channel(0)
                );
            }
        }
    }

    #[test]
    fn skipping_hidden_shadows_preserves_rounded_card_edges() {
        for r @ Rect(x, y, w, h) in [Rect(12, 12, 135, 69), Rect(-9, -6, 160, 89)] {
            let mut fast = Canvas::new(161, 92);
            let mut full = Canvas::new(161, 92);
            fast.buf.fill(0xfdecd9);
            full.buf.fill(0xfdecd9);
            fast.card(r);
            for (s, dy, a) in [(7, 7, 10), (4, 5, 15), (2, 4, 18), (0, 3, 30)] {
                full.glass(
                    Rect(x - s, y + dy - s, w + 2 * s, h + 2 * s),
                    22 + s,
                    0x102b53,
                    a,
                );
            }
            full.round(r, 22, PAPER);
            full.round(Rect(x + 1, y + 1, w - 2, h - 2), 21, PANEL);
            assert_eq!(fast.buf, full.buf);
        }
    }
}
