//! Benchmark decoded battle inputs without Python, FFI, or JSON costs.
use afk_core::Battle;
use std::{
    hint::black_box,
    io::{self, BufRead},
    time::Instant,
};
fn main() {
    let cases: Vec<Battle> = io::stdin()
        .lock()
        .lines()
        .map(|line| serde_json::from_str(&line.unwrap()).unwrap())
        .collect();
    assert!(!cases.is_empty());
    let run = || {
        let start = Instant::now();
        for b in &cases {
            black_box(b.run().unwrap());
        }
        start.elapsed().as_secs_f64()
    };
    run();
    for _ in 0..11 {
        println!("{}", run());
    }
}
