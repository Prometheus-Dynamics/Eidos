pub(crate) use crate::dictionary::{hamming_bytes, packed_marker_bytes};
pub(crate) use crate::{
    ArucoDetection2d, ArucoDetections, ArucoDictionary, ArucoQuad, ArucoQuads, EidosResult,
};
pub(crate) use eidos_core::{EidosError, FrameLease};
pub(crate) use eidos_frame::{LumaPolicy, luma_source};
pub(crate) use eidos_sampling::{
    BorderMode, SamplePoint, SampleQuad, sample_luma, sample_quad_point,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BitGrid {
    pub(crate) size: u8,
    pub(crate) bits: Vec<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DecodedMarker {
    pub id: u32,
    pub rotation: u8,
    pub hamming_distance: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecodeReject {
    WrongSize { expected: u8, actual: u8 },
    TooManyCorrections { best_distance: u8, max: u8 },
    EmptyDictionary,
}

pub struct QuadDecoder {
    dictionary: &'static ArucoDictionary,
    max_correction_bits: u8,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BitGridSamplerConfig {
    pub marker_size: u8,
    pub threshold: u8,
}

pub struct BitGridSampler {
    config: BitGridSamplerConfig,
}

pub struct BitGridSamplerArgs<'a> {
    pub frame: &'a FrameLease,
    pub quad: &'a ArucoQuad,
}

pub struct DecodeQuadsArgs<'a> {
    pub frame: &'a FrameLease,
    pub quads: &'a ArucoQuads,
}

pub struct QuadDetectionDecoder {
    decoder: QuadDecoder,
    sampler: BitGridSampler,
    detections: ArucoDetections,
}
impl BitGridSampler {
    pub fn new(config: BitGridSamplerConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> BitGridSamplerConfig {
        self.config
    }

    pub fn apply(&mut self, args: BitGridSamplerArgs<'_>) -> EidosResult<BitGrid> {
        let packed = self.sample_packed_bytes(args)?;
        Ok(BitGrid::from_packed_bytes(self.config.marker_size, &packed))
    }

    pub fn sample_packed_bytes(&mut self, args: BitGridSamplerArgs<'_>) -> EidosResult<[u8; 7]> {
        let source = luma_source(args.frame, LumaPolicy::PreferNative)?;
        let rows = source.rows()?;
        let size = self.config.marker_size as usize;
        let quad = sample_quad_from_aruco(args.quad);
        let mut packed = [0u8; 7];
        for y in 0..size {
            let v = (y as f32 + 0.5) / size as f32;
            for x in 0..size {
                let index = y * size + x;
                let u = (x as f32 + 0.5) / size as f32;
                let sample = sample_quad_point(quad, u, v);
                let sx = sample.x.round() as i32;
                let sy = sample.y.round() as i32;
                if sx < 0 || sy < 0 || sy as usize >= rows.len() || sx as usize >= rows.width() {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "ArUco bit sample lies outside source frame",
                    });
                }
                if sample_luma(BorderMode::Clamp, rows, rows.width(), rows.len(), sx, sy)?
                    >= self.config.threshold
                {
                    packed[index / 8] |= 1 << (7 - (index % 8));
                }
            }
        }
        Ok(packed)
    }
}

pub(crate) fn sample_quad_from_aruco(quad: &ArucoQuad) -> SampleQuad {
    SampleQuad {
        corners: quad.corners.map(|point| SamplePoint {
            x: point.x as f32,
            y: point.y as f32,
        }),
    }
}

impl QuadDetectionDecoder {
    pub fn new(dictionary: &'static ArucoDictionary, max_correction_bits: u8) -> Self {
        Self {
            decoder: QuadDecoder::new(dictionary).max_correction_bits(max_correction_bits),
            sampler: BitGridSampler::new(BitGridSamplerConfig {
                marker_size: dictionary.marker_size,
                threshold: 128,
            }),
            detections: ArucoDetections::default(),
        }
    }

    pub fn apply(&mut self, args: DecodeQuadsArgs<'_>) -> EidosResult<&ArucoDetections> {
        decode_quads_into(&self.decoder, &mut self.sampler, args, &mut self.detections)?;
        Ok(&self.detections)
    }

    pub fn apply_into(
        &mut self,
        args: DecodeQuadsArgs<'_>,
        detections: &mut ArucoDetections,
    ) -> EidosResult<()> {
        decode_quads_into(&self.decoder, &mut self.sampler, args, detections)
    }
}

fn decode_quads_into(
    decoder: &QuadDecoder,
    sampler: &mut BitGridSampler,
    args: DecodeQuadsArgs<'_>,
    detections: &mut ArucoDetections,
) -> EidosResult<()> {
    detections.items.clear();
    if detections.items.capacity() < args.quads.items.len() {
        detections.items.reserve(args.quads.items.len());
    }
    for quad in &args.quads.items {
        let packed = sampler.sample_packed_bytes(BitGridSamplerArgs {
            frame: args.frame,
            quad,
        })?;
        let Ok(decoded) = decoder.decode_packed_bytes(packed) else {
            continue;
        };
        detections.items.push(ArucoDetection2d {
            id: decoded.id,
            rotation: decoded.rotation,
            hamming_distance: decoded.hamming_distance,
            quad: *quad,
        });
    }
    Ok(())
}

impl BitGrid {
    pub fn new(size: u8, bits: Vec<bool>) -> Result<Self, DecodeReject> {
        if bits.len() != size as usize * size as usize {
            return Err(DecodeReject::WrongSize {
                expected: size,
                actual: crate::dictionary::integer_sqrt(bits.len()) as u8,
            });
        }
        Ok(Self { size, bits })
    }

    pub fn from_marker(
        dictionary: &'static ArucoDictionary,
        id: u32,
        rotation: u8,
    ) -> Option<Self> {
        let marker = dictionary.marker_iter().find(|marker| marker.id == id)?;
        let bytes = marker.rotations.get(rotation as usize)?;
        Some(Self::from_packed_bytes(dictionary.marker_size, bytes))
    }

    pub fn size(&self) -> u8 {
        self.size
    }

    pub fn bit(&self, x: usize, y: usize) -> bool {
        self.bits[y * self.size as usize + x]
    }

    pub fn packed_bytes(&self) -> [u8; 7] {
        let mut packed = [0u8; 7];
        for (i, bit) in self.bits.iter().enumerate() {
            if *bit {
                packed[i / 8] |= 1 << (7 - (i % 8));
            }
        }
        packed
    }

    fn from_packed_bytes(size: u8, bytes: &[u8; 7]) -> Self {
        let len = size as usize * size as usize;
        let mut bits = Vec::with_capacity(len);
        for i in 0..len {
            bits.push(bytes[i / 8] & (1 << (7 - (i % 8))) != 0);
        }
        Self { size, bits }
    }
}

impl QuadDecoder {
    pub fn new(dictionary: &'static ArucoDictionary) -> Self {
        Self {
            dictionary,
            max_correction_bits: dictionary.max_correction_bits,
        }
    }

    pub fn max_correction_bits(mut self, max_correction_bits: u8) -> Self {
        self.max_correction_bits = max_correction_bits;
        self
    }

    pub fn decode_packed_bytes(&self, bytes: [u8; 7]) -> Result<DecodedMarker, DecodeReject> {
        decode_packed_bytes(self.dictionary, self.max_correction_bits, bytes)
    }

    pub fn decode_bits(&self, bits: &BitGrid) -> Result<DecodedMarker, DecodeReject> {
        if bits.size != self.dictionary.marker_size {
            return Err(DecodeReject::WrongSize {
                expected: self.dictionary.marker_size,
                actual: bits.size,
            });
        }
        self.decode_packed_bytes(bits.packed_bytes())
    }
}
pub fn decode_packed_bytes(
    dictionary: &ArucoDictionary,
    max_correction_bits: u8,
    candidate: [u8; 7],
) -> Result<DecodedMarker, DecodeReject> {
    if dictionary.marker_len() == 0 {
        return Err(DecodeReject::EmptyDictionary);
    }
    let byte_count = packed_marker_bytes(dictionary.marker_size);
    if max_correction_bits == 0 {
        for marker in dictionary.marker_iter() {
            for (rotation, marker_bytes) in marker.rotations.iter().enumerate() {
                if candidate[..byte_count] == marker_bytes[..byte_count] {
                    return Ok(DecodedMarker {
                        id: marker.id,
                        rotation: rotation as u8,
                        hamming_distance: 0,
                    });
                }
            }
        }
        return Err(DecodeReject::TooManyCorrections {
            best_distance: 1,
            max: 0,
        });
    }
    let mut best = DecodedMarker {
        id: 0,
        rotation: 0,
        hamming_distance: u8::MAX,
    };
    for marker in dictionary.marker_iter() {
        for (rotation, marker_bytes) in marker.rotations.iter().enumerate() {
            let distance = hamming_bytes(candidate, *marker_bytes, byte_count);
            if distance < best.hamming_distance {
                best = DecodedMarker {
                    id: marker.id,
                    rotation: rotation as u8,
                    hamming_distance: distance,
                };
            }
        }
    }
    if best.hamming_distance > max_correction_bits {
        return Err(DecodeReject::TooManyCorrections {
            best_distance: best.hamming_distance,
            max: max_correction_bits,
        });
    }
    Ok(best)
}
