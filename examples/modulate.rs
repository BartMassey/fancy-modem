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
            writer.write_sample((s * amplitude) as i16).unwrap();
        }
    }
    writer.finalize().unwrap();
}

fn main() {
    let qa: [usize; NCHANNELS] = [QA - 1; NCHANNELS];
    let qp: [usize; NCHANNELS] = core::array::from_fn(|i| i % QP);
    let samples = modulate(&qa, &qp);
    hound_write(&samples);
}
