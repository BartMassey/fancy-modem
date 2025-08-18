#!/bin/sh
GENERATE=false
BER=false
CODEC=false
while [ $# -gt 0 ]
do
    case "$1" in
        --generate) GENERATE=true; shift ;;
        --ber) BER=true; shift ;;
        --codec) CODEC=true; shift ;;
    esac
done

if $GENERATE
then
    ldpc-toolbox peg 7168 8192 3 1 >h.alist
    ldpc-toolbox systematic h.alist > hs.alist
fi

if $BER
then
    ldpc-toolbox ber \
      --decoder HLMinstarapproxf64 \
      --min-ebn0 1.5 --max-ebn0 2.5 --step-ebn0 0.1 \
      --output-file /tmp/results.txt \
      hs.alist
fi

if $CODEC
then
    python randmessage.py
    ldpc-toolbox encode hs.alist msg.v fecmsg.v
fi
