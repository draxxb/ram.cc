//! Match the coin first, then read the white amount beside it. Only the
//! bottom-left crop of an eligible Rogue client is supplied to this decoder.
const COIN: [u32; 20] = [
    0,
    0b00000011111111000000,
    0b00001110000001110000,
    0b00011001111110011000,
    0b00110111100111101100,
    0b00101110000001110100,
    0b01101101100110110110,
    0b01011011100111011010,
    0b01011011000011011010,
    0b01010000000000001010,
    0b01010000000000001010,
    0b01011011000011011010,
    0b01011011100111011010,
    0b01101101100110110110,
    0b00101110000001110100,
    0b00110111100111101100,
    0b00011001111110011000,
    0b00001110000001110000,
    0b00000011111111000000,
    0,
];
const DIGITS: [[u8; 10]; 10] = [
    [28, 62, 34, 99, 99, 99, 99, 34, 62, 28],
    [28, 124, 28, 28, 28, 28, 28, 28, 127, 127],
    [60, 126, 70, 6, 12, 24, 48, 96, 127, 127],
    [60, 126, 6, 6, 28, 30, 6, 7, 126, 60],
    [14, 14, 30, 54, 54, 102, 127, 127, 6, 6],
    [126, 126, 96, 96, 124, 126, 6, 6, 126, 60],
    [30, 62, 96, 96, 124, 126, 99, 99, 62, 28],
    [127, 127, 6, 6, 12, 12, 24, 24, 48, 48],
    [28, 62, 99, 54, 28, 62, 99, 99, 62, 28],
    [28, 62, 99, 99, 63, 31, 3, 6, 62, 60],
];

struct Crop<'a> {
    w: usize,
    h: usize,
    b: &'a [u8],
}
impl Crop<'_> {
    fn green(&self, x: usize, y: usize) -> u8 {
        self.b[4 * (y * self.w + x) + 1]
    }
    fn white(&self, x: usize, y: usize) -> bool {
        let i = 4 * (y * self.w + x);
        let (b, g, r) = (self.b[i], self.b[i + 1], self.b[i + 2]);
        r.min(g).min(b) >= 187 && r.max(g).max(b) - r.min(g).min(b) < 38
    }
    fn coin(&self, x: usize, y: usize, d: usize) -> bool {
        let map = |v: usize| (2 * v + 1) * d / 40;
        let light = |i, j| self.green(x + map(i), y + map(j)) >= 163;
        if light(9, 9)
            || light(10, 10)
            || !light(9, 1)
            || !light(1, 10)
            || !light(18, 9)
            || !light(10, 18)
        {
            return false;
        }
        let mut err = 0;
        for (j, row) in COIN.iter().enumerate().take(19).skip(1) {
            for i in 1..19 {
                if (i < 4 || i > 15) && (j < 4 || j > 15) {
                    continue;
                }
                err += usize::from(light(i, j) != ((row >> (19 - i)) & 1 != 0));
            }
            if err > 37 {
                return false;
            }
        }
        true
    }
    fn digit(&self, x: usize, y: usize, w: usize, h: usize) -> Option<u32> {
        let mut rows = [0u8; 10];
        for (j, row) in rows.iter_mut().enumerate() {
            for i in 0..7 {
                *row = (*row << 1)
                    | u8::from(self.white(x + (2 * i + 1) * w / 14, y + (2 * j + 1) * h / 20));
            }
        }
        let mut scores = [0u32; 10];
        for (score, d) in scores.iter_mut().zip(DIGITS) {
            *score = rows.iter().zip(d).map(|(a, b)| (a ^ b).count_ones()).sum();
        }
        // Antialiased glyphs with the narrower stems used by the live client.
        for (index, alt) in [
            // Subpixel positioning after a separator sometimes makes 1
            // five pixels wide and shifts the stem one column to the right.
            (1, [14, 126, 14, 14, 14, 14, 14, 14, 127, 127]),
            (5, [62, 62, 48, 48, 62, 6, 3, 6, 126, 60]),
            // The leading six-pixel 5 has a full cap and a short lower stem.
            // Its lower left edge can brighten by one pixel against scenery.
            (5, [127, 127, 96, 96, 126, 3, 3, 3, 126, 60]),
            (6, [30, 63, 96, 96, 127, 99, 97, 99, 63, 30]),
            (1, [28, 60, 28, 28, 28, 28, 28, 28, 127, 127]),
            (2, [28, 126, 6, 6, 6, 12, 28, 56, 127, 127]),
            (3, [28, 62, 6, 6, 28, 14, 6, 7, 126, 60]),
            (6, [14, 62, 48, 96, 124, 115, 99, 35, 62, 28]),
            (8, [62, 127, 99, 99, 62, 62, 99, 99, 127, 62]),
            (8, [28, 62, 34, 50, 60, 62, 99, 99, 62, 28]),
            (9, [28, 62, 98, 99, 127, 59, 3, 6, 62, 56]),
        ] {
            scores[index] = scores[index].min(
                rows.iter()
                    .zip(alt)
                    .map(|(a, b)| (a ^ b).count_ones())
                    .sum(),
            );
        }
        let mut order = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
        order.sort_unstable_by_key(|&i| scores[i]);
        let best = order[0];
        (scores[best] <= 15 && scores[order[1]] >= scores[best] + 3).then_some(best as u32)
    }
    fn amount(&self, x: usize, y: usize, d: usize) -> Option<u32> {
        let mut cursor = x + d + d / 7;
        let mut n = 0u32;
        let mut group = 0;
        let mut comma = false;
        let top = y + d / 5;
        let bottom = y + d * 9 / 10;
        let ink = |xx: usize| (top..bottom).any(|yy| self.white(xx, yy));
        loop {
            let last = cursor;
            while cursor < self.w && cursor - last <= d / 4 && !ink(cursor) {
                cursor += 1
            }
            if cursor == self.w {
                return None;
            }
            if cursor - last > d / 4 {
                break;
            }
            let start = cursor;
            while cursor < self.w && ink(cursor) {
                cursor += 1
            }
            let width = cursor - start;
            if width > d / 2 || cursor == self.w {
                return None;
            }
            let used = |yy: usize| (start..cursor).any(|xx| self.white(xx, yy));
            let first = (top..bottom).find(|&yy| used(yy))?;
            let h = (top..bottom).rev().find(|&yy| used(yy))? + 1 - first;
            if first >= y + d * 3 / 5 && h <= d / 3 && width <= d / 4 {
                if group == 0 || group > 3 || (comma && group != 3) {
                    return None;
                }
                comma = true;
                group = 0;
                continue;
            }
            if h * 5 < d * 2
                || h * 5 > d * 3
                || width * 3 < h
                || width > h
                || first.abs_diff(y + d / 4) > d / 9
            {
                return None;
            }
            if group > 0 && n == 0 {
                return None;
            }
            let digit = self.digit(start, first, width, h)?;
            n = n.checked_mul(10)?.checked_add(digit)?;
            group += 1;
        }
        (group > 0 && (!comma || group == 3)).then_some(n)
    }
}
pub fn read(w: usize, b: &[u8]) -> Option<u32> {
    if w < 36 || b.len() % (4 * w) != 0 {
        return None;
    }
    let f = Crop {
        w,
        h: b.len() / (4 * w),
        b,
    };
    // Native HUD places a 20 px coin 10 px from the left and 11 px
    // above the bottom. Check it directly before trying scaled layouts.
    if w >= 64 && f.h >= 31 && f.coin(10, f.h - 31, 20) {
        return f.amount(10, f.h - 31, 20);
    }
    let mut found = None;
    for d in [20, 24, 30, 40, 16, 18, 22, 26, 28, 32, 36] {
        if f.h < d || w < d + 12 {
            continue;
        }
        for y in (0..=f.h - d).rev() {
            for x in 0..(w - d - 10).min(42) {
                if f.coin(x, y, d) {
                    if let Some(amount) = f.amount(x, y, d) {
                        if found.is_some_and(|old| old != amount) {
                            return None;
                        }
                        found = Some(amount);
                    }
                }
            }
        }
    }
    found
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn six_pixel_leading_eight() {
        let mut b = vec![0u8; 100 * 24 * 4];
        for (x, rows) in [
            (36usize, [30u8, 63, 51, 51, 30, 30, 51, 51, 63, 30]),
            (44, [12, 60, 12, 12, 12, 12, 12, 12, 63, 63]),
            (52, [28, 62, 51, 51, 51, 51, 51, 51, 62, 12]),
        ] {
            for (j, row) in rows.iter().enumerate() {
                for i in 0..6 {
                    if row & (32 >> i) != 0 {
                        let idx = 4 * ((5 + j) * 100 + x + i);
                        b[idx..idx + 4].fill(255);
                    }
                }
            }
        }
        let crop = Crop { b: &b, w: 100, h: 24 };
        assert_eq!(crop.amount(10, 0, 20), Some(810));
    }
    #[test]
    fn silver_fixture() {
        let Ok(path) = std::env::var("GLASS_SILVER_FIXTURE") else {
            return;
        };
        let mut b = std::fs::read(path).unwrap();
        assert_eq!(read(75, &b), Some(1430));
        let mut frame = vec![0u8; 320 * 196 * 4];
        for (i, row) in b.chunks_exact(75 * 4).enumerate() {
            let start = ((i + 110) * 320 + 18) * 4;
            frame[start..start + row.len()].copy_from_slice(row);
        }
        let start = std::time::Instant::now();
        assert_eq!(read(320, &frame), Some(1430));
        eprintln!("silver sample {:?}", start.elapsed());
        for row in b.chunks_exact_mut(75 * 4) {
            row[..26 * 4].fill(0)
        }
        assert_eq!(read(75, &b), None);
    }
    #[test]
    fn narrow_stems_after_thousands_separator() {
        for amount in [6110, 6095] {
            let mut b = vec![0u8; 100 * 24 * 4];
            let mut draw = |x: usize, y: usize, w: usize, rows: &[u8]| {
                for (j, row) in rows.iter().enumerate() {
                    for i in 0..w {
                        if row & (1 << (w - i - 1)) != 0 {
                            let idx = 4 * ((y + j) * 100 + x + i);
                            b[idx..idx + 4].fill(255);
                        }
                    }
                }
            };
            let narrow = [6, 30, 6, 6, 6, 6, 6, 6, 31, 31];
            draw(36, 5, 6, &[7, 31, 48, 48, 63, 51, 49, 51, 31, 7]);
            draw(44, 13, 3, &[7, 7, 3, 2, 4]);
            if amount == 6110 {
                draw(49, 5, 5, &narrow);
                draw(57, 5, 5, &narrow);
                draw(64, 5, 7, &DIGITS[0]);
            } else {
                draw(48, 5, 7, &DIGITS[0]);
                draw(56, 5, 7, &[28, 62, 98, 99, 127, 59, 3, 6, 62, 56]);
                draw(64, 5, 7, &[62, 62, 48, 48, 62, 6, 3, 6, 126, 60]);
            }
            assert_eq!(
                Crop {
                    b: &b,
                    w: 100,
                    h: 24
                }
                .amount(10, 0, 20),
                Some(amount)
            );
        }
    }
    #[test]
    fn leading_five_under_changing_light() {
        for edge in [3, 35] {
            for seven in [8, 24] {
                let mut bytes = vec![0u8; 100 * 24 * 4];
                let mut paint = |x: usize, y: usize, w: usize, rows: &[u8]| {
                    for (j, &row) in rows.iter().enumerate() {
                        for i in 0..w {
                            if row & (1 << (w - 1 - i)) != 0 {
                                let start = 4 * ((y + j) * 100 + x + i);
                                bytes[start..start + 4].fill(255);
                            }
                        }
                    }
                };
                paint(36, 5, 6, &[63, 63, 48, 48, 62, 3, 3, edge, 62, 28]);
                paint(44, 13, 3, &[7, 7, 3, 2, 4]);
                paint(48, 5, 7, &[127, 127, 6, 4, 12, 12, seven, 24, 24, 24]);
                paint(56, 5, 7, &DIGITS[0]);
                paint(64, 5, 7, &DIGITS[4]);
                let frame = Crop {
                    w: 100,
                    h: 24,
                    b: &bytes,
                };
                assert_eq!(frame.amount(10, 0, 20), Some(5704));
            }
        }
    }
    #[test]
    fn digit_templates() {
        for (n, rows) in DIGITS.iter().enumerate() {
            let mut b = Vec::new();
            for row in rows {
                for i in (0..7).rev() {
                    b.extend([if (row >> i) & 1 == 1 { 255 } else { 0 }; 4])
                }
            }
            let crop = Crop { b: &b, w: 7, h: 10 };
            assert_eq!(crop.digit(0, 0, 7, 10), Some(n as u32));
        }
    }
}
