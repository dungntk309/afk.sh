//! Time afk_advance on a captured payload: cargo run --release --example advance_bench -- FILE
fn main() {
    let path = std::env::args().nth(1).expect("payload file");
    let text = std::fs::read_to_string(path).unwrap();
    let t = std::time::Instant::now();
    let mut waves = 0;
    for _ in 0..5 {
        let seg: afk_core::advance::Segment = serde_json::from_str(&text).unwrap();
        let done = seg.run().unwrap();
        waves += done.waves();
    }
    let dt = t.elapsed().as_secs_f64() * 1000.0;
    println!("{waves} waves, {:.3} ms/wave", dt / waves as f64);
}
