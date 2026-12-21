//! Direction-based skies. Each face uses the same sphere, including the poles.
use std::f32::consts::{PI, TAU};
pub const NAMES: [&str; 6] = ["rt", "ft", "lf", "bk", "up", "dn"];
pub const PRESETS: [&str; 4] = ["Daybreak", "Ember", "Aurora", "Starlight"];
pub const SIZE: usize = 699192;
pub const PANO: usize = 2048;
type Color = [f32; 3];

fn ray(face: usize, u: f32, v: f32) -> Color {
    let r = match face {
        0 => [u, -v, 1.],
        1 => [1., -v, -u],
        2 => [-u, -v, -1.],
        3 => [-1., -v, u],
        4 => [u, 1., v],
        _ => [u, -1., -v],
    };
    let length = (1. + (u * u + v * v)).sqrt();
    r.map(|x| x / length)
}
fn hash(x: i32, y: i32, z: i32) -> f32 {
    let mut n = (x as u32).wrapping_mul(0x8da6b343)
        ^ (y as u32).wrapping_mul(0xd8163841)
        ^ (z as u32).wrapping_mul(0xcb1ab31f);
    n = (n ^ (n >> 16)).wrapping_mul(0x7feb352d);
    n = (n ^ (n >> 15)).wrapping_mul(0x846ca68b);
    (n ^ (n >> 16)) as f32 / u32::MAX as f32
}
fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn blend(a: Color, b: Color, t: f32) -> Color {
    std::array::from_fn(|i| mix(a[i], b[i], t.clamp(0., 1.)))
}
fn smooth(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn noise(x: f32, y: f32, z: f32) -> f32 {
    let (a, b, c) = (x.floor() as i32, y.floor() as i32, z.floor() as i32);
    let (u, v, w) = (
        smooth(x - a as f32),
        smooth(y - b as f32),
        smooth(z - c as f32),
    );
    let line = |j, k| mix(hash(a, j, k), hash(a + 1, j, k), u);
    let plane = |k| mix(line(b, k), line(b + 1, k), v);
    mix(plane(c), plane(c + 1), w)
}
fn cloud(x: f32, y: f32, z: f32) -> f32 {
    let mut f = 1.;
    let mut out = 0.;
    for _ in 0..5 {
        out += noise(x * f + 23., y * f - 17., z * f + 8.) / f;
        f *= 2.08;
    }
    out * 0.532
}
fn sky(p: usize, [x, y, z]: Color) -> Color {
    let h = y.max(0.);
    let horizon = match p {
        0 => [255., 225., 196.],
        1 => [255., 145., 74.],
        2 => [55., 115., 146.],
        _ => [124., 85., 154.],
    };
    let top = match p {
        0 => [25., 101., 193.],
        1 => [44., 25., 93.],
        2 => [2., 10., 35.],
        _ => [6., 5., 32.],
    };
    let mut rgb = blend(horizon, top, 1. - (-h * 3.9).exp());
    if y < 0. {
        return blend(rgb, top, -y * 1.8);
    }
    let mist = cloud(x * 3., h * 10., z * 3.);
    if p <= 1 {
        let glow = (0.41 * x + 0.12 * y + 0.904 * z).max(0.).powf(11.);
        if p == 1 {
            rgb = blend(
                rgb,
                [253., 83., 118.],
                0.68 * (-((h - 0.19) * 5.).powi(2)).exp(),
            );
        }
        rgb = blend(
            rgb,
            [255., 237., 174.],
            glow * (if p == 0 { 0.35 } else { 0.92 }),
        );
        let streaks = cloud(x * 5., h * 22. + mist * 2., z * 4.);
        let mask = smooth((mist * 0.55 + streaks * 0.45 - 0.47) * 5.) * smooth(h * 14.);
        let lit = if p == 0 {
            [255., 251., 241.]
        } else {
            blend([255., 170., 111.], [135., 64., 125.], h * 1.55)
        };
        return blend(rgb, lit, mask * 0.87);
    }
    let band = if p == 2 {
        let curve =
            y - 0.48 + 0.22 * (x * 4. + z * 3. + mist * 2.).sin() + 0.14 * (z * 6. - x * 5.).sin();
        let light = (-curve.abs() * 10.).exp() * 0.76 + (-curve.abs() * 3.5).exp() * 0.23;
        let rays = noise(x * 69., y * 2., z * 69.);
        rgb = blend(
            rgb,
            blend(
                [53., 255., 186.],
                [111., 89., 255.],
                0.37 + curve * 2. + x * 0.55,
            ),
            light * (0.69 + rays * 0.42) * smooth(h * 8.),
        );
        light * 0.45
    } else {
        let lane = (x * 0.52 + y * 0.71 - z * 0.48 + 0.05 + (mist - 0.5) * 0.38).abs();
        let dust = cloud(x * 9., y * 10., z * 9.);
        let light = (-lane * 4.6).exp() * (mist * 0.9 + dust * 0.4);
        rgb = blend(
            rgb,
            blend([70., 111., 238.], [255., 128., 215.], mist),
            light,
        );
        rgb = blend(rgb, [252., 217., 255.], (-lane * 19.).exp() * dust * 0.7);
        light
    };
    let star = hash(
        (x * 382.).floor() as i32,
        (y * 382.).floor() as i32,
        (z * 382.).floor() as i32,
    );
    let light = smooth((star - 0.996 + band * 0.006) * 240.) * smooth(h * 8.);
    blend(rgb, [244., 249., 255.], light)
}
fn panorama(bytes: &[u8], [x, y, z]: Color) -> Color {
    let h = PANO / 2;
    let u = (0.5 + x.atan2(z) / TAU) * PANO as f32 - 0.5;
    let v = ((0.5 - y.asin() / PI) * h as f32 - 0.5).clamp(0., (h - 1) as f32);
    let x = (u.floor() as isize).rem_euclid(PANO as isize) as usize;
    let y = v.floor() as usize;
    let row = |y: usize, i: usize| {
        mix(
            bytes[4 * (y * PANO + x) + i] as f32,
            bytes[4 * (y * PANO + (x + 1) % PANO) + i] as f32,
            u - u.floor(),
        )
    };
    std::array::from_fn(|i| mix(row(y, i), row((y + 1).min(h - 1), i), v.fract()))
}

fn pixel(c: Color) -> [u8; 3] {
    c.map(|k| k.round().clamp(0., 255.) as u8)
}
pub fn preview(p: usize) -> Result<Vec<u8>, String> {
    let mut bytes = vec![];
    let mut data = Vec::with_capacity(240 * 112 * 3);
    for y in 0..112 {
        for x in 0..240 {
            let a = (x as f32 / 240. - 0.5) * 2.6 + 0.25;
            let b = 1.14 - y as f32 / 112. * 1.15;
            data.extend(pixel(sky(
                p,
                [b.cos() * a.sin(), b.sin(), b.cos() * a.cos()],
            )));
        }
    }
    let mut enc = png::Encoder::new(&mut bytes, 240, 112);
    enc.set_color(png::ColorType::Rgb);
    enc.write_header()
        .map_err(|e| e.to_string())?
        .write_image_data(&data)
        .map_err(|e| e.to_string())?;
    Ok(bytes)
}
fn pack(c: [u8; 3]) -> u16 {
    let [r, g, b] = c.map(u32::from);
    ((((r * 31 + 127) / 255) << 11) | (((g * 63 + 127) / 255) << 5) | ((b * 31 + 127) / 255)) as u16
}
fn unpack(c: u16) -> [i32; 3] {
    let (r, g, b) = ((c >> 11) as i32, ((c >> 5) & 63) as i32, (c & 31) as i32);
    [
        (r << 3) | (r >> 2),
        (g << 2) | (g >> 4),
        (b << 3) | (b >> 2),
    ]
}
// BC1, opaque mode. Select the closest palette entry for each texel.
fn block(texels: [[u8; 3]; 16], output: &mut Vec<u8>) {
    let mut lo = texels[0];
    let mut hi = lo;
    let lum = |[r, g, b]: [u8; 3]| r as u16 * 3 + g as u16 * 6 + b as u16;
    for &c in &texels {
        if lum(c) < lum(lo) {
            lo = c
        }
        if lum(c) > lum(hi) {
            hi = c
        }
    }
    let (a, b) = (pack(hi), pack(lo));
    let (mut a, b) = (a.max(b), a.min(b));
    let b = if a == b && a == 65535 {
        65534
    } else {
        if a == b {
            a += 1
        }
        b
    };
    output.extend(a.to_le_bytes());
    output.extend(b.to_le_bytes());
    let (c, d) = (unpack(a), unpack(b));
    let palette = [
        c,
        d,
        std::array::from_fn(|i| (2 * c[i] + d[i]) / 3),
        std::array::from_fn(|i| (c[i] + 2 * d[i]) / 3),
    ];
    let mut bits = 0u32;
    for (n, color) in texels.iter().enumerate() {
        let mut dist = i32::MAX;
        let mut index = 0;
        for (k, p) in palette.iter().enumerate() {
            let e = (0..3).map(|i| (p[i] - color[i] as i32).pow(2)).sum();
            if e < dist {
                dist = e;
                index = k as u32
            }
        }
        bits |= index << (2 * n);
    }
    output.extend(bits.to_le_bytes());
}
pub fn face(index: usize, p: usize, custom: Option<&[u8]>) -> Vec<u8> {
    let mut out = Vec::with_capacity(SIZE);
    out.resize(128, 0);
    for (offset, value) in [
        (0, 0x20534444u32),
        (4, 124),
        (8, 0xA1007),
        (12, 1024),
        (16, 1024),
        (20, 524288),
        (28, 11),
        (76, 32),
        (80, 4),
        (84, 0x31545844),
        (108, 0x401008),
    ] {
        out[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }
    let mut size = 1024;
    let mut pixels = Vec::with_capacity(size * size);
    for y in 0..size {
        for x in 0..size {
            let d = ray(
                index,
                (x as f32 + 0.5) / 512. - 1.,
                (y as f32 + 0.5) / 512. - 1.,
            );
            pixels.push(pixel(if let Some(data) = custom {
                panorama(data, d)
            } else {
                sky(p, d)
            }));
        }
    }
    loop {
        for y in (0..size).step_by(4) {
            for x in (0..size).step_by(4) {
                let tile = std::array::from_fn(|i| {
                    pixels[(y + i / 4).min(size - 1) * size + (x + i % 4).min(size - 1)]
                });
                block(tile, &mut out);
            }
        }
        if size == 1 {
            break;
        }
        let half = size / 2;
        for y in 0..half {
            for x in 0..half {
                let a = 2 * y * size + 2 * x;
                pixels[y * half + x] = std::array::from_fn(|i| {
                    ((pixels[a][i] as u16
                        + pixels[a + 1][i] as u16
                        + pixels[a + size][i] as u16
                        + pixels[a + size + 1][i] as u16
                        + 2)
                        / 4) as u8
                });
            }
        }
        size = half;
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_edges_match_including_rotated_poles() {
        for s in 0..=20 {
            let a = s as f32 / 10. - 1.;
            for f in 0..4 {
                assert_eq!(ray(f, 1., a), ray((f + 1) % 4, -1., a))
            }
            for (f, u, v) in [(0, a, 1.), (1, 1., -a), (2, -a, -1.), (3, -1., a)] {
                assert_eq!(ray(f, a, -1.), ray(4, u, v));
                assert_eq!(ray(f, a, 1.), ray(5, u, -v));
            }
        }
    }
    #[test]
    fn preset_textures_and_previews() {
        for p in 0..4 {
            let b = face(0, p, None);
            assert_eq!(b.len(), SIZE);
            assert_eq!(&b[..4], b"DDS ");
            assert_eq!(&b[84..88], b"DXT1");
            assert_eq!(b[28], 11);
            let thumb = preview(p).unwrap();
            if let Some(dir) = std::env::var_os("RAMCC_PREVIEWS") {
                std::fs::write(
                    std::path::Path::new(&dir).join(format!("preview-{p}.png")),
                    thumb,
                )
                .unwrap();
            }
        }
    }
    #[test]
    fn custom_longitude_wraps() {
        let mut bytes = vec![0; PANO * PANO * 2];
        for i in (0..bytes.len()).step_by(4) {
            bytes[i] = 200;
        }
        for f in 0..6 {
            assert_eq!(panorama(&bytes, ray(f, 0., 0.)), [200., 0., 0.]);
        }
    }
}
