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
    clear(24, 38, 28);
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
    let body: u8 = 206;
    let body_g: u8 = 186;
    let body_b: u8 = 120;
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
    if paused < 0.5 {
        let u = (t * speed) % 1.0;
        draw_train(u);
    }
    0
}