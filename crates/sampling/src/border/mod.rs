use super::*;
pub fn border_coord(
    border: BorderMode,
    width: usize,
    height: usize,
    x: i32,
    y: i32,
) -> Option<(usize, usize)> {
    if width == 0 || height == 0 {
        return None;
    }
    if x >= 0 && y >= 0 && x < width as i32 && y < height as i32 {
        return Some((x as usize, y as usize));
    }
    match border {
        BorderMode::Constant(_) => None,
        BorderMode::Clamp => Some((
            x.clamp(0, width as i32 - 1) as usize,
            y.clamp(0, height as i32 - 1) as usize,
        )),
        BorderMode::Mirror => Some((mirror_coord(x, width), mirror_coord(y, height))),
        BorderMode::Repeat => Some((repeat_coord(x, width), repeat_coord(y, height))),
        BorderMode::Reflect101 => Some((reflect101_coord(x, width), reflect101_coord(y, height))),
        BorderMode::Transparent | BorderMode::Skip => None,
    }
}

pub fn mirror_coord(value: i32, len: usize) -> usize {
    if len <= 1 {
        return 0;
    }
    let period = (len as i32 - 1) * 2;
    let wrapped = value.rem_euclid(period);
    if wrapped < len as i32 {
        wrapped as usize
    } else {
        (period - wrapped) as usize
    }
}

pub fn repeat_coord(value: i32, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    value.rem_euclid(len as i32) as usize
}

pub fn reflect101_coord(value: i32, len: usize) -> usize {
    if len <= 1 {
        return 0;
    }
    let period = len as i32 * 2;
    let wrapped = value.rem_euclid(period);
    if wrapped < len as i32 {
        wrapped as usize
    } else {
        (period - wrapped - 1) as usize
    }
}
