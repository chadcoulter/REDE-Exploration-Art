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
// A traveling shine sweep brightens the glyph fill as it crosses (animation inside
// the text); the dark outline is left untouched so legibility holds.
// Drawn in the framebuffer so it appears in the canvas AND any exported frames/GIF.
fn blit_wordmark(t: f64) {
    if WM.len() < WM_W * WM_H * 4 { return; }
    let ox = (W as isize - WM_W as isize) / 2;
    let oy = (H as isize - WM_H as isize) / 2;
    for y in 0..WM_H {
        for x in 0..WM_W {
            let i = (y * WM_W + x) * 4;
            let a = WM[i + 3] as u32;
            if a == 0 { continue; }
            let mut rr = WM[i] as u32;
            let mut gg = WM[i + 1] as u32;
            let mut bb = WM[i + 2] as u32;
            let sum = rr + gg + bb;
            if sum > 400 {
                // traveling diagonal shine band
                let sweep = (x as f64 * 0.035 + y as f64 * 0.02 - t * 4.0).sin();
                let s = sweep * 0.5 + 0.5;
                let boost = 1.0 + 1.1 * s * s;
                rr = (rr as f64 * boost) as u32;
                gg = (gg as f64 * boost) as u32;
                bb = (bb as f64 * boost) as u32;
                let w = (s * s * 120.0) as u32; // push toward white at the band peak
                rr = (rr + w).min(255);
                gg = (gg + w).min(255);
                bb = (bb + w).min(255);
            }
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
                *p = ((rr * ar + dr * inv) / 65535) as u8;
                *p.add(1) = ((gg * ar + dg * inv) / 65535) as u8;
                *p.add(2) = ((bb * ar + db * inv) / 65535) as u8;
                *p.add(3) = 255;
            }
        }
    }
}

// Animated motes drifting inside the wordmark area (behind the glyphs).
fn draw_logo_interior(t: f64) {
    let lx0 = (W as f64 - WM_W as f64) / 2.0;
    let ly0 = (H as f64 - WM_H as f64) / 2.0;
    let mw0 = lx0 + 6.0; let mw1 = lx0 + WM_W as f64 - 6.0;
    let mh0 = ly0 + 6.0; let mh1 = ly0 + WM_H as f64 - 6.0;
    let bw = mw1 - mw0; let bh = mh1 - mh0;
    let npart = 110;
    let mut i = 0;
    while i < npart {
        let f = i as f64;
        let bx = mw0 + bw * (0.10 + 0.80 * (f * 0.61803398875).fract());
        let by = mh0 + bh * (0.12 + 0.76 * (f * 0.41421356237).fract());
        let rad = 5.0 + (f * 0.23).fract() * 16.0;
        let spd = 0.35 + (f * 0.17).fract() * 1.15;
        let ph = f * 2.39996322973;
        let x = bx + rad * (t * spd + ph).cos();
        let y = by + rad * 0.65 * (t * spd * 1.27 + ph).sin();
        let br = 30.0 + (f * 0.37).fract() * 220.0;
        let rr = 0.8 + (f * 0.11).fract() * 2.0;
        let (r, g, b) = match i % 3 {
            0 => (120u8, 255u8, 220u8),
            1 => (80u8, 255u8, 150u8),
            _ => (150u8, 255u8, 255u8),
        };
        let k = br / 255.0;
        disc(x, y, rr, (r as f64 * k) as u8, (g as f64 * k) as u8, (b as f64 * k) as u8, true);
        i += 1;
    }
}

// Neon-bordered rounded frame around the wordmark: pulsing glow + a bright comet
// traveling around the perimeter.
fn draw_logo_frame(t: f64) {
    let fw = WM_W as f64 + 52.0; let fh = WM_H as f64 + 52.0; let fr = 24.0;
    let cx = W as f64 / 2.0; let cy = H as f64 / 2.0;
    let n = 240;
    let pulse = 0.72 + 0.28 * (t * 1.8).sin();
    let p = round_rect_perimeter(fw, fh, fr);
    let mut k = 0;
    while k < n {
        let s0 = k as f64 / n as f64 * p;
        let s1 = (k + 1) as f64 / n as f64 * p;
        let (ax, ay) = round_rect_point(fw, fh, fr, s0);
        let (bx, by) = round_rect_point(fw, fh, fr, s1);
        let (ax, ay, bx, by) = (ax + cx, ay + cy, bx + cx, by + cy);
        glow_line(ax, ay, bx, by, 14.0, 0, (120.0 * pulse) as u8, (60.0 * pulse) as u8, true); // wide halo
        glow_line(ax, ay, bx, by, 3.0, (110.0 * pulse) as u8, (255.0 * pulse) as u8, (185.0 * pulse) as u8, true); // core
        glow_line(ax, ay, bx, by, 1.2, (200.0 * pulse) as u8, 255, (235.0 * pulse) as u8, true); // white-hot spine
        k += 1;
    }
    // traveling comet
    let speed = 0.55;
    let com = (t * speed).rem_euclid(1.0) * p;
    let segs = 26;
    let len = 0.20 * p;
    let mut c = 0;
    while c < segs {
        let s0 = com + c as f64 / segs as f64 * len;
        let s1 = com + (c + 1) as f64 / segs as f64 * len;
        let (ax, ay) = round_rect_point(fw, fh, fr, s0);
        let (bx, by) = round_rect_point(fw, fh, fr, s1);
        glow_line(ax + cx, ay + cy, bx + cx, by + cy, 6.0, 200, 255, 240, true);
        c += 1;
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

// ---- 3D helpers: simple perspective projection + rotation ----
const FOCAL: f64 = 900.0;

#[inline]
fn persp(z: f64) -> f64 {
    FOCAL / (FOCAL + z) // z>0 farther -> smaller; z<0 closer -> bigger
}

#[inline]
fn project(x: f64, y: f64, z: f64, cx0: f64, cy0: f64) -> (f64, f64, f64) {
    let s = persp(z);
    (cx0 + x * s, cy0 + y * s, s)
}

#[inline]
fn rot_y(x: f64, y: f64, z: f64, a: f64) -> (f64, f64, f64) {
    let (c, s) = (a.cos(), a.sin());
    (x * c + z * s, y, -x * s + z * c)
}

#[inline]
fn rot_x(x: f64, y: f64, z: f64, a: f64) -> (f64, f64, f64) {
    let (c, s) = (a.cos(), a.sin());
    (x, y * c - z * s, y * s + z * c)
}

// rotate 3D points by spin (Y) then tilt (X), then project -> screen + depth scale
fn proj_pts(
    pts3d: &[(f64, f64, f64)],
    spin: f64,
    tilt: f64,
    cx0: f64,
    cy0: f64,
    out: &mut Vec<(f64, f64, f64)>,
) {
    out.clear();
    for &(x, y, z) in pts3d {
        let (x, y, z) = rot_y(x, y, z, spin);
        let (x, y, z) = rot_x(x, y, z, tilt);
        out.push(project(x, y, z, cx0, cy0));
    }
}

// draw a projected polyline with per-segment thickness scaled by depth
fn draw_proj(scr: &[(f64, f64, f64)], width: f64, r: u8, g: u8, b: u8, additive: bool) {
    for w in scr.windows(2) {
        let sc = (w[0].2 + w[1].2) * 0.5;
        glow_line(w[0].0, w[0].1, w[1].0, w[1].1, (width * sc).max(0.6), r, g, b, additive);
    }
}

// a 3D ellipse/ring (closed: last point == first)
fn ellipse_ring3d(rx: f64, ry: f64, z: f64, steps: usize, out: &mut Vec<(f64, f64, f64)>) {
    out.clear();
    for i in 0..=steps {
        let a = i as f64 / steps as f64 * std::f64::consts::TAU;
        out.push((rx * a.cos(), ry * a.sin(), z));
    }
}

// ---- rounded-rect border (for the neon frame around the wordmark) ----
fn round_rect_perimeter(w: f64, h: f64, r: f64) -> f64 {
    let r = r.min(w / 2.0).min(h / 2.0);
    2.0 * (w - 2.0 * r) + 2.0 * (h - 2.0 * r) + 2.0 * std::f64::consts::PI * r
}

// point at arc-length s (in [0,P)) around a rounded rect centered at origin
fn round_rect_point(w: f64, h: f64, r: f64, s: f64) -> (f64, f64) {
    let r = r.min(w / 2.0).min(h / 2.0);
    let p = round_rect_perimeter(w, h, r);
    let s = s.rem_euclid(p);
    let top = w - 2.0 * r;
    let right = h - 2.0 * r;
    let arcq = std::f64::consts::FRAC_PI_2 * r;
    let (x0, y0, x1, y1) = (-w / 2.0, -h / 2.0, w / 2.0, h / 2.0);
    let (tx, ty) = (x0 + r, y0 + r);
    let (trx, try_) = (x1 - r, y0 + r);
    let (brx, bry) = (x1 - r, y1 - r);
    let (blx, bly) = (x0 + r, y1 - r);
    let mut acc = 0.0;
    // top straight (tx, y0) -> (trx, y0)
    if s < acc + top { let u = (s - acc) / top.max(1e-9); return (tx + (trx - tx) * u, y0); }
    acc += top;
    // TR arc: center (trx, try_), -90deg -> 0deg
    if s < acc + arcq { let u = (s - acc) / arcq; let a = -std::f64::consts::FRAC_PI_2 + u * std::f64::consts::FRAC_PI_2; return (trx + r * a.cos(), try_ + r * a.sin()); }
    acc += arcq;
    // right straight (x1, try_) -> (x1, bry)
    if s < acc + right { let u = (s - acc) / right.max(1e-9); return (x1, try_ + (bry - try_) * u); }
    acc += right;
    // BR arc: center (brx, bry), 0 -> 90deg
    if s < acc + arcq { let u = (s - acc) / arcq; let a = u * std::f64::consts::FRAC_PI_2; return (brx + r * a.cos(), bry + r * a.sin()); }
    acc += arcq;
    // bottom straight (brx, y1) -> (blx, y1)
    if s < acc + top { let u = (s - acc) / top.max(1e-9); return (brx + (blx - brx) * u, y1); }
    acc += top;
    // BL arc: center (blx, bly), 90 -> 180deg
    if s < acc + arcq { let u = (s - acc) / arcq; let a = std::f64::consts::FRAC_PI_2 + u * std::f64::consts::FRAC_PI_2; return (blx + r * a.cos(), bly + r * a.sin()); }
    acc += arcq;
    // left straight (x0, bly) -> (x0, ty)
    if s < acc + right { let u = (s - acc) / right.max(1e-9); return (x0, bly + (ty - bly) * u); }
    acc += right;
    // TL arc: center (tx, ty), 180 -> 270deg
    let u = (s - acc) / arcq.max(1e-9);
    let a = std::f64::consts::PI + u * std::f64::consts::FRAC_PI_2;
    (tx + r * a.cos(), ty + r * a.sin())
}

// ---- end 3D helpers ----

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
    let shock = if age > 0.0 && age < 1.1 { 1.0 - age / 1.1 } else { 0.0 };

    // faint grid (subtle parallax drift on bloom)
    let goff = bloom * 18.0;
    let mut g = 0;
    while g < 14 {
        let p = g as f64 * 62.0 - goff;
        glow_line(p, 0.0, p, H as f64, 1.0, 0, 24, 0, true);
        glow_line(0.0, p, W as f64, p, 1.0, 0, 24, 0, true);
        g += 1;
    }

    // ---- 3D ribbons: tilted ellipse rings spinning around Y (foreshorten as they turn) ----
    let mut rp = Vec::new();
    ellipse_ring3d(240.0, 130.0, -140.0, 170, &mut rp);
    let mut spr = Vec::new();
    proj_pts(&rp, t * 0.50, 0.55, cx0, cy0, &mut spr);
    draw_proj(&spr, 4.0 + bloom * 2.5, 0, 200, 100, true);
    draw_proj(&spr, 1.6, 150, 255, 190, true);
    let mut rp2 = Vec::new();
    ellipse_ring3d(180.0, 100.0, 150.0, 170, &mut rp2);
    let mut spr2 = Vec::new();
    proj_pts(&rp2, -t * 0.35 + 1.7, -0.50, cx0, cy0, &mut spr2);
    draw_proj(&spr2, 3.5 + bloom * 2.0, 220, 150, 40, true);
    draw_proj(&spr2, 1.4, 255, 215, 160, true);

    // ---- 3D hexagonal prism (wireframe), spinning + tilting; blooms taller/closer ----
    let spin = t * 0.35 + bloom * 1.4;
    let tilt = 0.42;
    let hex_r = 205.0 * (1.0 + 0.22 * bloom) + shock * 90.0;
    let h = 150.0 * (1.0 + 0.35 * bloom);
    let mut top3: Vec<(f64, f64, f64)> = Vec::new();
    let mut bot3: Vec<(f64, f64, f64)> = Vec::new();
    let mut i = 0;
    while i < 6 {
        let a = i as f64 / 6.0 * std::f64::consts::TAU;
        let (x, y) = (hex_r * a.cos(), hex_r * a.sin());
        top3.push((x, y, h / 2.0));
        bot3.push((x, y, -h / 2.0));
        i += 1;
    }
    let mut top: Vec<(f64, f64, f64)> = Vec::new();
    let mut bot: Vec<(f64, f64, f64)> = Vec::new();
    proj_pts(&top3, spin, tilt, cx0, cy0, &mut top);
    proj_pts(&bot3, spin, tilt, cx0, cy0, &mut bot);
    draw_proj(&top, 2.6 + bloom * 1.5, 80, 255, 140, true);
    draw_proj(&bot, 1.8, 50, 200, 170, true);
    let mut i2 = 0;
    while i2 < 6 {
        let sc = (top[i2].2 + bot[i2].2) * 0.5;
        glow_line(top[i2].0, top[i2].1, bot[i2].0, bot[i2].1, (2.0 * sc).max(0.6), 70, 255, 170, true);
        i2 += 1;
    }

    // ---- 6 tiles on a tilted 3D ring that spins around Y (come forward / go back) ----
    let tile_spin = t * 0.30 + bloom * 1.6;
    let tile_tilt = 0.55;
    let tile_rad = 250.0 * (1.0 + 0.12 * bloom);
    let mut i3 = 0;
    while i3 < 6 {
        let a = i3 as f64 / 6.0 * std::f64::consts::TAU;
        let (lx, ly) = (tile_rad * a.cos(), tile_rad * a.sin());
        let (x, y, z) = rot_y(lx, ly, 0.0, tile_spin);
        let (x, y, z) = rot_x(x, y, z, tile_tilt);
        let (sx, sy, sc) = project(x, y, z, cx0, cy0);
        let pulse = 0.8 + 0.2 * (t * 2.0 + i3 as f64).sin();
        let s = 26.0 * (1.0 + 0.30 * bloom) * pulse * (0.65 + 0.35 * sc);
        let th = 5.0 * sc;
        square(sx + th * 0.7, sy + th * 0.9, s, 5, 9, 9, false); // extrusion/thickness
        square(sx, sy, s, 12, 22, 18, false); // front plate
        square(sx, sy, s + 3.0 * sc, 0, 165, 95, true); // border glow
        if i3 % 3 == 0 {
            diamond(sx, sy, s * 0.34, s * 0.34, 180, 255, 180, false);
        } else if i3 % 3 == 1 {
            glow_line(sx, sy - s * 0.4, sx, sy + s * 0.4, 4.0, 200, 255, 160, false);
        } else {
            glow_line(sx - s * 0.35, sy + s * 0.35, sx, sy - s * 0.35, 3.0, 220, 255, 140, false);
            glow_line(sx, sy - s * 0.35, sx + s * 0.35, sy + s * 0.35, 3.0, 220, 255, 140, false);
            glow_line(sx - s * 0.35, sy + s * 0.35, sx + s * 0.35, sy + s * 0.35, 3.0, 220, 255, 140, false);
        }
        i3 += 1;
    }

    // ---- 6 gems on a smaller tilted 3D orbit, sparkling, depth-scaled ----
    let gem_spin = -t * 0.42 + bloom * 1.2;
    let gem_tilt = -0.35;
    let gem_rad = 175.0 * (1.0 + 0.18 * bloom);
    let mut j = 0;
    while j < 6 {
        let a = j as f64 / 6.0 * std::f64::consts::TAU + 0.3;
        let (lx, ly) = (gem_rad * a.cos(), gem_rad * a.sin());
        let (x, y, z) = rot_y(lx, ly, 0.0, gem_spin);
        let (x, y, z) = rot_x(x, y, z, gem_tilt);
        let (sx, sy, sc) = project(x, y, z, cx0, cy0);
        let gr = (14.0 + bloom * 12.0) * (0.6 + 0.4 * sc) + (t * 3.0 + j as f64).sin() * 1.5;
        disc(sx, sy, gr * 2.8 * sc, 0, 150, 60, true);
        diamond(sx, sy, gr * sc, gr * sc, 200, 255, 225, false);
        disc(sx - gr * 0.35 * sc, sy - gr * 0.4 * sc, gr * 0.35 * sc, 255, 255, 240, true); // specular
        j += 1;
    }

    // shockwave ring from click point — squashed (reads as a 3D ripple) + trailing ring
    if shock > 0.0 {
        let steps = 96;
        let squash = 0.62;
        let sr = 40.0 + age * 460.0;
        let mut s = 0;
        while s <= steps {
            let a = s as f64 / steps as f64 * std::f64::consts::TAU;
            let rx = cx + sr * a.cos();
            let ry = cy + sr * squash * a.sin();
            disc(rx, ry, 3.0 + (1.0 - shock) * 2.0, (60 + shock as i32 * 120) as u8, (200 + shock as i32 * 55) as u8, 120, true);
            s += 1;
        }
        let sr2 = sr * 1.14;
        let mut s2 = 0;
        while s2 <= steps {
            let a = s2 as f64 / steps as f64 * std::f64::consts::TAU;
            let rx = cx + sr2 * a.cos();
            let ry = cy + sr2 * squash * a.sin();
            disc(rx, ry, 2.0, (40 + shock as i32 * 90) as u8, (150 + shock as i32 * 70) as u8, 110, true);
            s2 += 1;
        }
    }

    // logo interior (motes behind glyphs), neon frame, then the wordmark with its shine sweep
    draw_logo_interior(t);
    draw_logo_frame(t);
    blit_wordmark(t);

    0
}
