#!/bin/sh
# Os exemplos novos (exemplos/novos): luz do sol, vidro e profundidade de campo.
# Uso: tools/demos.sh [nome...]   (sem nome: todos). Saída em renders/demos/.
B=target/release/sunflow-light
O=renders/demos
mkdir -p $O
roda() {
  nome=$1; shift
  case " $ALVOS " in *" $nome "*|"  ") ;; *) return ;; esac
  echo "== $nome"
  $B "$@" -o "$O/$nome.png" 2>&1 | grep -v "render  " | grep -v '^\s*$'
}
ALVOS="$*"

# cidade de cubos com prédios de vidro, sol baixo e desfoque de maquete
roda cidade render exemplos/novos/cidade.es --az -40 --el 24 --zoom 1.8 \
  --sun 120 30 --material "#d4ecff=glass" --dof 2 --bounces 1 --light-samples 8

# esponja de Menger: por dentro, com o sol entrando pelo túnel
roda menger-tunel render exemplos/novos/menger.es --eye 0.38 0.40 0.47 --look 1.0 0.58 0.42 --up 0 0 1 \
  --fov 72 --sun 160 25 --sun-size 1 --light-samples 12 --bounces 2

# esponja de Menger: por fora, de perto, com desfoque
roda menger render exemplos/novos/menger.es --eye 2.4 -1.6 2.1 --look 0.5 0.5 0.5 --up 0 0 1 --fov 30 \
  --sun 120 30 --sun-size 1 --dof 1 --light-samples 8 --bounces 1

# binary kite em 4K: 410 mil cubos, desfoque com foco no centro
roda kite-4k kite --grid 32 --length 400 --size 3840x2160 --dof 1
