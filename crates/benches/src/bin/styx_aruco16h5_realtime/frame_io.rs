use super::*;

pub(super) fn select_first_camera(
    width: Option<u32>,
    height: Option<u32>,
    backend_choice: BackendChoice,
) -> Result<SelectedCamera, Box<dyn Error>> {
    let devices = probe_all();
    if devices.is_empty() {
        return Err("Styx found no cameras; check v4l2 permissions and connected cameras".into());
    }
    let backend_priority = backend_choice.priority();
    let Some(first) = devices.iter().find(|device| {
        device
            .backends
            .iter()
            .any(|backend| backend_priority.contains(&backend.kind))
    }) else {
        for device in &devices {
            print_supported_modes(device);
        }
        return Err(format!(
            "no first-camera candidate exposes requested backend `{}`",
            backend_choice.label()
        )
        .into());
    };
    println!(
        "selected first {} camera candidate: {}",
        backend_choice.label(),
        first.identity.display
    );
    let mut request = CameraRequest::from_devices(vec![first.clone()])
        .backend_priority(backend_priority)
        .format_priority([
            FourCc::R8,
            FourCc::GREY,
            FourCc::NV12,
            FourCc::MJPG,
            FourCc::JPEG,
            FourCc::YUYV,
            FourCc::RG24,
            FourCc::RGB3,
            FourCc::BGR3,
            FourCc::BG24,
            FourCc::RGBA,
            FourCc::BGRA,
        ])
        .fastest_interval();
    if let (Some(width), Some(height)) = (width, height) {
        request = request
            .min_resolution(width, height)
            .max_resolution(width, height);
    }
    match request.select() {
        Ok(selected) => Ok(selected),
        Err(err) => {
            print_supported_modes(first);
            Err(format!("failed to select a usable first-camera mode: {err}").into())
        }
    }
}

pub(super) fn print_supported_modes(device: &ProbedDevice) {
    eprintln!("supported modes for {}:", device.identity.display);
    for backend in &device.backends {
        eprintln!("  backend={:?}", backend.kind);
        for mode in &backend.descriptor.modes {
            let res = mode.format.resolution;
            eprintln!(
                "    {} {}x{} intervals={:?}",
                mode.format.code, res.width, res.height, mode.intervals
            );
        }
    }
}

pub(super) fn make_display_frame<'a>(
    src: &FrameLease,
    cache: &'a mut Option<FrameLease>,
) -> Result<&'a mut FrameLease, Box<dyn Error>> {
    let descriptor = src.descriptor();
    let width = descriptor.width;
    let height = descriptor.height;
    let needs_alloc = cache.as_ref().is_none_or(|frame| {
        let display = frame.descriptor();
        display.width != width || display.height != height || display.fourcc != FourCc::RG24
    });
    if needs_alloc {
        let resolution = Resolution::new(width, height).ok_or("invalid display resolution")?;
        let format = MediaFormat::new(FourCc::RG24, resolution, ColorSpace::Srgb);
        *cache = Some(FrameLease::allocate_host_owned(
            format,
            src.meta().timestamp,
        )?);
    }
    let dst = cache.as_mut().ok_or("display frame was not allocated")?;
    dst.meta_mut().timestamp = src.meta().timestamp;
    copy_to_rg24(src, dst)?;
    Ok(dst)
}

pub(super) fn make_grid_frame<'a>(
    top_left: &FrameLease,
    top_right: &FrameLease,
    bottom_left: &FrameLease,
    bottom_right: &FrameLease,
    cache: &'a mut Option<FrameLease>,
) -> Result<&'a mut FrameLease, Box<dyn Error>> {
    let descriptor = top_left.descriptor();
    let width = descriptor.width;
    let height = descriptor.height;
    let grid_width = width.saturating_mul(2);
    let grid_height = height.saturating_mul(2);
    let needs_alloc = cache.as_ref().is_none_or(|frame| {
        let display = frame.descriptor();
        display.width != grid_width
            || display.height != grid_height
            || display.fourcc != FourCc::RG24
    });
    if needs_alloc {
        let resolution =
            Resolution::new(grid_width, grid_height).ok_or("invalid 4-grid resolution")?;
        let format = MediaFormat::new(FourCc::RG24, resolution, ColorSpace::Srgb);
        *cache = Some(FrameLease::allocate_host_owned(
            format,
            top_left.meta().timestamp,
        )?);
    }
    let grid = cache.as_mut().ok_or("4-grid frame was not allocated")?;
    grid.meta_mut().timestamp = top_left.meta().timestamp;
    clear_rg24(grid)?;
    copy_panel_to_grid(top_left, grid, 0, 0)?;
    copy_panel_to_grid(top_right, grid, width as usize, 0)?;
    copy_panel_to_grid(bottom_left, grid, 0, height as usize)?;
    copy_panel_to_grid(bottom_right, grid, width as usize, height as usize)?;
    Ok(grid)
}

pub(super) fn clear_rg24(frame: &mut FrameLease) -> Result<(), Box<dyn Error>> {
    let mut planes = frame.planes_mut();
    let Some(mut plane) = planes.pop() else {
        return Err("4-grid frame has no planes".into());
    };
    plane.data().fill(0);
    Ok(())
}

pub(super) fn copy_panel_to_grid(
    panel: &FrameLease,
    grid: &mut FrameLease,
    x_offset: usize,
    y_offset: usize,
) -> Result<(), Box<dyn Error>> {
    let panel_descriptor = panel.descriptor();
    if panel_descriptor.fourcc != FourCc::RG24 {
        return Err("4-grid panel must be RG24".into());
    }
    let width = panel_descriptor.width as usize;
    let height = panel_descriptor.height as usize;
    let row_bytes = width.saturating_mul(3);
    let panel_planes = panel.planes();
    let Some(panel_plane) = panel_planes.first().copied() else {
        return Err("4-grid panel has no planes".into());
    };
    let mut grid_planes = grid.planes_mut();
    let Some(mut grid_plane) = grid_planes.pop() else {
        return Err("4-grid frame has no planes".into());
    };
    let panel_stride = panel_plane.stride();
    let grid_stride = grid_plane.stride();
    let panel_data = panel_plane.data();
    let grid_data = grid_plane.data();
    require_rows(panel_data, panel_stride, row_bytes, height, "4-grid panel")?;
    let grid_required = (y_offset + height - 1)
        .saturating_mul(grid_stride)
        .saturating_add(x_offset.saturating_mul(3))
        .saturating_add(row_bytes);
    if grid_data.len() < grid_required {
        return Err("4-grid destination too small".into());
    }
    for y in 0..height {
        let src_start = y * panel_stride;
        let dst_start = (y_offset + y) * grid_stride + x_offset * 3;
        let src_row = &panel_data[src_start..src_start + row_bytes];
        let dst_row = &mut grid_data[dst_start..dst_start + row_bytes];
        dst_row.copy_from_slice(src_row);
    }
    Ok(())
}

pub(super) fn copy_frame_to_luma_raw(
    src: &FrameLease,
    dst: &mut [u8],
) -> Result<(), Box<dyn Error>> {
    let descriptor = src.descriptor();
    let width = descriptor.width as usize;
    let height = descriptor.height as usize;
    if dst.len() != width.saturating_mul(height) {
        return Err("luma destination size does not match frame dimensions".into());
    }
    let src_planes = src.planes();
    let Some(src_plane) = src_planes.first().copied() else {
        return Err("source frame has no planes".into());
    };
    let src_stride = src_plane.stride();
    let src_data = src_plane.data();
    match descriptor.fourcc {
        FourCc::R8 | FourCc::GREY | FourCc::NV12 => {
            require_rows(src_data, src_stride, width, height, "luma source")?;
            for y in 0..height {
                let src_start = y * src_stride;
                let dst_start = y * width;
                dst[dst_start..dst_start + width]
                    .copy_from_slice(&src_data[src_start..src_start + width]);
            }
        }
        FourCc::YUYV => {
            let src_row_bytes = width.saturating_mul(2);
            require_rows(src_data, src_stride, src_row_bytes, height, "YUYV source")?;
            for y in 0..height {
                let src_start = y * src_stride;
                let dst_start = y * width;
                let src_row = &src_data[src_start..src_start + src_row_bytes];
                let dst_row = &mut dst[dst_start..dst_start + width];
                for x in 0..width {
                    dst_row[x] = src_row[x * 2];
                }
            }
        }
        FourCc::RG24 | FourCc::RGB3 => {
            copy_rgb_to_luma(src_data, src_stride, dst, width, height, false)?;
        }
        FourCc::BGR3 | FourCc::BG24 => {
            copy_rgb_to_luma(src_data, src_stride, dst, width, height, true)?;
        }
        FourCc::RGBA => {
            copy_rgba_to_luma(src_data, src_stride, dst, width, height, false)?;
        }
        FourCc::BGRA => {
            copy_rgba_to_luma(src_data, src_stride, dst, width, height, true)?;
        }
        other => return Err(format!("unsupported detector source format {other}").into()),
    }
    Ok(())
}

pub(super) fn copy_to_rg24(src: &FrameLease, dst: &mut FrameLease) -> Result<(), Box<dyn Error>> {
    let descriptor = src.descriptor();
    let width = descriptor.width as usize;
    let height = descriptor.height as usize;
    let src_planes = src.planes();
    let Some(src_plane) = src_planes.first().copied() else {
        return Err("source frame has no planes".into());
    };
    let mut dst_planes = dst.planes_mut();
    let Some(mut dst_plane) = dst_planes.pop() else {
        return Err("display frame has no planes".into());
    };
    let src_stride = src_plane.stride();
    let dst_stride = dst_plane.stride();
    let src_data = src_plane.data();
    let dst_data = dst_plane.data();

    match descriptor.fourcc {
        FourCc::RG24 | FourCc::RGB3 => {
            copy_rgb_rows(
                src_data, src_stride, dst_data, dst_stride, width, height, false,
            )?;
        }
        FourCc::BGR3 | FourCc::BG24 => {
            copy_rgb_rows(
                src_data, src_stride, dst_data, dst_stride, width, height, true,
            )?;
        }
        FourCc::RGBA => {
            copy_rgba_rows(
                src_data, src_stride, dst_data, dst_stride, width, height, false,
            )?;
        }
        FourCc::BGRA => {
            copy_rgba_rows(
                src_data, src_stride, dst_data, dst_stride, width, height, true,
            )?;
        }
        FourCc::R8 | FourCc::GREY | FourCc::NV12 => {
            copy_luma_rows(src_data, src_stride, dst_data, dst_stride, width, height, 1)?;
        }
        FourCc::YUYV => {
            copy_luma_rows(src_data, src_stride, dst_data, dst_stride, width, height, 2)?;
        }
        other => return Err(format!("unsupported preview source format {other}").into()),
    }
    Ok(())
}

fn copy_rgb_rows(
    src: &[u8],
    src_stride: usize,
    dst: &mut [u8],
    dst_stride: usize,
    width: usize,
    height: usize,
    swap_rb: bool,
) -> Result<(), Box<dyn Error>> {
    let src_row_bytes = width.saturating_mul(3);
    let dst_row_bytes = width.saturating_mul(3);
    require_rows(src, src_stride, src_row_bytes, height, "rgb source")?;
    require_rows(dst, dst_stride, dst_row_bytes, height, "rgb destination")?;
    for y in 0..height {
        let src_row = &src[y * src_stride..y * src_stride + src_row_bytes];
        let dst_row = &mut dst[y * dst_stride..y * dst_stride + dst_row_bytes];
        if !swap_rb {
            dst_row.copy_from_slice(src_row);
            continue;
        }
        for x in 0..width {
            let i = x * 3;
            dst_row[i] = src_row[i + 2];
            dst_row[i + 1] = src_row[i + 1];
            dst_row[i + 2] = src_row[i];
        }
    }
    Ok(())
}

fn copy_rgba_rows(
    src: &[u8],
    src_stride: usize,
    dst: &mut [u8],
    dst_stride: usize,
    width: usize,
    height: usize,
    swap_rb: bool,
) -> Result<(), Box<dyn Error>> {
    let src_row_bytes = width.saturating_mul(4);
    let dst_row_bytes = width.saturating_mul(3);
    require_rows(src, src_stride, src_row_bytes, height, "rgba source")?;
    require_rows(dst, dst_stride, dst_row_bytes, height, "rgba destination")?;
    for y in 0..height {
        let src_row = &src[y * src_stride..y * src_stride + src_row_bytes];
        let dst_row = &mut dst[y * dst_stride..y * dst_stride + dst_row_bytes];
        for x in 0..width {
            let src_i = x * 4;
            let dst_i = x * 3;
            let (r, g, b) = (src_row[src_i], src_row[src_i + 1], src_row[src_i + 2]);
            if swap_rb {
                dst_row[dst_i] = b;
                dst_row[dst_i + 1] = g;
                dst_row[dst_i + 2] = r;
            } else {
                dst_row[dst_i] = r;
                dst_row[dst_i + 1] = g;
                dst_row[dst_i + 2] = b;
            }
        }
    }
    Ok(())
}

fn copy_rgb_to_luma(
    src: &[u8],
    src_stride: usize,
    dst: &mut [u8],
    width: usize,
    height: usize,
    swap_rb: bool,
) -> Result<(), Box<dyn Error>> {
    let src_row_bytes = width.saturating_mul(3);
    require_rows(src, src_stride, src_row_bytes, height, "rgb source")?;
    for y in 0..height {
        let src_row = &src[y * src_stride..y * src_stride + src_row_bytes];
        let dst_row = &mut dst[y * width..y * width + width];
        for (dst_pixel, pixel) in dst_row.iter_mut().zip(src_row.as_chunks::<3>().0) {
            let (r, g, b) = if swap_rb {
                (pixel[2], pixel[1], pixel[0])
            } else {
                (pixel[0], pixel[1], pixel[2])
            };
            *dst_pixel = rgb_luma(r, g, b);
        }
    }
    Ok(())
}

fn copy_rgba_to_luma(
    src: &[u8],
    src_stride: usize,
    dst: &mut [u8],
    width: usize,
    height: usize,
    swap_rb: bool,
) -> Result<(), Box<dyn Error>> {
    let src_row_bytes = width.saturating_mul(4);
    require_rows(src, src_stride, src_row_bytes, height, "rgba source")?;
    for y in 0..height {
        let src_row = &src[y * src_stride..y * src_stride + src_row_bytes];
        let dst_row = &mut dst[y * width..y * width + width];
        for (dst_pixel, pixel) in dst_row.iter_mut().zip(src_row.as_chunks::<4>().0) {
            let (r, g, b) = if swap_rb {
                (pixel[2], pixel[1], pixel[0])
            } else {
                (pixel[0], pixel[1], pixel[2])
            };
            *dst_pixel = rgb_luma(r, g, b);
        }
    }
    Ok(())
}

#[inline]
fn rgb_luma(r: u8, g: u8, b: u8) -> u8 {
    ((77u16 * u16::from(r) + 150u16 * u16::from(g) + 29u16 * u16::from(b) + 128) >> 8) as u8
}

fn copy_luma_rows(
    src: &[u8],
    src_stride: usize,
    dst: &mut [u8],
    dst_stride: usize,
    width: usize,
    height: usize,
    src_step: usize,
) -> Result<(), Box<dyn Error>> {
    let src_row_bytes = width.saturating_mul(src_step);
    let dst_row_bytes = width.saturating_mul(3);
    require_rows(src, src_stride, src_row_bytes, height, "luma source")?;
    require_rows(dst, dst_stride, dst_row_bytes, height, "luma destination")?;
    for y in 0..height {
        let src_row = &src[y * src_stride..y * src_stride + src_row_bytes];
        let dst_row = &mut dst[y * dst_stride..y * dst_stride + dst_row_bytes];
        for x in 0..width {
            let value = src_row[x * src_step];
            let dst_i = x * 3;
            dst_row[dst_i] = value;
            dst_row[dst_i + 1] = value;
            dst_row[dst_i + 2] = value;
        }
    }
    Ok(())
}

pub(super) fn require_rows(
    data: &[u8],
    stride: usize,
    row_bytes: usize,
    height: usize,
    label: &str,
) -> Result<(), Box<dyn Error>> {
    let required = stride.saturating_mul(height.saturating_sub(1)) + row_bytes;
    if data.len() < required {
        return Err(format!("{label} too small for visible rows").into());
    }
    Ok(())
}
