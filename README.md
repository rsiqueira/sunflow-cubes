# sunflow-cubes

Renderiza cenas de cubos do [Structure Synth](https://structuresynth.sourceforge.net/) e do
[Sunflow](https://sunflow.sourceforge.net/) sem precisar de Java. Escrevi em 2026 para renderizar de novo as
composições que fiz em 2010 com essas duas ferramentas. As imagens estão em
[Cubos de 2010, renderizados de novo](https://postbit.com/@rsiqueira/cubos-de-2010/).

<table>
<tr>
<td><img src="docs/img/master-cube-caos-40.jpg" alt="Cubo alaranjado cercado de cubos claros girados"></td>
<td><img src="docs/img/master-cube-caos-95.jpg" alt="Nuvem irregular de cubos em torno de um cubo alaranjado"></td>
<td><img src="docs/img/master-sphere.jpg" alt="Esfera laranja sobre um tapete de esferas menores"></td>
</tr>
<tr>
<td><img src="docs/img/spiral-over-plane.jpg" alt="Lâminas claras curvadas em espiral, como uma concha"></td>
<td><img src="docs/img/spiral-forest.jpg" alt="Espiral de blocos rosados coberta de pequenos pinheiros"></td>
<td><img src="docs/img/spiral-mandala.jpg" alt="Mandala de ripas coloridas entrelaçadas"></td>
</tr>
<tr>
<td><img src="docs/img/caixa-na-caixa.jpg" alt="Molduras de cubo alaranjadas, uma dentro da outra"></td>
<td><img src="docs/img/tentacular.jpg" alt="Tentáculos verdes e rosados saindo de um centro"></td>
<td><img src="docs/img/binary-kite.jpg" alt="Parede de cubos pretos e brancos que se desfaz em fitas"></td>
</tr>
</table>

Não é um Sunflow completo. Faz só o que essas cenas usam: cubos, esferas e triângulos, oclusão de ambiente
(o shader `amb-occ`), câmera pinhole, filtro Mitchell e saída em sRGB. Comparadas aos PNGs que o Sunflow gerou
em 2010, as imagens diferem em média 2 tons em 255 por pixel, que é o ruído da oclusão.

## Os dois formatos

- **`.es` (EisenScript)** é o programa do Structure Synth: regras que chamam a si mesmas, cada uma movendo,
  girando, encolhendo e mudando a cor do que vem depois. O `cubos` interpreta o script como o Structure Synth
  interpretava: mesmas regras, mesma ordem de construção e o mesmo gerador aleatório (Mersenne Twister),
  então a mesma semente gera os mesmos cubos.
- **`.sc`** é a cena que o Structure Synth exportava para o Sunflow: câmera, shaders e a lista de cubos já
  calculados, um `instance` com uma matriz de transformação por cubo.

Este é o `exemplos/Master Cube chaos-40.es`:

```
set maxdepth 9

// piso
{z 1 s 280 280 1 color #ffffff } box

{hue 18 sat 0.7 } R1

rule R1 {
  { x  1 y 0 z 0.25 rz 30 s 0.5 sat 0.7 hue 10} R1
  { x -1 y 0 z 0.25 rz 30 s 0.5 sat 0.7 hue 10} R1
  { x 0 y  1 z 0.25 rz 30 s 0.5 sat 0.7 hue 10} R1
  { x 0 y -1 z 0.25 rz 30 s 0.5 sat 0.7 hue 10} R1

  { x 1 y -1 z 0.25 rz 35 s 0.5 sat 0.7 hue 10} R1
  { x -1 y -1 z 0.25 rz -35 s 0.5 sat 0.7 hue 10} R1
  { x 1 y 1 z 0.25 rz -35 s 0.5 sat 0.7 hue 10} R1
  { x -1 y 1 z 0.25 rz 35 s 0.5 sat 0.7 hue 10} R1

  box
}
```

Cada cubo desenha a si mesmo (`box`) e cria oito filhos com metade do tamanho, deslocados para os lados e
um pouco para cima, girados e com a cor alterada. A regra se repete até o limite de profundidade ou de
objetos do Structure Synth: aqui, 4.682 cubos contando o piso. A pasta `exemplos/` tem os 29 scripts das
composições de 2010.

## Instalar

Precisa do Rust ([rustup.rs](https://rustup.rs/)):

```
cargo install --git https://github.com/rsiqueira/sunflow-cubes
```

Isso instala o comando `cubos`. Para compilar a partir do clone: `cargo build --release` (o binário fica em
`target/release/cubos`).

## Usar

```
cubos render "exemplos/Master Cube chaos-40.es" -o master-cube.png
cubos render "exemplos/Master Cube chaos-40.es" --az -55 --el 30 --zoom 1.4 --size 3840x2160
cubos render cena.sc                        # cena exportada para o Sunflow
cubos render cena.es --camera-from cena.sc  # script com a câmera de uma exportação antiga
cubos render cena.es --quick                # prévia rápida
cubos kite --seed 3 --twist 2               # gerador de "binary kite"
```

O `.es` não guarda câmera (ela ficava na tela do Structure Synth). Sem `--camera-from` ou `--eye/--look`, o
`cubos` enquadra a cena sozinho; `--az`, `--el` e `--zoom` ajustam o ângulo. `cubos` sem argumentos lista
todas as opções.

O `cubos kite` gera uma grade de cubos pretos e brancos que se desfaz em tentáculos, inspirada no exemplo
BinaryKite do Structure Synth e na
[versão em Cinema 4D do smart-page.net](https://www.smart-page.net/blog/2010/06/25/the-binary-kite-even-more-cubes-with-py4d/).

Para conferir a reprodução: `cubos compare a.png b.png --diff d.png` mede a diferença entre duas imagens, e
`cubos es-vs-sc x.es x.sc` compara os cubos gerados pelo script com os de uma exportação.

## O que não está implementado

Luzes, vidro, metal, texturas, fótons e iluminação global do Sunflow: shaders desconhecidos viram difusos, com
aviso. Do Structure Synth, `grid` vira arestas finas e `line` e `point` são ignorados. Scripts com escolhas
aleatórias feitos em versões antigas do Structure Synth podem gerar cubos diferentes, porque essas versões
usavam outro gerador aleatório.

## Créditos e licença

O interpretador de EisenScript (`src/es.rs`) é uma tradução para Rust do código do Structure Synth, de
Mikael Hvidtfeldt Christensen, distribuído sob GPL 3; `src/mt.rs` reproduz o MTRand de Richard J. Wagner, o
Mersenne Twister que o Structure Synth usa. O formato das cenas e a
renderização seguem o Sunflow, de Christopher Kulla. Este projeto é distribuído sob a [GPL 3](LICENSE).
