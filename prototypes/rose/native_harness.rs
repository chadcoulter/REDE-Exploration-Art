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
    // Timeline: slow bloom loop (closed -> open -> closed -> open) with a slowly
    // cycling hue, so the GIF shows both the bloom animation and color change.
    // t in seconds; hue advances ~0.09/sec so it wraps once over the clip.
    let mut frames: Vec<(f64, f64, f64, f64, f64)> = Vec::new();
    let mut t = 0.0f64;
    while t <= 11.0 {
        let hue = (t * 0.09) % 1.0;
        frames.push((t, 400.0, 400.0, 0.0, hue));
        t += 0.11;
    }
    std::fs::create_dir_all("frames").unwrap();
    for (i, (t, cx, cy, age, hue)) in frames.iter().enumerate() {
        render(*t, *cx, *cy, *age, *hue);
        write_ppm(&format!("frames/f_{:03}.ppm", i));
        println!("frame {i} t={t:.2} hue={hue:.2}");
    }
    println!("wrote {} frames", frames.len());
}