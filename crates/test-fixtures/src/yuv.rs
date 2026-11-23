use eidos_core::{EidosError, FourCc, FrameLease};

/// A `width` x `height` YUV frame of `fourcc` (`NV12`, `NV21`, `I420`,
/// `YU12`, `YV12`, `YUYV` or `UYVY`) whose luma is `luma` (row-major,
/// `width * height` bytes), with chroma that differs per sample and between
/// U and V, so a reader that mixes up the chroma order or reads chroma as
/// luma shows it. Rows are tight; 4:2:0 formats need even dimensions and
/// 4:2:2 ones an even width.
pub fn yuv_frame_with_luma(
    fourcc: FourCc,
    width: u32,
    height: u32,
    luma: &[u8],
) -> Result<FrameLease, EidosError> {
    let (w, h) = (width as usize, height as usize);
    if luma.len() != w * h {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "fixture luma length must be width * height",
        });
    }
    let u_at = |x: usize, y: usize| (17 + 29 * (x / 2) + 53 * y) as u8;
    let v_at = |x: usize, y: usize| (201 + 31 * (x / 2) + 47 * y) as u8;
    let mut frame = eidos_frame::allocate(fourcc, width, height)?;
    {
        let mut planes = frame.write().ok_or(EidosError::FrameNotWritable {
            mutability: eidos_core::FrameMutability::ReadOnly,
        })?;
        match fourcc {
            FourCc::YUYV | FourCc::UYVY => {
                let (luma_offset, u_offset, v_offset) = if fourcc == FourCc::YUYV {
                    (0, 1, 3)
                } else {
                    (1, 0, 2)
                };
                let plane = planes
                    .plane(0)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "missing YUV packed plane",
                    })?
                    .data;
                for y in 0..h {
                    let row = &mut plane[y * w * 2..(y + 1) * w * 2];
                    for x in 0..w {
                        row[2 * x + luma_offset] = luma[y * w + x];
                    }
                    for (pair, macropixel) in row.chunks_exact_mut(4).enumerate() {
                        macropixel[u_offset] = u_at(2 * pair, y);
                        macropixel[v_offset] = v_at(2 * pair, y);
                    }
                }
            }
            FourCc::NV12 | FourCc::NV21 | FourCc::I420 | FourCc::YU12 | FourCc::YV12 => {
                planes
                    .plane(0)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "missing Y plane",
                    })?
                    .data[..w * h]
                    .copy_from_slice(luma);
                let (cw, ch) = (w / 2, h / 2);
                match fourcc {
                    FourCc::NV12 | FourCc::NV21 => {
                        let (u, v) = if fourcc == FourCc::NV12 {
                            (0, 1)
                        } else {
                            (1, 0)
                        };
                        let plane = planes
                            .plane(1)
                            .ok_or(EidosError::InvalidFrameDescriptor {
                                reason: "missing UV plane",
                            })?
                            .data;
                        for y in 0..ch {
                            for x in 0..cw {
                                plane[y * w + 2 * x + u] = u_at(2 * x, y);
                                plane[y * w + 2 * x + v] = v_at(2 * x, y);
                            }
                        }
                    }
                    _ => {
                        let (u, v) = if fourcc == FourCc::YV12 {
                            (2, 1)
                        } else {
                            (1, 2)
                        };
                        {
                            let u_plane = planes
                                .plane(u)
                                .ok_or(EidosError::InvalidFrameDescriptor {
                                    reason: "missing U plane",
                                })?
                                .data;
                            for y in 0..ch {
                                for x in 0..cw {
                                    u_plane[y * cw + x] = u_at(2 * x, y);
                                }
                            }
                        }
                        {
                            let v_plane = planes
                                .plane(v)
                                .ok_or(EidosError::InvalidFrameDescriptor {
                                    reason: "missing V plane",
                                })?
                                .data;
                            for y in 0..ch {
                                for x in 0..cw {
                                    v_plane[y * cw + x] = v_at(2 * x, y);
                                }
                            }
                        }
                    }
                }
            }
            _ => return Err(EidosError::UnsupportedFormat { fourcc }),
        }
    }
    Ok(frame)
}
