// Native harness: includes the real renderer and dumps frames as PPM so we can
// verify the WASM-equivalent graphics and build a preview GIF. Not shipped to the web.
include!("renderer.rs");

use std::io::Write;

fn write_ppm(path: &str) {
    let mut f = std::fs::File::create(path).unwrap();
    f.write_all(format!("P6\n{} {}\n255\n", W, H).as_bytes()).unwrap();
    let mut rgb = Vec::with_capacity(W * H * 3);
    unsafe {
        let p = base();
        for i in (0..N).step_by(4) {
            rgb.push(*p.add(i));
            rgb.push(*p.add(i + 1));
            rgb.push(*p.add(i + 2));
        }
    }
    f.write_all(&rgb).unwrap();
}

fn main() {
    // one full lap (~22s at speed 0.045), sampling every 0.2s
    let speed = 0.045;
    let mut t = 0.0f64;
    let mut i = 0usize;
    std::fs::create_dir_all("frames").unwrap();
    while t <= 22.0 {
        render(t, 400.0, 400.0, speed, 0.0);
        write_ppm(&format!("frames/f_{:03}.ppm", i));
        t += 0.2;
        i += 1;
    }
    println!("wrote {} frames", i);
}