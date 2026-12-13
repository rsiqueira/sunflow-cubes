# Galeria de técnicas do Sunflow Light

[Voltar ao artigo no Postbit](https://postbit.com/@rsiqueira/sunflow-light/)

Com Git e Rust instalados, prepare o projeto uma vez.

```sh
git clone https://github.com/rsiqueira/sunflow-light.git
cd sunflow-light
cargo build --release
```

Execute cada comando na raiz do projeto. Os arquivos `.es` contêm as regras do
Structure Synth. O `.sc` inclui objetos, materiais, iluminação e câmera.
Duas cenas usam diretamente o gerador `kite` em Rust. Para reproduzir uma cena
pelo nome da seção, use o [script de demonstrações](../tools/demos.sh), por
exemplo `sh tools/demos.sh observatorio`.

## caos-40

**Master Cube · Caos 40** · [Código-fonte](../exemplos/Master%20Cube%20chaos-40.es)

<img src="img/master-cube-caos-40.jpg" width="480" alt="Master Cube · Caos 40">

```sh
target/release/sunflow-light render "exemplos/Master Cube chaos-40.es" --size 1920x1080 \
  --eye -1.0436 5.41484 -1.30581 --look 5.10415 -11.7233 7.24862 \
  --up .17213 -.390217 -.90449 --fov 55.1814 -o renders/demos/caos-40.png
```

## menger-tunel

**Menger por dentro** · [Código-fonte](../exemplos/novos/menger.es)

<img src="img/novo-menger-tunel.jpg" width="480" alt="Menger por dentro">

```sh
target/release/sunflow-light render exemplos/novos/menger.es --eye 0.38 0.40 0.47 --look 1.0 0.58 0.42 --up 0 0 1 \
  --fov 72 --sun 160 25 --sun-size 1 --light-samples 12 --bounces 2 -o renders/demos/menger-tunel.png
```

## cidade

**Cidade** · [Código-fonte](../exemplos/novos/cidade.es)

<img src="img/novo-cidade.jpg" width="480" alt="Cidade">

```sh
target/release/sunflow-light render exemplos/novos/cidade.es --az -40 --el 24 --zoom 1.8 \
  --sun 120 30 --material "#d4ecff=glass" --dof 2 --bounces 1 --light-samples 8 -o renders/demos/cidade.png
```

## menger

**Menger por fora** · [Código-fonte](../exemplos/novos/menger.es)

<img src="img/novo-menger.jpg" width="480" alt="Menger por fora">

```sh
target/release/sunflow-light render exemplos/novos/menger.es --eye 2.4 -1.6 2.1 --look 0.5 0.5 0.5 --up 0 0 1 --fov 30 \
  --sun 120 30 --sun-size 1 --dof 1 --light-samples 8 --bounces 1 -o renders/demos/menger.png
```

## fosca

**Porcelana fosca** · [Código-fonte](../exemplos/novos/porcelana.es)

<img src="img/fosca.png" width="480" alt="Porcelana fosca">

```sh
target/release/sunflow-light render exemplos/novos/porcelana.es --eye 1 -8.6 3.6 --look .5 .5 .8 --up 0 0 1 \
  --fov 41 --sun 125 35 --sun-size 7 --light-samples 8 --bounces 1 --size 1280x720 -o renders/demos/fosca.png
```

## porcelana

**Shiny Diffuse** · [Código-fonte](../exemplos/novos/porcelana.es)

<img src="img/porcelana.png" width="480" alt="Shiny Diffuse">

```sh
target/release/sunflow-light render exemplos/novos/porcelana.es --eye 1 -8.6 3.6 --look .5 .5 .8 --up 0 0 1 \
  --fov 41 --sun 125 35 --sun-size 7 --light-samples 8 --bounces 1 --size 1280x720 \
  --material '#405467=shiny:0.7' --material '#ed925c=shiny:0.35' \
  --material '#8bc6bd=shiny:0.42' --material '#ece5d1=shiny:0.25' -o renders/demos/porcelana.png
```

## observatorio

**Observatório** · [Código-fonte](../exemplos/novos/observatorio.sc)

<img src="img/observatorio.png" width="480" alt="Observatório">

```sh
target/release/sunflow-light render exemplos/novos/observatorio.sc -o renders/demos/observatorio.png
```

## kite-4k

**Profundidade de campo** · [Código-fonte](../src/kite.rs)

<img src="img/novo-kite-4k.jpg" width="480" alt="Profundidade de campo">

```sh
target/release/sunflow-light kite --grid 32 --length 400 --size 3840x2160 --dof 1 -o renders/demos/kite-4k.png
```

## dupla

**Dupla** · [Código-fonte](../exemplos/novos/dupla.es)

<img src="img/dupla.png" width="480" alt="Dupla">

```sh
target/release/sunflow-light render exemplos/novos/dupla.es --eye -32 .5 .5 --look 0 .5 .5 --up 0 0 1 \
  --fov 41 --size 1920x1440 --seed 14 --bg '#999999' --linear --grain .32 --ao .5 -o renders/demos/dupla.png
```

## ascensao

**Ascensão** · [Código-fonte](../exemplos/novos/ascensao.es)

<img src="img/ascensao.png" width="480" alt="Ascensão">

```sh
target/release/sunflow-light render exemplos/novos/ascensao.es --eye -32 .5 .5 --look 0 .5 .5 --up 0 0 1 \
  --fov 49 --size 1600x1520 --seed 28 --bg '#bbbbbb' --linear --grain .38 --ao .5 -o renders/demos/ascensao.png
```

## kite-reflexo

**Reflexo** · [Código-fonte](../src/kite.rs)

<img src="3d/data/kite-reflexo.png" width="480" alt="Reflexo">

```sh
target/release/sunflow-light kite --grid 10 --length 132 --seed 70 --cube .99 --white .46 \
  --end-scale .045 --ramp 1 --twist 7.5 --freq-along .081 --freq-across .155 \
  --eye -13.076 29.544 29.691 --look 12.076 9.664 5.771 --up .41756 -.43293 .79889 \
  --fov 48 --floor -9 --linear --bg '#f9f9f9' --size 1280x1920 --aa 6 --ao .75 -o renders/demos/kite-reflexo.png
```
