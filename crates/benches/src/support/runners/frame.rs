use super::*;

pub(crate) fn run_frame_catalog_row(
    row: &SupportMatrixRow,
    size: BenchFrameSize,
    iterations: u64,
) -> Result<BenchReport, EidosError> {
    let setup_start = Instant::now();
    let frame = build_frame(size, row.input_format)?;
    let source = luma_source(&frame, LumaPolicy::PreferNative)?;
    let rows = source.rows()?;
    let mut luma = vec![0u8; size.width as usize];
    let setup_elapsed_ns = setup_start.elapsed().as_nanos();
    let start = Instant::now();
    let mut checksum = 0u64;
    match row.operation {
        "luma_access" => {
            crate::case::counted(|| -> Result<(), EidosError> {
                for _ in 0..iterations {
                    for y in 0..rows.len() {
                        let row = rows.row(y)?;
                        row.copy_luma_to(&mut luma)?;
                        checksum =
                            checksum.saturating_add(luma.first().copied().unwrap_or(0) as u64);
                        checksum =
                            checksum.saturating_add(luma.last().copied().unwrap_or(0) as u64);
                    }
                }
                Ok(())
            })?;
        }
        _ => return missing_runner("frame", row.operation),
    }
    finish_report_with_scratch(
        BenchReportContext::new(row, size, iterations, setup_elapsed_ns, start, checksum),
        0,
    )
}
