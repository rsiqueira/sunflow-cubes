#!/bin/sh
# Rodar da raiz com o acervo original em scenes/.
set -eu
for nome in master-cube-caos-40 master-sphere spiral-mandala spiral-forest binary-kite; do
    cp "postbit/post/$nome.jpg" docs/3d/data/
done
exportar() {
    nome=$1
    shift
    target/debug/sunflow-light render "$@" --preview3d -o "docs/3d/data/$nome.cub"
}
exportar master-cube-caos-40 "exemplos/Master Cube chaos-40.es" --camera-from "scenes/sc/rods-master cube chaos-10.sc" --size 1920x1080
exportar master-sphere scenes/sc/rods-output4.sc
exportar spiral-mandala scenes/sc/spiral-mandala.sc
exportar spiral-forest scenes/sc/spiral-forest.sc
exportar binary-kite scenes/es/BinaryKite.es --no-grid --seed 2 --bg "#aaaaaa" --zoom 1.6 --az -50 --el 25
PREVIEW3D=1 sh tools/demos.sh kite-frontal kite-3x3 kite-ss kite-reflexo kite-reflexo-horizontal intervalo-perspectiva
exportar stonehenge docs/3d/data/stonehenge.es --eye 4 -26 6.2 --look 0 0 3 --up 0 0 1 --fov 51 --size 768x432
