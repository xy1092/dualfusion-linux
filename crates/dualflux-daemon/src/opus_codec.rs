//! The only libopus ABI boundary. Each codec belongs to the pacer thread.
use std::{
    ffi::{CStr, c_char, c_int, c_void},
    ptr::NonNull,
};
unsafe extern "C" {
    fn opus_encoder_create(
        rate: c_int,
        channels: c_int,
        application: c_int,
        error: *mut c_int,
    ) -> *mut c_void;
    fn opus_encoder_ctl(enc: *mut c_void, request: c_int, ...) -> c_int;
    fn opus_encode(
        enc: *mut c_void,
        pcm: *const i16,
        frames: c_int,
        data: *mut u8,
        max: c_int,
    ) -> c_int;
    fn opus_encoder_destroy(enc: *mut c_void);
    fn opus_decoder_create(rate: c_int, channels: c_int, error: *mut c_int) -> *mut c_void;
    fn opus_decode(
        dec: *mut c_void,
        data: *const u8,
        len: c_int,
        pcm: *mut i16,
        frames: c_int,
        fec: c_int,
    ) -> c_int;
    fn opus_decoder_destroy(dec: *mut c_void);
    fn opus_get_version_string() -> *const c_char;
}

pub fn version() -> &'static str {
    // SAFETY: libopus returns a process-lifetime NUL-terminated string.
    unsafe { CStr::from_ptr(opus_get_version_string()) }
        .to_str()
        .unwrap_or("libopus")
}

pub struct Encoder<const CHANNELS: usize>(NonNull<c_void>);
impl<const C: usize> Encoder<C> {
    pub fn new() -> Result<Self, i32> {
        assert!(matches!(C, 1 | 2));
        let mut error = 0;
        // SAFETY: valid format and application, error is a writable int.
        let ptr = unsafe { opus_encoder_create(48000, C as i32, 2049, &mut error) };
        let enc = Self(NonNull::new(ptr).ok_or(error)?);
        // OPUS_SET_BITRATE, VBR, COMPLEXITY, FORCE_MODE (MODE_CELT_ONLY).
        for (request, value) in [(4002, 160000), (4006, 0), (4010, 5), (11002, 1002)] {
            enc.set(request, value)?;
        }
        Ok(enc)
    }
    fn set(&self, request: i32, value: i32) -> Result<(), i32> {
        // SAFETY: callers use only CTLs accepting one promoted integer.
        let rc = unsafe { opus_encoder_ctl(self.0.as_ptr(), request, value) };
        if rc < 0 { Err(rc) } else { Ok(()) }
    }
    pub fn encode(&mut self, pcm: &[[i16; C]; 480], packet: &mut [u8; 200]) -> Result<(), i32> {
        // SAFETY: 480 interleaved frames with the configured channel count.
        let n = unsafe {
            opus_encode(
                self.0.as_ptr(),
                pcm.as_ptr().cast(),
                480,
                packet.as_mut_ptr(),
                200,
            )
        };
        if n == 200 && packet[0] & 0x80 != 0 {
            Ok(())
        } else {
            Err(n)
        }
    }
}
impl<const C: usize> Drop for Encoder<C> {
    fn drop(&mut self) {
        // SAFETY: uniquely owned encoder from opus_encoder_create.
        unsafe { opus_encoder_destroy(self.0.as_ptr()) }
    }
}

pub struct Decoder<const CHANNELS: usize>(NonNull<c_void>);
impl<const C: usize> Decoder<C> {
    pub fn new() -> Result<Self, i32> {
        assert!(matches!(C, 1 | 2));
        let mut error = 0;
        // SAFETY: the channel count and writable error slot match the ABI.
        let ptr = unsafe { opus_decoder_create(48000, C as i32, &mut error) };
        Ok(Self(NonNull::new(ptr).ok_or(error)?))
    }
    pub fn decode(&mut self, packet: &[u8], out: &mut [[i16; C]; 480]) -> Result<(), i32> {
        if packet.is_empty() || packet.len() > 1275 {
            return Err(-1);
        }
        // SAFETY: packet length is checked, output is exactly 480 frames.
        let n = unsafe {
            opus_decode(
                self.0.as_ptr(),
                packet.as_ptr(),
                packet.len() as i32,
                out.as_mut_ptr().cast(),
                480,
                0,
            )
        };
        if n == 480 { Ok(()) } else { Err(n) }
    }
}
impl<const C: usize> Drop for Decoder<C> {
    fn drop(&mut self) {
        // SAFETY: uniquely owned decoder from opus_decoder_create.
        unsafe { opus_decoder_destroy(self.0.as_ptr()) }
    }
}

#[cfg(test)]
pub fn mic_fixture() -> [u8; 71] {
    // D4 is a super-wideband 10ms CELT TOC with the stereo flag. Feed
    // identical channels and use Opus's mono downmix, as on the controller.
    let enc = Encoder::<2>::new().unwrap();
    enc.set(4008, 1104).unwrap();
    enc.set(4022, 2).unwrap();
    enc.set(4002, 56800).unwrap();
    let input = tone::<2>();
    let mut packet = [0; 71];
    // SAFETY: same encoder and input contract, 56.8 kb/s -> 71 bytes.
    let n = unsafe {
        opus_encode(
            enc.0.as_ptr(),
            input.as_ptr().cast(),
            480,
            packet.as_mut_ptr(),
            71,
        )
    };
    assert_eq!(n, 71);
    assert_eq!(packet[0], 0xd4);
    packet
}
#[cfg(test)]
fn tone<const C: usize>() -> [[i16; C]; 480] {
    std::array::from_fn(|i| [((i as f32 * std::f32::consts::TAU / 48.0).sin() * 16000.0) as i16; C])
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn real_celt_cbr_stereo() {
        let mut enc = Encoder::<2>::new().unwrap();
        let mut dec = Decoder::<2>::new().unwrap();
        let mut input = tone::<2>();
        for p in &mut input {
            p[1] = -p[0];
        }
        let mut bytes = [0; 200];
        let mut out = [[0; 2]; 480];
        for _ in 0..4 {
            enc.encode(&input, &mut bytes).unwrap();
            assert_eq!(bytes[0] & 0x84, 0x84);
            dec.decode(&bytes, &mut out).unwrap();
        }
        assert!(out.iter().any(|p| p[0] > 6000 && p[1] < -6000));
        assert!(!version().is_empty());
    }
    #[test]
    fn real_mono_and_d4_uplink() {
        let mut mono = Encoder::<1>::new().unwrap();
        let mut packet = [0; 200];
        mono.encode(&tone(), &mut packet).unwrap();
        for bytes in [packet.as_slice(), mic_fixture().as_slice()] {
            let mut samples = [[0]; 480];
            let mut dec = Decoder::<1>::new().unwrap();
            dec.decode(bytes, &mut samples).unwrap();
            assert!(samples.iter().any(|p| p[0].unsigned_abs() > 2000));
            assert!(dec.decode(&[], &mut samples).is_err());
        }
    }
}
