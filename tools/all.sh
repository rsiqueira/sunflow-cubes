#!/bin/sh
# Renderiza tudo: kite, BinaryKite e todas as cenas .sc em scenes/sc (qualidade final).
B=target/release/sunflow-light
mkdir -p renders/final
$B kite -o renders/final/kite-close.png
$B kite --view auto --az -60 --el 20 --zoom 1.15 -o renders/final/kite-inteiro.png
$B render scenes/es/BinaryKite.es --seed 2 --bg "#aaaaaa" --zoom 1.6 --az -50 --el 25 -o renders/final/BinaryKite-seed2.png
$B render "scenes/sc/rods-master cube chaos-10.sc" --size 1920x1080 -o renders/final/master-cube-chaos-10.png
for f in scenes/sc/*.sc; do
  n=$(basename "$f" .sc)
  [ "$n" = "rods-tmp" ] && continue
  $B render "$f" -o "renders/final/$n.png" 2>&1 | grep -E '\->|erro' || true
done
