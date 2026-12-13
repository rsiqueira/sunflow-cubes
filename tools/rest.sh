#!/bin/sh
# Renderiza as cenas .sc que ainda não têm imagem em renders/final.
B=target/release/sunflow-light
for f in scenes/sc/*.sc; do
  n=$(basename "$f" .sc)
  [ "$n" = "rods-tmp" ] && continue
  [ -f "renders/final/$n.png" ] && continue
  echo "== $n"
  $B render "$f" -o "renders/final/$n.png" > "renders/final/.log-$n.txt" 2>&1
  echo "   status $? $(grep -E '\->|erro' "renders/final/.log-$n.txt")"
done
