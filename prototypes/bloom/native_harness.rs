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
    // timeline: idle until t=1.0, then a click, bloom decays
    let mut frames: Vec<(f64, f64, f64, f64)> = Vec::new();
    let click_t = 1.0;
    let mut t = 0.0f64;
    while t <= 3.0 {
        // before the click age=0 (no bloom); after, age grows and the bloom decays
        let age_arg = if t >= click_t { t - click_t } else { 0.0 };
        frames.push((t, 400.0, 400.0, age_arg));
        t += 0.125;
    }
    std::fs::create_dir_all("frames").unwrap();
    for (i, (t, cx, cy, age)) in frames.iter().enumerate() {
        render(*t, *cx, *cy, *age);
        write_ppm(&format!("frames/f_{:03}.ppm", i));
        println!("frame {i} t={t:.2} age={age:.2}");
    }
    println!("wrote {} frames", frames.len());
}
