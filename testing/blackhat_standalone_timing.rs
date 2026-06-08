use std::cmp::{max, min};
use std::env;
use std::fs;
use std::time::Instant;

#[derive(Clone)]
struct FrameSpec {
    label: String,
    path: String,
}

fn percentile(mut values: Vec<f64>, p: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let index = ((values.len() - 1) as f64 * p + 0.5).floor() as usize;
    values[index.min(values.len() - 1)]
}

fn filter_line(
    src: &[u8],
    n: usize,
    src_stride: usize,
    dst: &mut [u8],
    dst_stride: usize,
    radius: isize,
    want_max: bool,
    deque: &mut Vec<usize>,
) {
    deque.clear();
    let mut head = 0usize;
    let last = n.saturating_sub(1) as isize;
    for i in -radius..(n as isize + radius) {
        let sample = min(max(i, 0), last) as usize;
        let value = src[sample * src_stride];
        while deque.len() > head {
            let back = *deque.last().unwrap();
            let back_value = src[back * src_stride];
            let keep_back = if want_max {
                back_value > value
            } else {
                back_value < value
            };
            if keep_back {
                break;
            }
            deque.pop();
        }
        deque.push(sample);

        let expired_before = i - 2 * radius;
        while deque.len() > head && (deque[head] as isize) < expired_before {
            head += 1;
        }

        let out = i - radius;
        if out >= 0 && out < n as isize {
            dst[out as usize * dst_stride] = src[deque[head] * src_stride];
        }

        if head > 256 && head * 2 > deque.len() {
            deque.drain(0..head);
            head = 0;
        }
    }
}

fn horizontal_filter(
    src: &[u8],
    dst: &mut [u8],
    width: usize,
    height: usize,
    radius: isize,
    want_max: bool,
    deque: &mut Vec<usize>,
) {
    for y in 0..height {
        let row = y * width;
        filter_line(
            &src[row..row + width],
            width,
            1,
            &mut dst[row..row + width],
            1,
            radius,
            want_max,
            deque,
        );
    }
}

fn vertical_filter(
    src: &[u8],
    dst: &mut [u8],
    width: usize,
    height: usize,
    radius: isize,
    want_max: bool,
    deque: &mut Vec<usize>,
) {
    for x in 0..width {
        filter_line(
            &src[x..],
            height,
            width,
            &mut dst[x..],
            width,
            radius,
            want_max,
            deque,
        );
    }
}

fn blackhat_count(
    src: &[u8],
    width: usize,
    height: usize,
    radius: isize,
    threshold: i16,
    tmp1: &mut [u8],
    tmp2: &mut [u8],
    tmp3: &mut [u8],
    closed: &mut [u8],
    deque: &mut Vec<usize>,
) -> u64 {
    horizontal_filter(src, tmp1, width, height, radius, true, deque);
    vertical_filter(tmp1, tmp2, width, height, radius, true, deque);
    horizontal_filter(tmp2, tmp3, width, height, radius, false, deque);
    vertical_filter(tmp3, closed, width, height, radius, false, deque);
    closed
        .iter()
        .zip(src.iter())
        .map(|(c, s)| ((*c as i16 - *s as i16) >= threshold) as u64)
        .sum()
}

fn cap_g5_frames(root: &str) -> Vec<FrameSpec> {
    let mut frames = Vec::new();
    for i in 1..=22 {
        let label = format!("cap{i:03}");
        frames.push(FrameSpec {
            path: format!("{root}/{label}.gray.raw"),
            label,
        });
    }
    for i in 1..=9 {
        let label = format!("g5-cap{i:03}");
        frames.push(FrameSpec {
            path: format!("{root}/{label}.gray.raw"),
            label,
        });
    }
    frames
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut root = "/var/lib/helios/eidos-opencv-neon/eidos/stills/local78_20260605".to_string();
    let mut kernel = 41usize;
    let mut threshold = 12i16;
    let mut repeats = 100usize;
    let mut per_frame = false;

    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--root" => root = args.next().ok_or("missing --root value")?,
            "--kernel" => kernel = args.next().ok_or("missing --kernel value")?.parse()?,
            "--threshold" => {
                threshold = args.next().ok_or("missing --threshold value")?.parse()?
            }
            "--repeats" => repeats = args.next().ok_or("missing --repeats value")?.parse()?,
            "--per-frame" => per_frame = true,
            _ => return Err(format!("unknown arg {arg}").into()),
        }
    }

    let width = 1280usize;
    let height = 720usize;
    let pixels = width * height;
    let radius = (kernel / 2) as isize;
    let frames = cap_g5_frames(&root);
    let mut tmp1 = vec![0u8; pixels];
    let mut tmp2 = vec![0u8; pixels];
    let mut tmp3 = vec![0u8; pixels];
    let mut closed = vec![0u8; pixels];
    let mut deque = Vec::with_capacity(width.max(height) + kernel + 8);
    let mut samples = Vec::<f64>::with_capacity(frames.len() * repeats);
    let mut checksum = 0u64;

    println!(
        "frames={} repeats={} kernel={} threshold={}",
        frames.len(),
        repeats,
        kernel,
        threshold
    );
    if per_frame {
        println!("label,avg_us,p50_us,p95_us,max_us,checksum");
    }

    for frame in &frames {
        let src = fs::read(&frame.path)?;
        if src.len() != pixels {
            return Err(format!("{} size mismatch {}", frame.label, src.len()).into());
        }
        let _ = blackhat_count(
            &src,
            width,
            height,
            radius,
            threshold,
            &mut tmp1,
            &mut tmp2,
            &mut tmp3,
            &mut closed,
            &mut deque,
        );
        let mut frame_samples = Vec::with_capacity(repeats);
        let mut frame_sum = 0.0;
        let mut frame_checksum = 0u64;
        for _ in 0..repeats {
            let start = Instant::now();
            let count = blackhat_count(
                &src,
                width,
                height,
                radius,
                threshold,
                &mut tmp1,
                &mut tmp2,
                &mut tmp3,
                &mut closed,
                &mut deque,
            );
            let us = start.elapsed().as_secs_f64() * 1_000_000.0;
            samples.push(us);
            frame_samples.push(us);
            frame_sum += us;
            checksum = checksum.wrapping_add(count);
            frame_checksum = frame_checksum.wrapping_add(count);
        }
        if per_frame {
            println!(
                "{},{:.3},{:.3},{:.3},{:.3},{}",
                frame.label,
                frame_sum / repeats as f64,
                percentile(frame_samples.clone(), 0.50),
                percentile(frame_samples.clone(), 0.95),
                percentile(frame_samples, 1.00),
                frame_checksum
            );
        }
    }

    let avg = samples.iter().sum::<f64>() / samples.len().max(1) as f64;
    println!(
        "samples={} avg_us={:.3} p50_us={:.3} p90_us={:.3} p95_us={:.3} p99_us={:.3} max_us={:.3} checksum={}",
        samples.len(),
        avg,
        percentile(samples.clone(), 0.50),
        percentile(samples.clone(), 0.90),
        percentile(samples.clone(), 0.95),
        percentile(samples.clone(), 0.99),
        percentile(samples, 1.00),
        checksum
    );
    Ok(())
}
