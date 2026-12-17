# Galeria de técnicas do Sunflow Light

[English](gallery.md) · **Português**

[Voltar ao artigo no Postbit](https://postbit.com/@rsiqueira/sunflow-light/)

Com Git e Rust instalados, prepare o projeto uma vez.

```sh
git clone https://github.com/rsiqueira/sunflow-light.git
cd sunflow-light
cargo build --release
```

Execute cada comando na raiz do projeto. Os arquivos `.es` contêm as regras do
Structure Synth. O `.sc` inclui objetos, materiais, iluminação e câmera.
Algumas cenas usam diretamente o gerador `kite` em Rust. Para reproduzir uma cena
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

## intervalo

**Intervalo** · [Cena](../exemplos/novos/intervalo.es)

Cada fileira tem 16 cubos e 15 vãos da largura de um cubo. O padrão se repete nos três eixos, formando uma escultura de 4.096 cubos.

<img src="img/intervalo.jpg" width="480" alt="Cubos dourados suspensos em fileiras regulares contra um fundo azul-escuro">

```sh
target/release/sunflow-light render exemplos/novos/intervalo.es --eye 62 -116 46 --up 0 0 1 --look 0 0 0 --fov 23 \
  --bg '#31465b' --bg-bottom '#09121f' --sun -50 48 --sun-size 9 --exposure .44 \
  --light-samples 6 --bounces 1 --size 1600x1600 --aa 3 -o renders/demos/intervalo.png
```

## intervalo-branco

**Intervalo em branco** · [Cena](../exemplos/novos/intervalo-branco.es)

Nesta versão de 6 × 6 × 6, cada vão continua com a largura de um cubo. Os 216 cubos brancos têm uma textura fina e projetam sombras suaves no piso claro.

<img src="img/intervalo-branco.jpg" width="480" alt="Cubos brancos suspensos em seis camadas, com sombras suaves no piso claro">

```sh
target/release/sunflow-light render exemplos/novos/intervalo-branco.es --eye 24 -43 20 --up 0 0 1 --look 0 0 -0.8 --fov 24 \
  --sun -33 56 --sun-size 34 --sun-power 2.5 --zenith '#ffffff' --horizon '#ffffff' \
  --ground '#bcbcbc' --sun-color '#ffffff' --exposure .44 --texture .09 32 \
  --bounces 1 --light-samples 16 --size 1600x1600 --aa 4 -o renders/demos/intervalo-branco.png
```

## intervalo-perspectiva

**Intervalo em branco · De baixo para cima** · [Cena](../exemplos/novos/intervalo-branco.es) · [Explorar em 3D](http://127.0.0.1:8310/3d/#intervalo-perspectiva)

A câmera fica entre o piso e a primeira camada, perto de uma quina. A proximidade acentua a diferença de tamanho aparente entre os cubos. O campo de visão de 78° permite enquadrar a escultura inteira.

Apenas o fundo muda entre as imagens. À esquerda, cinza neutro. À direita, cinza azulado.

<a href="img/intervalo-perspectiva.png"><img src="img/intervalo-perspectiva.png" width="360" alt="Fileiras de cubos brancos vistas de baixo contra um fundo cinza"></a> <a href="img/intervalo-perspectiva-azul.png"><img src="img/intervalo-perspectiva-azul.png" width="360" alt="Fileiras de cubos brancos vistas de baixo contra um fundo cinza azulado"></a>

```sh
target/release/sunflow-light render exemplos/novos/intervalo-branco.es --eye 8.1 -9.5 -5.64 --up 0 0 1 --look 0 0 2 --fov 78 \
  --bg '#828282' --bg-bottom '#bcbcbc' --sun -66 50 --sun-size 34 --sun-power 2.5 \
  --zenith '#ffffff' --horizon '#ffffff' --ground '#929292' --sun-color '#ffffff' \
  --exposure .44 --texture .09 32 --bounces 1 --light-samples 16 \
  --size 1600x1840 --aa 4 -o renders/demos/intervalo-perspectiva.png

target/release/sunflow-light render exemplos/novos/intervalo-branco.es --eye 8.1 -9.5 -5.64 --up 0 0 1 --look 0 0 2 --fov 78 \
  --bg '#76889a' --bg-bottom '#b9c5cf' --sun -66 50 --sun-size 34 --sun-power 2.5 \
  --zenith '#ffffff' --horizon '#ffffff' --ground '#929292' --sun-color '#ffffff' \
  --exposure .44 --texture .09 32 --bounces 1 --light-samples 16 \
  --size 1600x1840 --aa 4 -o renders/demos/intervalo-perspectiva-azul.png
```

## intervalo-concrete

**Intervalo em branco · Concreto** · [Abrir PNG de 3200 × 3680](img/intervalo-concrete.png)

Vista próxima com a câmera a 0,69 unidade acima do piso. O campo de visão horizontal é de 78°. O acabamento `--texture concrete` dá um grão sutil às faces brancas.

<img src="img/intervalo-concrete.png" width="400" alt="Vista de baixo para cima entre cubos de concreto branco na estrutura do Intervalo.">

```sh
sh tools/demos.sh intervalo-concrete
```

## intervalo-noturno

**Intervalo em branco · Prévia noturna** · [Cena](../exemplos/novos/intervalo-visitantes.es)

Esta prévia de 560 × 644 usa a mesma câmera de [De baixo para cima](#intervalo-perspectiva). Cada cubo e cada vão medem 3 m de lado. A escultura mede 33 m por eixo e a pessoa à direita tem cerca de 1,76 m de altura. As sombras ficam mais granuladas com a amostragem reduzida.

<img src="img/intervalo-noturno.png" width="560" alt="Uma silhueta à direita observa os cubos brancos suspensos sobre o piso claro">

```sh
target/release/sunflow-light render exemplos/novos/intervalo-visitantes.es --eye 8.1 -9.5 -5.64 --up 0 0 1 --look 0 0 2 --fov 78 \
  --bg '#010101' --bg-bottom '#6d6d6d' --sun -62 38 --sun-size 13 --sun-power 3.3 --fill 180 74 1.8 3 \
  --zenith '#ffffff' --horizon '#ffffff' --ground '#222222' --sun-color '#ffffff' \
  --exposure .28 --texture .09 32 --bounces 1 \
  --size 560x644 --aa 2 --light-samples 9 -o renders/demos/intervalo-noturno.png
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

## vitrais

**Vitrais** · [Código-fonte](../exemplos/novos/vitrais.es)

<img src="img/vitrais.png" width="600" alt="Luz colorida atravessa placas de vidro e uma esfera amplia a placa coral.">

A cor antes de `=glass` seleciona as peças e tinge a luz que passa por elas.
O número depois de `glass:` é o índice de refração. Experimente mudar apenas
o da esfera maior, de `1.52` para `1.0`, e observe como muda a imagem das placas.
O renderizador calcula a refração e os reflexos de Fresnel. Para as sombras,
ele estima a transmissão em linha reta, sem concentrar a luz em cáusticas.

```sh
target/release/sunflow-light render exemplos/novos/vitrais.es --eye 4 -10 5 --look .36 .55 1.83 --up 0 0 1 --fov 46 \
  --material '#41c5d9=glass:1.51' --material '#ffc34e=glass:1.51' \
  --material '#ff7151=glass:1.51' --material '#f4fcff=glass:1.52' \
  --sun 135 34 --sun-size 7 --sun-power 2.7 --exposure .42 --zenith '#154381' --horizon '#adc4da' \
  --bounces 1 --aa 6 --light-samples 9 --size 1920x1200 -o renders/demos/vitrais.png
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

## kite-3x3-textura

[Ver a imagem em resolução completa](img/kite-3x3-textura.png) · [Comparar com a original](3d/data/kite-3x3.png)

<img src="img/kite-3x3-textura.png" width="720" alt="Nove fitas de cubos de textura mineral sobre um degradê azul">

O [gerador em Rust](../src/kite.rs) conserva a semente, as nove fitas e o enquadramento do 3 × 3.
A luz lateral separa as faces. O foco fica na base, e as pontas mais distantes perdem um pouco de nitidez.

```sh
target/release/sunflow-light kite --grid 3 --seed 6 --length 32 --twist 15 --freq-across .29 \
  --freq-along .055 --end-scale .16 --ramp 3 --eye -10 -8 6 --look 5 1 .5 --fov 49 \
  --texture .38 72 --bg '#94bdcb' --bg-bottom '#102c40' --sun -46 44 --sun-size 28 \
  --sun-power 2.25 --zenith '#a4bdd5' --exposure .54 --dof .43 --focus 14 \
  --size 2400x1600 --aa 5 --light-samples 9 --bounces 1 \
  -o renders/demos/kite-3x3-textura.png
```

Em `--texture .38 72`, o primeiro número controla a intensidade de 0 a 1.
O segundo indica a frequência do ruído por unidade da cena. Aumente esse número
para obter uma granulação mais fina. O padrão varia em três dimensões e modula
a cor difusa das peças antes de calcular a luz. A geometria permanece lisa.

O fundo vai de `--bg` no alto até `--bg-bottom` na base. Essas cores não alteram
a iluminação do céu. Retire `--dof .43` para manter as pontas tão nítidas quanto a frente.

## kite-reflexo

**Reflexo** · [Código-fonte](../src/kite.rs)

<img src="3d/data/kite-reflexo.png" width="480" alt="Reflexo">

```sh
target/release/sunflow-light kite --grid 10 --length 132 --seed 70 --cube .99 --white .46 \
  --end-scale .045 --ramp 1 --twist 7.5 --freq-along .081 --freq-across .155 \
  --eye -13.076 29.544 29.691 --look 12.076 9.664 5.771 --up .41756 -.43293 .79889 \
  --fov 48 --floor -9 --linear --bg '#f9f9f9' --size 1280x1920 --aa 6 --ao .75 -o renders/demos/kite-reflexo.png
```

## kite-reflexo-horizontal

**Reflexo · Vista horizontal** · [Código-fonte](../src/kite.rs)

A câmera fica logo acima do piso e aponta para cima. Esta prévia em 16:9 mantém os 13.200 cubos da vista vertical e reduz a aresta de cada um para deixar pequenos vãos entre eles.

A textura `charcoal` dá granulação às peças escuras. Com o servidor da galeria local em execução, [experimente outros ângulos](http://127.0.0.1:8310/3d/#kite-reflexo-horizontal).

<img src="3d/data/kite-reflexo-horizontal.png" width="768" alt="Fitas de cubos pretos e brancos saem de um bloco à direita, com reflexo suave no piso.">

```sh
target/release/sunflow-light kite --grid 10 --length 132 --seed 70 --cube .89 --white .46 \
  --end-scale .045 --ramp 1 --twist 7.5 --freq-along .081 --freq-across .155 \
  --eye -10 22 -5.35 --look 16 12 2.8 --up 0 0 1 --fov 104 \
  --floor -5.95 --texture charcoal --linear --bg '#f9f9f9' --size 768x432 --aa 3 --ao .5 -o renders/demos/kite-reflexo-horizontal.png
```

## charcoal

**Pedra preta** · [Código-fonte](../exemplos/novos/charcoal.sc)

Uma luz local cria um brilho atrás do cubo. A textura `charcoal` dá grão às faces e mantém o piso liso.

<img src="img/charcoal.png" width="672" alt="Cubo de pedra preta com o topo iluminado e uma sombra projetada para a esquerda">

```sh
target/release/sunflow-light render exemplos/novos/charcoal.sc --texture charcoal --sun 137 46 --sun-size 10 --sun-power 1.45 \
  --fill 65 12 .59 10 --sun-color '#ffffff' --point 58 94 21 2350 2 \
  --zenith '#949494' --horizon '#555555' --ground '#303030' \
  --exposure .54 --bounces 1 --light-samples 4 --aa 3 -o renders/demos/charcoal.png
```

[Compare com o preenchimento mais frontal](img/charcoal-fill.png). Troque `--fill 65 12 .59 10` por `--fill 3 12 .59 26` para revelar o grão na face esquerda sem aumentar a potência.

## charcoal-grit

**Pedra preta · Piso granulado** · [Código-fonte](../exemplos/novos/charcoal.sc)

O material `grit` dá ao piso um grão fino sob a mesma luz da [versão com preenchimento frontal](img/charcoal-fill.png).

<img src="img/charcoal-grit.png" alt="Cubo de pedra preta sobre um piso escuro granulado, com luz ao fundo.">

```sh
sh tools/demos.sh charcoal-grit
```

## tetrominos

**Tetraminós de pedra** · [Código-fonte](../exemplos/novos/tetrominos.es)

O T à esquerda e o L à direita emolduram um único Z ao fundo. O S fica deitado em primeiro plano. As quatro peças repousam sobre o piso de arenito `--floor sandstone`.

<img src="img/tetrominos.png" alt="Quatro tetraminós de pedra escura em losango sobre um piso granulado de tom sépia claro.">

```sh
sh tools/demos.sh tetrominos
```

[Parede em relevo](img/tetrominos-wall.png) · [Parede de reboco](img/tetrominos-plaster.png) · [Gerador](../tools/tetromino-wall.py)

Na parede em relevo, 84 tetraminós preenchem uma grade de 28 × 12. As peças claras têm profundidades diferentes e juntas estreitas. As duas versões mantêm o piso, a câmera e a iluminação da cena original.

<img src="img/tetrominos-wall.png" alt="Quatro peças de pedra escura diante de uma parede de tetraminós claros encaixados em relevo.">

```sh
sh tools/demos.sh tetrominos-wall tetrominos-plaster
```

## kite-concrete

**Concreto · Detalhe** · [Código-fonte](../src/kite.rs)

Detalhe da [vista de perto](#kite-angulo) com `--texture concrete`. A imagem mostra uma região de 512 × 384 na escala do render em 4K.

[Ver a textura de outro ângulo](img/kite-alto-detalhe.png)

<img src="img/kite-concrete.png" alt="Grão fino nas faces escuras e textura mais sutil nas faces brancas.">

```sh
sh tools/demos.sh kite-concrete
```

## kite-angulo

**Reflexo · De perto** · [Código-fonte](../src/kite.rs)

A câmera fica 2,98 unidades acima do piso e a 23,5 unidades do alvo no plano horizontal. O campo de visão horizontal é de 104°.

<img src="img/kite-angulo.png" width="768" alt="Bloco inteiro visto de baixo, com a quina superior em destaque e fitas de cubos à esquerda">

```sh
target/release/sunflow-light kite --grid 10 --length 132 --seed 70 --cube .89 --white .46 \
  --end-scale .045 --ramp 1 --twist 7.5 --freq-along .081 --freq-across .155 \
  --eye -5.9336217 20.4360084 -2.97 --look 15.550964 10.914319 6.3 --up 0 0 1 --fov 104 \
  --floor -5.95 --texture charcoal --linear --bg '#f9f9f9' --size 768x432 --aa 3 --ao .5 -o renders/demos/kite-angulo.png
```

[Abrir o PNG em 4K](img/kite-angulo-4k.png) (3840 × 2160). Para reproduzir o mesmo enquadramento com 25 amostras por pixel, execute

```sh
sh tools/demos.sh kite-angulo-4k
```

## kite-alto

**Reflexo · Vista alta** · [Prévia](img/kite-alto.png) · [Abrir PNG em 4K](img/kite-alto-4k.png)

A câmera fica 16,74 unidades acima do piso, a uma distância horizontal de 20,74 do alvo, com campo de visão horizontal de 87°.

<img src="img/kite-alto.png" width="768" alt="Fitas de cubos em preto e branco vistas de cima, com o bloco em primeiro plano à direita.">

```sh
sh tools/demos.sh kite-alto
sh tools/demos.sh kite-alto-4k
```

## kite-curva

**Reflexo · Na curva** · [Concrete 4K](img/kite-curva-concrete-4k.png) · [Concrete](img/kite-curva-concrete.png) · [Charcoal](img/kite-curva-charcoal.png)

A câmera acompanha as fitas de perto, com campo de visão horizontal de 104° e inclinação de −8,22°. Compare o grão fino de `concrete` com as manchas maiores de `charcoal` nos cubos em primeiro plano.

<img src="img/kite-curva-concrete.png" width="768" alt="Fileiras de cubos pretos e brancos se curvam para cima e se afinam ao longe.">

```sh
sh tools/demos.sh kite-curva-charcoal kite-curva-concrete
sh tools/demos.sh kite-curva-concrete-4k
```

## kite-nevoa

**Binary Kite · Névoa** · [PNG · 768 × 432](3d/data/kite-nevoa.png) · [Explorar em 3D localmente](http://127.0.0.1:8310/3d/#kite-nevoa)

Os 13.200 cubos de concreto projetam uma sombra sobre o arenito. Com a câmera baixa e o campo de visão horizontal de 104°, a quina mais próxima se destaca enquanto as fitas distantes se dissipam.

<img src="3d/data/kite-nevoa.png" width="768" alt="Um bloco de cubos pretos e brancos flutua sobre o arenito. As fitas curvas desaparecem na névoa clara à esquerda.">

A galeria abre com **Atmosfera · Névoa** em 27%, equivalente a `--fog 0.018225 '#eeeeee'`.
O exemplo gera `renders/demos/kite-nevoa.png`.

```sh
sh tools/demos.sh kite-nevoa
```

## kite-sandstone

**Kite sobre arenito** · [Abrir PNG em 4K](img/kite-sandstone-4k.png)

A câmera fica 0,36 unidade acima do piso, com campo de visão horizontal de 78°. O arenito dos [tetraminós](#tetrominos) recebe um tom mais claro com `--floor-color '#c9c5c1'` para preservar o sépia na saída linear.

<img src="img/kite-sandstone.png" width="768" alt="Kite suspenso sobre um piso de arenito, com a face inferior dos cubos visível.">

```sh
sh tools/demos.sh kite-sandstone kite-sandstone-4k
```

## kite-interior

**Entre as fitas** · [Código-fonte](../src/kite.rs)

A câmera fica 11,05 unidades acima do piso e a 0,42 do alvo no plano horizontal. O campo de visão é de 104°.

<img src="img/kite-interior.png" width="768" alt="Fitas de cubos pretos e brancos vistas por dentro, com cubos grandes à direita.">

```sh
target/release/sunflow-light kite --grid 10 --length 132 --seed 70 --cube .89 --white .46 \
  --end-scale .045 --ramp 1 --twist 7.5 --freq-along .081 --freq-across .155 \
  --eye 14.807 11.798 5.1 --look 15.1911369 11.6281799 5.2033287 --up 0 0 1 --fov 104 \
  --floor -5.95 --texture charcoal --linear --bg '#f9f9f9' --size 768x432 --aa 3 --ao .75 -o renders/demos/kite-interior.png
```

## kite-interior-srgb

**Entre as fitas · sRGB** · [Código-fonte](../src/kite.rs)

A mesma câmera com saída sRGB para revelar detalhes nas sombras.

<img src="img/kite-interior-srgb.png" width="768" alt="Fitas de cubos pretos e brancos vistas por dentro, com cubos grandes à direita.">

```sh
target/release/sunflow-light kite --grid 10 --length 132 --seed 70 --cube .89 --white .46 \
  --end-scale .045 --ramp 1 --twist 7.5 --freq-along .081 --freq-across .155 \
  --eye 14.807 11.798 5.1 --look 15.1911369 11.6281799 5.2033287 --up 0 0 1 --fov 104 \
  --floor -5.95 --texture charcoal --bg '#f2f2f2' --size 768x432 --aa 3 --ao .75 -o renders/demos/kite-interior-srgb.png
```
