//! Replay inputs: PGM frames, `truth.json` and reference corner files.

use std::{collections::HashMap, fs, path::Path};

use eidos_core::{
    BufferSize, ColorRange, ColorSpace, FourCc, FrameEntry, FrameLease, FramePool, MediaFormat,
    Resolution, layouts_from_slice, plane_layout_with_stride,
};

use super::BoxResult;

pub(crate) type Quad = [[f32; 2]; 4];

pub(crate) struct GrayImage {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) data: Vec<u8>,
}

/// Parses a reference corner file: `{"<frame>": {"<id>": [[x, y]; 4]}}`.
pub(crate) fn load_reference(path: &Path) -> BoxResult<HashMap<String, HashMap<u32, Quad>>> {
    let value: serde_json::Value = serde_json::from_str(&fs::read_to_string(path)?)?;
    let object = value.as_object().ok_or("reference is not an object")?;
    let mut out = HashMap::with_capacity(object.len());
    for (frame, markers) in object {
        let markers = markers
            .as_object()
            .ok_or("reference frame entry is not an object")?;
        let mut quads = HashMap::with_capacity(markers.len());
        for (id, points) in markers {
            quads.insert(id.parse()?, parse_quad(points)?);
        }
        let name = Path::new(frame)
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or("reference key has no file name")?;
        out.insert(name.to_owned(), quads);
    }
    Ok(out)
}

pub(crate) fn parse_quad(points: &serde_json::Value) -> BoxResult<Quad> {
    let points = points.as_array().ok_or("corners are not an array")?;
    if points.len() != 4 {
        return Err("corners need four points".into());
    }
    let mut quad = [[0.0f32; 2]; 4];
    for (dst, point) in quad.iter_mut().zip(points) {
        let point = point.as_array().ok_or("corner is not an array")?;
        if point.len() != 2 {
            return Err("corner needs two coordinates".into());
        }
        for (axis, value) in dst.iter_mut().zip(point) {
            *axis = value.as_f64().ok_or("coordinate is not a number")? as f32;
        }
    }
    Ok(quad)
}

pub(crate) fn read_pgm(path: &Path) -> BoxResult<GrayImage> {
    let bytes = fs::read(path)?;
    let mut fields = Vec::with_capacity(4);
    let mut i = 0usize;
    while fields.len() < 4 {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i < bytes.len() && bytes[i] == b'#' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        let start = i;
        while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if start == i {
            return Err(format!("{} has a truncated PGM header", path.display()).into());
        }
        fields.push(String::from_utf8_lossy(&bytes[start..i]).into_owned());
    }
    if fields[0] != "P5" || fields[3] != "255" {
        return Err(format!("{} is not an 8-bit binary PGM", path.display()).into());
    }
    let width: usize = fields[1].parse()?;
    let height: usize = fields[2].parse()?;
    let start = i + 1;
    let data = bytes
        .get(start..start + width * height)
        .ok_or_else(|| format!("{} is shorter than its header says", path.display()))?
        .to_vec();
    Ok(GrayImage {
        width,
        height,
        data,
    })
}

/// 2x2 box average with rounding, as a camera ISP half-size output.
pub(crate) fn downscale2(image: &GrayImage) -> GrayImage {
    let (width, height) = (image.width / 2, image.height / 2);
    let mut data = vec![0u8; width * height];
    for y in 0..height {
        let top = &image.data[2 * y * image.width..];
        let bottom = &image.data[(2 * y + 1) * image.width..];
        for x in 0..width {
            let sum = u16::from(top[2 * x])
                + u16::from(top[2 * x + 1])
                + u16::from(bottom[2 * x])
                + u16::from(bottom[2 * x + 1]);
            data[y * width + x] = ((sum + 2) >> 2) as u8;
        }
    }
    GrayImage {
        width,
        height,
        data,
    }
}

/// R8 frame holding `image`, with `stride_pad` bytes of padding per row.
pub(crate) fn luma_frame(image: &GrayImage, stride_pad: usize) -> BoxResult<FrameLease> {
    let resolution =
        Resolution::new(image.width as u32, image.height as u32).ok_or("invalid resolution")?;
    let format = MediaFormat::new(
        FourCc::R8,
        resolution,
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    let stride = image.width + stride_pad;
    let layout = plane_layout_with_stride(resolution.width, resolution.height, stride);
    let layouts = layouts_from_slice(&[layout])?;
    let pool: FramePool<()> = FramePool::host(1, BufferSize::new(layout.len.max(1), 0))?;
    let mut frame = pool.acquire(FrameEntry::new(0, 0, format, layouts))?;
    {
        let mut planes = frame.write().ok_or("frame not writable")?;
        let plane = planes.plane(0).ok_or("frame has no plane")?;
        for (y, row) in image.data.chunks_exact(image.width).enumerate() {
            plane.data[y * stride..y * stride + image.width].copy_from_slice(row);
        }
    }
    Ok(frame)
}

#[derive(Clone)]
pub(crate) struct TruthEntry {
    pub(crate) placed: Vec<u32>,
    pub(crate) corners: HashMap<u32, Quad>,
}

/// Parses `truth.json`, keyed by frame file name.
pub(crate) fn load_truth(path: &Path) -> BoxResult<HashMap<String, TruthEntry>> {
    let value: serde_json::Value = serde_json::from_str(&fs::read_to_string(path)?)?;
    let object = value.as_object().ok_or("truth.json is not an object")?;
    let mut out = HashMap::with_capacity(object.len());
    for (key, entry) in object {
        let name = Path::new(key)
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or("truth key has no file name")?
            .to_owned();
        let placed = entry["placed"]
            .as_array()
            .ok_or("truth entry has no placed ids")?
            .iter()
            .map(|id| {
                id.as_u64()
                    .map(|id| id as u32)
                    .ok_or("placed id is not an integer")
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut corners = HashMap::new();
        if let Some(map) = entry.get("corners").and_then(|c| c.as_object()) {
            for (id, points) in map {
                corners.insert(id.parse()?, parse_quad(points)?);
            }
        }
        out.insert(name, TruthEntry { placed, corners });
    }
    Ok(out)
}
