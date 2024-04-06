use num_complex::Complex32;
use microfft::inverse::ifft_512 as ifft;

use core::f32::consts::PI;

pub const NCHANNELS: usize = 16;
pub const NFFT: usize = 512;
const NGUARD: usize = 4;
const NSTART: usize = 21;

pub const QP: usize = 4;
pub const PHASES: [f32; QP] = [-PI, -PI / 2.0, 0.0, PI / 2.0];
pub const QA: usize = 8;

pub fn modulate(qa: &[usize; NCHANNELS], qp: &[usize; NCHANNELS]) -> [f32; NFFT] {
    let mut buf = [Complex32::default(); NFFT];
    for i in 0..NCHANNELS {
        let a = qa[i] as f32 / (QA * NCHANNELS) as f32;
        let a = a * 0.5 * NFFT as f32;
        let p = PHASES[qp[i]];
        let b = (NGUARD + 1) * i + NSTART;
        let re = a * f32::cos(p);
        let im = -a * f32::sin(p);
        buf[b] = Complex32{ re, im };
        let im = -im;
        buf[NFFT - b] = Complex32{ re, im };
    }
    let _ = ifft(&mut buf);
    core::array::from_fn(|i| buf[i].re)
}
