#!/bin/sh
# Rodar da raiz com o acervo original em scenes/.
set -eu
exportar() {
    nome=$1
    shift
    target/debug/cubos render "$@" --preview3d -o "docs/3d/data/$nome.cub"
}
exportar master-cube-caos-40 "exemplos/Master Cube chaos-40.es" --camera-from "scenes/sc/rods-master cube chaos-10.sc" --size 1920x1080
exportar master-sphere scenes/sc/rods-output4.sc
exportar spiral-mandala scenes/sc/spiral-mandala.sc
exportar spiral-forest scenes/sc/spiral-forest.sc
exportar binary-kite scenes/es/BinaryKite.es --no-grid --seed 2 --bg "#aaaaaa" --zoom 1.6 --az -50 --el 25
