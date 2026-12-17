# Sunflow Light

[English](README.md) · **Português**

[Galeria de técnicas e bastidores no Postbit](https://postbit.com/@rsiqueira/sunflow-light/) · [Código e comandos de cada imagem](docs/galeria.md)

Sunflow Light é uma reimplementação independente e parcial do Sunflow em Rust. Renderiza cenas do [Structure Synth](https://structuresynth.sourceforge.net/) e do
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

O renderizador suporta cubos, esferas e triângulos, oclusão de ambiente
(o shader `amb-occ`), câmera pinhole, filtro Mitchell e saída em sRGB. Para cenas novas, também tem sol e
céu, vidro, espelho e profundidade de campo (veja [Sol, vidro e desfoque](#sol-vidro-e-desfoque)). Comparadas aos PNGs que o Sunflow gerou
em 2010, as imagens diferem em média 2 tons em 255 por pixel, que é o ruído da oclusão.

## Sunflow no navegador

[Baixe o estúdio para hospedagem estática](docs/sunflow-light-web.zip). Extraia o ZIP e
publique o conteúdo da pasta com `index.html`, preservando os caminhos. O site pode ficar
em uma subpasta. Use HTTP ou HTTPS, com JavaScript em módulos, Web Workers, WebGL 2 e
WebAssembly habilitados. Abrir o HTML diretamente pelo sistema de arquivos pode bloquear
os módulos. O visitante usa o navegador, sem terminal ou servidor de renderização.

- **Qualidade da prévia** tem cinco níveis, de Rápida a Superdetalhada. O padrão é Detalhada.
  O navegador lembra a escolha. Os níveis mais altos aumentam a resolução e o detalhe das
  sombras, com oclusão de ambiente em GPUs compatíveis. O ajuste só afeta a navegação.
- **Renderizar PNG** usa Rust no navegador nos 13 exemplos. Experimente 256 × 256 para um ícone
  quadrado ou 3840 × 2160 para uma imagem em 16:9. Imagens maiores começam com uma prévia
  rápida e ganham detalhes do centro para as bordas. Clique para examinar os pixels.
  **Cancelar** mantém a imagem parcial até voltar ao 3D. Use **Baixar PNG** antes de fechar.
- Mantenha a aba aberta. Imagens grandes podem levar minutos e exigir bastante memória.
  A cena é processada localmente. Sombras da prévia e wireframe são controles de visualização.
  O render usa a luz e os materiais da cena, inclusive para calcular sombras.

Para recriar o pacote depois de alterar o código, use as ferramentas abaixo na raiz do projeto.
O ZIP inclui os dois módulos WebAssembly, o Three.js, as cenas e os fontes do motor.

```sh
npm ci --prefix docs/3d
rustup target add wasm32-unknown-unknown
sh tools/editor.sh
sh tools/web-render.sh
node --test docs/3d/*.test.mjs
python3 tools/package-web.py
```

## Explorar em 3D

A galeria local contém Master Cube · Caos 40, Master Sphere, Spiral Mandala, Spiral Forest,
Intervalo, Stonehenge e sete vistas do Binary Kite. As fotos e as cenas compactadas já estão no Git. Para abrir a galeria,
rode na raiz do projeto com npm e Python 3 instalados:

```sh
npm ci --prefix docs/3d
python3 -m http.server 8310 --bind 127.0.0.1 --directory docs
```

Abra [a galeria local](http://127.0.0.1:8310/3d/) em um navegador com WebGL 2.
Selecione uma miniatura para abrir a vista interativa. Arraste para girar, use a roda ou
a pinça para aproximar e arraste com o botão direito ou dois dedos para deslocar.
Desative **Piso** para olhar por baixo. **Restaurar câmera** interrompe o giro
e volta ao enquadramento inicial.
A galeria, Maré e o bestiário seguem o idioma do navegador. Use o menu de idioma para alternar entre inglês e português.

Abra o [Intervalo em perspectiva](http://127.0.0.1:8310/3d/#intervalo-perspectiva)
ou o [Kite horizontal](http://127.0.0.1:8310/3d/#kite-reflexo-horizontal).
**Sombras** alterna a projeção aproximada no piso da prévia 3D. Começa ligada no Intervalo e desligada no Kite.
A iluminação final é calculada pelo Sunflow. No Intervalo, experimente altura 5 e distância 21 para ver mais piso.
Por padrão, o comando do Intervalo preserva o formato vertical em 560 × 644. Para a resolução original, use `--size 1600x1840 --aa 4`.

Ajuste a altura sobre o piso, o campo de visão horizontal e a distância horizontal até o alvo.
Arraste com o botão esquerdo para orbitar ou ajuste **Giro horizontal** (ângulo do alvo até a câmera a partir de +X).
A inclinação positiva indica que a câmera olha para cima. O painel mostra as coordenadas da câmera e do alvo.
O quadro **Dados da câmera** acompanha os movimentos no canto superior esquerdo da imagem, inclusive em tela cheia.
Clique no título para recolher ou expandir os dados antes de tirar um print.
Arraste com o botão direito para mudar o alvo. **Guardar ângulo** salva uma posição por cena neste navegador.
Use **Recuperar ângulo** para comparar e **Copiar comando do Sunflow** para renderizar a vista
na raiz do projeto após `cargo build --release`. A prévia aproxima a luz, a textura e o reflexo.

Experimente [Stonehenge](http://127.0.0.1:8310/3d/#stonehenge), um estudo de 65 blocos de pedra
granulada sobre arenito. O [código EisenScript](docs/3d/data/stonehenge.es) é editável no navegador.
As luzes e os materiais do estúdio podem diferir das fotos originais.

**Atmosfera · Névoa** aproxima a cor das superfícies distantes da cor escolhida. Experimente 15%
no Kite ou 25% em Stonehenge. **Remover névoa** restaura o padrão de zero. O céu permanece igual.
As vistas salvas, o PNG e o comando copiado incluem a névoa. Por exemplo, 20% gera `--fog 0.01 '#eeeeee'`.
É um efeito de profundidade. Ele não simula fachos de luz ou dispersão entre objetos.

**Entrar em RV** aparece quando o navegador informa suporte a WebXR imersivo em contexto seguro.
Em óculos autônomos, abra a galeria hospedada em HTTPS no navegador dos próprios óculos.
Escolha a posição e a direção da câmera antes de entrar. O horizonte fica nivelado e os movimentos
da cabeça controlam a vista. Saia pelo menu dos óculos. Não há locomoção por controles.

Use **Salvar cena** para nomear uma vista de qualquer obra. Em **Minhas cenas**, clique na miniatura
para recuperar câmera, luzes, material, piso, enquadramento, opções do PNG e edições aplicadas.
Dá para renomear ou excluir cenas, ver ou copiar o JSON e baixar uma cena ou a lista toda em JSON.
A exportação omite miniaturas. Ainda não há importação. Limpar os dados do site apaga as cenas.
**Guardar ângulo** continua como atalho independente.

**Copiar comando do Sunflow** também mostra o comando completo abaixo do botão.
Escolha o formato pelo desenho em **Proporção**. A mudança mantém o campo de visão horizontal e muda o espaço acima e abaixo da cena.
**Material da escultura** começa em **Concreto** exceto em Stonehenge e exporta `--texture concrete`.
Use **Grão fino** para reproduzir `--texture .09 32`. O acabamento polido e a pedra granulada
usam as cores originais da escultura como seletores de material. Se mudar as cores no código,
ajuste os seletores `--material` no comando. A prévia é aproximada.
No modo de luz solar, ajuste a direção relativa à câmera e a elevação
do sol. **Guardar ângulo** também guarda essas opções, o material e a proporção.
Com luz solar, **Qualidade do render PNG** começa em 16 amostras de luz. Escolha **64 amostras · Menos ruído**
para suavizar sombras e luz indireta. Isso leva mais tempo e afeta apenas o PNG e o comando copiado.
Use **Qualidade da prévia** para ajustar o detalhe durante a navegação.

Em **Céu**, experimente Névoa, Grafite ou Noite. Escolha uma cor sólida ou defina as cores do topo
e da base de um degradê vertical. O fundo muda na prévia, no PNG e no comando copiado
(`--bg` e, opcionalmente, `--bg-bottom`). As luzes continuam iguais. O espelho pode refletir
a nova cor. **Padrão da cena** restaura o fundo original. As cenas salvas incluem os dois ajustes.

**Mesmas luzes da prévia** é o padrão com luz solar. A prévia, o PNG e o comando copiado
compartilham quatro luzes direcionais e uma ambiente. Ajuste cada cor separadamente.
O sol e a luz superior projetam sombras. O PNG usa traçado de raios e uma rebatida difusa
atenuada, por isso sombras e contraste ainda podem variar. O Intervalo também oferece **Suave** e **Contraste**.

Nas duas vistas com reflexo do Kite, escolha **Sol · Arenito** e **Mesmas luzes da prévia**
para obter concreto mais escuro, arenito mais claro e sombras mais definidas. **Suave** mantém
sombras mais difusas. Ao adaptar um comando antigo do Kite horizontal com luz solar, remova
`--ao .5`. Esse multiplicador reduz pela metade as amostras de luz solicitadas.

Em **Configurar piso**, escolha branco fosco ou o arenito dos tetraminós.
Ajuste a largura e a profundidade com o piso visível. As duas vistas com reflexo do Kite
começam em Estúdio com espelho infinito. Mover o sol ativa a luz solar e o arenito.
O comando copiado usa `--studio` para reproduzir a luz ambiente e a luz da câmera da prévia.
A oclusão local preserva os detalhes entre fileiras. O PNG calcula reflexos e sombras de
contato por traçado de raios, por isso eles podem diferir da prévia. Em comandos antigos
do Estúdio, troque `--linear --bg '#f9f9f9'` por `--studio --bg '#f2f2f2'` após recompilar.
O comando copiado leva o piso personalizado em `--floor` e `--floor-size`.

#### Editor de EisenScript

Use **Editar .es** e **Aplicar** no Intervalo, Stonehenge, Master Cube, Master Sphere,
Spiral Mandala, Spiral Forest, Binary Kite ou [Binary Kite · Structure Synth](http://127.0.0.1:8310/3d/#kite-ss).
Os dois Kites editáveis usam `--seed 2`. O Structure Synth inclui 8 mil cubos e 96 mil arestas de grade.
As outras cinco vistas do Kite usam geradores Rust sem arquivos EisenScript correspondentes.

O editor aceita `box`, `sphere` e `grid`. Cada grade acrescenta 12 arestas. Os limites são 50 mil
objetos no código, 110 mil peças visíveis, 256 KiB de código e cinco segundos para a geração.
Câmera, piso e céu ficam separados. Aplicar sem mudar o código preserva a vista.
Em caso de erro, a última prévia válida fica na tela. Use **Baixar .es** e salve o arquivo
com o nome sugerido na raiz do projeto antes de executar o comando copiado.
Nas cenas antigas, a galeria adapta os eixos originais e usa `--es-srgb` nas cores das caixas.
Para registrar um exemplo editável, coloque o `.es` de mesmo nome ao lado do `.cub` em
`docs/3d/data/` e execute `python3 tools/package-web.py` para atualizar a lista de códigos e o ZIP.

Só o piso original do Intervalo é incluído quando visível. Para cenas do Intervalo
editadas, o comando copiado usa `--interval-floor on` ou `--interval-floor off`. Funciona
tanto com o código colado do editor quanto com o arquivo baixado. O programa reconhece
apenas a linha final exata do piso exportado pelo editor. Para usar essa opção com uma
instalação antiga, recompile com `cargo build --release`.

O interpretador WebAssembly já acompanha a galeria. Para recompilá-lo e conferir a geometria:

```sh
rustup target add wasm32-unknown-unknown
sh tools/editor.sh
node --test docs/3d/editor.test.mjs
```

O Three.js carrega sob demanda e desenha as instâncias com iluminação simples.
Nas duas vistas geradas por EisenScript, a prévia do Binary Kite omite as 96 mil barras de contorno e mantém os 8 mil cubos.
O exportador aceita caixas e esferas. Por exemplo:

```sh
cargo run -- render "exemplos/Master Cube chaos-40.es" --preview3d -o cena.cub
```

Para regenerar a galeria, use `cargo build && sh tools/preview3d.sh` com o acervo
local em `scenes/` e os JPEGs gerados por `postbit/gerar.py` em `postbit/post/`.
O script reproduz as opções de câmera e semente do post. O terceiro campo de cada
obra em `docs/3d/gallery.js` indica o índice do piso, começando em zero, ou -1 sem piso.

## Os dois formatos

- **`.es` (EisenScript)** é o programa do Structure Synth: regras que chamam a si mesmas, cada uma movendo,
  girando, encolhendo e mudando a cor do que vem depois. O `sunflow-light` interpreta o script como o Structure Synth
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
cargo install --git https://github.com/rsiqueira/sunflow-light
```

Isso instala `sunflow-light` e mantém `cubos` como comando equivalente para scripts antigos. Para compilar a partir do clone: `cargo build --release` (o binário fica em
`target/release/sunflow-light`).

## Usar

```
sunflow-light render "exemplos/Master Cube chaos-40.es" -o master-cube.png
sunflow-light render "exemplos/Master Cube chaos-40.es" --az -55 --el 30 --zoom 1.4 --size 3840x2160
sunflow-light render cena.sc                        # cena exportada para o Sunflow
sunflow-light render cena.es --camera-from cena.sc  # script com a câmera de uma exportação antiga
sunflow-light render cena.es --quick                # prévia rápida
sunflow-light kite --seed 3 --twist 2               # gerador de "binary kite"
```

O `.es` não guarda câmera (ela ficava na tela do Structure Synth). Sem `--camera-from` ou `--eye/--look`, o
`sunflow-light` enquadra a cena sozinho; `--az`, `--el` e `--zoom` ajustam o ângulo. `sunflow-light` sem argumentos lista
todas as opções.

O `sunflow-light kite` gera uma grade de cubos pretos e brancos que se desfaz em tentáculos, inspirada no exemplo
BinaryKite do Structure Synth e na
[versão em Cinema 4D do smart-page.net](https://www.smart-page.net/blog/2010/06/25/the-binary-kite-even-more-cubes-with-py4d/).

### Binary Kite

| [Frontal · 16×16](docs/3d/data/kite-frontal.png) | [Nove fitas · 3×3](docs/3d/data/kite-3x3.png) | [Structure Synth · 10×10](docs/3d/data/kite-ss.png) |
| --- | --- | --- |
| ![Grade frontal e fitas curvas](docs/3d/data/kite-frontal.png) | ![Nove fitas saindo de um bloco](docs/3d/data/kite-3x3.png) | ![Cubos contornados em preto vistos de cima e de lado](docs/3d/data/kite-ss.png) |

As duas primeiras imagens usam o gerador Rust. A terceira vem de uma [adaptação](exemplos/novos/BinaryKite.es)
do exemplo `Examples/BinaryKite.es` do [Structure Synth 1.5.0](https://deb.debian.org/debian/pool/main/s/structure-synth/).
A [captura original](https://structuresynth.sourceforge.net/images/ss1.jpg) mostra a semente 2.
Estimei a câmera pelos cantos da grade, abri um pouco o campo de visão e ajustei o contraste das arestas.
A sequência de cubos pode variar entre versões do interpretador.

#### Binary Kite · Névoa

[![Um bloco de cubos pretos e brancos flutua sobre o arenito. As fitas curvas desaparecem na névoa clara à esquerda.](docs/3d/data/kite-nevoa.png)](docs/galeria.md#kite-nevoa)

[Explorar em 3D localmente](http://127.0.0.1:8310/3d/#kite-nevoa) · [Configuração do render](docs/galeria.md#kite-nevoa)

```sh
sh tools/demos.sh kite-nevoa
```

#### Reflexo

<a href="docs/3d/data/kite-reflexo.png"><img src="docs/3d/data/kite-reflexo.png" width="440" alt="Binary Kite com cem fitas curvas em preto e branco sobre um piso refletor"></a>

A vista vertical usa 100 fitas com 132 cubos cada. A escala diminui em progressão
geométrica até 4,5% do tamanho inicial. A [imagem de referência de Simon Chorley](https://www.flickr.com/photos/mylaboratory/2638460623/)
inspirou o ângulo da câmera e o reflexo difuso.

Em cenas com oclusão de ambiente, `--floor Z` coloca um piso horizontal na altura Z,
abaixo da câmera. O piso usa a cor de fundo, recebe sombra de oclusão e reflete a
cena com desfoque crescente conforme a distância. Use um fundo claro e posicione
o piso abaixo da estrutura. A prévia 3D mostra a geometria sem esse efeito.

Depois de `cargo build --release`, rode `sh tools/demos.sh kite-frontal kite-3x3 kite-ss kite-reflexo`
para gerar os PNGs em `renders/demos/`. Para atualizar as cenas interativas, use
`cargo build && PREVIEW3D=1 sh tools/demos.sh kite-frontal kite-3x3 kite-ss kite-reflexo`.

Para conferir a reprodução: `sunflow-light compare a.png b.png --diff d.png` mede a diferença entre duas imagens, e
`sunflow-light es-vs-sc x.es x.sc` compara os cubos gerados pelo script com os de uma exportação.

#### Textura na superfície

A textura `--texture charcoal` dá às superfícies pretas e cinza-escuras uma base
`#3c3c3c` com granulação de concreto. Ela seleciona tons neutros de `#000000` a
`#404040` nos materiais `amb-occ`, `diffuse` e `shiny`. As peças brancas continuam lisas.
Veja o [Kite horizontal](docs/galeria.md#kite-reflexo-horizontal).

Para vistas próximas, `--texture concrete` combina três escalas de ruído em eixos
inclinados e aplica grão mais suave nas peças claras. Veja o [detalhe do Kite](docs/galeria.md#kite-concrete).
Use `--material '#434343=grit:5'` para dar a um piso de cor `#434343` uma aparência de pedra
granulada. Com sol, pequenas variações na orientação da superfície também afetam a luz direta.
Aumentar a frequência reduz o tamanho dos grãos. Use `--material '#333333=diffuse'` para
um acabamento fosco. A [cena de tetraminós](docs/galeria.md#tetrominos) combina os dois materiais.

Use `--floor sandstone` ou `--floor default` para adicionar o piso de estúdio dos
tetraminós. É uma placa de arenito fosco de 360 × 238 unidades, com grão fino e
um leve tom sépia. A superfície fica em Z = 0. Use `--floor sandstone:-2` para
baixá-la duas unidades. Sem a opção, a cena mantém o piso original. A forma
numérica `--floor Z` continua criando o piso reflexivo no modo de oclusão de ambiente.
A opção `--floor-color '#c9c5c1'` clareia o arenito na [vista baixa do Kite](docs/galeria.md#kite-sandstone)
com saída linear. A cor padrão do material é `#575451`.

No [Binary Kite 3 × 3 com textura](docs/galeria.md#kite-3x3-textura), `--texture .38 72`
varia a cor das peças pretas e brancas. O fundo usa um degradê de `--bg` a `--bg-bottom`.
Para reproduzir a imagem, execute `sh tools/demos.sh kite-3x3-textura`.

#### Grão fotográfico

| [Dupla](docs/img/dupla.png) | [Ascensão](docs/img/ascensao.png) |
| --- | --- |
| ![Dois Binary Kites com grades 5×5 em planos diferentes](docs/img/dupla.png) | ![Binary Kite visto de baixo com fitas curvas](docs/img/ascensao.png) |

Estudos inspirados em duas composições de Syntopia no Flickr,
[a dupla](https://www.flickr.com/photos/syntopia/2060892830/) e
[a vista de baixo](https://www.flickr.com/photos/syntopia/2060113009/).
Para renderizar, use `sh tools/demos.sh dupla ascensao` após compilar em modo release.

`--grain 0.32` acrescenta grão monocromático à imagem final, mais visível nos meios-tons.
A intensidade vai de 0 (padrão) a 1. A distribuição é repetível e independente da
semente que define a geometria. Para comparar, retire `--grain` e seu valor.

#### Maré

[Ver o cardume](docs/3d/mare-school.jpg) · [Ver os tentáculos longos](docs/3d/mare-long.jpg)

Com o servidor da [galeria local](#explorar-em-3d) em execução, abra
[Maré](http://127.0.0.1:8310/3d/mare.html). A animação WebGL usa as 100 fitas da
cena Reflexo. Uma onda percorre cada fita da base à ponta. A câmera acompanha a
estrutura, enquanto as partículas em suspensão se deslocam ao redor dela.
Arraste para girar, use a roda ou a pinça para aproximar e pause para observar as curvas.

Em **Cardume**, o adulto nada com uma criatura de 218 elos por fita, outra com
grade de 5 × 5 e um filhote de 10 × 10 a 34% da escala do adulto. Selecione
**Original** ou **Tentáculos longos** para acompanhar uma delas de perto.
O controle **Superfície – Abismo** muda a iluminação e a névoa. Os raios de luz
são desenhados na textura de fundo ao mudar a profundidade.

**Ligar som** inicia a paisagem sonora em estéreo. A Web Audio API sintetiza
a correnteza, as bolhas e os chamados das criaturas no navegador. A água fica
mais abafada em profundidade, e o filhote responde quando passa perto.
O som começa desligado e acompanha a pausa da animação.
[Ouça uma amostra de 32 segundos em estéreo](docs/3d/mare.mp3).

#### O Abismo Algorítmico

[Explorar o bestiário em 3D](https://postbit.com/static/cubos/bestiario.html) · [Caderno de campo com as doze espécies](docs/bestiario.md)

| [Menger Medusa](https://postbit.com/static/cubos/bestiario.html#menger-medusa) | [Möbius Ray](https://postbit.com/static/cubos/bestiario.html#mobius-ray) | [Fibonacci Nautilus](https://postbit.com/static/cubos/bestiario.html#fibonacci-nautilus) |
| --- | --- | --- |
| ![Medusa com coroa perfurada](docs/img/bestiario/menger-medusa.jpg) | ![Arraia com asa quadriculada](docs/img/bestiario/mobius-ray.jpg) | ![Concha espiral de cubos](docs/img/bestiario/fibonacci-nautilus.jpg) |

O Binary Kite ganhou onze companheiros de mergulho. Cada um se move segundo uma regra
geométrica e tem um chamado próprio. Na galeria local, abra [bestiario.html](http://127.0.0.1:8310/3d/bestiario.html).

## Sol, vidro e desfoque

Além da oclusão de ambiente de 2010, o `sunflow-light` tem estes recursos para cenas novas:

- **Sol e céu** (`--sun AZ EL`): luz direta com sombra suave, céu azul e luz rebatida entre os cubos, no
  lugar da oclusão de ambiente. `AZ` é o ângulo do sol em relação à câmera (0 = atrás dela, 90 = à direita,
  180 = contraluz) e `EL` a altura. No `.sc`, a luz `sunsky` do Sunflow faz o mesmo.
- **Segunda luz** (`--fill AZ EL POWER DIAMETER`) adiciona uma fonte branca direcional a `--sun`.
  Os ângulos seguem a mesma convenção. O diâmetro angular em graus controla a suavidade da sombra.
- **Luz local** (`--point X Y Z P R`) acrescenta uma fonte branca a `--sun`. A intensidade
  cai com o quadrado da distância. P é a potência e R é o raio em unidades da cena.
  Use raio zero para sombra dura. Veja [Pedra preta](docs/galeria.md#charcoal).
- **Vidro e espelho** (`--material "#rrggbb=glass"`, `--material "#rrggbb=mirror"`): os objetos daquela
  cor viram vidro (que deixa passar a luz, tingida pela cor) ou espelho. No `.sc`, os shaders `glass` e
  `mirror`. Se a cor não existir na cena, o aviso lista as cores mais usadas.
- **Shiny Diffuse** (`--material "#ed925c=shiny:0.35"`) soma o reflexo à cor difusa.
  O coeficiente é de 0 a 1 (padrão 0,5). A reflexão fica mais forte em ângulos rasantes.
  Funciona com oclusão de ambiente ou sol e céu. Em arquivos `.sc`, use
  `shader { name esmalte type shiny diff 0.8 0.3 0.1 refl 0.35 }`. O campo `texture` do shader no arquivo ainda não é suportado.
- **Profundidade de campo** (`--dof 1`): a abertura da lente em % da distância de foco; o foco fica no que
  estiver no centro da imagem, ou em `--focus D`. No `.sc`, a câmera `thinlens`.

<table>
<tr>
<td><img src="docs/img/novo-cidade.jpg" alt="Cidade de cubos brancos com torres de vidro azul, sombras longas e desfoque de maquete"></td>
<td><img src="docs/img/novo-menger-tunel.jpg" alt="Dentro de uma esponja de Menger, paredes furadas iluminadas pelo sol e o céu azul ao fundo"></td>
</tr>
<tr>
<td><img src="docs/img/novo-menger.jpg" alt="Canto de uma esponja de Menger com furos de vários tamanhos, o fundo desfocado"></td>
<td><img src="docs/img/novo-kite-4k.jpg" alt="Parede de cubos pretos e brancos que se curva e se desfaz em tentáculos desfocados"></td>
</tr>
</table>

#### Vitrais

[![Placas e esferas de vidro projetam luz turquesa, âmbar e coral](docs/img/vitrais.png)](docs/galeria.md#vitrais)

A esfera maior funciona como lente. A placa coral atrás dela ocupa quase toda a
esfera quando vista desse ângulo. [Veja a cena](exemplos/novos/vitrais.es) e
[o comando de renderização](docs/galeria.md#vitrais).

#### Porcelana

| Porcelana fosca | Shiny Diffuse |
| --- | --- |
| ![Esferas foscas](docs/img/fosca.png) | ![Esferas esmaltadas sobre piso azul refletor](docs/img/porcelana.png) |

Para reproduzir a segunda imagem, use `sh tools/demos.sh porcelana` após compilar em modo release.
Para a primeira, retire as opções `--material` do mesmo comando.

[Receita da vista interna da esponja de Menger](docs/menger-tunel.md) com câmera, sol e cores do céu.

Os scripts de `exemplos/novos/` usam esses recursos, e `tools/demos.sh` tem as linhas de comando completas
(cidade: 16 mil cubos em 1,5 min; esponja de Menger: 160 mil cubos; kite: 410 mil cubos em 4K, 5 min num
notebook de 8 núcleos):

```
sunflow-light render exemplos/novos/cidade.es --az -40 --el 24 --zoom 1.8 \
  --sun 120 30 --material "#d4ecff=glass" --dof 2
sunflow-light render exemplos/novos/menger.es --eye 0.38 0.40 0.47 --look 1.0 0.58 0.42 --up 0 0 1 \
  --fov 72 --sun 160 25 --sun-size 1
sunflow-light kite --grid 32 --length 400 --size 3840x2160 --dof 1
```

## O que não está implementado

Luzes pontuais e de área declaradas em arquivos de cena, metal, texturas, fótons e cáusticas do Sunflow: shaders desconhecidos viram
difusos, com aviso. Do Structure Synth, `grid` vira arestas finas e `line` e `point` são ignorados. Scripts com escolhas
aleatórias feitos em versões antigas do Structure Synth podem gerar cubos diferentes, porque essas versões
usavam outro gerador aleatório.

## Créditos e licença

O interpretador de EisenScript (`src/es.rs`) é uma tradução para Rust do código do Structure Synth, de
Mikael Hvidtfeldt Christensen, distribuído sob GPL 3; `src/mt.rs` reproduz o MTRand de Richard J. Wagner, o
Mersenne Twister que o Structure Synth usa. O formato das cenas e a
renderização seguem o Sunflow, de Christopher Kulla. Este projeto é distribuído sob a [GPL 3](LICENSE).
