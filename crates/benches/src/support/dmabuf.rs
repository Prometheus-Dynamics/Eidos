//! Grey frames in dmabufs allocated from `/dev/dma_heap/system`, reused like
//! a camera's buffer pool: the dense node bench's `--dmabuf 1` and the GPU
//! frame import's test.

use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::sync::Arc;

use eidos_core::{
    BufferMemory, BufferSize, ColorRange, ColorSpace, FourCc, FrameEntry, FrameLease, FramePool,
    MediaFormat, Resolution, packed_layouts,
};
use styx_frame::FdMemory;

/// `DMA_HEAP_IOCTL_ALLOC`: `_IOWR('H', 0, struct dma_heap_allocation_data)`.
const DMA_HEAP_IOCTL_ALLOC: libc::c_ulong = 0xC018_4800;

#[repr(C)]
struct Allocation {
    len: u64,
    fd: u32,
    fd_flags: u32,
    heap_flags: u64,
}

/// A pool of dmabuf grey frames of one size.
pub struct DmabufFrames {
    pool: FramePool,
    width: u32,
    height: u32,
    next_id: u64,
}

impl DmabufFrames {
    /// `count` dmabufs of a `width` x `height` grey frame (with 256 bytes
    /// of padding past it, which v3dv's import wants).
    pub fn new(width: u32, height: u32, count: usize) -> Result<Self, String> {
        let path = c"/dev/dma_heap/system";
        // SAFETY: a plain open of a NUL-terminated path.
        let heap = unsafe { libc::open(path.as_ptr(), libc::O_RDWR | libc::O_CLOEXEC) };
        if heap < 0 {
            return Err(format!(
                "cannot open /dev/dma_heap/system: {}",
                std::io::Error::last_os_error()
            ));
        }
        // SAFETY: `heap` is a descriptor just opened, owned here.
        let heap = unsafe { OwnedFd::from_raw_fd(heap) };
        let payload = width as usize * height as usize;
        let len = (payload + 256).next_multiple_of(4096);
        let slack = len - payload;
        let mut memories: Vec<Box<dyn BufferMemory>> = Vec::with_capacity(count);
        for _ in 0..count {
            let mut request = Allocation {
                len: len as u64,
                fd: 0,
                fd_flags: (libc::O_RDWR | libc::O_CLOEXEC) as u32,
                heap_flags: 0,
            };
            // SAFETY: the ioctl writes `request.fd` and reads the rest.
            let r = unsafe { libc::ioctl(heap.as_raw_fd(), DMA_HEAP_IOCTL_ALLOC, &mut request) };
            if r < 0 {
                return Err(format!(
                    "dma-heap allocation: {}",
                    std::io::Error::last_os_error()
                ));
            }
            // SAFETY: the kernel gave us this descriptor.
            let fd = unsafe { OwnedFd::from_raw_fd(request.fd as i32) };
            let mem = FdMemory::dmabuf(fd, len, true).map_err(|e| format!("dmabuf mmap: {e}"))?;
            memories.push(Box::new(mem));
        }
        let pool = FramePool::new(BufferSize::new(payload, slack), memories)
            .map_err(|e| format!("dmabuf pool: {e}"))?;
        Ok(Self {
            pool,
            width,
            height,
            next_id: 0,
        })
    }

    /// The frame of `pixels` in a buffer no one holds (a new frame over
    /// it), or an error when every buffer is held.
    pub fn frame(&mut self, pixels: &[u8], t_ns: u64) -> Result<Arc<FrameLease>, String> {
        let res = Resolution::new(self.width, self.height).ok_or("frame size")?;
        let format = MediaFormat::new(FourCc::GREY, res, ColorSpace::Srgb, ColorRange::Unknown);
        let layouts = packed_layouts(FourCc::GREY, self.width, self.height, None, None)
            .map_err(|e| e.to_string())?;
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        let mut frame = self
            .pool
            .acquire(FrameEntry::new(id, t_ns, format, layouts))
            .map_err(|e| format!("every dmabuf frame is held: {e}"))?;
        {
            let mut planes = frame.write().ok_or("dmabuf frame not writable")?;
            let plane = planes.plane(0).ok_or("missing plane 0")?;
            let copy_len = pixels.len().min(plane.data.len());
            plane.data[..copy_len].copy_from_slice(&pixels[..copy_len]);
        }
        Ok(Arc::new(frame))
    }
}
