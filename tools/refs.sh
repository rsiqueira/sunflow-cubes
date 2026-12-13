#!/bin/sh
# Renderiza as três cenas de referência e compara com os PNGs de 2010.
set -e
B=target/release/sunflow-light
mkdir -p renders
$B render "scenes/sc/rods-master cube chaos-10.sc" --size 1920x1080 -o renders/master-cube-chaos-10.png
$B render "scenes/sc/spiral over plane.sc" -o "renders/spiral over plane.png"
$B render "scenes/sc/caixa-na-caixa.sc" -o "renders/Think inside the box.png"
for n in "master-cube-chaos-10" "spiral over plane" "Think inside the box"; do
  echo "== $n"
  $B compare "renders/$n.png" "scenes/ref/$n.png" --diff "renders/$n-diff.png"
done
