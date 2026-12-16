use super::*;

struct CallerMemory {
    ptr: NonNull<u8>,
    len: usize,
    writable: bool,
}

#[allow(unsafe_code)]
// SAFETY: `CallerMemory` is only constructed in tests where the backing slice
// outlives the `FrameLease` and is not accessed concurrently.
unsafe impl Send for CallerMemory {}
#[allow(unsafe_code)]
// SAFETY: same as `Send` above.
unsafe impl Sync for CallerMemory {}

#[allow(unsafe_code)]
// SAFETY: test callers ensure `ptr` points to `len` valid bytes for the life
// of this `CallerMemory`, and writable when `self.writable` is true.
unsafe impl BufferMemory for CallerMemory {
    fn kind(&self) -> MemoryKind {
        MemoryKind::Host
    }

    fn len(&self) -> usize {
        self.len
    }

    fn cpu_ptr(&self) -> Option<NonNull<u8>> {
        Some(self.ptr)
    }

    fn cpu_writable(&self) -> bool {
        self.writable
    }
}

#[test]
fn from_bytes_builds_frames_that_read_back_unchanged() {
    // NV12 checks multi-plane input: a full-size luma plane followed by the
    // interleaved half-size chroma plane.
    let cases = [
        (FourCc::R8, 7u32, 5u32, 7 * 5),
        (FourCc::RGB3, 7, 5, 7 * 5 * 3),
        (FourCc::NV12, 8, 6, 8 * 6 + 8 * 3),
    ];
    for (fourcc, width, height, len) in cases {
        let bytes: Vec<u8> = (0..len).map(|index| (index * 37 + 11) as u8).collect();
        let frame = from_bytes(fourcc, width, height, &bytes).expect("frame from bytes");
        let descriptor = frame.descriptor();
        assert_eq!((descriptor.width, descriptor.height), (width, height));
        assert_eq!(
            frame.to_visible_vec().expect("frame bytes"),
            bytes,
            "{fourcc:?}"
        );
    }
    assert!(from_bytes(FourCc::R8, 4, 3, &[0; 11]).is_err());
    assert!(from_bytes(FourCc::R8, 0, 3, &[]).is_err());
}

#[test]
fn allocate_uses_format_color_and_resized_like_keeps_source_metadata() {
    assert_eq!(
        allocate(FourCc::RGBA, 4, 2).expect("rgba").format().color,
        ColorSpace::Srgb
    );
    assert_eq!(
        allocate(FourCc::R8, 4, 2).expect("luma").format().color,
        ColorSpace::Unknown
    );
    assert!(allocate(FourCc::R8, 0, 2).is_err());

    let mut src = allocate(FourCc::BGR3, 6, 4).expect("source");
    let mut entry = *src.entry();
    entry.timestamp_ns = 42;
    entry.format.color = ColorSpace::Unknown;
    src.set_entry(entry).expect("set entry");
    let resized = allocate_resized_like(&src, 4, 6).expect("resized");
    let format = *resized.format();
    assert_eq!(format.code, FourCc::BGR3);
    assert_eq!(format.color, ColorSpace::Unknown);
    assert_eq!(
        (
            format.resolution.width.get(),
            format.resolution.height.get()
        ),
        (4, 6)
    );
    assert_eq!(resized.timestamp_ns(), 42);

    let mask = allocate_mask(3, 2).expect("mask");
    assert_eq!(
        mask.as_frame().to_visible_vec().expect("mask bytes"),
        vec![0; 6]
    );
}

#[test]
fn region_frames_take_allocates_layout_in_caller_memory() {
    let cases = [
        FourCc::R8,
        FourCc::RGB3,
        FourCc::RGBA,
        FourCc::YUYV,
        FourCc::NV12,
        FourCc::I420,
        FourCc::RGGB,
        FourCc::R16,
    ];
    for fourcc in cases {
        let (width, height) = (7u32, 5u32);
        let mut owned = allocate(fourcc, width, height).expect("allocate");
        let bytes = region_frame_bytes(fourcc, width, height).expect("region size");
        let mut memory = vec![0xa5u8; bytes + 3];
        let backing = CallerMemory {
            ptr: NonNull::new(memory.as_mut_ptr()).expect("non-null"),
            len: memory.len(),
            writable: true,
        };
        let mut frame = frame_in_memory(fourcc, width, height, backing).expect("region frame");
        assert_eq!(frame.format(), owned.format(), "{fourcc:?}");
        assert_eq!(frame.mutability(), FrameMutability::Mutable);
        let strides: Vec<(usize, usize)> =
            frame.layouts().iter().map(|l| (l.stride, l.len)).collect();
        let owned_strides: Vec<(usize, usize)> =
            owned.layouts().iter().map(|l| (l.stride, l.len)).collect();
        assert_eq!(strides, owned_strides, "{fourcc:?}");
        // Ops take it as they take an owned frame.
        assert_eq!(
            validate_writable(&mut frame)
                .map(|_| ())
                .map_err(|err| err.to_string()),
            validate_writable(&mut owned)
                .map(|_| ())
                .map_err(|err| err.to_string()),
            "{fourcc:?}"
        );
        // Writes land in the caller's memory, plane after plane.
        let plane_count = frame.layouts().len();
        {
            let mut planes = frame.write().expect("writable");
            for index in 0..plane_count {
                planes
                    .plane(index)
                    .expect("plane")
                    .data
                    .fill(index as u8 + 1);
            }
        }
        drop(frame);
        assert_eq!(memory[0], 1, "{fourcc:?}");
        assert_eq!(
            memory[bytes - 1] as usize,
            owned.layouts().len(),
            "{fourcc:?}"
        );
        assert_eq!(memory[bytes], 0xa5, "{fourcc:?}");
    }
}

#[test]
fn region_frames_refuse_read_only_or_short_memory() {
    let ro = ReadOnlyHostBacking(vec![0u8; 12].into_boxed_slice());
    assert!(matches!(
        frame_in_memory(FourCc::R8, 4, 3, ro),
        Err(EidosError::FrameNotWritable { .. })
    ));
    let short = HostMemory::new(11);
    assert!(mask_in_memory(4, 3, short).is_err());
    assert!(region_frame_bytes(FourCc::MJPG, 4, 3).is_err());
    let exact = HostMemory::new(12);
    let mask = mask_in_memory(4, 3, exact).expect("mask");
    assert_eq!(mask.as_frame().format().code, FourCc::R8);
}
