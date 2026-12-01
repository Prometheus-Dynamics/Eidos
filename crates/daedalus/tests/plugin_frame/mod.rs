//! The three frames a frame-reading node meets, over the same pixels: a
//! lease of this build with `()` metadata, a lease of this build whose pool
//! carries a host's own metadata, and a frame of another build (a `Relay`
//! with its own `styx:frame` table, as a plugin's host would hand it over),
//! which has no lease here.
#![allow(dead_code)]
#![allow(unsafe_code)]

use std::ffi::c_void;
use std::sync::Arc;

use daedalus_abi::{ForeignHandle, ProvideForeign, SharedForeign};
use eidos_core::{FrameLease, FramePool};
use styx_daedalus::{FrameBufferC, FrameEntryC, FrameInterface, FrameTable, StyxFrame};

/// A host's own per-frame metadata: the pool is `FramePool<HostMeta>`, not
/// `FramePool<()>`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HostMeta {
    pub exposure_us: u32,
    pub sequence: u64,
}

/// A frame of another build: its own table, which reads the frame it wraps
/// only through `styx:frame`, as a plugin's host would. `buffer`, when set,
/// replaces the wrapped frame's buffer record (its descriptor and kind), so
/// a test can hand over what a dma-buf or memfd frame of another build says
/// about itself; the bytes are still the wrapped frame's own mapping.
pub struct Relay {
    frame: StyxFrame,
    buffer: Option<FrameBufferC>,
    generation: Option<u64>,
}

unsafe extern "C" fn relay_entry(data: *const c_void, out: *mut FrameEntryC) {
    // SAFETY: `data` is the handle's `Relay` (made from an `Arc<Relay>` by
    // `ForeignHandle::from_arc`), alive while the handle is held.
    let relay = unsafe { &*data.cast::<Relay>() };
    let mut entry = relay.frame.entry();
    if let Some(generation) = relay.generation {
        entry.generation = generation;
    }
    // SAFETY: the caller hands a record to write, valid for one write.
    unsafe { out.write(entry) }
}

unsafe extern "C" fn relay_buffer(data: *const c_void, out: *mut FrameBufferC) {
    // SAFETY: as for `relay_entry`.
    let relay = unsafe { &*data.cast::<Relay>() };
    let buffer = relay.buffer.unwrap_or_else(|| relay.frame.buffer());
    // SAFETY: as for `relay_entry`.
    unsafe { out.write(buffer) }
}

unsafe extern "C" fn relay_bytes(data: *const c_void, len: *mut u64) -> *const u8 {
    // SAFETY: as for `relay_entry`.
    let relay = unsafe { &*data.cast::<Relay>() };
    let (ptr, n) = relay
        .frame
        .bytes()
        .map_or((std::ptr::null(), 0), |b| (b.as_ptr(), b.len() as u64));
    // SAFETY: the caller hands a length to write, valid for one write.
    unsafe { len.write(n) };
    ptr
}

unsafe extern "C" fn relay_meta(data: *const c_void, out: *mut u8, cap: u64) -> u64 {
    // SAFETY: as for `relay_entry`.
    let relay = unsafe { &*data.cast::<Relay>() };
    // SAFETY: the caller lends `cap` writable bytes at `out`.
    let out = unsafe { std::slice::from_raw_parts_mut(out, cap as usize) };
    relay.frame.meta(out) as u64
}

static RELAY: FrameTable = FrameTable {
    entry: relay_entry,
    buffer: relay_buffer,
    bytes: relay_bytes,
    meta: relay_meta,
};

// SAFETY: each function of the table reads only the handle's `Relay`, which
// the handle owns (`ForeignHandle::from_arc` of an `Arc<Relay>`) and keeps
// alive while it is held; `Relay` is `Send + Sync` (a `StyxFrame` and plain
// records).
unsafe impl ProvideForeign<FrameInterface> for Relay {
    fn vtable() -> &'static FrameTable {
        &RELAY
    }
}

/// `frame` as another build hands it over: through the `Relay` table, with
/// `buffer` and `generation` in place of the frame's own when given.
pub fn relay_with(
    frame: StyxFrame,
    buffer: Option<FrameBufferC>,
    generation: Option<u64>,
) -> StyxFrame {
    let relay = Relay {
        frame,
        buffer,
        generation,
    };
    let handle = ForeignHandle::from_arc::<Relay, FrameInterface>(Arc::new(relay));
    let theirs = StyxFrame::checked(SharedForeign::new(handle)).expect("a styx:frame");
    assert!(
        theirs.lease().is_none(),
        "another build's frame has no lease here"
    );
    theirs
}

/// `frame` handed over by another build, as it is.
pub fn relay(frame: StyxFrame) -> StyxFrame {
    relay_with(frame, None, None)
}

/// `frame` as this build's `styx:frame` value: one more share of its lease.
pub fn unit(frame: &FrameLease) -> StyxFrame {
    eidos_daedalus::frames::styx_frame(frame.share()).expect("frame value")
}

/// `frame`'s pixels in a buffer of a one-buffer `FramePool<HostMeta>`, with
/// the same entry and layout (the host's own pool). The pool is returned too.
pub fn host_meta_lease(
    frame: &FrameLease,
) -> (FramePool<HostMeta>, eidos_core::FrameLease<HostMeta>) {
    let pool = FramePool::<HostMeta>::host(1, frame.pool().buffer_size()).expect("host pool");
    let mut lease = pool.acquire(*frame.entry()).expect("a buffer");
    fill_from(&mut lease, frame);
    (pool, lease)
}

/// Copies `frame`'s whole buffer into `lease` (the same size: a pool of
/// `frame`'s buffer size).
pub fn fill_from<M>(lease: &mut eidos_core::FrameLease<M>, frame: &FrameLease) {
    let read = frame.read().expect("readable frame");
    let src = read.bytes();
    let mut write = lease.write().expect("sole lease");
    let dst = write.bytes();
    dst[..src.len()].copy_from_slice(src);
}

/// `frame`'s pixels as a `styx:frame` value of a `FramePool<HostMeta>`.
pub fn host_meta(frame: &FrameLease) -> StyxFrame {
    let (pool, mut lease) = host_meta_lease(frame);
    *lease.meta_mut().expect("sole lease") = HostMeta {
        exposure_us: 8_000,
        sequence: frame.entry().id,
    };
    StyxFrame::from_lease(lease, pool.buffer_size()).expect("frame value")
}

/// The three frames over `frame`'s pixels, named.
pub fn kinds(frame: &FrameLease) -> [(&'static str, StyxFrame); 3] {
    [
        ("lease<()>", unit(frame)),
        ("lease<HostMeta>", host_meta(frame)),
        ("other build", relay(unit(frame))),
    ]
}

/// The kinds' names, in [`kinds`] order.
pub const KINDS: [&str; 3] = ["lease<()>", "lease<HostMeta>", "other build"];

/// A 640x400 grey frame of `shade(x, y)` per pixel.
fn shaded(timestamp: u64, shade: impl Fn(usize, usize) -> u8) -> FrameLease {
    let (width, height) = (640u32, 400u32);
    let format = eidos_core::MediaFormat::new(
        eidos_core::FourCc::R8,
        eidos_core::Resolution::new(width, height).expect("size"),
        eidos_core::ColorSpace::Unknown,
        eidos_core::ColorRange::Full,
    );
    let pixels: Vec<u8> = (0..height as usize)
        .flat_map(|y| (0..width as usize).map(move |x| (x, y)))
        .map(|(x, y)| shade(x, y))
        .collect();
    eidos_core::frame_from_visible_bytes(format, timestamp, &pixels).expect("frame")
}

/// Square side of the rendered boards, pixels, and their top-left corner.
const SQUARE_PX: usize = 40;
const BOARD_ORIGIN: (usize, usize) = (120, 60);

/// The square `(row, col)` of the board under pixel `(x, y)`, in a board of
/// `squares_x` x `squares_y` squares drawn fronto-parallel at
/// [`BOARD_ORIGIN`].
fn square_at(x: usize, y: usize, squares_x: usize, squares_y: usize) -> Option<(usize, usize)> {
    let (ox, oy) = BOARD_ORIGIN;
    let (col, row) = (
        x.checked_sub(ox)? / SQUARE_PX,
        y.checked_sub(oy)? / SQUARE_PX,
    );
    (col < squares_x && row < squares_y).then_some((row, col))
}

/// A chessboard of `inner_rows` x `inner_cols` inner corners, fronto-parallel
/// (the shading of `calibration_target::tests::render::chessboard_shade`:
/// black 35 where `row + col` is even, white 225, paper 200 around it).
pub fn chessboard_scene(inner_rows: u32, inner_cols: u32, timestamp: u64) -> FrameLease {
    let (sx, sy) = (inner_cols as usize + 1, inner_rows as usize + 1);
    shaded(timestamp, |x, y| match square_at(x, y, sx, sy) {
        Some((row, col)) if (row + col) % 2 == 0 => 35,
        Some(_) => 225,
        None => 200,
    })
}

/// A ChArUco `board`, fronto-parallel (the shading of
/// `calibration_target::tests::render::charuco_shade`: black squares,
/// marker squares white with the board's marker of that layout index
/// centred, black border, set bits white).
pub fn charuco_scene(
    board: &eidos_detectors::calibration_target::CharucoBoard,
    timestamp: u64,
) -> FrameLease {
    let dict = eidos_aruco::dictionary(board.dictionary());
    let cells = usize::from(dict.marker_size) + 2;
    let (sx, sy) = (board.squares_x() as usize, board.squares_y() as usize);
    let marker_px = board.marker_size() / board.square_size() * SQUARE_PX as f64;
    let mut index_of = vec![None; sx * sy];
    let mut next = 0usize;
    for row in 0..sy {
        for col in 0..sx {
            if board.is_marker_square(row as u32, col as u32) {
                index_of[row * sx + col] = Some(next);
                next += 1;
            }
        }
    }
    let grids: Vec<Option<eidos_aruco::BitGrid>> = (0..board.marker_count())
        .map(|index| eidos_aruco::BitGrid::from_marker(dict, board.marker_id(index)?, 0))
        .collect();
    shaded(timestamp, |x, y| {
        let Some((row, col)) = square_at(x, y, sx, sy) else {
            return 200;
        };
        let Some(index) = index_of[row * sx + col] else {
            return 35;
        };
        let (ox, oy) = BOARD_ORIGIN;
        let centre = |i: usize, o: usize| o as f64 + (i as f64 + 0.5) * SQUARE_PX as f64;
        let u = (x as f64 + 0.5 - (centre(col, ox) - marker_px / 2.0)) / marker_px;
        let v = (y as f64 + 0.5 - (centre(row, oy) - marker_px / 2.0)) / marker_px;
        if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
            return 225;
        }
        let (ci, cj) = ((u * cells as f64) as usize, (v * cells as f64) as usize);
        if ci == 0 || cj == 0 || ci == cells - 1 || cj == cells - 1 {
            return 35;
        }
        match grids.get(index).and_then(Option::as_ref) {
            Some(grid) if grid.bit(ci - 1, cj - 1) => 240,
            Some(_) => 25,
            None => 225,
        }
    })
}

/// Whether a mask has both set and clear pixels (it found structure).
pub fn mask_has_structure(mask: &[u8]) -> bool {
    mask.contains(&255) && mask.contains(&0)
}
