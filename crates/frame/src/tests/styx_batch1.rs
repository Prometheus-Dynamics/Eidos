//! Tests for Styx Batch 1 unblocked features wired into `eidos-core` / `eidos-frame`:
//! - B4: safe `HostMemory::from_vec().read_only()`, `StaticMemory`, `SharedMemory`
//! - B3: `cpu_uncached` hint + `ResidentLuma::is_uncached` / `ensure_cached`
//! - B7: format-aware `CropRect`, zero-copy `read_cropped`, counted `crop_into`
//! - B2: progressive frames (`acquire_progressive`, `advance_progress`, `rows_ready`, `wait_rows`)

use super::*;

#[test]
fn b4_safe_memory_wrappers_require_no_unsafe() {
    static ROM: [u8; 64] = [0x5A; 64];
    let static_frame = frame_in_memory_readonly(FourCc::GREY, 8, 8, 8, StaticMemory::new(&ROM))
        .expect("static frame");
    assert!(!static_frame.is_cpu_uncached());
    assert_eq!(static_frame.to_visible_vec().expect("vis"), ROM);

    let vec_bytes = vec![0x3Cu8; 64];
    let host_ro = frame_in_memory_readonly(
        FourCc::GREY,
        8,
        8,
        8,
        HostMemory::from_vec(vec_bytes.clone()).read_only(),
    )
    .expect("host ro");
    assert!(!host_ro.is_cpu_uncached());
    assert_eq!(host_ro.to_visible_vec().expect("vis"), vec_bytes);

    #[cfg(target_has_atomic = "ptr")]
    {
        let shared = alloc::sync::Arc::<[u8]>::from(vec_bytes.as_slice());
        let shared_frame =
            frame_in_memory_readonly(FourCc::GREY, 8, 8, 8, SharedMemory::new(shared))
                .expect("shared frame");
        assert_eq!(shared_frame.to_visible_vec().expect("vis"), vec_bytes);
    }
}

#[test]
fn b3_resident_luma_ensure_cached_copies_only_uncached_frames() {
    let data: Vec<u8> = (0u8..64).collect();
    let cached = from_bytes(FourCc::GREY, 8, 8, &data).expect("cached");
    assert!(!ResidentLuma::is_uncached(&cached));

    let mut slot = None;
    {
        let out = ResidentLuma::ensure_cached(&mut slot, &cached).expect("ensure cached");
        assert_eq!(out.to_visible_vec().expect("vis"), data);
    }
    assert!(slot.is_none(), "cached frame must be borrowed in place");

    // MappedDmabufBacking has MemoryKind::Dmabuf -> cpu_uncached() == true by default.
    let uncached = dmabuf_luma_bytes(&data, 8, 8);
    assert!(ResidentLuma::is_uncached(&uncached));

    let copied = ResidentLuma::ensure_cached(&mut slot, &uncached).expect("ensure uncached");
    assert!(!ResidentLuma::is_uncached(copied));
    assert_eq!(copied.to_visible_vec().expect("vis"), data);
    assert!(slot.is_some());

    // Second frame of the same geometry reuses the slot in place via refill.
    let data2: Vec<u8> = (100u8..164).collect();
    let uncached2 = dmabuf_luma_bytes(&data2, 8, 8);
    let copied2 = ResidentLuma::ensure_cached(&mut slot, &uncached2).expect("refill");
    assert!(!ResidentLuma::is_uncached(copied2));
    assert_eq!(copied2.to_visible_vec().expect("vis"), data2);
}

#[test]
fn b7_crop_rect_reads_zero_copy_and_copies_into_dst() {
    let mut src_bytes = vec![0u8; 16 * 12];
    for y in 0..12 {
        for x in 0..16 {
            src_bytes[y * 16 + x] = (y * 16 + x) as u8;
        }
    }
    let src = from_bytes(FourCc::GREY, 16, 12, &src_bytes).expect("src");
    let rect = CropRect::new(4, 2, 8, 6);

    let cropped_read = src.read_cropped(rect).expect("valid crop").expect("mapped");
    let plane = cropped_read.plane(0).expect("plane 0");
    assert_eq!(plane.stride, 16);
    for y in 0..6 {
        let row = &plane.data[y * plane.stride..y * plane.stride + 8];
        for (x, &px) in row.iter().enumerate() {
            assert_eq!(px, ((y + 2) * 16 + (x + 4)) as u8);
        }
    }
    drop(cropped_read);

    let dst_fmt = MediaFormat::with_defaults(FourCc::GREY, Resolution::new(8, 6).unwrap());
    let mut dst = allocate_host_frame(dst_fmt, 0, None, None).expect("dst");
    src.crop_into(rect, &mut dst).expect("crop_into");
    let vis = dst.to_visible_vec().expect("vis");
    for y in 0..6 {
        for x in 0..8 {
            assert_eq!(vis[y * 8 + x], ((y + 2) * 16 + (x + 4)) as u8);
        }
    }
}

#[test]
fn b2_progressive_row_advancement_and_wait() {
    let format = MediaFormat::with_defaults(FourCc::GREY, Resolution::new(16, 12).unwrap());
    let layouts = eidos_core::packed_layouts(FourCc::GREY, 16, 12, None, None).expect("layouts");
    let pool: FramePool<()> = FramePool::host(1, BufferSize::new(16 * 12, 0)).expect("pool");
    let entry = FrameEntry::new(1, 100, format, layouts);
    let lease = pool.acquire_progressive(entry).expect("progressive");
    assert_eq!(lease.rows_ready(), 0);

    assert!(lease.advance_progress(6));
    assert_eq!(lease.rows_ready(), 6);
    // `wait_rows` blocks on a condition variable: Styx has it with `std` only.
    #[cfg(feature = "std")]
    assert_eq!(
        lease.wait_rows(4, std::time::Duration::from_millis(5)),
        crate::ProgressWait::Rows(6)
    );
    assert!(lease.complete_progress());
    assert_eq!(lease.rows_ready(), 12);
    #[cfg(feature = "std")]
    assert_eq!(
        lease.wait_rows(12, std::time::Duration::from_millis(5)),
        crate::ProgressWait::Complete
    );
}

fn dmabuf_luma_bytes(bytes: &[u8], width: u32, height: u32) -> FrameLease {
    let format = MediaFormat::with_defaults(FourCc::GREY, Resolution::new(width, height).unwrap());
    let layouts =
        eidos_core::packed_layouts(FourCc::GREY, width, height, None, None).expect("layouts");
    let pool: FramePool<()> = FramePool::new(
        BufferSize::new(bytes.len().max(1), 0),
        vec![
            Box::new(MappedDmabufBacking(bytes.to_vec().into_boxed_slice()))
                as Box<dyn BufferMemory>,
        ],
    )
    .expect("dmabuf pool");
    pool.acquire(FrameEntry::new(7, 42, format, layouts))
        .expect("acquire dmabuf")
}

fn frame_in_memory_readonly<M: BufferMemory + 'static>(
    fourcc: FourCc,
    width: u32,
    height: u32,
    stride: usize,
    memory: M,
) -> EidosResult<FrameLease> {
    let res = Resolution::new(width, height).expect("non-zero");
    let format = MediaFormat::with_defaults(fourcc, res);
    let len = (height as usize - 1) * stride + width as usize;
    let layouts = Layouts::new(&[PlaneLayout::new(0, stride, len)]).expect("layouts");
    let pool: FramePool<()> = FramePool::new(
        BufferSize::new(memory.len().max(1), 0),
        vec![Box::new(memory) as Box<dyn BufferMemory>],
    )?;
    Ok(pool.acquire(FrameEntry::new(0, 0, format, layouts))?)
}
