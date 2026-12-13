#!/bin/sh
# Renderiza os .es sem .sc correspondente e os dois .sc da pasta old.Structure Synth.
B=target/release/sunflow-light
O=renders/final
MC="scenes/sc/rods-master cube chaos-10.sc"
r() { echo "== $2"; $B render "$1" -o "$O/$2.png" $3 > "$O/.log-$2.txt" 2>&1; echo "   status $? $(grep -E '\->|erro|aviso' "$O/.log-$2.txt" | tr '\n' ' ')"; }
# família Master Cube: mesma câmera do master-cube-chaos-10 de 2010
for n in "Master Cube C" "Master Cube chaos-10" "Master Cube chaos-15" "Master Cube chaos-40" "Master Cube chaos-95"; do
  echo "== es-$n"; $B render "scenes/es/$n.es" --camera-from "$MC" --size 1920x1080 -o "$O/es-$n.png" > "$O/.log-es-$n.txt" 2>&1; echo "   status $? $(grep -E '\->|erro' "$O/.log-es-$n.txt" | tr '\n' ' ')"
done
# variações de quatro filhos e pirâmide/esfera: enquadramento automático
for n in "master cube 035" "master cube-higher" "Master Cube chaos-half middle" "Master Sphere" "Master Pyramid"; do
  echo "== es-$n"; $B render "scenes/es/$n.es" --az -55 --el 30 -o "$O/es-$n.png" > "$O/.log-es-$n.txt" 2>&1; echo "   status $? $(grep -E '\->|erro' "$O/.log-es-$n.txt" | tr '\n' ' ')"
done
echo "== es-Spiral over plane 30 degrees top view"
$B render "scenes/es/Spiral over plane 30 degrees top view.es" --camera-from "scenes/sc/spiral over plane.sc" -o "$O/es-Spiral over plane 30 degrees top view.png" 2>&1 | grep -E '\->|erro'
echo "== es-spiral-mandala aztec"
$B render "scenes/es/spiral-mandala aztec.es" --camera-from "scenes/sc/spiral-mandala.sc" -o "$O/es-spiral-mandala aztec.png" 2>&1 | grep -E '\->|erro'
r scenes/old/output.sc "old-output"
r scenes/old/spiral-over-plane-mandala-v1.sc "old-spiral-over-plane-mandala-v1"
# a imagem master-cube-chaos-40.png de 2010 não tem .sc: compara com o .es de hoje
$B compare "$O/es-Master Cube chaos-40.png" scenes/ref/master-cube-chaos-40.png
