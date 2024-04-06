use fancy_modem::*;
extern crate hound;

fn hound_write(samples: &[f32]) {
    let sample_rate = 48000;
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create("modulate.wav", spec).unwrap();
    for _ in 0..1000 {
        for &s in samples {
            let amplitude = i16::MAX as f32;
            writer.write_sample((s.clamp(-1.0, 1.0) * amplitude) as i16).unwrap();
        }
    }
    writer.finalize().unwrap();
}

fn main() {
    use core::f32::consts::PI;

    let px: [usize; 16] = [0, 3, 2, 1, 3, 0, 2, 2, 0, 0, 1, 1, 3, 1, 3, 2];
    let qa: [usize; NCHANNELS] = core::array::from_fn(|i| 4 + px[(i + 5) % 13]);
    let qp: [usize; NCHANNELS] = core::array::from_fn(|i| px[i % 13]);
    let mut samples = modulate(&qa, &qp);
    let nfft = samples.len();
    for (i, s) in samples.iter_mut().enumerate() {
        let sin = f32::sin(PI * (i as f32 + 0.5) / nfft as f32);
        *s *= sin * sin;
    }
    hound_write(&samples);
}
