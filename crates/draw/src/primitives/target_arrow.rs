struct RasterTarget<'rows, 'frame> {
    rows: &'rows mut VisibleRowsMut<'frame>,
    channels: PackedChannels,
    width: i32,
    height: i32,
    config: DrawConfig,
}

fn draw_arrow(
    target: &mut RasterTarget<'_, '_>,
    start: PointI,
    end: PointI,
    color: Rgba8,
    head_len: u32,
) -> EidosResult<()> {
    draw_line(
        target.rows,
        target.channels,
        target.width,
        target.height,
        start,
        end,
        color,
        target.config,
    )?;
    if head_len == 0 || start == end {
        return Ok(());
    }

    let dx = (end.x - start.x) as f32;
    let dy = (end.y - start.y) as f32;
    let len = (dx * dx + dy * dy).sqrt();
    if len <= f32::EPSILON {
        return Ok(());
    }

    let ux = dx / len;
    let uy = dy / len;
    let px = -uy;
    let py = ux;
    let head = head_len as f32;
    let wing = head * 0.5;
    let base_x = end.x as f32 - ux * head;
    let base_y = end.y as f32 - uy * head;

    let left = PointI {
        x: (base_x + px * wing).round() as i32,
        y: (base_y + py * wing).round() as i32,
    };
    let right = PointI {
        x: (base_x - px * wing).round() as i32,
        y: (base_y - py * wing).round() as i32,
    };

    draw_line(
        target.rows,
        target.channels,
        target.width,
        target.height,
        end,
        left,
        color,
        target.config,
    )?;
    draw_line(
        target.rows,
        target.channels,
        target.width,
        target.height,
        end,
        right,
        color,
        target.config,
    )
}
