//! Grey frames in dmabufs allocated from `/dev/dma_heap/system`, reused like
//! a camera's buffer pool: the dense node bench's `--dmabuf 1` and the GPU
//! frame import's test.

use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::sync::Arc;

use eidos_core::FrameLease;
use styx_core::buffer::{FrameFdPlane, FrameMeta, PlaneLayout};
use styx_core::format::{ColorSpace, FourCc, MediaFormat, Resolution};

/// `DMA_HEAP_IOCTL_ALLOC`: `_IOWR('H', 0, struct dma_heap_allocation_data)`.
const DMA_HEAP_IOCTL_ALLOC: libc::c_ulong = 0xC018_4800;

#[repr(C)]
struct Allocation {
    len: u64,
    fd: u32,
    fd_flags: u32,
    heap_flags: u64,
}

struct Buffer {
    fd: OwnedFd,
    map: *mut u8,
    /// The frame last made over it (free again once no one holds it).
    frame: Option<Arc<FrameLease>>,
}

/// A pool of dmabuf grey frames of one size.
pub struct DmabufFrames {
    buffers: Vec<Buffer>,
    width: u32,
    height: u32,
    len: usize,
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
        let len = (width as usize * height as usize + 256).next_multiple_of(4096);
        let mut buffers = Vec::new();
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
            // SAFETY: a shared writable mapping of the whole dmabuf.
            let map = unsafe {
                libc::mmap(
                    std::ptr::null_mut(),
                    len,
                    libc::PROT_READ | libc::PROT_WRITE,
                    libc::MAP_SHARED,
                    fd.as_raw_fd(),
                    0,
                )
            };
            if map == libc::MAP_FAILED {
                return Err(format!("dmabuf mmap: {}", std::io::Error::last_os_error()));
            }
            buffers.push(Buffer {
                fd,
                map: map.cast(),
                frame: None,
            });
        }
        Ok(Self {
            buffers,
            width,
            height,
            len,
        })
    }

    /// The frame of `pixels` in a buffer no one holds (a new frame over
    /// it), or an error when every buffer is held.
    pub fn frame(&mut self, pixels: &[u8], t_ns: u64) -> Result<Arc<FrameLease>, String> {
        let len = self.len;
        let (width, height) = (self.width, self.height);
        let buffer = self
            .buffers
            .iter_mut()
            .find(|b| b.frame.as_ref().is_none_or(|f| Arc::strong_count(f) == 1))
            .ok_or("every dmabuf frame is held")?;
        buffer.frame = None;
        let fd = buffer.fd.as_raw_fd();
        styx_core::buffer::dmabuf_begin_cpu_write(fd).map_err(|e| e.to_string())?;
        // SAFETY: the mapping holds `len` bytes, more than a frame.
        unsafe {
            std::ptr::copy_nonoverlapping(pixels.as_ptr(), buffer.map, pixels.len().min(len));
        }
        styx_core::buffer::dmabuf_end_cpu_write(fd).map_err(|e| e.to_string())?;
        let res = Resolution::new(width, height).ok_or("frame size")?;
        let meta = FrameMeta::new(MediaFormat::new(FourCc::GREY, res, ColorSpace::Srgb), t_ns);
        let plane = FrameFdPlane {
            fd: buffer.fd.try_clone().map_err(|e| e.to_string())?,
            offset: 0,
            len,
        };
        let layout = PlaneLayout {
            offset: 0,
            len: width as usize * height as usize,
            stride: width as usize,
        };
        let frame = FrameLease::from_dmabuf(meta, [layout].into_iter().collect(), vec![plane])
            .map_err(|e| format!("{e:?}"))?;
        let frame = Arc::new(frame);
        buffer.frame = Some(frame.clone());
        Ok(frame)
    }
}

impl Drop for DmabufFrames {
    fn drop(&mut self) {
        for b in &self.buffers {
            // SAFETY: the mapping made in `new`, of `len` bytes.
            unsafe { libc::munmap(b.map.cast(), self.len) };
        }
    }
}
