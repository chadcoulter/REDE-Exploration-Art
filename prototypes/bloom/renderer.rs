// REDE-Exploration-Art / bloom prototype
// WASM renderer: draws the REDΣ emblem furniture (hex, ribbons, 6 tiles, 6 gems,
// faint grid) into an RGBA framebuffer. A click seeds a bloom that expands and
// eases back to rest. The REDΣ wordmark is a separate stationary HTML overlay.
//
// Exports (no wasm-bindgen):
//   memory                      linear memory (contains the framebuffer)
//   fb_ptr() -> i32             pointer to the RGBA buffer
//   fb_len() -> i32             buffer length in bytes (W*H*4)
//   render(t, cx, cy, age) -> i32  render one frame; t=sec, age=sec since click


const W: usize = 800;
const H: usize = 800;
const N: usize = W * H * 4;

static mut FB: [u8; N] = [0u8; N];

static mut LAST_CX: f64 = 400.0;
static mut LAST_CY: f64 = 400.0;
static mut LAST_T: f64 = -1.0;

include!("wordmark_meta.rs");
static WM: &[u8] = include_bytes!("wordmark.rgba");

// Blit the stationary REDΣ wordmark (alpha-over) centered, on top of the furniture.
// Drawn in the framebuffer so it appears in the canvas AND any exported frames/GIF.
fn blit_wordmark() {
    if WM.len() < WM_W * WM_H * 4 { return; }
    let ox = (W as isize - WM_W as isize) / 2;
    let oy = (H as isize - WM_H as isize) / 2;
    for y in 0..WM_H {
        for x in 0..WM_W {
            let i = (y * WM_W + x) * 4;
            let a = WM[i + 3] as u32;
            if a == 0 { continue; }
            let dx = ox + x as isize;
            let dy = oy + y as isize;
            if dx < 0 || dy < 0 || dx >= W as isize || dy >= H as isize { continue; }
            let di = (dy as usize * W + dx as usize) * 4;
            unsafe {
                let p = base().add(di);
                let ar = a * 257;
                let dr = *p as u32;
                let dg = *p.add(1) as u32;
                let db = *p.add(2) as u32;
                let inv = 65535 - ar;
                *p = ((WM[i] as u32 * ar + dr * inv) / 65535) as u8;
                *p.add(1) = ((WM[i + 1] as u32 * ar + dg * inv) / 65535) as u8;
                *p.add(2) = ((WM[i + 2] as u32 * ar + db * inv) / 65535) as u8;
                *p.add(3) = 255;
            }
        }
    }
}

#[inline(always)]
fn base() -> *mut u8 {
    core::ptr::addr_of_mut!(FB).cast::<u8>()
}

#[inline(always)]
fn px(x: isize, y: isize, r: u8, g: u8, b: u8) {
    if x < 0 || y < 0 || x >= W as isize || y >= H as isize {
        return;
    }
    let i = (y as usize * W + x as usize) * 4;
    unsafe {
        let p = base().add(i);
        *p = r;
        *p.add(1) = g;
        *p.add(2) = b;
        *p.add(3) = 255;
    }
}

#[inline(always)]
fn add(x: isize, y: isize, dr: i32, dg: i32, db: i32) {
    if x < 0 || y < 0 || x >= W as isize || y >= H as isize {
        return;
    }
    let i = (y as usize * W + x as usize) * 4;
    unsafe {
        let p = base().add(i);
        *p = ((*p as u16 + dr as u16).min(255)) as u8;
        *p.add(1) = ((*p.add(1) as u16 + dg as u16).min(255)) as u8;
        *p.add(2) = ((*p.add(2) as u16 + db as u16).min(255)) as u8;
    }
}

fn clear(r: u8, g: u8, b: u8) {
    unsafe {
        let p = base();
        for i in (0..N).step_by(4) {
            *p.add(i) = r;
            *p.add(i + 1) = g;
            *p.add(i + 2) = b;
            *p.add(i + 3) = 255;
        }
    }
}

#[inline]
fn disc(cx: f64, cy: f64, rad: f64, r: u8, g: u8, b: u8, additive: bool) {
    let x0 = (cx - rad).floor() as isize;
    let x1 = (cx + rad).ceil() as isize;
    let y0 = (cy - rad).floor() as isize;
    let y1 = (cy + rad).ceil() as isize;
    let r2 = rad * rad;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let dx = x as f64 + 0.5 - cx;
            let dy = y as f64 + 0.5 - cy;
            if dx * dx + dy * dy <= r2 {
                if additive {
                    add(x, y, r as i32, g as i32, b as i32);
                } else {
                    px(x, y, r, g, b);
                }
            }
        }
    }
}

#[inline]
// thick glowing line: stamp discs along the segment
fn glow_line(x0: f64, y0: f64, x1: f64, y1: f64, width: f64, r: u8, g: u8, b: u8, additive: bool) {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let len = (dx * dx + dy * dy).sqrt();
    if len == 0.0 {
        disc(x0, y0, width, r, g, b, additive);
        return;
    }
    let steps = (len / (width * 0.5)).ceil() as isize;
    for i in 0..=steps {
        let t = i as f64 / steps as f64;
        let x = x0 + dx * t;
        let y = y0 + dy * t;
        disc(x, y, width * 0.5, r, g, b, additive);
    }
}

fn diamond(cx: f64, cy: f64, rx: f64, ry: f64, r: u8, g: u8, b: u8, additive: bool) {
    let x0 = (cx - rx).floor() as isize;
    let x1 = (cx + rx).ceil() as isize;
    let y0 = (cy - ry).floor() as isize;
    let y1 = (cy + ry).ceil() as isize;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let dx = (x as f64 + 0.5 - cx) / rx;
            let dy = (y as f64 + 0.5 - cy) / ry;
            if dx * dx + dy * dy <= 1.0 {
                if additive {
                    add(x, y, r as i32, g as i32, b as i32);
                } else {
                    px(x, y, r, g, b);
                }
            }
        }
    }
}

fn square(cx: f64, cy: f64, half: f64, r: u8, g: u8, b: u8, additive: bool) {
    let x0 = (cx - half).floor() as isize;
    let x1 = (cx + half).ceil() as isize;
    let y0 = (cy - half).floor() as isize;
    let y1 = (cy + half).ceil() as isize;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let dx = (x as f64 + 0.5 - cx).abs();
            let dy = (y as f64 + 0.5 - cy).abs();
            if dx <= half && dy <= half {
                if additive {
                    add(x, y, r as i32, g as i32, b as i32);
                } else {
                    px(x, y, r, g, b);
                }
            }
        }
    }
}

fn hex_points(cx: f64, cy: f64, rad: f64, rot: f64, out: &mut [(f64, f64); 6]) {
    for i in 0..6 {
        let a = rot + i as f64 * std::f64::consts::PI / 3.0;
        out[i] = (cx + rad * a.cos(), cy + rad * a.sin());
    }
}

fn poly_glow(pts: &[(f64, f64); 6], width: f64, r: u8, g: u8, b: u8, additive: bool) {
    for i in 0..6 {
        let (x0, y0) = pts[i];
        let (x1, y1) = pts[(i + 1) % 6];
        glow_line(x0, y0, x1, y1, width, r, g, b, additive);
    }
}

// A figure-eight / infinity ribbon param curve
fn ribbon_points(phase: f64, scale: f64, ox: f64, oy: f64, out: &mut Vec<(f64, f64)>) {
    out.clear();
    let steps = 160;
    for i in 0..=steps {
        let a = i as f64 / steps as f64 * std::f64::consts::TAU + phase;
        let px_ = (a.sin() * a.cos()) * scale * 1.4 + ox;
        let py_ = (a.sin() * a.sin()) * scale * 0.9 + oy;
        out.push((px_, py_));
    }
}

fn poly_line(pts: &[(f64, f64)], width: f64, r: u8, g: u8, b: u8, additive: bool) {
    for w in pts.windows(2) {
        glow_line(w[0].0, w[0].1, w[1].0, w[1].1, width, r, g, b, additive);
    }
}

#[no_mangle]
pub extern "C" fn fb_ptr() -> *mut u8 {
    base()
}

#[no_mangle]
pub extern "C" fn fb_len() -> u32 {
    N as u32
}

#[no_mangle]
pub extern "C" fn render(t: f64, cx: f64, cy: f64, age: f64) -> i32 {
    unsafe {
        LAST_CX = cx;
        LAST_CY = cy;
        LAST_T = t;
    }
    // background: near-black with a subtle central green radial glow (kept dark)
    clear(2, 4, 3);
    let cx0 = W as f64 / 2.0;
    let cy0 = H as f64 / 2.0;
    let mut k = 0;
    while k < 14 {
        let rad = 80.0 + k as f64 * 26.0;
        disc(cx0, cy0, rad, 0, 3, 1, true);
        k += 1;
    }

    // bloom intensity from time since click (fast attack-ish, exponential decay)
    let bloom = if age > 0.0 { (-age * 2.2).exp() } else { 0.0 };
    let shock = if age > 0.0 && age < 1.1 { (1.0 - age / 1.1) } else { 0.0 };

    let rot = t * 0.12 + bloom * 0.9;
    let hex_rad = 210.0 * (1.0 + 0.28 * bloom) + shock * 120.0;

    // faint grid
    let mut g = 0;
    while g < 12 {
        let p = g as f64 * 68.0;
        glow_line(p, 0.0, p, H as f64, 1.0, 0, 26, 0, true);
        glow_line(0.0, p, W as f64, p, 1.0, 0, 26, 0, true);
        g += 1;
    }

    // ribbons (two flowing loops) — thicker, with a bright core; brighter/faster with bloom
    let mut rp = Vec::new();
    ribbon_points(t * 0.55, 230.0 * (1.0 + 0.15 * bloom), cx0, cy0, &mut rp);
    poly_line(&rp, 4.0 + bloom * 2.5, 0, 200, 100, true);
    poly_line(&rp, 1.6, 150, 255, 190, true);
    let mut rp2 = Vec::new();
    ribbon_points(t * 0.42 + 1.7, 170.0 * (1.0 + 0.2 * bloom), cx0, cy0, &mut rp2);
    poly_line(&rp2, 3.5 + bloom * 2.0, 220, 150, 40, true);
    poly_line(&rp2, 1.4, 255, 215, 160, true);

    // main hexagon wireframe
    let mut hp = [(0.0, 0.0); 6];
    hex_points(cx0, cy0, hex_rad, rot, &mut hp);
    poly_glow(&hp, 2.5 + bloom * 2.5, 80, 255, 140, true);

    // inner hex
    let mut hp2 = [(0.0, 0.0); 6];
    hex_points(cx0, cy0, hex_rad * 0.62, -rot * 1.3, &mut hp2);
    poly_glow(&hp2, 1.5, 40, 200, 120, true);

    // 6 tiles at octagon-ish radius, with simple glyph marks
    let tile_rad = hex_rad * 1.18;
    let mut i = 0;
    while i < 6 {
        let a = std::f64::consts::PI / 2.0 + i as f64 * std::f64::consts::PI / 3.0;
        let tx = cx0 + tile_rad * a.cos();
        let ty = cy0 + tile_rad * a.sin();
        let pulse = 0.75 + 0.25 * (t * 2.0 + i as f64).sin();
        let s = 26.0 * (1.0 + 0.25 * bloom) * pulse;
        // tile plate
        square(tx, ty, s, 12, 20, 16, false);
        // border glow
        square(tx, ty, s + 3.0, 0, 160, 90, true);
        // glyph mark: abstract per-tile mark (diamond / bar / triangle)
        let mark: f64 = (i as f64) * 1.7;
        if i % 3 == 0 {
            diamond(tx, ty, s * 0.34, s * 0.34, 180, 255, 180, false);
        } else if i % 3 == 1 {
            // vertical bar
            glow_line(tx, ty - s * 0.4, tx, ty + s * 0.4, 4.0, 200, 255, 160, false);
        } else {
            // triangle-ish: three short lines
            glow_line(tx - s * 0.35, ty + s * 0.35, tx, ty - s * 0.35, 3.0, 220, 255, 140, false);
            glow_line(tx, ty - s * 0.35, tx + s * 0.35, ty + s * 0.35, 3.0, 220, 255, 140, false);
            glow_line(tx - s * 0.35, ty + s * 0.35, tx + s * 0.35, ty + s * 0.35, 3.0, 220, 255, 140, false);
        }
        let _ = mark;
        i += 1;
    }

    // 6 gems at inner vertices, pulsing
    let mut j = 0;
    while j < 6 {
        let a = std::f64::consts::PI / 2.0 + j as f64 * std::f64::consts::PI / 3.0 + 0.3;
        let gx = cx0 + hex_rad * 0.8 * a.cos();
        let gy = cy0 + hex_rad * 0.8 * a.sin();
        let gr = 15.0 + bloom * 11.0 + (t * 3.0 + j as f64).sin() * 2.0;
        disc(gx, gy, gr * 2.8, 0, 150, 60, true);
        diamond(gx, gy, gr, gr, 210, 255, 225, false);
        j += 1;
    }

    // shockwave ring from click point
    if shock > 0.0 {
        let sr = 40.0 + age * 420.0;
        let steps = 96;
        let mut s = 0;
        while s <= steps {
            let a = s as f64 / steps as f64 * std::f64::consts::TAU;
            let rx = cx + sr * a.cos();
            let ry = cy + sr * a.sin();
            disc(rx, ry, 3.0, (60 + shock as i32 * 120) as u8, (200 + shock as i32 * 55) as u8, 120, true);
            s += 1;
        }
    }

    // stationary REDΣ wordmark on top (in framebuffer, so it shows in canvas and previews)
    blit_wordmark();

    0
}
