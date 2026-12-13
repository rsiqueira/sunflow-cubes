#!/bin/sh
# Testa o deslocamento de meio pixel contra a referência.
B=target/release/sunflow-light
for o in "-0.25 -0.25" "0 0" "0.25 0.25"; do
  $B render "scenes/sc/caixa-na-caixa.sc" --aa 3 --ao 0.5 --pixel-offset $o -o renders/off.png 2>/dev/null
  echo "offset $o: $($B compare renders/off.png "scenes/ref/Think inside the box.png")"
done
rm -f renders/off.png
