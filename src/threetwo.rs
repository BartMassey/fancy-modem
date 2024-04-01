/*!
This codec converts between an ordinary byte stream and a
byte stream in "3-2 code" suitable for use in a trellis-style (?)
modem.

Assume an output modulator that is time quantized and also
value-quantized, with $Q$ distinct values. In this case,
$\lfloor\log_2(Q)\rfloor$ bits of data could be encoded for
each output timestep.

However, assume that big jumps in quantized output value are
forbidden because modulation reasons. In particular, assume
that at time $t$ the output value $y\[t\]$ must be one of
three possible values: $y\[t-1\]-1$, $y\[t-1\]$, or $y\[t-1\]+1$.
This allows encoding $\lfloor\log_2(3)\rfloor=1$ bits per
output step, which is pretty inefficient.

To mitigate this inefficiency, it is reasonable to group the
input bits, and generate the output bits for multiple
timesteps at once. Let's accept input bits three at a time,
and generate output transitions two at a time.
The following table can be used:

    Input   Output
    000     -1,-1
    001     -1, 0
    010     -1,+1
    011      0,-1
    000      0,+1
    001     +1,-1
    010     +1, 0
    011     +1,+1

The astute reader will note that one possible output pair
has been left out of the mapping, namely `0, 0`. Thus, the
relative efficiency of this coding is $8/9$, which is not
bad. This encoding has the nice property that all output
pairs include at least one input transition: this can be
used for self-clocking.

The astute reader will also note that important cases have
been left out. When $y\[t\]=Q-1$ no upward transition is
available. When $y\[t\]=0$ no downward transition is
available. Futher, when $y\[t\]=Q-2$ or $y\[t\]=1$ two "wrong"
transitions can lead out of bounds.

Because the output value $y\[t\]$ will be known by the decoder
at the start of the frame, these cases can all be handled
with a different encoding. For simplicity, the upper and
lower cases can be grouped together, at some loss of
efficiency. Assuming $Q\ge 4$ this encoding works:

    y[0]  Input   Output
    Q,Q-1 00     -1,-1
          01     -1, 0
          10     -1,+1
          11      0,-1

    0,1   00     +1,+1
          01     +1, 0
          10     +1,-1
          11      0,+1

The efficiency of these encodings is $4/9$. However, they
have the interesting property that half the outputs push
$y\[t+2\]$ away from the extrema, making it more likely that
the next bits will be encoded more efficiently. They also
guarantee at least one transition per two output values.
*/

