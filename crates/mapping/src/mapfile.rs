//! The map file: a live map written to bytes and read back (format version 1).
//!
//! The layout is in `docs/map-format.md`. Everything is little-endian, floats
//! are their IEEE bits, and nothing is padded, so a map written, read and
//! written again gives the same bytes. Reading is bounded: counts are checked
//! against the bytes that remain, and every failure is an `Err`, never a panic.

use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, RotationMatrix3,
    Se3Transform, Translation3,
};

use crate::api::{AlignmentState, CalibrationInfo};

/// The eight bytes every map file starts with.
pub const MAP_FILE_MAGIC: [u8; 8] = *b"EIDMAP\0\0";
/// The format version this build writes and reads.
pub const MAP_FILE_VERSION: u16 = 1;
/// Bytes of a map point's descriptor: the BRIEF used for relocalization.
pub const DESCRIPTOR_BYTES: usize = 32;

/// A 6x6 covariance, row-major (rotation radians first, then translation metres).
pub type Covariance6 = [[f64; 6]; 6];

/// Most items of one kind a file may hold.
const MAX_ITEMS: usize = 1 << 22;
/// Most bytes of the creator string.
const MAX_CREATOR: usize = 256;
/// Flags a version 1 file may carry: none. Bit 0 is reserved for compression.
const FLAGS_SUPPORTED: u16 = 0;

/// A tag of the map: its pose in the map frame and the pose's covariance.
#[derive(Clone, Debug, PartialEq)]
pub struct FileTag {
    pub id: u32,
    /// The frame that placed it.
    pub placed: u64,
    pub pose: Se3Transform,
    pub covariance: Covariance6,
}

/// A keyframe: its camera pose in the map frame and the pose's covariance.
#[derive(Clone, Debug, PartialEq)]
pub struct FileKeyframe {
    pub frame: u64,
    pub pose: Se3Transform,
    pub covariance: Covariance6,
}

/// A map point with the descriptor that relocalization matches it by.
#[derive(Clone, Debug, PartialEq)]
pub struct FilePoint {
    /// Position in the map frame.
    pub position: [f64; 3],
    /// Window observations at the last bundle adjustment that saw it.
    pub observations: u16,
    /// Grey level at its first sighting.
    pub grey: u8,
    /// Shown in snapshots (see `MapSnapshot::points`).
    pub confident: bool,
    /// The frame that created it.
    pub created: u64,
    /// The position's prior covariance, in the map frame (row-major, metres).
    pub covariance: [[f64; 3]; 3],
    pub descriptor: [u8; DESCRIPTOR_BYTES],
}

/// Everything a map file holds, as data. `LiveMapper::save_map` builds one
/// from a mapper and `LiveMapper::with_map` starts a mapper from one.
#[derive(Clone, Debug, PartialEq)]
pub struct MapFile {
    /// When the map was first created (nanoseconds since the Unix epoch, 0 if unknown).
    pub created_unix_ns: u64,
    /// What wrote it, e.g. `eidos-mapping 1.0.1-dev`.
    pub creator: String,
    /// The image size the camera's intrinsics are for.
    pub width: u32,
    pub height: u32,
    /// The tags' side, in metres.
    pub tag_size_m: f64,
    /// The camera the map was built with (intrinsics, distortion, lens).
    pub camera: CameraCalibration,
    /// Where the camera's calibration came from.
    pub calibration: CalibrationInfo,
    /// The map frame's transform to the reference frame the mapper reported in.
    pub reference_from_map: Se3Transform,
    pub alignment: AlignmentState,
    pub alignment_covariance: Covariance6,
    /// The tag that defined the map's frame, or `u32::MAX` for none.
    pub reference_tag: u32,
    /// The chain's random walk (see `MapperConfig::placement_step_m`).
    pub walk: Covariance6,
    /// Frames the map covers: the next frame index a mapper started from it takes.
    pub frame_count: u64,
    /// Tags, by ascending id.
    pub tags: Vec<FileTag>,
    /// Keyframes, by ascending frame.
    pub keyframes: Vec<FileKeyframe>,
    /// Points that have a descriptor, in creation order.
    pub points: Vec<FilePoint>,
}

impl MapFile {
    /// The file's bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = Writer(Vec::with_capacity(
            256 + self.tags.len() * 400 + self.keyframes.len() * 320 + self.points.len() * 120,
        ));
        w.bytes(&MAP_FILE_MAGIC);
        w.u16(MAP_FILE_VERSION);
        w.u16(0);
        w.u64(self.created_unix_ns);
        w.u16(self.creator.len() as u16);
        w.bytes(self.creator.as_bytes());
        w.u32(self.width);
        w.u32(self.height);
        w.f64(self.tag_size_m);
        let c = &self.camera;
        for v in [
            c.intrinsics.fx,
            c.intrinsics.fy,
            c.intrinsics.cx,
            c.intrinsics.cy,
            c.intrinsics.skew,
            c.distortion.k1,
            c.distortion.k2,
            c.distortion.k3,
            c.distortion.k4,
            c.distortion.k5,
            c.distortion.k6,
            c.distortion.p1,
            c.distortion.p2,
        ] {
            w.f64(v);
        }
        w.u8(c.undistort_iters);
        w.u8(match c.lens_model {
            LensModel::Pinhole => 0,
            LensModel::Fisheye => 1,
        });
        let i = &self.calibration;
        w.u8(u8::from(i.estimated));
        w.u8(u8::from(i.converged));
        w.f64(i.rms_px);
        w.u32(i.views as u32);
        w.u32(i.frames as u32);
        w.u32(i.revision);
        w.u32(i.width as u32);
        w.u32(i.height as u32);
        w.se3(&self.reference_from_map);
        w.u8(u8::from(self.alignment.aligned));
        w.u32(self.alignment.matched_tags as u32);
        w.f64(self.alignment.residual_m);
        w.cov6(&self.alignment_covariance);
        w.u32(self.reference_tag);
        w.cov6(&self.walk);
        w.u64(self.frame_count);
        w.u32(self.tags.len() as u32);
        for t in &self.tags {
            w.u32(t.id);
            w.u64(t.placed);
            w.se3(&t.pose);
            w.cov6(&t.covariance);
        }
        w.u32(self.keyframes.len() as u32);
        for k in &self.keyframes {
            w.u64(k.frame);
            w.se3(&k.pose);
            w.cov6(&k.covariance);
        }
        w.u32(self.points.len() as u32);
        for p in &self.points {
            for v in p.position {
                w.f64(v);
            }
            w.u16(p.observations);
            w.u8(p.grey);
            w.u8(u8::from(p.confident));
            w.u64(p.created);
            for row in &p.covariance {
                for v in row {
                    w.f64(*v);
                }
            }
            w.bytes(&p.descriptor);
        }
        w.0
    }

    /// Reads a file's bytes. Fails on a wrong magic, an unknown version or
    /// flags, a truncated or oversized body, and on contents the mapper
    /// could not represent (unsorted keyframes, duplicate tag ids).
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        let mut r = Reader { b: bytes, at: 0 };
        if r.take(8)? != MAP_FILE_MAGIC {
            return Err("not a map file (bad magic)".to_owned());
        }
        let version = r.u16()?;
        if version != MAP_FILE_VERSION {
            return Err(format!(
                "unsupported map file version {version} (this build reads version {MAP_FILE_VERSION})"
            ));
        }
        let flags = r.u16()?;
        if flags & !FLAGS_SUPPORTED != 0 {
            return Err(format!(
                "unsupported map file flags {flags:#x} (version {MAP_FILE_VERSION} has none)"
            ));
        }
        let created_unix_ns = r.u64()?;
        let len = usize::from(r.u16()?);
        if len > MAX_CREATOR {
            return Err("creator string too long".to_owned());
        }
        let creator =
            String::from_utf8(r.take(len)?.to_vec()).map_err(|_| "creator is not UTF-8")?;
        let width = r.u32()?;
        let height = r.u32()?;
        if width == 0 || height == 0 {
            return Err("empty image size".to_owned());
        }
        let tag_size_m = r.f64()?;
        let mut v = [0.0; 13];
        for x in &mut v {
            *x = r.f64()?;
        }
        let camera = CameraCalibration {
            intrinsics: CameraIntrinsics {
                fx: v[0],
                fy: v[1],
                cx: v[2],
                cy: v[3],
                skew: v[4],
            },
            distortion: DistortionCoefficients {
                k1: v[5],
                k2: v[6],
                k3: v[7],
                k4: v[8],
                k5: v[9],
                k6: v[10],
                p1: v[11],
                p2: v[12],
            },
            undistort_iters: r.u8()?,
            lens_model: match r.u8()? {
                0 => LensModel::Pinhole,
                1 => LensModel::Fisheye,
                other => return Err(format!("unknown lens model {other}")),
            },
        };
        let calibration = CalibrationInfo {
            estimated: r.flag()?,
            converged: r.flag()?,
            rms_px: r.f64()?,
            views: r.u32()? as usize,
            frames: r.u32()? as usize,
            revision: r.u32()?,
            uncertainty: None,
            width: r.u32()? as usize,
            height: r.u32()? as usize,
        };
        let reference_from_map = r.se3()?;
        let alignment = AlignmentState {
            aligned: r.flag()?,
            matched_tags: r.u32()? as usize,
            residual_m: r.f64()?,
        };
        let alignment_covariance = r.cov6()?;
        let reference_tag = r.u32()?;
        let walk = r.cov6()?;
        let frame_count = r.u64()?;

        let n = r.count(4 + 8 + 12 * 8 + 36 * 8)?;
        let mut tags = Vec::with_capacity(n);
        for _ in 0..n {
            tags.push(FileTag {
                id: r.u32()?,
                placed: r.u64()?,
                pose: r.se3()?,
                covariance: r.cov6()?,
            });
        }
        if tags.windows(2).any(|w| w[0].id >= w[1].id) {
            return Err("tag ids are not strictly ascending".to_owned());
        }
        let n = r.count(8 + 12 * 8 + 36 * 8)?;
        let mut keyframes = Vec::with_capacity(n);
        for _ in 0..n {
            keyframes.push(FileKeyframe {
                frame: r.u64()?,
                pose: r.se3()?,
                covariance: r.cov6()?,
            });
        }
        if keyframes.windows(2).any(|w| w[0].frame >= w[1].frame) {
            return Err("keyframes are not strictly ascending".to_owned());
        }
        let n = r.count(3 * 8 + 2 + 1 + 1 + 8 + 9 * 8 + DESCRIPTOR_BYTES)?;
        let mut points = Vec::with_capacity(n);
        for _ in 0..n {
            let position = [r.f64()?, r.f64()?, r.f64()?];
            let observations = r.u16()?;
            let grey = r.u8()?;
            let confident = r.flag()?;
            let created = r.u64()?;
            let mut covariance = [[0.0; 3]; 3];
            for row in &mut covariance {
                for x in row.iter_mut() {
                    *x = r.f64()?;
                }
            }
            let mut descriptor = [0u8; DESCRIPTOR_BYTES];
            descriptor.copy_from_slice(r.take(DESCRIPTOR_BYTES)?);
            points.push(FilePoint {
                position,
                observations,
                grey,
                confident,
                created,
                covariance,
                descriptor,
            });
        }
        if r.at != bytes.len() {
            return Err(format!("{} bytes after the map", bytes.len() - r.at));
        }
        Ok(Self {
            created_unix_ns,
            creator,
            width,
            height,
            tag_size_m,
            camera,
            calibration,
            reference_from_map,
            alignment,
            alignment_covariance,
            reference_tag,
            walk,
            frame_count,
            tags,
            keyframes,
            points,
        })
    }
}

struct Writer(Vec<u8>);

impl Writer {
    fn bytes(&mut self, b: &[u8]) {
        self.0.extend_from_slice(b);
    }
    fn u8(&mut self, v: u8) {
        self.0.push(v);
    }
    fn u16(&mut self, v: u16) {
        self.bytes(&v.to_le_bytes());
    }
    fn u32(&mut self, v: u32) {
        self.bytes(&v.to_le_bytes());
    }
    fn u64(&mut self, v: u64) {
        self.bytes(&v.to_le_bytes());
    }
    fn f64(&mut self, v: f64) {
        self.u64(v.to_bits());
    }
    fn se3(&mut self, p: &Se3Transform) {
        for row in &p.rotation.m {
            for v in row {
                self.f64(*v);
            }
        }
        self.f64(p.translation.x);
        self.f64(p.translation.y);
        self.f64(p.translation.z);
    }
    fn cov6(&mut self, c: &Covariance6) {
        for row in c {
            for v in row {
                self.f64(*v);
            }
        }
    }
}

struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self
            .at
            .checked_add(n)
            .filter(|&e| e <= self.b.len())
            .ok_or_else(|| "truncated map file".to_owned())?;
        let s = &self.b[self.at..end];
        self.at = end;
        Ok(s)
    }
    fn array<const N: usize>(&mut self) -> Result<[u8; N], String> {
        let mut a = [0u8; N];
        a.copy_from_slice(self.take(N)?);
        Ok(a)
    }
    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.array::<1>()?[0])
    }
    fn flag(&mut self) -> Result<bool, String> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            other => Err(format!("flag byte {other} is not 0 or 1")),
        }
    }
    fn u16(&mut self) -> Result<u16, String> {
        Ok(u16::from_le_bytes(self.array()?))
    }
    fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.array()?))
    }
    fn u64(&mut self) -> Result<u64, String> {
        Ok(u64::from_le_bytes(self.array()?))
    }
    fn f64(&mut self) -> Result<f64, String> {
        Ok(f64::from_bits(self.u64()?))
    }
    /// A count of items of at least `item` bytes: refused when the rest of
    /// the file cannot hold them, so a corrupt count allocates nothing.
    fn count(&mut self, item: usize) -> Result<usize, String> {
        let n = self.u32()? as usize;
        if n > MAX_ITEMS || n.saturating_mul(item) > self.b.len() - self.at {
            return Err(format!("item count {n} does not fit the file"));
        }
        Ok(n)
    }
    fn se3(&mut self) -> Result<Se3Transform, String> {
        let mut m = [[0.0; 3]; 3];
        for row in &mut m {
            for x in row.iter_mut() {
                *x = self.f64()?;
            }
        }
        Ok(Se3Transform {
            rotation: RotationMatrix3 { m },
            translation: Translation3 {
                x: self.f64()?,
                y: self.f64()?,
                z: self.f64()?,
            },
        })
    }
    fn cov6(&mut self) -> Result<Covariance6, String> {
        let mut c = [[0.0; 6]; 6];
        for row in &mut c {
            for x in row.iter_mut() {
                *x = self.f64()?;
            }
        }
        Ok(c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pose(k: f64) -> Se3Transform {
        Se3Transform {
            rotation: RotationMatrix3 {
                m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            },
            translation: Translation3 {
                x: k,
                y: -k * 0.5,
                z: 1.0 / 3.0,
            },
        }
    }

    fn cov(k: f64) -> Covariance6 {
        let mut c = [[0.0; 6]; 6];
        for (i, row) in c.iter_mut().enumerate() {
            row[i] = k + i as f64;
        }
        c[0][1] = k * 1e-3;
        c[1][0] = k * 1e-3;
        c
    }

    fn sample() -> MapFile {
        MapFile {
            created_unix_ns: 1_700_000_000_123_456_789,
            creator: "eidos-mapping test".to_owned(),
            width: 1280,
            height: 800,
            tag_size_m: 0.1651,
            camera: CameraCalibration {
                intrinsics: CameraIntrinsics {
                    fx: 900.5,
                    fy: 901.25,
                    cx: 640.0,
                    cy: 400.0,
                    skew: 0.0,
                },
                distortion: DistortionCoefficients {
                    k1: -0.1,
                    k2: 0.02,
                    ..DistortionCoefficients::default()
                },
                undistort_iters: 20,
                lens_model: LensModel::Fisheye,
            },
            calibration: CalibrationInfo {
                estimated: true,
                converged: true,
                rms_px: 0.37,
                views: 40,
                frames: 300,
                revision: 2,
                uncertainty: None,
                width: 1280,
                height: 800,
            },
            reference_from_map: pose(0.5),
            alignment: AlignmentState {
                aligned: true,
                matched_tags: 2,
                residual_m: 0.004,
            },
            alignment_covariance: cov(1e-4),
            reference_tag: 7,
            walk: cov(2e-4),
            frame_count: 1021,
            tags: vec![
                FileTag {
                    id: 3,
                    placed: 12,
                    pose: pose(1.0),
                    covariance: cov(3e-3),
                },
                FileTag {
                    id: 7,
                    placed: 0,
                    pose: pose(-1.0),
                    covariance: [[0.0; 6]; 6],
                },
            ],
            keyframes: vec![
                FileKeyframe {
                    frame: 5,
                    pose: pose(0.1),
                    covariance: cov(4e-3),
                },
                FileKeyframe {
                    frame: 1020,
                    pose: pose(0.2),
                    covariance: cov(5e-3),
                },
            ],
            points: vec![
                FilePoint {
                    position: [0.25, -0.5, 2.0],
                    observations: 9,
                    grey: 200,
                    confident: true,
                    created: 11,
                    covariance: [[1e-4, 0.0, 0.0], [0.0, 1e-4, 0.0], [0.0, 0.0, 4e-3]],
                    descriptor: [0xA5; DESCRIPTOR_BYTES],
                },
                FilePoint {
                    position: [-1.0, 0.75, 3.5],
                    observations: 2,
                    grey: 3,
                    confident: false,
                    created: 1019,
                    covariance: [[2e-4, 0.0, 0.0], [0.0, 2e-4, 0.0], [0.0, 0.0, 9e-2]],
                    descriptor: [0x3C; DESCRIPTOR_BYTES],
                },
            ],
        }
    }

    #[test]
    fn a_map_file_round_trips_to_the_same_bytes() {
        let file = sample();
        let bytes = file.encode();
        assert_eq!(&bytes[..8], &MAP_FILE_MAGIC);
        let back = MapFile::decode(&bytes).expect("reads its own bytes");
        assert_eq!(back, file);
        assert_eq!(back.encode(), bytes);
    }

    #[test]
    fn an_unknown_version_is_refused_not_panicked_on() {
        let mut bytes = sample().encode();
        bytes[8] = 2;
        let err = MapFile::decode(&bytes).unwrap_err();
        assert!(err.contains("unsupported map file version 2"), "{err}");
    }

    #[test]
    fn unknown_flags_and_a_bad_magic_are_refused() {
        let mut bytes = sample().encode();
        bytes[10] = 1;
        assert!(MapFile::decode(&bytes).unwrap_err().contains("flags"));
        let mut bytes = sample().encode();
        bytes[0] = b'X';
        assert!(MapFile::decode(&bytes).unwrap_err().contains("magic"));
    }

    #[test]
    fn truncated_and_padded_files_are_refused() {
        let bytes = sample().encode();
        for cut in [0, 7, 20, bytes.len() / 2, bytes.len() - 1] {
            assert!(MapFile::decode(&bytes[..cut]).is_err(), "cut at {cut}");
        }
        let mut long = bytes.clone();
        long.push(0);
        assert!(
            MapFile::decode(&long)
                .unwrap_err()
                .contains("after the map")
        );
    }

    #[test]
    fn a_count_the_file_cannot_hold_allocates_nothing() {
        let file = sample();
        let mut bytes = file.encode();
        // The point count sits just before the points: the file ends with
        // `points.len()` rows of `140` bytes, so the count is at that offset.
        let points_count_at = bytes.len() - file.points.len() * 140 - 4;
        bytes[points_count_at..points_count_at + 4].copy_from_slice(&u32::MAX.to_le_bytes());
        let err = MapFile::decode(&bytes).unwrap_err();
        assert!(err.contains("does not fit"), "{err}");
    }
}
