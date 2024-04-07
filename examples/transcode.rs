use fancy_modem::*;
use fastrand::{seed, u8};

fn main() {
    seed(7);
    let packet: [u8; 16] = core::array::from_fn(|_| u8(..));
    let encoded = encode_three(&packet, 2, 4);
    let decoded = decode_three(&encoded, 2, 4).unwrap();
    assert_eq!(&packet, &*decoded);
}
