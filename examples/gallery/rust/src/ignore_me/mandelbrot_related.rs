//! NOTE: This file is **unrelated** to the main topic of our example.
//! Only for generating beautiful image.
//! Mandelbrot is copied and modified from
//! https://github.com/ProgrammingRust/mandelbrot/blob/task-queue/src/main.rs and
//! https://github.com/Ducolnd/rust-mandelbrot/blob/master/src/main.rs

use crate::api::mandelbrot::{Point, Size};
use crate::calivene_generated::CALIVENE_HANDLER;
use anyhow::{ensure, Result};
use calivene::for_generated::futures::future::try_join_all;
use calivene::spawn_blocking_with;
use num_complex::Complex;
use std::io::Write;
use std::sync::LazyLock;

/// Try to determine if `c` is in the Mandelbrot set, using at most `limit`
/// iterations to decide.
///
/// If `c` is not a member, return `Some(i)`, where `i` is the number of
/// iterations it took for `c` to leave the circle of radius two centered on the
/// origin. If `c` seems to be a member (more precisely, if we reached the
/// iteration limit without being able to prove that `c` is not a member),
/// return `None`.
fn escape_time(c: Complex<f64>, limit: usize) -> Option<usize> {
    let mut z = Complex { re: 0.0, im: 0.0 };
    let mut ans = None;
    for i in 0..limit {
        if z.norm_sqr() > 4.0 {
            // NOTE: Normal mandelbrot should NOT compute like this,
            // but should immediately return once find the answer.
            // However, here we just want to let Rust compute something heavy
            // and have *predictable* time. Otherwise, different images are generated
            // with different computation time, and thus the user will be confused why
            // their changed parameters does not reflect change of computation time (because
            // indeed the computation is influenced by the specific image).
            if ans.is_none() {
                ans = Some(i);
            }
        }
        z = z * z + c;
    }
    ans
}

/// Given the row and column of a pixel in the output image, return the
/// corresponding point on the complex plane.
///
/// `bounds` is a pair giving the width and height of the image in pixels.
/// `pixel` is a (column, row) pair indicating a particular pixel in that image.
/// The `upper_left` and `lower_right` parameters are points on the complex
/// plane designating the area our image covers.
fn pixel_to_point(
    bounds: (usize, usize),
    pixel: (usize, usize),
    upper_left: Complex<f64>,
    lower_right: Complex<f64>,
) -> Complex<f64> {
    let (width, height) = (
        lower_right.re - upper_left.re,
        upper_left.im - lower_right.im,
    );
    Complex {
        re: upper_left.re + pixel.0 as f64 * width / bounds.0 as f64,
        im: upper_left.im - pixel.1 as f64 * height / bounds.1 as f64,
        // Why subtraction here? pixel.1 increases as we go down,
        // but the imaginary component increases as we go up.
    }
}

#[test]
fn test_pixel_to_point() {
    assert_eq!(
        pixel_to_point(
            (100, 200),
            (25, 175),
            Complex { re: -1.0, im: 1.0 },
            Complex { re: 1.0, im: -1.0 },
        ),
        Complex {
            re: -0.5,
            im: -0.75,
        }
    );
}

fn render_band(
    rows: std::ops::Range<usize>,
    bounds: (usize, usize),
    upper_left: Complex<f64>,
    lower_right: Complex<f64>,
) -> Result<Vec<u8>> {
    let mut pixels = Vec::new();
    pixels.try_reserve_exact(rows.len() * bounds.0)?;
    for row in rows {
        for column in 0..bounds.0 {
            let point = pixel_to_point(bounds, (column, row), upper_left, lower_right);
            pixels.push(escape_time(point, 255).map_or(0, |count| 255 - count as u8));
        }
    }
    Ok(pixels)
}

static PALETTE: LazyLock<[[u8; 3]; 256]> = LazyLock::new(|| {
    std::array::from_fn(|i| {
        let (r, g, b) = colorize_pixel(i as u8);
        [r, g, b]
    })
});

const A: f64 = 1.0 * (1.0 / std::f64::consts::LOG2_10);
const B: f64 = (1.0 / (3.0 * std::f64::consts::SQRT_2)) * (1.0 / std::f64::consts::LOG2_10);

pub fn colorize_pixel(it: u8) -> (u8, u8, u8) {
    if it == 0 {
        return (0, 0, 0);
    }
    let it = it as f64;

    let c: f64 = (1.0_f64 / ((7.0 * 3.0_f64).powf(1.0 / 8.0))) * (1.0 / std::f64::consts::LOG2_10);

    let r = 255.0 * ((1.0 - (A * it).cos()) / 2.0);
    let g = 255.0 * ((1.0 - (B * it).cos()) / 2.0);
    let b = 255.0 * ((1.0 - (c * it).cos()) / 2.0);

    (r as u8, b as u8, g as u8)
}

fn write_image(bands: Vec<Vec<u8>>, bounds: (usize, usize)) -> Result<Vec<u8>> {
    let mut buf = Vec::new();
    let mut encoder = png::Encoder::new(&mut buf, bounds.0 as u32, bounds.1 as u32);
    encoder.set_color(png::ColorType::Indexed);
    encoder.set_palette(PALETTE.as_flattened());
    encoder.set_compression(png::Compression::Fast);
    let mut writer = encoder.write_header()?;
    let mut stream = writer.stream_writer()?;
    for band in bands {
        stream.write_all(&band)?;
    }
    stream.finish()?;
    writer.finish()?;
    Ok(buf)
}

fn band_rows(height: usize, bands: usize, index: usize) -> std::ops::Range<usize> {
    let rows = height / bands;
    let remainder = height % bands;
    let top = index * rows + index.min(remainder);
    top..top + rows + usize::from(index < remainder)
}

pub async fn mandelbrot(
    image_size: Size,
    zoom_point: Point,
    scale: f64,
    num_threads: i32,
) -> Result<Vec<u8>> {
    ensure!(
        image_size.width > 0 && image_size.height > 0,
        "Image dimensions must be positive"
    );
    ensure!(num_threads > 0, "Thread count must be positive");
    let bounds = (image_size.width as usize, image_size.height as usize);
    // One byte per pixel. Apply the PNG decoder's allocation budget before spawning jobs.
    ensure!(
        bounds.0 <= png::Limits::default().bytes / bounds.1,
        "Image exceeds the pixel budget"
    );
    ensure!(scale > 0.0 && (scale * 2.0).is_finite(), "Invalid scale");
    let upper_left = Complex::new(zoom_point.x - scale, zoom_point.y - scale);
    let lower_right = Complex::new(zoom_point.x + scale, zoom_point.y + scale);
    ensure!(
        upper_left.is_finite() && lower_right.is_finite(),
        "Invalid viewport"
    );

    let parallelism = std::thread::available_parallelism().map_or(4, |n| n.get());
    let bands = (num_threads as usize).min(bounds.1).min(parallelism);
    let jobs = (0..bands).map(|i| async move {
        let rows = band_rows(bounds.1, bands, i);
        spawn_blocking_with(
            move || render_band(rows, bounds, upper_left, lower_right),
            CALIVENE_HANDLER.thread_pool(),
        )
        .await?
    });
    write_image(try_join_all(jobs).await?, bounds)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uneven_bands_preserve_dimensions_and_pixel_values() -> Result<()> {
        let bounds = (7, 5);
        let render = |rows| render_band(rows, bounds, Complex::new(-2., -1.), Complex::new(1., 1.));
        let bands = (0..3)
            .map(|i| render(band_rows(5, 3, i)))
            .collect::<Result<_>>()?;
        let png = write_image(bands, bounds)?;
        let image = image::load_from_memory(&png)?.into_rgb8();
        assert_eq!(image.dimensions(), (7, 5));
        let indices = render(0..5)?;
        for (pixel, index) in image.pixels().zip(indices) {
            let (r, g, b) = colorize_pixel(index);
            assert_eq!(pixel.0, [r, g, b]);
        }
        Ok(())
    }

    #[test]
    fn invalid_requests_fail_before_scheduling_workers() {
        use calivene::for_generated::futures::executor::block_on;
        for (width, height, workers, scale) in [
            (0, 1, 1, 1.),
            (1, -1, 1, 1.),
            (1, 1, 0, 1.),
            (1, 1, -1, 1.),
            (i32::MAX, i32::MAX, 1, 1.),
            (1, 1, 1, 0.),
            (1, 1, 1, -1.),
            (1, 1, 1, f64::NAN),
            (1, 1, 1, f64::INFINITY),
            (1, 1, 1, f64::MAX),
        ] {
            let result = block_on(mandelbrot(
                Size { width, height },
                Point { x: 0., y: 0. },
                scale,
                workers,
            ));
            assert!(result.is_err());
        }
    }
}
