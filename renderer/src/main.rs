//! One line of battle state in, one base64 PNG out. Art programs are
//! compiled into the binary. stdin is JSON data and is never evaluated as code.
mod canvas;
mod effects;
mod hud;
mod surface;
mod world;
use base64::{engine::general_purpose::STANDARD, Engine};
mod art;
use std::io::{self, BufRead, Write};
use std::time::Instant;
use surface::Surface;
use tiny_skia::Pixmap;

fn png(image: &Pixmap, buf: &mut Vec<u8>) -> Result<(), png::EncodingError> {
    buf.clear();
    let mut encoder = png::Encoder::new(buf, image.width(), image.height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    encoder.set_filter(png::FilterType::Up);
    let mut writer = encoder.write_header()?;
    // Streaming mode uses full DEFLATE, including matches between rows.
    let mut stream = writer.stream_writer_with_size(65536)?;
    stream.write_all(image.data())?;
    stream.finish()?;
    writer.finish()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let fixed = std::env::args().any(|a| a == "--frame-clock");
    let art = art::Art::new();
    let mut bytes = Vec::new();
    let mut line = String::new();
    let mut out = io::stdout().lock();
    for input in io::stdin().lock().lines() {
        let state = serde_json::from_str(&input?)?;
        let picture = art.frame(state, fixed);
        png(&picture.borrow().pixels, &mut bytes)?;
        line.clear();
        STANDARD.encode_string(&bytes, &mut line);
        line.push('\n');
        out.write_all(line.as_bytes())?;
        out.flush()?;
    }
    Ok(())
}
