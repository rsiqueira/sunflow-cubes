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
  if [ "${PREVIEW3D:-}" = 1 ]; then
    target/debug/sunflow-light "$@" --preview3d -o "docs/3d/data/$nome.cub" || exit 1
    return
  fi
  $B "$@" -o "$O/$nome.png" 2>&1 | grep -v "render  " | grep -v '^\s*$'
}
ALVOS="$*"

roda intervalo render exemplos/novos/intervalo.es --eye 62 -116 46 --up 0 0 1 --look 0 0 0 --fov 23 \
  --bg '#31465b' --bg-bottom '#09121f' --sun -50 48 --sun-size 9 --exposure .44 \
  --light-samples 6 --bounces 1 --size 1600x1600 --aa 3

roda intervalo-branco render exemplos/novos/intervalo-branco.es --eye 24 -43 20 --up 0 0 1 --look 0 0 -0.8 --fov 24 \
  --sun -33 56 --sun-size 34 --sun-power 2.5 --zenith '#ffffff' --horizon '#ffffff' \
  --ground '#bcbcbc' --sun-color '#ffffff' --exposure .44 --texture .09 32 \
  --bounces 1 --light-samples 16 --size 1600x1600 --aa 4

roda intervalo-concrete render exemplos/novos/intervalo-branco.es \
  --eye 4.63721 -4.4849 -5.05509 --look 0.8655 0.67181 2.40074 --up 0 0 1 --fov 78 \
  --bg '#828282' --bg-bottom '#bcbcbc' --sun -66 50 --sun-size 34 --sun-power 2.5 \
  --zenith '#ffffff' --horizon '#ffffff' --ground '#929292' --sun-color '#ffffff' \
  --exposure .44 --texture concrete --bounces 1 --light-samples 16 --size 3200x3680 --aa 3

roda intervalo-perspectiva render exemplos/novos/intervalo-branco.es --eye 8.1 -9.5 -5.64 --up 0 0 1 --look 0 0 2 --fov 78 \
  --bg '#828282' --bg-bottom '#bcbcbc' --sun -66 50 --sun-size 34 --sun-power 2.5 \
  --zenith '#ffffff' --horizon '#ffffff' --ground '#929292' --sun-color '#ffffff' \
  --exposure .44 --texture .09 32 --bounces 1 --light-samples 16 \
  --size 1600x1840 --aa 4

roda intervalo-perspectiva-azul render exemplos/novos/intervalo-branco.es --eye 8.1 -9.5 -5.64 --up 0 0 1 --look 0 0 2 --fov 78 \
  --bg '#76889a' --bg-bottom '#b9c5cf' --sun -66 50 --sun-size 34 --sun-power 2.5 \
  --zenith '#ffffff' --horizon '#ffffff' --ground '#929292' --sun-color '#ffffff' \
  --exposure .44 --texture .09 32 --bounces 1 --light-samples 16 \
  --size 1600x1840 --aa 4

roda intervalo-noturno render exemplos/novos/intervalo-visitantes.es --eye 8.1 -9.5 -5.64 --up 0 0 1 --look 0 0 2 --fov 78 \
  --bg '#010101' --bg-bottom '#6d6d6d' --sun -62 38 --sun-size 13 --sun-power 3.3 --fill 180 74 1.8 3 \
  --zenith '#ffffff' --horizon '#ffffff' --ground '#222222' --sun-color '#ffffff' \
  --exposure .28 --texture .09 32 --bounces 1 \
  --size 560x644 --aa 2 --light-samples 9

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

# Binary Kite de frente e em escala reduzida, com nove fitas.
roda kite-frontal kite --grid 16 --seed 18 --length 100 --twist 3.8 \
  --eye -50 6 10 --look 0 8 8 --fov 53 --bg '#c4cad0' --size 2400x1600
roda kite-3x3 kite --grid 3 --seed 6 --length 32 --twist 15 --freq-across .29 \
  --freq-along .055 --end-scale .16 --ramp 3 --eye -10 -8 6 --look 5 1 .5 \
  --fov 49 --bg '#c4cad0' --size 2400x1600

# Mesmas nove fitas, com textura no material, luz lateral e profundidade de campo.
roda kite-3x3-textura kite --grid 3 --seed 6 --length 32 --twist 15 --freq-across .29 \
  --freq-along .055 --end-scale .16 --ramp 3 --eye -10 -8 6 --look 5 1 .5 --fov 49 \
  --texture .38 72 --bg '#94bdcb' --bg-bottom '#102c40' --sun -46 44 --sun-size 28 \
  --sun-power 2.25 --zenith '#a4bdd5' --exposure .54 --dof .43 --focus 14 \
  --size 2400x1600 --aa 5 --light-samples 9 --bounces 1

# Reconstituição da vista do Structure Synth (ss1.jpg), com pequena margem na base.
roda kite-ss render exemplos/novos/BinaryKite.es --seed 2 --bg '#aaaaaa' \
  --eye -36.712 -22.742 38.516 --look -5.933 -6.726 18.614 --up .3271 .422 .8455 \
  --fov 30 --size 1920x1338 --aa 4 --ao .5

# Binary Kite vertical, com fitas afiladas e piso acetinado.
roda kite-reflexo kite --grid 10 --length 132 --seed 70 --cube .99 --white .46 \
  --end-scale .045 --ramp 1 --twist 7.5 --freq-along .081 --freq-across .155 \
  --eye -13.076 29.544 29.691 --look 12.076 9.664 5.771 --up .41756 -.43293 .79889 \
  --fov 48 --floor -9 --linear --bg '#f9f9f9' --size 1280x1920 --aa 6 --ao .75

roda kite-reflexo-horizontal kite --grid 10 --length 132 --seed 70 --cube .89 --white .46 \
  --end-scale .045 --ramp 1 --twist 7.5 --freq-along .081 --freq-across .155 \
  --eye -10 22 -5.35 --look 16 12 2.8 --up 0 0 1 --fov 104 \
  --floor -5.95 --texture charcoal --linear --bg '#f9f9f9' --size 768x432 --aa 3 --ao .5

# A névoa usa a mesma geometria interativa de kite-reflexo-horizontal.
if [ "${PREVIEW3D:-}" != 1 ]; then
  roda kite-nevoa kite --grid 10 --length 132 --seed 70 --cube .89 --white .46 \
    --end-scale .045 --ramp 1 --twist 7.5 --freq-along .081 --freq-across .155 --texture concrete \
    --eye -9.50813 25.2985 -1.06103 --look 16 12 2.8 --up 0 0 1 --fov 104 \
    --floor sandstone:-5.95 --floor-size 360 238 --floor-color '#928c86' \
    --sun -66 50 --sun-size 4 --sun-power 2.15 --sun-color '#ffffff' \
    --fill 0 90 1.2 6 --fill-color '#ffffff' --unshadowed 36.6693 8.53077 1.03 '#ffffff' \
    --unshadowed 0 -90 0.58 '#ffffff' --ambient 0.69 '#ffffff' \
    --bounces 1 --bounce-gain .24 --neutral-tones --exposure .34 --light-samples 16 \
    --material '#121212=diffuse' --material '#dbdbdb=diffuse' \
    --fog 0.018225 '#eeeeee' --bg '#f2f2f2' --size 768x432 --aa 3
fi

roda charcoal render exemplos/novos/charcoal.sc --texture charcoal --sun 137 46 --sun-size 10 --sun-power 1.45 \
  --fill 65 12 .59 10 --sun-color '#ffffff' --point 58 94 21 2350 2 \
  --zenith '#949494' --horizon '#555555' --ground '#303030' \
  --exposure .54 --bounces 1 --light-samples 4 --aa 3

tetrominos() {
  name=$1; shift
  case " $ALVOS " in *" $name "*|"  ") ;; *) return ;; esac
  scene=exemplos/novos/tetrominos.es
  if [ "$name" != tetrominos ]; then
    scene="$O/$name.es"
    python3 tools/tetromino-wall.py "${name#tetrominos-}" > "$scene" || exit 1
  fi
  roda "$name" render "$scene" "$@" \
    --eye 0 -95 31 --look 0 0 7 --up 0 0 1 --fov 48 --size 800x640 --texture charcoal \
    --sun 146 55 --sun-size 36 --sun-power 1.8 --sun-color '#ffffff' \
    --fill -55 24 1.6 65 --material '#333333=diffuse' --floor sandstone \
    --zenith '#cbcbcb' --horizon '#eeeeee' --ground '#777777' \
    --exposure .96 --bounces 1 --light-samples 9 --aa 4 --bg '#f7f6f5' --bg-bottom '#bdb9b6'
}
tetrominos tetrominos
tetrominos tetrominos-plaster --material '#8a8580=grit:12'
tetrominos tetrominos-wall --material '#8a8580=grit:12' --material '#87827d=grit:12' \
  --material '#928d88=grit:12' --material '#7f7a75=grit:12' --material '#827d78=grit:12' --material '#575451=diffuse'

roda charcoal-grit render exemplos/novos/charcoal.sc --texture charcoal \
  --sun 137 46 --sun-size 10 --sun-power 1.45 \
  --fill 3 12 .59 26 --sun-color '#ffffff' \
  --point 58 94 21 2350 2 \
  --zenith '#949494' --horizon '#555555' --ground '#303030' \
  --exposure .54 --bounces 1 --light-samples 6 --aa 4 --material '#434343=grit:5'

roda kite-concrete kite --grid 10 --length 132 --seed 70 --cube .89 --white .46 \
  --end-scale .045 --ramp 1 --twist 7.5 --freq-along .081 --freq-across .155 --texture concrete \
  --eye -5.9336217 20.4360084 -2.97 --look 15.550964 10.914319 6.3 --up 0 0 1 --fov 19.33728865 --pixel-offset -1106 -16 \
  --floor -5.95 --linear --bg '#f9f9f9' --size 512x384 --aa 5 --ao 1

kite_angulo() {
  name=$1; shift
  roda "$name" kite --grid 10 --length 132 --seed 70 --cube .89 --white .46 \
    --end-scale .045 --ramp 1 --twist 7.5 --freq-along .081 --freq-across .155 \
    --eye -5.9336217 20.4360084 -2.97 --look 15.550964 10.914319 6.3 --up 0 0 1 --fov 104 \
    --floor -5.95 --texture charcoal --linear --bg '#f9f9f9' "$@"
}
kite_angulo kite-angulo --size 768x432 --aa 3 --ao .5
kite_angulo kite-angulo-4k --size 3840x2160 --aa 5 --ao 1

kite_alto() {
  name=$1; shift
  roda "$name" kite --grid 10 --length 132 --seed 70 --cube .89 --white .46 \
    --end-scale .045 --ramp 1 --twist 7.5 --freq-along .081 --freq-across .155 --texture concrete \
    --eye -10 35 10.79 --look 6.63590 22.61475 10.69023 --up 0 0 1 --fov 87 \
    --floor -5.95 --linear --bg '#f9f9f9' "$@"
}
kite_alto kite-alto --size 768x432 --aa 3 --ao .5
kite_alto kite-alto-4k --size 3840x2160 --aa 4 --ao .75

kite_curva() {
  name=$1; finish=$2; shift 2
  roda "$name" kite --grid 10 --length 132 --seed 70 --cube .89 --white .46 \
    --end-scale .045 --ramp 1 --twist 7.5 --freq-along .081 --freq-across .155 --texture "$finish" \
    --eye -1.07212 4.44067 10.87483 --look 18.74787 7.66608 7.97296 --up 0 0 1 --fov 104 \
    --floor -5.95 --linear --bg '#f9f9f9' "$@"
}
kite_curva kite-curva-charcoal charcoal --size 768x432 --aa 3 --ao .5
kite_curva kite-curva-concrete concrete --size 768x432 --aa 3 --ao .5
kite_curva kite-curva-concrete-4k concrete --size 3840x2160 --aa 4 --ao .5

kite_sandstone() {
  name=$1; shift
  roda "$name" kite --grid 10 --length 132 --seed 70 --cube .89 --white .46 \
    --end-scale .045 --ramp 1 --twist 7.5 --freq-along .081 --freq-across .155 --texture concrete \
    --eye -14.95438 23.64333 -5.58628 --look 15.65811 11.00973 5.66977 --up 0 0 1 --fov 78 \
    --floor sandstone:-5.95 --floor-color '#c9c5c1' --linear --bg '#f9f9f9' "$@"
}
kite_sandstone kite-sandstone --size 768x432 --aa 2 --ao .5
kite_sandstone kite-sandstone-4k --size 3840x2160 --aa 4 --ao .75

roda kite-interior kite --grid 10 --length 132 --seed 70 --cube .89 --white .46 \
  --end-scale .045 --ramp 1 --twist 7.5 --freq-along .081 --freq-across .155 \
  --eye 14.807 11.798 5.1 --look 15.1911369 11.6281799 5.2033287 --up 0 0 1 --fov 104 \
  --floor -5.95 --texture charcoal --linear --bg '#f9f9f9' --size 768x432 --aa 3 --ao .75

roda kite-interior-srgb kite --grid 10 --length 132 --seed 70 --cube .89 --white .46 \
  --end-scale .045 --ramp 1 --twist 7.5 --freq-along .081 --freq-across .155 \
  --eye 14.807 11.798 5.1 --look 15.1911369 11.6281799 5.2033287 --up 0 0 1 --fov 104 \
  --floor -5.95 --texture charcoal --bg '#f2f2f2' --size 768x432 --aa 3 --ao .75

roda porcelana render exemplos/novos/porcelana.es --eye 1 -8.6 3.6 --look .5 .5 .8 --up 0 0 1 \
  --fov 41 --sun 125 35 --sun-size 7 --light-samples 8 --bounces 1 --size 1280x720 \
  --material '#405467=shiny:0.7' --material '#ed925c=shiny:0.35' \
  --material '#8bc6bd=shiny:0.42' --material '#ece5d1=shiny:0.25'

# Dois estudos com grão fotográfico, em preto e branco.
roda dupla render exemplos/novos/dupla.es --eye -32 .5 .5 --look 0 .5 .5 --up 0 0 1 \
  --fov 41 --size 1920x1440 --seed 14 --bg '#999999' --linear --grain .32 --ao .5
roda ascensao render exemplos/novos/ascensao.es --eye -32 .5 .5 --look 0 .5 .5 --up 0 0 1 \
  --fov 49 --size 1600x1520 --seed 28 --bg '#bbbbbb' --linear --grain .38 --ao .5

roda fosca render exemplos/novos/porcelana.es --eye 1 -8.6 3.6 --look .5 .5 .8 --up 0 0 1 \
  --fov 41 --sun 125 35 --sun-size 7 --light-samples 8 --bounces 1 --size 1280x720
roda observatorio render exemplos/novos/observatorio.sc

roda caos-40 render "exemplos/Master Cube chaos-40.es" --size 1920x1080 \
  --eye -1.0436 5.41484 -1.30581 --look 5.10415 -11.7233 7.24862 \
  --up .17213 -.390217 -.90449 --fov 55.1814

# Vidro colorido com sombras tingidas e refração.
roda vitrais render exemplos/novos/vitrais.es --eye 4 -10 5 --look .36 .55 1.83 --up 0 0 1 --fov 46 \
  --material '#41c5d9=glass:1.51' --material '#ffc34e=glass:1.51' \
  --material '#ff7151=glass:1.51' --material '#f4fcff=glass:1.52' \
  --sun 135 34 --sun-size 7 --sun-power 2.7 --exposure .42 --zenith '#154381' --horizon '#adc4da' \
  --bounces 1 --aa 6 --light-samples 9 --size 1920x1200
