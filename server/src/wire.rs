//! Bytes on the wire: varints, quantized offsets, angles and speeds.
//!
//! Everything the server sends is written with a [`Writer`] and read back
//! with a [`Reader`]; the game's own types (what a unit is, its state, an
//! event, an intent) say how they are written by implementing [`Wire`].
//! No JSON, no text: a position near the player is about 11 bytes.

use std::fmt;

/// Data that could not be read (cut short, out of range, unknown tag).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WireError(pub &'static str);

impl fmt::Display for WireError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "bad server data: {}", self.0)
    }
}

impl std::error::Error for WireError {}

/// A type the server can send: how it is written and read.
pub trait Wire: Sized {
    fn put(&self, w: &mut Writer);
    fn take(r: &mut Reader) -> Result<Self, WireError>;
}

/// Quantization step of a position offset: 1/64 m (1.6 cm).
pub const STEP_M: f32 = 1.0 / 64.0;
/// Quantization step of a speed: 1/8 m/s, up to 31.9 m/s.
pub const SPEED_STEP: f32 = 0.125;

/// Writes bytes for one packet.
#[derive(Default, Debug, Clone)]
pub struct Writer {
    buf: Vec<u8>,
}

impl Writer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.buf.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.buf
    }

    pub fn u8(&mut self, v: u8) {
        self.buf.push(v);
    }

    /// An unsigned number in 1 byte per 7 bits (LEB128): small numbers are small.
    pub fn varint(&mut self, mut v: u64) {
        while v >= 0x80 {
            self.buf.push((v as u8) | 0x80);
            v >>= 7;
        }
        self.buf.push(v as u8);
    }

    /// A signed number, small either side of zero (zigzag, then varint).
    pub fn zigzag(&mut self, v: i64) {
        self.varint(((v << 1) ^ (v >> 63)) as u64);
    }

    pub fn f32(&mut self, v: f32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn f64(&mut self, v: f64) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn bool(&mut self, v: bool) {
        self.u8(v as u8);
    }

    /// Bytes with their length in front.
    /// Bytes as they are, no length before them (the rest of a packet).
    pub fn raw(&mut self, v: &[u8]) {
        self.buf.extend_from_slice(v);
    }

    pub fn bytes(&mut self, v: &[u8]) {
        self.varint(v.len() as u64);
        self.buf.extend_from_slice(v);
    }

    pub fn str(&mut self, v: &str) {
        self.bytes(v.as_bytes());
    }

    /// A length in metres relative to an anchor, in [`STEP_M`] steps.
    pub fn offset(&mut self, metres: f32) {
        self.zigzag((metres / STEP_M).round() as i64);
    }

    /// An angle in degrees, in 256 steps (1.4°).
    pub fn angle(&mut self, deg: f32) {
        self.u8(angle_byte(deg));
    }

    /// A speed in m/s, in [`SPEED_STEP`] steps.
    pub fn speed(&mut self, mps: f32) {
        self.u8(speed_byte(mps));
    }

    pub fn put<T: Wire>(&mut self, v: &T) {
        v.put(self);
    }
}

/// Reads one packet's bytes.
#[derive(Debug, Clone)]
pub struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    pub fn new(b: &'a [u8]) -> Self {
        Reader { b, at: 0 }
    }

    /// Everything not read yet, which is then read.
    pub fn rest(&mut self) -> &'a [u8] {
        let r = &self.b[self.at..];
        self.at = self.b.len();
        r
    }

    /// How many bytes have been read.
    pub fn read(&self) -> usize {
        self.at
    }

    /// Whether every byte was read.
    pub fn done(&self) -> bool {
        self.at == self.b.len()
    }

    /// Fails unless every byte was read (trailing bytes are a bad packet).
    pub fn finish(&self) -> Result<(), WireError> {
        if self.done() {
            Ok(())
        } else {
            Err(WireError("bytes left over"))
        }
    }

    pub fn u8(&mut self) -> Result<u8, WireError> {
        let v = *self.b.get(self.at).ok_or(WireError("cut short"))?;
        self.at += 1;
        Ok(v)
    }

    pub fn varint(&mut self) -> Result<u64, WireError> {
        let mut v = 0u64;
        for shift in (0..64).step_by(7) {
            let b = self.u8()?;
            v |= u64::from(b & 0x7f) << shift;
            if b & 0x80 == 0 {
                return Ok(v);
            }
        }
        Err(WireError("varint too long"))
    }

    pub fn zigzag(&mut self) -> Result<i64, WireError> {
        let v = self.varint()?;
        Ok(((v >> 1) as i64) ^ -((v & 1) as i64))
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], WireError> {
        let end = self.at + N;
        let s = self.b.get(self.at..end).ok_or(WireError("cut short"))?;
        self.at = end;
        Ok(s.try_into().expect("length checked"))
    }

    pub fn f32(&mut self) -> Result<f32, WireError> {
        let v = f32::from_le_bytes(self.array()?);
        v.is_finite()
            .then_some(v)
            .ok_or(WireError("not a finite number"))
    }

    pub fn f64(&mut self) -> Result<f64, WireError> {
        let v = f64::from_le_bytes(self.array()?);
        v.is_finite()
            .then_some(v)
            .ok_or(WireError("not a finite number"))
    }

    pub fn bool(&mut self) -> Result<bool, WireError> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(WireError("not a bool")),
        }
    }

    /// Bytes with their length in front, at most `max`.
    pub fn bytes(&mut self, max: usize) -> Result<&'a [u8], WireError> {
        let n = self.varint()? as usize;
        if n > max {
            return Err(WireError("too long"));
        }
        let end = self.at + n;
        let s = self.b.get(self.at..end).ok_or(WireError("cut short"))?;
        self.at = end;
        Ok(s)
    }

    pub fn str(&mut self, max: usize) -> Result<String, WireError> {
        let b = self.bytes(max)?;
        String::from_utf8(b.to_vec()).map_err(|_| WireError("not text"))
    }

    pub fn offset(&mut self) -> Result<f32, WireError> {
        Ok(self.zigzag()? as f32 * STEP_M)
    }

    pub fn angle(&mut self) -> Result<f32, WireError> {
        Ok(byte_angle(self.u8()?))
    }

    pub fn speed(&mut self) -> Result<f32, WireError> {
        Ok(self.u8()? as f32 * SPEED_STEP)
    }

    pub fn take<T: Wire>(&mut self) -> Result<T, WireError> {
        T::take(self)
    }

    /// A count of items still to come, refused when the packet cannot hold
    /// that many (each item takes at least one byte).
    pub fn count(&mut self) -> Result<usize, WireError> {
        let n = self.varint()? as usize;
        if n > self.b.len() - self.at {
            return Err(WireError("count larger than the packet"));
        }
        Ok(n)
    }
}

/// An angle in degrees as one byte.
pub fn angle_byte(deg: f32) -> u8 {
    (deg.rem_euclid(360.0) / 360.0 * 256.0).round() as u32 as u8
}

/// One byte back to degrees (0 to 358.6).
pub fn byte_angle(b: u8) -> f32 {
    b as f32 * 360.0 / 256.0
}

/// A speed as one byte (clamped to what a byte holds).
pub fn speed_byte(mps: f32) -> u8 {
    (mps.max(0.0) / SPEED_STEP).round().min(255.0) as u8
}

impl Wire for u32 {
    fn put(&self, w: &mut Writer) {
        w.varint(u64::from(*self));
    }
    fn take(r: &mut Reader) -> Result<Self, WireError> {
        u32::try_from(r.varint()?).map_err(|_| WireError("number too large"))
    }
}

impl Wire for String {
    fn put(&self, w: &mut Writer) {
        w.str(self);
    }
    fn take(r: &mut Reader) -> Result<Self, WireError> {
        r.str(1 << 16)
    }
}

impl Wire for Vec<u8> {
    fn put(&self, w: &mut Writer) {
        w.bytes(self);
    }
    fn take(r: &mut Reader) -> Result<Self, WireError> {
        Ok(r.bytes(1 << 20)?.to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_round_trip_and_small_ones_stay_small() {
        let mut w = Writer::new();
        for v in [0u64, 1, 127, 128, 300, u64::MAX] {
            w.varint(v);
        }
        for v in [0i64, -1, 1, -8191, 8191, i64::MIN, i64::MAX] {
            w.zigzag(v);
        }
        w.f32(1.5);
        w.str("Arn");
        let b = w.into_bytes();
        let mut r = Reader::new(&b);
        for v in [0u64, 1, 127, 128, 300, u64::MAX] {
            assert_eq!(r.varint().unwrap(), v);
        }
        for v in [0i64, -1, 1, -8191, 8191, i64::MIN, i64::MAX] {
            assert_eq!(r.zigzag().unwrap(), v);
        }
        assert_eq!(r.f32().unwrap(), 1.5);
        assert_eq!(r.str(16).unwrap(), "Arn");
        r.finish().unwrap();
        // 120 m from the anchor: two bytes.
        let mut w = Writer::new();
        w.offset(120.0);
        assert_eq!(w.len(), 2);
    }

    #[test]
    fn offsets_angles_and_speeds_keep_their_precision() {
        let mut w = Writer::new();
        w.offset(-37.31);
        w.angle(359.9);
        w.angle(-90.0);
        w.speed(6.3);
        w.speed(500.0);
        let b = w.into_bytes();
        let mut r = Reader::new(&b);
        assert!((r.offset().unwrap() + 37.31).abs() <= STEP_M / 2.0);
        assert!(r.angle().unwrap() < 1.0, "359.9 wraps to 0");
        assert!((r.angle().unwrap() - 270.0).abs() < 1.0);
        assert!((r.speed().unwrap() - 6.3).abs() <= SPEED_STEP / 2.0);
        assert_eq!(r.speed().unwrap(), 255.0 * SPEED_STEP);
    }

    #[test]
    fn bad_packets_are_refused_not_trusted() {
        assert!(Reader::new(&[0x80]).varint().is_err());
        assert!(Reader::new(&[5, b'a']).str(16).is_err());
        assert!(Reader::new(&[200]).count().is_err());
        assert!(Reader::new(&f32::NAN.to_le_bytes()).f32().is_err());
        let mut r = Reader::new(&[1, 2]);
        r.u8().unwrap();
        assert!(r.finish().is_err());
    }
}
