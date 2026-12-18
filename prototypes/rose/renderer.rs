// REDE-Exploration-Art / rose prototype
// WASM renderer: a procedural rose whose petals spiral outward. The bloom opens
// and closes on a slow loop (and pulses on a click), and the hue is supplied by
// the caller so the page can let the user change the color.
//
// Exports (no wasm-bindgen):
//   memory / fb_ptr() / fb_len() / render(t, cx, cy, age, hue)
//     t = seconds (drives the open/close animation), age = sec since click (pulse),
//     hue = 0..1 flower color

const W: usize = 800;
const H: usize = 800;
const N: usize = W * H * 4;

static mut FB: [u8; N] = [0u8; N];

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

// soft radial glow (additive, quadratic falloff)
fn glow(cx: f64, cy: f64, rad: f64, r: f64, g: f64, b: f64) {
    let x0 = (cx - rad).floor() as isize;
    let x1 = (cx + rad).ceil() as isize;
    let y0 = (cy - rad).floor() as isize;
    let y1 = (cy + rad).ceil() as isize;
    let r2 = rad * rad;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let dx = x as f64 + 0.5 - cx;
            let dy = y as f64 + 0.5 - cy;
            let d2 = dx * dx + dy * dy;
            if d2 < r2 {
                let f = 1.0 - d2 / r2;
                let f = f * f;
                add(x, y, (r * f) as i32, (g * f) as i32, (b * f) as i32);
            }
        }
    }
}

// Filled teardrop petal rooted at (bx,by), pointing along `ang` (radians).
// Length L, max half-width W, alpha-blended (0..1).
fn petal(bx: f64, by: f64, ang: f64, pl: f64, hw: f64, r: u8, g: u8, b: u8, alpha: f64) {
    if pl <= 0.0 || hw <= 0.0 {
        return;
    }
    let ca = ang.cos();
    let sa = ang.sin();
    // tight bbox: base, tip, and mid +/- half-width perpendicular
    let tipx = bx + pl * ca;
    let tipy = by + pl * sa;
    let midx = bx + 0.5 * pl * ca;
    let midy = by + 0.5 * pl * sa;
    let pxx = -sa;
    let pyy = ca;
    let xs = [bx, tipx, midx + hw * pxx, midx - hw * pxx];
    let ys = [by, tipy, midy + hw * pyy, midy - hw * pyy];
    let x0 = (xs.iter().cloned().fold(f64::INFINITY, f64::min) - 2.0).floor() as isize;
    let x1 = (xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max) + 2.0).ceil() as isize;
    let y0 = (ys.iter().cloned().fold(f64::INFINITY, f64::min) - 2.0).floor() as isize;
    let y1 = (ys.iter().cloned().fold(f64::NEG_INFINITY, f64::max) + 2.0).ceil() as isize;
    // alpha in 0..1 -> 16-bit (full opacity = 65535)
    let ar = (alpha.clamp(0.0, 1.0) * 65535.0) as u32;
    let inv = 65535 - ar;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let dx = x as f64 + 0.5 - bx;
            let dy = y as f64 + 0.5 - by;
            let lx = dx * ca + dy * sa;
            let ly = -dx * sa + dy * ca;
            if lx < 0.0 || lx > pl {
                continue;
            }
            let d = lx / pl;
            // teardrop profile: pointed base, widest mid-outer, pointed tip
            let prof = (d.min(1.0).max(0.0) * std::f64::consts::PI).sin().powf(0.75);
            if ly.abs() <= hw * prof {
                // Shaded edges (no outline): darken softly toward the petal rim and
                // a touch toward the base, so each petal reads as a form with volume.
                let edge_t = if hw * prof > 1e-6 {
                    (ly.abs() / (hw * prof)).min(1.0)
                } else {
                    1.0
                };
                let sh = (1.0
                    - 0.26 * edge_t.powf(2.0)
                    - 0.08 * (1.0 - d).powi(2))
                    .max(0.0);
                let sr = (r as f64 * sh) as u8;
                let sg = (g as f64 * sh) as u8;
                let sb = (b as f64 * sh) as u8;
                unsafe {
                    let i = (y as usize * W + x as usize) * 4;
                    let p = base().add(i);
                    let dr = *p as u32;
                    let dg = *p.add(1) as u32;
                    let db = *p.add(2) as u32;
                    *p = ((sr as u32 * ar + dr * inv) / 65535) as u8;
                    *p.add(1) = ((sg as u32 * ar + dg * inv) / 65535) as u8;
                    *p.add(2) = ((sb as u32 * ar + db * inv) / 65535) as u8;
                }
            }
        }
    }
}

// vivid HSV -> RGB (max channel 255, min 0)
fn hue_rgb(h: f64) -> (u8, u8, u8) {
    let h = h - h.floor();
    let r = h * 6.0;
    let i = r.floor() as i32;
    let f = r - i as f64;
    let p = 0.0;
    let q = 1.0 - f;
    let t = f;
    let (r1, g1, b1) = match ((i % 6) + 6) % 6 {
        0 => (1.0, t, p),
        1 => (q, 1.0, p),
        2 => (p, 1.0, t),
        3 => (p, q, 1.0),
        4 => (t, p, 1.0),
        _ => (1.0, p, q),
    };
    (
        (r1 * 255.0) as u8,
        (g1 * 255.0) as u8,
        (b1 * 255.0) as u8,
    )
}

fn draw_rose(cx: f64, cy: f64, t: f64, hue: f64, bloom: f64) {
    let (hr, hg, hb) = hue_rgb(hue);
    let (cr, cg, cb) = hue_rgb((hue + 0.55) % 1.0); // complementary accent for the eye

    // background: near-black with a soft hue-tinted radial glow behind the rose
    glow(cx, cy, 430.0, hr as f64 * 0.10, hg as f64 * 0.10, hb as f64 * 0.10);

    // global size/spread: closed = small tight bud, open = full flower
    let s = 0.42 + 0.58 * bloom;

    // --- petals: layered whorls, inner tight -> outer spread
    let layers = 6;
    let max_petals = 240usize;
    let mut placed = 0usize;
    'layers: for layer in 0..layers {
        let lf = layer as f64 / (layers - 1) as f64; // 0 inner .. 1 outer
        let radius = (18.0 + 150.0 * lf.powf(1.15)) * s;
        let count = 7 + (layer as f64 * 4.0).floor() as usize;
        let len = (40.0 + 130.0 * lf) * s;
        let wid = (16.0 + 72.0 * lf) * s;
        let off = layer as f64 * 1.1 + t * 0.05;
        for j in 0..count {
            if placed >= max_petals {
                break 'layers;
            }
            let a = off + j as f64 * std::f64::consts::TAU / count as f64;
            // base near the layer radius; petal points outward with a tangential curl
            let bx = cx + radius * a.cos();
            let by = cy + radius * a.sin();
            let pang = a + 0.55;
            let shade = 0.7 + 0.3 * lf; // inner a touch deeper, outer brighter
            let rr = (hr as f64 * shade) as u8;
            let gg = (hg as f64 * shade) as u8;
            let bb = (hb as f64 * shade) as u8;
            petal(bx, by, pang, len, wid, rr, gg, bb, 0.94);
            placed += 1;
        }
    }

    // --- a few long outer accent petals for the open "petal" silhouette
    for k in 0..16 {
        let a = t * 0.3 + k as f64 * std::f64::consts::TAU / 16.0;
        let radius = (150.0 + 50.0 * bloom) * s;
        let bx = cx + radius * a.cos();
        let by = cy + radius * a.sin();
        let pang = a + 0.7;
        let rr = (hr as f64 * 1.12).min(255.0) as u8;
        let gg = (hg as f64 * 1.12).min(255.0) as u8;
        let bb = (hb as f64 * 1.12).min(255.0) as u8;
        petal(bx, by, pang, (110.0 + 60.0 * bloom) * s, (34.0 + 26.0 * bloom) * s, rr, gg, bb, 0.45);
    }

    // --- center eye: complementary glow + stamens + bright core
    let eye_r = (24.0 + 30.0 * bloom) * s;
    for k in 0..24 {
        let a = t * 0.8 + k as f64 * std::f64::consts::TAU / 24.0;
        let rr = (cr as f64 * 1.15).min(255.0) as u8;
        let gg = (cg as f64 * 1.15).min(255.0) as u8;
        let bb = (cb as f64 * 1.15).min(255.0) as u8;
        let ex = cx + (16.0 + 6.0 * bloom) * a.cos();
        let ey = cy + (16.0 + 6.0 * bloom) * a.sin();
        glow_line2(cx, cy, ex, ey, 2.5, rr, gg, bb);
    }
    glow(cx, cy, eye_r * 2.4, cr as f64 * 0.55, cg as f64 * 0.55, cb as f64 * 0.55);
    disc(cx, cy, eye_r, (cr as f64 * 0.95).min(255.0) as u8, (cg as f64 * 0.95).min(255.0) as u8, (cb as f64 * 0.95).min(255.0) as u8, false);
    disc(cx, cy, eye_r * 0.45, 255, 250, 235, false);
}

fn glow_line2(x0: f64, y0: f64, x1: f64, y1: f64, width: f64, r: u8, g: u8, b: u8) {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let len = (dx * dx + dy * dy).sqrt();
    if len == 0.0 {
        disc(x0, y0, width, r, g, b, true);
        return;
    }
    let steps = (len / (width * 0.5)).ceil() as isize;
    for i in 0..=steps {
        let t = i as f64 / steps as f64;
        disc(x0 + dx * t, y0 + dy * t, width * 0.5, r, g, b, true);
    }
}

include!("text_meta.rs");
static TXT: &[u8] = include_bytes!("text.rgba");

// Blit the script "I LOVE YOU" light-pen sprite: reveal left-to-right by a
// writing progress, hold, then fade out; loops. A glowing pen tip marks the
// frontier while writing. Drawn over the rose.
fn blit_text(t: f64, cx: f64, cy: f64) {
    let write_d = 3.2;
    let hold_d = 1.1;
    let fade_d = 1.9;
    let cycle = write_d + hold_d + fade_d;
    let phase = t % cycle;
    let (progress, fade, pen_on) = if phase < write_d {
        (phase / write_d, 1.0, true)
    } else if phase < write_d + hold_d {
        (1.0, 1.0, false)
    } else {
        let fp = (phase - (write_d + hold_d)) / fade_d;
        (1.0, (1.0 - fp).max(0.0), false)
    };
    let frontier = progress * TW as f64;
    let ox = cx - TW as f64 / 2.0;
    let oy = (cy + 60.0) - TH as f64 / 2.0;
    for y in 0..TH {
        for x in 0..TW {
            let i = (y * TW + x) * 4;
            let a = TXT[i + 3] as f64 / 255.0;
            if a <= 0.0 || (x as f64) >= frontier {
                continue;
            }
            let alpha = (a * fade).clamp(0.0, 1.0);
            if alpha <= 0.0 {
                continue;
            }
            let xi = (ox + x as f64).round() as isize;
            let yi = (oy + y as f64).round() as isize;
            if xi < 0 || yi < 0 || xi >= W as isize || yi >= H as isize {
                continue;
            }
            let di = (yi as usize * W + xi as usize) * 4;
            let r = TXT[i] as u32;
            let g = TXT[i + 1] as u32;
            let b = TXT[i + 2] as u32;
            let ar = (alpha * 65535.0) as u32;
            let inv = 65535 - ar;
            unsafe {
                let p = base().add(di);
                let dr = *p as u32;
                let dg = *p.add(1) as u32;
                let db = *p.add(2) as u32;
                *p = ((r * ar + dr * inv) / 65535) as u8;
                *p.add(1) = ((g * ar + dg * inv) / 65535) as u8;
                *p.add(2) = ((b * ar + db * inv) / 65535) as u8;
            }
        }
    }
    // glowing pen tip at the frontier while writing
    if pen_on && progress > 0.002 && progress < 0.998 {
        let px = ox + frontier;
        let py = oy + TH as f64 / 2.0;
        let pulse = 0.85 + 0.15 * (t * 9.0).sin();
        glow(px, py, 24.0, 255.0 * pulse, 255.0 * pulse, 240.0 * pulse);
        disc(px, py, 6.0, 255, 255, 248, false);
        disc(px, py, 2.5, 255, 255, 255, false);
    }
}

include!("text2_meta.rs");
static TXT2: &[u8] = include_bytes!("text2.rgba");

// Static "To Debra:" caption: always fully visible, no animation, drawn above
// the "I LOVE YOU" writing (which sits at cy+60).
fn blit_caption(cx: f64, cy: f64) {
    let ox = cx - TW2 as f64 / 2.0;
    let ily_center = cy + 60.0;
    let gap = 70.0;
    let oy = ily_center - TH as f64 / 2.0 - gap - TH2 as f64 / 2.0;
    for y in 0..TH2 {
        for x in 0..TW2 {
            let i = (y * TW2 + x) * 4;
            let a = TXT2[i + 3] as f64 / 255.0;
            if a <= 0.0 {
                continue;
            }
            let xi = (ox + x as f64).round() as isize;
            let yi = (oy + y as f64).round() as isize;
            if xi < 0 || yi < 0 || xi >= W as isize || yi >= H as isize {
                continue;
            }
            let di = (yi as usize * W + xi as usize) * 4;
            let r = TXT2[i] as u32;
            let g = TXT2[i + 1] as u32;
            let b = TXT2[i + 2] as u32;
            let ar = (a * 65535.0) as u32;
            let inv = 65535 - ar;
            unsafe {
                let p = base().add(di);
                let dr = *p as u32;
                let dg = *p.add(1) as u32;
                let db = *p.add(2) as u32;
                *p = ((r * ar + dr * inv) / 65535) as u8;
                *p.add(1) = ((g * ar + dg * inv) / 65535) as u8;
                *p.add(2) = ((b * ar + db * inv) / 65535) as u8;
            }
        }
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
pub extern "C" fn render(t: f64, cx: f64, cy: f64, age: f64, hue: f64) -> i32 {
    clear(5, 5, 9);
    // click pulse: briefly push the bloom open, then settle back
    let pulse = if age > 0.0 && age < 1.4 {
        (1.0 - age / 1.4) * 0.9
    } else {
        0.0
    };
    // slow open/close loop (period ~9s) plus the click pulse
    let bloom = ((0.5 - 0.5 * (t * 0.72).cos()) + pulse).clamp(0.0, 1.0);
    draw_rose(cx, cy, t, hue, bloom);
    blit_text(t, cx, cy);
    blit_caption(cx, cy);
    0
}