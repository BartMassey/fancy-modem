/*!
This codec converts between an ordinary byte stream and a
byte stream in "3-2 code" suitable for use in a trellis-style (?)
modem.

Assume an output modulator that produces a given carrier
frequency — a *channel* — for some time period — a *frame* —
and is amplitude-quantized, with $Q_A$ distinct amplitude
values. In this case, $\lfloor\log_2(Q_A)\rfloor$ bits of
data could be encoded for each output timestep. 

However, assume that big jumps in $Q_A$ are forbidden,
because sudden large amplitude changes correspond to sudden
deviations in carrier frequency.  To prevent this, at time
$t$ the output value $y\[t\]$ must be one of three possible
values: $y\[t-1\]-1$, $y\[t-1\]$, or $y\[t-1\]+1$.  This
allows encoding $\lfloor\log_2(3)\rfloor=1$ bits per output
step, which is pretty inefficient.

To mitigate this inefficiency, it is reasonable to group the
input bits, and generate the output bits for multiple
timesteps at once. Let's accept input bits three at a time,
and generate output transitions two at a time.
The following table can be used:

```text
Input   Output
000     -1,-1
001     -1, 0
010     -1,+1
011      0,-1
000      0,+1
001     +1,-1
010     +1, 0
011     +1,+1
```

The astute reader will note that one possible output pair
has been left out of the mapping, namely `0, 0`. Thus, the
relative efficiency of this coding is $8/9$, which is not
bad. This encoding has the nice property that all output
pairs include at least one input transition: this can be
used for self-clocking.

The astute reader will also note that important cases have
been left out. When $y\[t\]=Q_A-1$ no upward transition is
available. When $y\[t\]=0$ no downward transition is
available. Futher, when $y\[t\]=Q_A-2$ or $y\[t\]=1$ two "wrong"
transitions can lead out of bounds.

Because the output value $y\[t\]$ will be known by the
decoder at the start of the frame, these cases can be
handled with different encodings. For simplicity, the upper
and lower cases can be grouped together, at some loss of
efficiency. Assuming $Q_A\ge 4$ this encoding works:

```text
y[0]  Input   Output
Q,Q-1 00     -1,-1
      01     -1, 0
      10     -1,+1
      11      0,-1

0,1   00     +1,+1
      01     +1, 0
      10     +1,-1
      11      0,+1
```

The efficiency of these encodings is $4/9$. However, they
have the interesting property that half the outputs push
$y\[t+2\]$ away from the extrema, making it more likely that
the next bits will be encoded more efficiently. They also
guarantee at least one transition per two output values.

When encoding a frame, there may be 1 or 2 "leftover" bits
in the frame depending on the penultimate value of $Q$. In
this case, a zero padding bit is appended if necessary to
make 2 leftover bits, and an additional output pair is
produced using the $Q,Q-1$ encoding if necessary or the
$0,1$ encoding otherwise.

In addition to amplitude coding in the channel, phase
encoding is also possible. A simple choice is four phases
$Q_P$, namely $-\pi$, $-\over{\pi}{2}$, $0$,
$\over{\pi}{2}$. Since phases "wrap around", the three-bit
table can be used in all cases: there are no "illegal"
transitions. Run-out encoding of leftover bits will be
handled as in the amplitude case, for consistency.

A *packet* is encoding by splitting it as evenly as possible
into bytes and sending each fraction through an available
channel.  At the start of each packet all channels' phases
will be $0$ and all channels' amplitude will be maximal.

*/

use bitstream::BitStream;

#[derive(Debug, Clone, Copy)]
pub enum ThreeTwoError {
    DecodeError(usize),
}

#[rustfmt::ignore]
static THREE_TABLE: [[i8; 2]; 8] = [
    /*000*/     [-1, -1],
    /*001*/     [-1,  0],
    /*010*/     [-1,  1],
    /*011*/     [0,  -1],
    /*100*/     [0,   1],
    /*101*/     [1,  -1],
    /*110*/     [1,   0],
    /*111*/     [1,   1],
];

#[rustfmt::ignore]
static TWO_TABLE_HIGH: [[i8; 2]; 4] = [
    /*00*/      [-1, -1],
    /*01*/      [-1,  0],
    /*10*/      [-1,  1],
    /*11*/      [0,  -1],
];

#[rustfmt::ignore]
static TWO_TABLE_LOW: [[i8; 2]; 4] = [
    /*00*/      [1,  1],
    /*01*/      [1,  0],
    /*10*/      [1, -1],
    /*11*/      [0,  1],
];

pub fn encode_three_two(frame: &[u8], mut q0: usize, q: usize) -> Vec<usize> {
    assert!(q >= 4);
    let nframe = frame.len();
    let mut result = Vec::with_capacity(nframe * 4);
    let mut bs = BitStream::default();
    let mut i = 0;

    let bounds = |q0| {
        let high = q0 >= q - 1;
        let low = q0 <= 1;
        (high, low)
    };

    let mut out = |q0: &mut usize, outputs: [i8; 2]| {
        for out in outputs {
            *q0 = (*q0 as isize + out as isize) as usize;
            result.push(*q0);
        }
    };

    loop {
        let (high, low) = bounds(q0);
        let nextract = if high || low {
            2
        } else {
            3
        };
        if bs.len() < nextract {
            if i >= nframe {
                break;
            }
            bs.insert(frame[i], 8);
            i += 1;
        }
        let bits = bs.extract(nextract).unwrap() as usize;
        let outputs = if high {
            TWO_TABLE_HIGH[bits]
        } else if low {
            TWO_TABLE_LOW[bits]
        } else {
            THREE_TABLE[bits]
        };
        out(&mut q0, outputs);
    }
    if !bs.is_empty() {
        let mut bits = (bs.extract(1).unwrap() << 1) as usize;
        if let Some(bit) = bs.extract(1) {
            bits |= bit as usize;
        }
        assert!(bs.is_empty());
        let (high, _) = bounds(q0);
        let outputs = if high {
            TWO_TABLE_HIGH[bits]
        } else {
            TWO_TABLE_LOW[bits]
        };
        out(&mut q0, outputs);
    }
    result
}

pub fn encode_three(frame: &[u8], mut q0: usize, q: usize) -> Vec<usize> {
    assert!(q >= 4);
    let nframe = frame.len();
    let mut result = Vec::with_capacity(nframe * 4);
    let mut bs = BitStream::default();
    let mut i = 0;

    let mut out = |q0: &mut usize, outputs: [i8; 2]| {
        for out in outputs {
            *q0 = (*q0 as isize + q as isize + out as isize) as usize % q;
            result.push(*q0);
        }
    };

    loop {
        let nextract = 3;
        if bs.len() < nextract {
            if i >= nframe {
                break;
            }
            bs.insert(frame[i], 8);
            i += 1;
        }
        let bits = bs.extract(nextract).unwrap() as usize;
        let outputs = THREE_TABLE[bits];
        out(&mut q0, outputs);
    }
    if !bs.is_empty() {
        let mut bits = (bs.extract(1).unwrap() << 1) as usize;
        if let Some(bit) = bs.extract(1) {
            bits |= bit as usize;
        }
        assert!(bs.is_empty());
        let outputs = if q0 >= q - 1 {
            TWO_TABLE_HIGH[bits]
        } else {
            TWO_TABLE_LOW[bits]
        };
        out(&mut q0, outputs);
    }
    result
}

#[rustfmt::ignore]
static INV_THREE_TABLE: [Option<u8>; 16] = [
    /*0000*/  None,
    /*0001*/  Some(0b100),
    /*0010*/  None,
    /*0011*/  Some(0b011),
    /*0100*/  Some(0b110),
    /*0101*/  Some(0b111),
    /*0110*/  None,
    /*0111*/  Some(0b101),
    /*1000*/  None,
    /*1001*/  None,
    /*1010*/  None,
    /*1011*/  None,
    /*1100*/  Some(0b001),
    /*1101*/  Some(0b010),
    /*1110*/  None,
    /*1111*/  Some(0b000),
];

#[rustfmt::ignore]
static INV_TWO_TABLE_HIGH: [Option<u8>; 16] = [
    /*0000*/  None,
    /*0001*/  None,
    /*0010*/  None,
    /*0011*/  Some(0b11),
    /*0100*/  None,
    /*0101*/  None,
    /*0110*/  None,
    /*0111*/  None,
    /*1000*/  None,
    /*1001*/  None,
    /*1010*/  None,
    /*1011*/  None,
    /*1100*/  Some(0b01),
    /*1101*/  Some(0b10),
    /*1110*/  None,
    /*1111*/  Some(0b00),
];

#[rustfmt::ignore]
static INV_TWO_TABLE_LOW: [Option<u8>; 16] = [
    /*0000*/  None,
    /*0001*/  Some(0b11),
    /*0010*/  None,
    /*0011*/  None,
    /*0100*/  Some(0b01),
    /*0101*/  Some(0b00),
    /*0110*/  None,
    /*0111*/  Some(0b10),
    /*1000*/  None,
    /*1001*/  None,
    /*1010*/  None,
    /*1011*/  None,
    /*1100*/  None,
    /*1101*/  None,
    /*1110*/  None,
    /*1111*/  None,
];

#[test]
fn test_inv_three_table() {
    let mut is_some = 0;
    for (i, output) in INV_THREE_TABLE.into_iter().enumerate() {
        if let Some(idx) = output {
            let [d1, d2] = THREE_TABLE[idx as usize];
            let b1 = decode_delta(d1 as isize).unwrap();
            let b2 = decode_delta(d2 as isize).unwrap();
            let expected_output = (b1 << 2) | b2;
            assert!(
                expected_output == i,
                "mismatch: {:04b} {:04b}",
                i, expected_output,
            );
            is_some += 1;
        }
    }
    assert_eq!(8, is_some);
}

#[test]
fn test_inv_two_tables() {
    let tables = [
        (&TWO_TABLE_HIGH, &INV_TWO_TABLE_HIGH),
        (&TWO_TABLE_LOW, &INV_TWO_TABLE_LOW),
    ];
    for (fwd, inv) in tables {
        let mut is_some = 0;
        for (i, &output) in inv.into_iter().enumerate() {
            if let Some(idx) = output {
                let [d1, d2] = fwd[idx as usize];
                let b1 = decode_delta(d1 as isize).unwrap();
                let b2 = decode_delta(d2 as isize).unwrap();
                let expected_output = (b1 << 2) | b2;
                assert!(
                    expected_output == i,
                    "mismatch: {:04b} {:04b}",
                    i, expected_output,
                );
                is_some += 1;
            }
        }
        assert_eq!(4, is_some);
    }
}

fn decode_delta(delta: isize) -> Option<usize> {
    match delta {
        -1 => Some(0b11),
        0 => Some(0b00),
        1 => Some(0b01),
        _ => None,
    }
}

fn wrapped_difference(qx: usize, q0: usize, q: usize) -> isize {
    // Calculation here is complicated by the
    // possibility of wraparound: q-1→0 or 0→q-1.
    //
    // XXX This `if` statement is garbage and should
    // be replaced by modulo arithmetic, but I'm not
    // seeing it.
    if q0 == q - 1 && qx == 0 {
        1
    } else if q0 == 0 && qx == q - 1 {
        -1
    } else {
        qx as isize - q0 as isize
    }
}

pub fn decode_three(tr: &[usize], mut q0: usize, q: usize) -> Result<Vec<u8>, ThreeTwoError> {
    let ntr = tr.len();
    let mut result = Vec::with_capacity(ntr);
    let mut bs = BitStream::default();
    let mut i = 0;
    loop {
        if i >= ntr - 2 {
            break;
        }
        let input = &tr[i..=i + 1];
        let mut idx = 0;
        for &qx in input {
            let delta = wrapped_difference(qx, q0, q);
            let bits = decode_delta(delta)
                .ok_or(ThreeTwoError::DecodeError(i))?;
            idx <<= 2;
            idx |= bits;
            q0 = qx;
            i += 1;
        }
        match INV_THREE_TABLE[idx] {
            Some(bits) => {
                bs.insert(bits, 3);
                if bs.len() >= 8 {
                    let byte = bs.extract(8).unwrap();
                    result.push(byte as u8);
                }
            }
            None => return Err(ThreeTwoError::DecodeError(i)),
        }
    }
    if let Some(b) = bs.extract(1) {
        let fin = (b << 2) as u8;
        result.push(fin);
    }
    Ok(result)
}

#[test]
fn test_three_transcode() {
    use fastrand::{seed, u8};

    seed(7);
    let packet: [u8; 32] = core::array::from_fn(|_| u8(..));
    let encoded = encode_three(&packet, 2, 4);
    let decoded = decode_three(&encoded, 2, 4).unwrap();
    assert_eq!(&packet, &*decoded);
}
