use eidos_benches::{BenchFrameSize, BenchInputFixture, approximate_quality_report_markdown};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let sizes = arg_value(&args, "--sizes")
        .map(|value| parse_sizes(&value))
        .transpose()?
        .unwrap_or_else(|| vec![BenchFrameSize::HD, BenchFrameSize::FHD]);
    let fixtures = arg_value(&args, "--fixtures")
        .or_else(|| arg_value(&args, "--fixture"))
        .map(|value| parse_fixtures(&value))
        .transpose()?
        .unwrap_or_else(|| BenchInputFixture::BENCH_SUITE.to_vec());
    let report = approximate_quality_report_markdown(&sizes, &fixtures)?;
    if let Some(path) = arg_value(&args, "--out") {
        std::fs::write(path, report)?;
    } else {
        print!("{report}");
    }
    Ok(())
}

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find(|window| window[0] == name)
        .map(|window| window[1].clone())
}

fn parse_sizes(value: &str) -> Result<Vec<BenchFrameSize>, Box<dyn std::error::Error>> {
    let mut sizes = Vec::new();
    for part in value.split(',').filter(|part| !part.trim().is_empty()) {
        let (width, height) = part
            .trim()
            .split_once('x')
            .ok_or_else(|| format!("invalid size `{part}`, expected WIDTHxHEIGHT"))?;
        let size = BenchFrameSize {
            width: width.parse()?,
            height: height.parse()?,
        };
        if !sizes.contains(&size) {
            sizes.push(size);
        }
    }
    if sizes.is_empty() {
        return Err("at least one --sizes entry is required".into());
    }
    Ok(sizes)
}

fn parse_fixtures(value: &str) -> Result<Vec<BenchInputFixture>, Box<dyn std::error::Error>> {
    let mut fixtures = Vec::new();
    for part in value.split(',').filter(|part| !part.trim().is_empty()) {
        let fixture =
            BenchInputFixture::parse(part).ok_or_else(|| format!("invalid fixture `{part}`"))?;
        if !fixtures.contains(&fixture) {
            fixtures.push(fixture);
        }
    }
    if fixtures.is_empty() {
        return Err("at least one --fixtures entry is required".into());
    }
    Ok(fixtures)
}
