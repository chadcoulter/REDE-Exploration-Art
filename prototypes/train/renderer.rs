// REDE-Exploration-Art / train prototype
// WASM renderer: a flat top-down model railway. A simple oval track (gravel bed,
// wooden ties, two rails) with a locomotive + carriages looping around it.
//
// Exports (no wasm-bindgen):
//   memory / fb_ptr() / fb_len() / render(t, cx, cy, speed, paused)
//     t = seconds (animation clock), speed = laps scaling, paused = 0/1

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

// thick line: stamp discs along the segment (radius = width/2)
fn stroke(x0: f64, y0: f64, x1: f64, y1: f64, width: f64, r: u8, g: u8, b: u8, additive: bool) {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let len = (dx * dx + dy * dy).sqrt();
    if len == 0.0 {
        disc(x0, y0, width * 0.5, r, g, b, additive);
        return;
    }
    let steps = (len / (width * 0.4)).ceil() as isize;
    for i in 0..=steps {
        let t = i as f64 / steps as f64;
        disc(x0 + dx * t, y0 + dy * t, width * 0.5, r, g, b, additive);
    }
}

// filled rotated rectangle centered (cx,cy), axes (tx,ty) tangent and (nx,ny) normal
fn fill_rect(cx: f64, cy: f64, tx: f64, ty: f64, nx: f64, ny: f64, hl: f64, hw: f64, r: u8, g: u8, b: u8) {
    let c = [
        (cx - hl * tx - hw * nx, cy - hl * ty - hw * ny),
        (cx + hl * tx - hw * nx, cy + hl * ty - hw * ny),
        (cx - hl * tx + hw * nx, cy - hl * ty + hw * ny),
        (cx + hl * tx + hw * nx, cy + hl * ty + hw * ny),
    ];
    let x0 = c.iter().map(|p| p.0).fold(f64::INFINITY, f64::min).floor() as isize;
    let x1 = c.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max).ceil() as isize;
    let y0 = c.iter().map(|p| p.1).fold(f64::INFINITY, f64::min).floor() as isize;
    let y1 = c.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max).ceil() as isize;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let dx = x as f64 + 0.5 - cx;
            let dy = y as f64 + 0.5 - cy;
            let lt = dx * tx + dy * ty;
            let ln = dx * nx + dy * ny;
            if lt.abs() <= hl && ln.abs() <= hw {
                px(x, y, r, g, b);
            }
        }
    }
}

// filled triangle (x0,y0),(x1,y1),(x2,y2)
fn fill_tri(x0: f64, y0: f64, x1: f64, y1: f64, x2: f64, y2: f64, r: u8, g: u8, b: u8) {
    let minx = x0.min(x1).min(x2).floor() as isize;
    let maxx = x0.max(x1).max(x2).ceil() as isize;
    let miny = y0.min(y1).min(y2).floor() as isize;
    let maxy = y0.max(y1).max(y2).ceil() as isize;
    let d = (y1 - y0) * (x2 - x0) - (x1 - x0) * (y2 - y0);
    if d.abs() < 1e-9 {
        return;
    }
    for y in miny..=maxy {
        for x in minx..=maxx {
            let pfx = x as f64 + 0.5;
            let pfy = y as f64 + 0.5;
            let w0 = ((y1 - pfy) * (x2 - pfx) - (y2 - pfy) * (x1 - pfx)) / d;
            let w1 = ((y2 - pfy) * (x0 - pfx) - (y0 - pfy) * (x2 - pfx)) / d;
            let w2 = ((y0 - pfy) * (x1 - pfx) - (y1 - pfy) * (x0 - pfx)) / d;
            if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                px(x, y, r, g, b);
            }
        }
    }
}

// soft additive radial glow
fn glow(cx: f64, cy: f64, rad: f64, r: u8, g: u8, b: u8, strength: f64) {
    let x0 = (cx - rad).floor() as isize;
    let x1 = (cx + rad).ceil() as isize;
    let y0 = (cy - rad).floor() as isize;
    let y1 = (cy + rad).ceil() as isize;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let dx = x as f64 + 0.5 - cx;
            let dy = y as f64 + 0.5 - cy;
            let d = (dx * dx + dy * dy).sqrt();
            if d < rad {
                let inten = (1.0 - d / rad).powi(2) * strength;
                add(
                    x,
                    y,
                    (r as f64 * inten) as i32,
                    (g as f64 * inten) as i32,
                    (b as f64 * inten) as i32,
                );
            }
        }
    }
}

// ---- oval track geometry ----
const CX: f64 = 400.0;
const CY: f64 = 400.0;
const A: f64 = 300.0; // semi-major (x)
const B: f64 = 180.0; // semi-minor (y)

fn ell_pt(u: f64) -> (f64, f64) {
    let a = u * std::f64::consts::TAU;
    (CX + A * a.cos(), CY + B * a.sin())
}

// outward normal (unit)
fn ell_normal(u: f64) -> (f64, f64) {
    let a = u * std::f64::consts::TAU;
    let (c, s) = (a.cos(), a.sin());
    let len = ((c / A).powi(2) + (s / B).powi(2)).sqrt();
    (c / A / len, s / B / len)
}

// tangent (unit, direction of increasing u)
fn ell_tan(u: f64) -> (f64, f64) {
    let a = u * std::f64::consts::TAU;
    let (c, s) = (a.cos(), a.sin());
    let tx = -A * s;
    let ty = B * c;
    let len = (tx * tx + ty * ty).sqrt();
    (tx / len, ty / len)
}

// rotate local (lx,ly) by the tangent (tx,ty) around (px,py)
fn place(px: f64, py: f64, tx: f64, ty: f64, lx: f64, ly: f64) -> (f64, f64) {
    (px + lx * tx - ly * ty, py + lx * ty + ly * tx)
}

fn draw_ground() {
    clear(200, 210, 212);
}

fn draw_track() {
    let bed_r = 96u8;
    let bed_g = 80u8;
    let bed_b = 62u8;
    let bed_hw = 24.0; // bed half-width

    // gravel bed: thick oval stroke
    let steps = 300;
    for i in 0..=steps {
        let u = i as f64 / steps as f64;
        let (x, y) = ell_pt(u);
        disc(x, y, bed_hw, bed_r, bed_g, bed_b, false);
    }

    // wooden ties across the bed (distinct rectangles with gaps so the bed shows)
    let ties = 84;
    let tr: u8 = 172;
    let tg: u8 = 124;
    let tb: u8 = 80;
    for i in 0..ties {
        let u = i as f64 / ties as f64;
        let (x, y) = ell_pt(u);
        let (tx, ty) = ell_tan(u);
        let (nx, ny) = ell_normal(u);
        fill_rect(x, y, tx, ty, nx, ny, 8.0, 19.0, tr, tg, tb);
    }

    // two rails, offset along the normal
    let rail_off = bed_hw - 6.0;
    let rail_r: u8 = 46;
    let rail_g: u8 = 46;
    let rail_b: u8 = 50;
    for s in [-1.0, 1.0] {
        for i in 0..=500 {
            let u = i as f64 / 500.0;
            let (x, y) = ell_pt(u);
            let (nx, ny) = ell_normal(u);
            let ox = x + nx * rail_off * s;
            let oy = y + ny * rail_off * s;
            disc(ox, oy, 2.4, rail_r, rail_g, rail_b, false);
        }
    }
}

// draw a locomotive (local +X = forward)
fn draw_loco(px: f64, py: f64, tx: f64, ty: f64) {
    let red: u8 = 178;
    let red_d: u8 = 120;
    let black: u8 = 34;
    // body
    let (x0, y0) = place(px, py, tx, ty, -40.0, 0.0);
    let (x1, y1) = place(px, py, tx, ty, 34.0, 0.0);
    stroke(x0, y0, x1, y1, 30.0, red, 30, 28, false);
    // cab (front, slightly taller width)
    let (cx0, cy0) = place(px, py, tx, ty, 24.0, 0.0);
    let (cx1, cy1) = place(px, py, tx, ty, 46.0, 0.0);
    stroke(cx0, cy0, cx1, cy1, 34.0, red_d, 22, 22, false);
    // cab window strip
    let (wx0, wy0) = place(px, py, tx, ty, 28.0, 0.0);
    let (wx1, wy1) = place(px, py, tx, ty, 42.0, 0.0);
    stroke(wx0, wy0, wx1, wy1, 20.0, 150, 190, 210, false);
    // chimney
    let (hx0, hy0) = place(px, py, tx, ty, -22.0, -8.0);
    disc(hx0, hy0, 7.0, black, black, black + 4, false);
    // cowcatcher
    let (kx0, ky0) = place(px, py, tx, ty, 44.0, -10.0);
    let (kx1, ky1) = place(px, py, tx, ty, 58.0, 0.0);
    let (kx2, ky2) = place(px, py, tx, ty, 44.0, 10.0);
    stroke(kx0, ky0, kx1, ky1, 6.0, black, black, black + 4, false);
    stroke(kx1, ky1, kx2, ky2, 6.0, black, black, black + 4, false);
    // wheels (two rows of small dark discs)
    for &lx in &[-30.0, -12.0, 8.0, 30.0] {
        for &ly in &[-14.0, 14.0] {
            let (wx, wy) = place(px, py, tx, ty, lx, ly);
            disc(wx, wy, 6.0, 24, 24, 28, false);
        }
    }
    // headlight
    let (lx2, ly2) = place(px, py, tx, ty, 44.0, 0.0);
    disc(lx2, ly2, 6.0, 255, 240, 180, false);
    disc(lx2, ly2, 12.0, 120, 110, 60, true);
}

// draw a carriage (local +X = forward)
fn draw_car(px: f64, py: f64, tx: f64, ty: f64) {
    let body: u8 = 64;
    let body_g: u8 = 116;
    let body_b: u8 = 196;
    // body
    let (x0, y0) = place(px, py, tx, ty, -34.0, 0.0);
    let (x1, y1) = place(px, py, tx, ty, 30.0, 0.0);
    stroke(x0, y0, x1, y1, 26.0, body, body_g, body_b, false);
    // roof
    let (rx0, ry0) = place(px, py, tx, ty, -32.0, 0.0);
    let (rx1, ry1) = place(px, py, tx, ty, 28.0, 0.0);
    stroke(rx0, ry0, rx1, ry1, 20.0, 232, 224, 196, false);
    // windows
    for &lx in &[-22.0, -6.0, 10.0] {
        let (wx0, wy0) = place(px, py, tx, ty, lx, -9.0);
        let (wx1, wy1) = place(px, py, tx, ty, lx + 8.0, -9.0);
        stroke(wx0, wy0, wx1, wy1, 7.0, 140, 180, 210, false);
        let (wx0, wy0) = place(px, py, tx, ty, lx, 9.0);
        let (wx1, wy1) = place(px, py, tx, ty, lx + 8.0, 9.0);
        stroke(wx0, wy0, wx1, wy1, 7.0, 140, 180, 210, false);
    }
    // wheels
    for &lx in &[-24.0, -4.0, 16.0] {
        for &ly in &[-13.0, 13.0] {
            let (wx, wy) = place(px, py, tx, ty, lx, ly);
            disc(wx, wy, 5.0, 24, 24, 28, false);
        }
    }
}

fn draw_train(u: f64) {
    let du = 0.062;
    // loco at u, carriages behind
    let (x, y) = ell_pt(u);
    let (tx, ty) = ell_tan(u);
    draw_loco(x, y, tx, ty);
    // carriage 1
    let u1 = u - du;
    let (x1, y1) = ell_pt(u1);
    let (tx1, ty1) = ell_tan(u1);
    draw_car(x1, y1, tx1, ty1);
    // carriage 2
    let u2 = u - du * 2.0;
    let (x2, y2) = ell_pt(u2);
    let (tx2, ty2) = ell_tan(u2);
    draw_car(x2, y2, tx2, ty2);
}

// stamp discs around a circle (ring)
fn circle(cx: f64, cy: f64, rad: f64, r: u8, g: u8, b: u8, additive: bool) {
    let steps = (std::f64::consts::TAU * rad / 2.0).ceil().max(8.0) as isize;
    for i in 0..=steps {
        let a = i as f64 / steps as f64 * std::f64::consts::TAU;
        disc(cx + rad * a.cos(), cy + rad * a.sin(), 1.7, r, g, b, additive);
    }
}

// ---- Christmas village ----

fn draw_house(cx: f64, cy: f64, s: f64, body: u8, roof: u8) {
    let half = s / 2.0;
    // body square (slightly shaded)
    fill_rect(cx, cy, 1.0, 0.0, 0.0, 1.0, half, half, body, body.wrapping_sub(20), body.wrapping_sub(36));
    // roof triangle (apex up)
    fill_tri(cx - half, cy + half * 0.35, cx + half, cy + half * 0.35, cx, cy - s * 0.62, roof, roof.wrapping_sub(30), roof.wrapping_sub(50));
    // snow on roof
    fill_tri(cx - half * 0.8, cy + half * 0.28, cx + half * 0.8, cy + half * 0.28, cx, cy - s * 0.52, 238, 242, 240);
    // door
    fill_rect(cx, cy + half * 0.82, 1.0, 0.0, 0.0, 1.0, half * 0.16, half * 0.22, 60, 52, 48);
    // two lit windows (warm) with glow
    for wx in [cx - half * 0.42, cx + half * 0.42] {
        let wcol: u8 = 255;
        let wng: u8 = 210;
        let wbl: u8 = 120;
        glow(wx, cy + half * 0.62, half * 0.9, 255, 200, 110, 0.5);
        fill_rect(wx, cy + half * 0.62, 1.0, 0.0, 0.0, 1.0, half * 0.2, half * 0.16, wcol, wng, wbl);
    }
}

fn draw_tree(cx: f64, cy: f64, h: f64) {
    // trunk
    fill_rect(cx, cy + h * 0.18, 1.0, 0.0, 0.0, 1.0, h * 0.07, h * 0.12, 96, 72, 52);
    // three foliage tiers
    let green: u8 = 52;
    let green_d: u8 = 34;
    fill_tri(cx - h * 0.42, cy + h * 0.12, cx + h * 0.42, cy + h * 0.12, cx, cy - h * 0.30, green, green_d, green_d);
    fill_tri(cx - h * 0.55, cy - h * 0.05, cx + h * 0.55, cy - h * 0.05, cx, cy - h * 0.48, green, green_d, green_d);
    fill_tri(cx - h * 0.40, cy - h * 0.32, cx + h * 0.40, cy - h * 0.32, cx, cy - h * 0.80, green_d, green_d, green);
    // snow caps on the tiers
    fill_tri(cx - h * 0.40, cy + h * 0.10, cx + h * 0.40, cy + h * 0.10, cx, cy - h * 0.24, 226, 232, 232);
    fill_tri(cx - h * 0.50, cy - h * 0.02, cx + h * 0.50, cy - h * 0.02, cx, cy - h * 0.44, 226, 232, 232);
    // star on top
    fill_tri(cx, cy - h * 1.02, cx - h * 0.10, cy - h * 0.90, cx + h * 0.10, cy - h * 0.90, 250, 220, 90);
}

fn draw_lamp(cx: f64, cy: f64, t: f64) {
    let flick = 1.0 + 0.10 * (t * 7.0 + cx).sin();
    // pole base + post
    disc(cx, cy, 5.0, 60, 56, 52, false);
    stroke(cx, cy, cx, cy - 14.0, 4.0, 70, 66, 62, false);
    // lamp head + warm glow (pulsing)
    glow(cx, cy - 20.0, 26.0 * flick, 255, 200, 110, 0.55);
    disc(cx, cy - 20.0, 7.0, 255, 236, 170, false);
    disc(cx, cy - 20.0, 3.0, 255, 250, 220, false);
}

// carousel that rotates its horses (animatronic)
fn draw_carousel(cx: f64, cy: f64, t: f64) {
    let r = 52.0;
    // base platform
    disc(cx, cy, r, 92, 74, 58, false);
    circle(cx, cy, r - 3.0, 150, 120, 80, false);
    // canopy
    disc(cx, cy, r * 0.78, 176, 64, 60, false);
    disc(cx, cy, r * 0.60, 214, 96, 88, false);
    circle(cx, cy, r * 0.78, 240, 220, 180, false);
    // rotating poles + horses
    let horses = 6;
    let rot = t * 0.9;
    for k in 0..horses {
        let a = rot + k as f64 / horses as f64 * std::f64::consts::TAU;
        let hx = cx + (r * 0.52) * a.cos();
        let hy = cy + (r * 0.52) * a.sin();
        // pole to center
        stroke(cx, cy, hx, hy, 2.5, 120, 100, 70, false);
        // horse body + head
        disc(hx, hy, 7.0, 240, 236, 220, false);
        disc(hx + 6.0, hy - 3.0, 4.0, 240, 236, 220, false);
        disc(hx, hy - 4.0, 2.0, 180, 120, 80, false);
    }
    // central pole
    disc(cx, cy, 6.0, 120, 100, 70, false);
}

// clock tower with moving hands (animatronic)
fn draw_clock_tower(cx: f64, cy: f64, t: f64) {
    let s = 46.0;
    let half = s / 2.0;
    // body
    fill_rect(cx, cy, 1.0, 0.0, 0.0, 1.0, half, half, 196, 192, 182);
    // roof
    fill_tri(cx - half, cy + half * 0.4, cx + half, cy + half * 0.4, cx, cy - s * 0.7, 96, 70, 110);
    // snow on roof
    fill_tri(cx - half * 0.8, cy + half * 0.3, cx + half * 0.8, cy + half * 0.3, cx, cy - s * 0.55, 236, 240, 240);
    // clock face
    let fr = half * 0.62;
    disc(cx, cy - half * 0.1, fr, 250, 246, 230, false);
    circle(cx, cy - half * 0.1, fr, 120, 110, 100, false);
    // hands (minute fast, hour slow)
    let min_a = t * 1.2;
    let hr_a = t * 0.12 + 1.0;
    let (fx, fy) = (cx, cy - half * 0.1);
    let (mx0, my0) = (fx + 14.0 * min_a.cos(), fy + 14.0 * min_a.sin());
    stroke(fx, fy, mx0, my0, 3.0, 40, 40, 50, false);
    let (hx0, hy0) = (fx + 8.0 * hr_a.cos(), fy + 8.0 * hr_a.sin());
    stroke(fx, fy, hx0, hy0, 4.0, 40, 40, 50, false);
    disc(fx, fy, 3.0, 40, 40, 50, false);
}

// fountain with a spinning water wheel (animatronic)
fn draw_fountain(cx: f64, cy: f64, t: f64) {
    let r = 40.0;
    // basin
    disc(cx, cy, r, 150, 148, 140, false);
    disc(cx, cy, r * 0.82, 120, 170, 210, false);
    // water wheel
    let wr = r * 0.5;
    circle(cx, cy, wr, 90, 80, 90, false);
    let rot = t * 2.4;
    let paddles = 8;
    for k in 0..paddles {
        let a = rot + k as f64 / paddles as f64 * std::f64::consts::TAU;
        let px = cx + wr * a.cos();
        let py = cy + wr * a.sin();
        fill_rect(px, py, -a.sin(), a.cos(), a.cos(), a.sin(), 4.0, 3.0, 120, 110, 100);
    }
    disc(cx, cy, 6.0, 90, 80, 90, false);
    // water jets
    for k in 0..5 {
        let a = k as f64 / 5.0 * std::f64::consts::TAU + t * 0.6;
        let jx = cx + (r * 0.55) * a.cos();
        let jy = cy + (r * 0.55) * a.sin();
        disc(jx, jy, 3.0, 170, 210, 240, false);
    }
}

// falling snow
fn draw_snow(t: f64) {
    let n = 140;
    for i in 0..n {
        let x0 = (i * 73) % W;
        let y0 = (i * 151) % H;
        let sp = 30.0 + (i % 6) as f64 * 14.0;
        let drift = 10.0 * (i % 3) as f64;
        let x = ((x0 as f64 + t * drift) % W as f64) as isize;
        let y = ((y0 as f64 + t * sp) % H as f64) as isize;
        let rad = if i % 5 == 0 { 2.0 } else { 1.2 };
        disc(x as f64, y as f64, rad, 245, 248, 248, false);
    }
}

fn draw_village(t: f64) {
    // inside the oval: animatronic focal points (train circles them)
    draw_fountain(212.0, 322.0, t);
    draw_clock_tower(588.0, 322.0, t);
    draw_carousel(400.0, 404.0, t);
    // inside trees
    draw_tree(286.0, 486.0, 62.0);
    draw_tree(520.0, 486.0, 56.0);
    draw_tree(400.0, 268.0, 48.0);
    // outside the oval: framing houses, trees, lamps (warm lit)
    draw_house(70.0, 96.0, 54.0, 176, 120);
    draw_house(730.0, 120.0, 58.0, 80, 110);
    draw_house(96.0, 706.0, 52.0, 214, 96);
    draw_house(712.0, 690.0, 56.0, 120, 96);
    draw_tree(150.0, 150.0, 54.0);
    draw_tree(650.0, 170.0, 60.0);
    draw_tree(150.0, 650.0, 58.0);
    draw_tree(660.0, 640.0, 54.0);
    // lamps around the track
    draw_lamp(400.0, 168.0, t);
    draw_lamp(400.0, 640.0, t);
    draw_lamp(64.0, 400.0, t);
    draw_lamp(744.0, 400.0, t);
    draw_lamp(180.0, 236.0, t);
    draw_lamp(620.0, 236.0, t);
    draw_lamp(180.0, 572.0, t);
    draw_lamp(620.0, 572.0, t);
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
pub extern "C" fn render(t: f64, cx: f64, cy: f64, speed: f64, paused: f64) -> i32 {
    let _ = (cx, cy);
    draw_ground();
    draw_track();
    draw_village(t);
    if paused < 0.5 {
        let u = (t * speed) % 1.0;
        draw_train(u);
    }
    draw_snow(t);
    0
}