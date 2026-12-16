//! Minimal read-only FlexBuffer (schema-less FlatBuffers) reader.
//!
//! TFLite stores the options of a custom operator (`TFLite_Detection_PostProcess`, for one) as
//! a FlexBuffer map in `Operator.custom_options`. This reader covers what such maps hold: a
//! root map whose values are scalars (`INT`, `UINT`, `FLOAT`, `BOOL`, `NULL`, and their
//! indirect forms) or nested maps. It borrows the bytes, allocates nothing, and bounds-checks
//! every read, so a malformed buffer is an [`MlError::InvalidFormat`], never a panic.
//!
//! Layout, as the format defines it: the last byte of the buffer is the byte width of the root
//! value, the byte before it the root's packed type (`type << 2 | bit_width`), and the root
//! value sits just before that. Offsets are unsigned and point backwards from where they are
//! stored. A map's values are a vector of `len` slots of the map's byte width followed by `len`
//! packed-type bytes; the three slots before the values hold the keys vector's offset, the keys
//! vector's byte width, and `len`. Keys are offsets to NUL-terminated strings, sorted.

use crate::backend::MlError;

const TYPE_NULL: u8 = 0;
const TYPE_INT: u8 = 1;
const TYPE_UINT: u8 = 2;
const TYPE_FLOAT: u8 = 3;
const TYPE_INDIRECT_INT: u8 = 6;
const TYPE_INDIRECT_UINT: u8 = 7;
const TYPE_INDIRECT_FLOAT: u8 = 8;
const TYPE_MAP: u8 = 9;
const TYPE_BOOL: u8 = 26;

const BAD: MlError = MlError::InvalidFormat("malformed FlexBuffer");

#[inline]
fn bytes_at(buf: &[u8], pos: usize, width: usize) -> Result<&[u8], MlError> {
    buf.get(pos..pos.checked_add(width).ok_or(BAD)?).ok_or(BAD)
}

fn read_uint(buf: &[u8], pos: usize, width: usize) -> Result<u64, MlError> {
    let b = bytes_at(buf, pos, width)?;
    Ok(match width {
        1 => u64::from(b[0]),
        2 => u64::from(u16::from_le_bytes([b[0], b[1]])),
        4 => u64::from(u32::from_le_bytes([b[0], b[1], b[2], b[3]])),
        8 => u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]),
        _ => return Err(BAD),
    })
}

fn read_int(buf: &[u8], pos: usize, width: usize) -> Result<i64, MlError> {
    let b = bytes_at(buf, pos, width)?;
    Ok(match width {
        1 => i64::from(b[0] as i8),
        2 => i64::from(i16::from_le_bytes([b[0], b[1]])),
        4 => i64::from(i32::from_le_bytes([b[0], b[1], b[2], b[3]])),
        8 => i64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]),
        _ => return Err(BAD),
    })
}

fn read_float(buf: &[u8], pos: usize, width: usize) -> Result<f64, MlError> {
    let b = bytes_at(buf, pos, width)?;
    Ok(match width {
        4 => f64::from(f32::from_le_bytes([b[0], b[1], b[2], b[3]])),
        8 => f64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]),
        _ => return Err(BAD),
    })
}

/// The position an offset stored at `pos` (`width` bytes wide) points back to.
fn follow(buf: &[u8], pos: usize, width: usize) -> Result<usize, MlError> {
    let off = usize::try_from(read_uint(buf, pos, width)?).map_err(|_| BAD)?;
    pos.checked_sub(off).ok_or(BAD)
}

/// One FlexBuffer value: where it is stored, the byte width of the slot holding it, and its
/// packed type.
#[derive(Clone, Copy, Debug)]
pub struct FlexRef<'a> {
    buf: &'a [u8],
    pos: usize,
    parent_width: usize,
    packed_type: u8,
}

impl<'a> FlexRef<'a> {
    /// The root value of a FlexBuffer.
    pub fn root(buf: &'a [u8]) -> Result<Self, MlError> {
        let n = buf.len();
        if n < 3 {
            return Err(BAD);
        }
        let parent_width = usize::from(buf[n - 1]);
        let packed_type = buf[n - 2];
        let pos = (n - 2).checked_sub(parent_width).ok_or(BAD)?;
        Ok(Self {
            buf,
            pos,
            parent_width,
            packed_type,
        })
    }

    #[inline]
    fn value_type(self) -> u8 {
        self.packed_type >> 2
    }

    /// Byte width of what an offset-typed value points at.
    #[inline]
    fn target_width(self) -> usize {
        1usize << (self.packed_type & 3)
    }

    /// `true` for a `NULL` value.
    pub fn is_null(self) -> bool {
        self.value_type() == TYPE_NULL
    }

    /// The value as an integer (floats truncate toward zero, `NULL` is 0).
    pub fn as_i64(self) -> Result<i64, MlError> {
        let (b, p, w) = (self.buf, self.pos, self.parent_width);
        match self.value_type() {
            TYPE_NULL => Ok(0),
            TYPE_INT => read_int(b, p, w),
            TYPE_UINT | TYPE_BOOL => {
                read_uint(b, p, w).and_then(|v| i64::try_from(v).map_err(|_| BAD))
            }
            TYPE_FLOAT => read_float(b, p, w).map(|v| v as i64),
            TYPE_INDIRECT_INT => read_int(b, follow(b, p, w)?, self.target_width()),
            TYPE_INDIRECT_UINT => read_uint(b, follow(b, p, w)?, self.target_width())
                .and_then(|v| i64::try_from(v).map_err(|_| BAD)),
            TYPE_INDIRECT_FLOAT => {
                read_float(b, follow(b, p, w)?, self.target_width()).map(|v| v as i64)
            }
            _ => Err(MlError::InvalidFormat("FlexBuffer value is not a number")),
        }
    }

    /// The value as a float (integers convert, `NULL` is 0).
    pub fn as_f64(self) -> Result<f64, MlError> {
        let (b, p, w) = (self.buf, self.pos, self.parent_width);
        match self.value_type() {
            TYPE_FLOAT => read_float(b, p, w),
            TYPE_INDIRECT_FLOAT => read_float(b, follow(b, p, w)?, self.target_width()),
            TYPE_UINT | TYPE_BOOL => read_uint(b, p, w).map(|v| v as f64),
            TYPE_INDIRECT_UINT => {
                read_uint(b, follow(b, p, w)?, self.target_width()).map(|v| v as f64)
            }
            _ => self.as_i64().map(|v| v as f64),
        }
    }

    /// The value as a boolean (numbers are `true` when non-zero, `NULL` is `false`).
    pub fn as_bool(self) -> Result<bool, MlError> {
        match self.value_type() {
            TYPE_FLOAT | TYPE_INDIRECT_FLOAT => self.as_f64().map(|v| v != 0.0),
            _ => self.as_i64().map(|v| v != 0),
        }
    }

    /// The value as a map.
    pub fn as_map(self) -> Result<FlexMap<'a>, MlError> {
        if self.value_type() != TYPE_MAP {
            return Err(MlError::InvalidFormat("FlexBuffer value is not a map"));
        }
        let pos = follow(self.buf, self.pos, self.parent_width)?;
        FlexMap::at(self.buf, pos, self.target_width())
    }
}

/// A FlexBuffer map, looked up by key.
#[derive(Clone, Copy, Debug)]
pub struct FlexMap<'a> {
    buf: &'a [u8],
    /// Start of the values vector.
    pos: usize,
    width: usize,
    len: usize,
    keys_pos: usize,
    keys_width: usize,
}

impl<'a> FlexMap<'a> {
    /// The root map of a FlexBuffer (an error when the root is not a map).
    pub fn from_root(buf: &'a [u8]) -> Result<Self, MlError> {
        FlexRef::root(buf)?.as_map()
    }

    fn at(buf: &'a [u8], pos: usize, width: usize) -> Result<Self, MlError> {
        let len_pos = pos.checked_sub(width).ok_or(BAD)?;
        let len = usize::try_from(read_uint(buf, len_pos, width)?).map_err(|_| BAD)?;
        let keys_width_pos = len_pos.checked_sub(width).ok_or(BAD)?;
        let keys_width =
            usize::try_from(read_uint(buf, keys_width_pos, width)?).map_err(|_| BAD)?;
        let keys_off_pos = keys_width_pos.checked_sub(width).ok_or(BAD)?;
        let keys_pos = follow(buf, keys_off_pos, width)?;
        if !matches!(keys_width, 1 | 2 | 4 | 8) {
            return Err(BAD);
        }
        // The values, their type bytes and the keys must all lie inside the buffer.
        let values_end = len
            .checked_mul(width)
            .and_then(|v| v.checked_add(len))
            .and_then(|v| v.checked_add(pos))
            .ok_or(BAD)?;
        let keys_end = len
            .checked_mul(keys_width)
            .and_then(|v| v.checked_add(keys_pos))
            .ok_or(BAD)?;
        if values_end > buf.len() || keys_end > buf.len() {
            return Err(BAD);
        }
        Ok(Self {
            buf,
            pos,
            width,
            len,
            keys_pos,
            keys_width,
        })
    }

    /// Number of entries.
    pub fn len(&self) -> usize {
        self.len
    }

    /// `true` when the map has no entries.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The key of entry `i` (bytes up to its NUL).
    pub fn key_at(&self, i: usize) -> Result<&'a [u8], MlError> {
        if i >= self.len {
            return Err(MlError::IndexOutOfBounds("FlexBuffer map entry"));
        }
        let start = follow(
            self.buf,
            self.keys_pos + i * self.keys_width,
            self.keys_width,
        )?;
        let rest = self.buf.get(start..).ok_or(BAD)?;
        let end = rest.iter().position(|&c| c == 0).ok_or(BAD)?;
        Ok(&rest[..end])
    }

    /// The value of entry `i`.
    pub fn value_at(&self, i: usize) -> Result<FlexRef<'a>, MlError> {
        if i >= self.len {
            return Err(MlError::IndexOutOfBounds("FlexBuffer map entry"));
        }
        Ok(FlexRef {
            buf: self.buf,
            pos: self.pos + i * self.width,
            parent_width: self.width,
            packed_type: self.buf[self.pos + self.len * self.width + i],
        })
    }

    /// The value stored under `key`, or `None` when the map has no such key.
    pub fn get(&self, key: &str) -> Result<Option<FlexRef<'a>>, MlError> {
        for i in 0..self.len {
            if self.key_at(i)? == key.as_bytes() {
                return self.value_at(i).map(Some);
            }
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;

    /// The custom options of the `TFLite_Detection_PostProcess` op of a published SSD
    /// MobileNet v2 model (11 keys; values 4 bytes wide, keys vector 1 byte wide).
    const SSD_OPTIONS: &str = "646574656374696f6e735f7065725f636c61737300685f7363616c65006d61785f636c61737365735f7065725f646574656374696f6e006d61785f646574656374696f6e73006e6d735f696f755f7468726573686f6c64006e6d735f73636f72655f7468726573686f6c64006e756d5f636c6173736573007573655f726567756c61725f6e6d7300775f7363616c6500785f7363616c6500795f7363616c65000ba18d866d5f4e3b30211a130b000000010000000b000000640000000000a04001000000140000009a99193f77cc2b325a000000000000000000a0400000204100002041060e06060e0e066a0e0e0e372601";

    fn hex(s: &str) -> Vec<u8> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }

    #[test]
    fn reads_a_real_detection_postprocess_options_map() {
        let bytes = hex(SSD_OPTIONS);
        let m = FlexMap::from_root(&bytes).unwrap();
        assert_eq!(m.len(), 11);
        assert_eq!(m.key_at(0).unwrap(), b"detections_per_class");
        let int = |k: &str| m.get(k).unwrap().unwrap().as_i64().unwrap();
        let flt = |k: &str| m.get(k).unwrap().unwrap().as_f64().unwrap();
        assert_eq!(int("max_detections"), 20);
        assert_eq!(int("max_classes_per_detection"), 1);
        assert_eq!(int("detections_per_class"), 100);
        assert_eq!(int("num_classes"), 90);
        assert!(
            !m.get("use_regular_nms")
                .unwrap()
                .unwrap()
                .as_bool()
                .unwrap()
        );
        assert_eq!(flt("y_scale"), 10.0);
        assert_eq!(flt("x_scale"), 10.0);
        assert_eq!(flt("h_scale"), 5.0);
        assert_eq!(flt("w_scale"), 5.0);
        assert_eq!(flt("nms_iou_threshold") as f32, 0.6);
        assert_eq!(flt("nms_score_threshold") as f32, 1e-8);
        assert!(m.get("missing").unwrap().is_none());
    }

    /// Builds `{a: <int8 -3>, b: <indirect float64 2.5>, c: <bool true>, d: <uint 200>,
    /// e: null}` with 1-byte map slots and a 2-byte keys vector, by hand.
    fn small_map() -> Vec<u8> {
        let mut b: Vec<u8> = Vec::new();
        let mut key_pos = [0usize; 5];
        for (i, k) in [b"a", b"b", b"c", b"d", b"e"].iter().enumerate() {
            key_pos[i] = b.len();
            b.extend_from_slice(*k);
            b.push(0);
        }
        // Indirect f64 (8-byte aligned is not required for the reader).
        let f_pos = b.len();
        b.extend_from_slice(&2.5f64.to_le_bytes());
        // Keys vector: len (2 bytes), then 2-byte offsets back to each key.
        b.extend_from_slice(&5u16.to_le_bytes());
        let keys_pos = b.len();
        for &kp in &key_pos {
            let at = b.len();
            b.extend_from_slice(&((at - kp) as u16).to_le_bytes());
        }
        // Map prefix (1-byte slots): keys offset, keys width, len.
        let at = b.len();
        b.push((at - keys_pos) as u8);
        b.push(2);
        b.push(5);
        let values_pos = b.len();
        b.push((-3i8) as u8); // a: INT
        let at = b.len();
        b.push((at - f_pos) as u8); // b: INDIRECT_FLOAT -> 8 bytes
        b.push(1); // c: BOOL
        b.push(200); // d: UINT
        b.push(0); // e: NULL
        b.extend_from_slice(&[
            TYPE_INT << 2,
            (TYPE_INDIRECT_FLOAT << 2) | 3,
            TYPE_BOOL << 2,
            TYPE_UINT << 2,
            TYPE_NULL << 2,
        ]);
        // Root: offset to the values (1 byte), packed type MAP with 1-byte slots, width 1.
        let at = b.len();
        b.push((at - values_pos) as u8);
        b.push(TYPE_MAP << 2);
        b.push(1);
        b
    }

    #[test]
    fn reads_narrow_slots_indirect_values_bools_and_nulls() {
        let bytes = small_map();
        let m = FlexMap::from_root(&bytes).unwrap();
        assert_eq!(m.len(), 5);
        let v = |k: &str| m.get(k).unwrap().unwrap();
        assert_eq!(v("a").as_i64().unwrap(), -3);
        assert_eq!(v("a").as_f64().unwrap(), -3.0);
        assert_eq!(v("b").as_f64().unwrap(), 2.5);
        assert_eq!(v("b").as_i64().unwrap(), 2);
        assert!(v("c").as_bool().unwrap());
        assert_eq!(v("d").as_i64().unwrap(), 200);
        assert!(v("e").is_null());
        assert_eq!(v("e").as_i64().unwrap(), 0);
        assert!(!v("e").as_bool().unwrap());
        assert!(v("a").as_map().is_err());
    }

    #[test]
    fn malformed_buffers_are_errors_not_panics() {
        assert!(FlexMap::from_root(&[]).is_err());
        assert!(FlexMap::from_root(&[1, 2]).is_err());
        let good = small_map();
        // Every truncation (a suffix is what the reader starts from) fails cleanly or reads.
        for cut in 0..good.len() {
            let _ = FlexMap::from_root(&good[cut..]).and_then(|m| m.get("b"));
        }
        // A root offset that points before the buffer.
        let mut bad = good.clone();
        let n = bad.len();
        bad[n - 3] = 0xff;
        assert!(FlexMap::from_root(&bad).is_err());
        // A root that is not a map.
        let mut not_map = good;
        let n = not_map.len();
        not_map[n - 2] = TYPE_INT << 2;
        assert!(FlexMap::from_root(&not_map).is_err());
        // Every single-byte corruption fails cleanly or reads.
        let bytes = hex(SSD_OPTIONS);
        for i in 0..bytes.len() {
            for v in [0u8, 0x7f, 0xff] {
                let mut c = bytes.clone();
                c[i] = v;
                if let Ok(m) = FlexMap::from_root(&c) {
                    for k in 0..m.len() {
                        let _ = m.key_at(k);
                        if let Ok(r) = m.value_at(k) {
                            let _ = (r.as_i64(), r.as_f64(), r.as_bool(), r.as_map());
                        }
                    }
                }
            }
        }
    }
}
