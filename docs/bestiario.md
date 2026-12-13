# O Abismo Algorítmico

[English](bestiary.md) · **Português**

[Entrar no bestiário em 3D](https://postbit.com/static/cubos/bestiario.html) · [Voltar à Maré](https://postbit.com/static/cubos/mare.html)

Selecione uma imagem para abrir a criatura. Arraste para girar e use a roda
do mouse ou o gesto de pinça para aproximar. As setas do teclado avançam e
recuam no catálogo. Ligue o som para ouvir o chamado de cada espécie.

O mergulho automático mostra os doze encontros em ordem de profundidade.
Partimos da concha do Fibonacci Nautilus a 65 m e passamos por dentro do
Cantor Leviathan a 6.200 m. As profundidades fazem parte da ficção.

## Caderno de campo

### 01 · [Binary Kite](https://postbit.com/static/cubos/bestiario.html#binary-kite)

**Cem fitas de cubos · 180 m**

[![Binary Kite](img/bestiario/binary-kite.jpg)](https://postbit.com/static/cubos/bestiario.html#binary-kite)

Uma onda percorre cada uma das cem fitas com um pequeno atraso. As pontas continuam a se mover depois que a cabeça muda de direção.

### 02 · [Fibonacci Nautilus](https://postbit.com/static/cubos/bestiario.html#fibonacci-nautilus)

**Espiral áurea · 65 m**

[![Fibonacci Nautilus](img/bestiario/fibonacci-nautilus.jpg)](https://postbit.com/static/cubos/bestiario.html#fibonacci-nautilus)

A cada quarto de volta, o raio da concha é multiplicado pela razão áurea. Observe as câmaras se dilatarem em torno do núcleo âmbar.

### 03 · [Menger Medusa](https://postbit.com/static/cubos/bestiario.html#menger-medusa)

**Esponja de Menger · 760 m**

[![Menger Medusa](img/bestiario/menger-medusa.jpg)](https://postbit.com/static/cubos/bestiario.html#menger-medusa)

Duas etapas de recorte deixam 400 cubos na coroa. Uma luz pulsa nos canais. Vista de baixo, a medusa tem janelas onde se esperaria encontrar olhos.

### 04 · [Möbius Ray](https://postbit.com/static/cubos/bestiario.html#mobius-ray)

**Fita de Möbius · 320 m**

[![Möbius Ray](img/bestiario/mobius-ray.jpg)](https://postbit.com/static/cubos/bestiario.html#mobius-ray)

Siga a margem turquesa durante duas voltas. Uma meia torção une os lados da asa, que dobra e se desdobra a cada batida.

### 05 · [Hilbert Serpent](https://postbit.com/static/cubos/bestiario.html#hilbert-serpent)

**Curva de Hilbert em 3D · 1.450 m**

[![Hilbert Serpent](img/bestiario/hilbert-serpent.jpg)](https://postbit.com/static/cubos/bestiario.html#hilbert-serpent)

O ponto dourado atravessa uma grade de 8 × 8 × 8 sem visitar duas vezes a mesma posição durante a travessia. O corpo se desfaz no rastro da luz.

### 06 · [Voronoi Bloom](https://postbit.com/static/cubos/bestiario.html#voronoi-bloom)

**Células de Voronoi · 110 m**

[![Voronoi Bloom](img/bestiario/voronoi-bloom.jpg)](https://postbit.com/static/cubos/bestiario.html#voronoi-bloom)

Cada faceta da pétala reúne os pontos mais próximos de uma semente. Aproxime a câmera para ver a flor abrir as duas coroas de vidro.

### 07 · [Cantor Leviathan](https://postbit.com/static/cubos/bestiario.html#cantor-leviathan)

**Conjunto de Cantor · 6.200 m**

[![Cantor Leviathan](img/bestiario/cantor-leviathan.jpg)](https://postbit.com/static/cubos/bestiario.html#cantor-leviathan)

Em cada costela, o terço central de cada arco desaparece três vezes. Alinhe a câmera com a espinha e aproxime-se até entrar no túnel.

### 08 · [Sierpinski Moth](https://postbit.com/static/cubos/bestiario.html#sierpinski-moth)

**Triângulo de Sierpinski · 440 m**

[![Sierpinski Moth](img/bestiario/sierpinski-moth.jpg)](https://postbit.com/static/cubos/bestiario.html#sierpinski-moth)

Quatro gerações de triângulos desenham cada lobo das asas. A dobra viaja da raiz até as extremidades, como numa vela submersa.

### 09 · [Tesseract Jelly](https://postbit.com/static/cubos/bestiario.html#tesseract-jelly)

**Projeção em quatro dimensões · 3.900 m**

[![Tesseract Jelly](img/bestiario/tesseract-jelly.jpg)](https://postbit.com/static/cubos/bestiario.html#tesseract-jelly)

Dezesseis vértices e 32 arestas giram no plano de uma quarta dimensão. Os cubos trocam de lugar, levando consigo os oito filamentos.

### 10 · [L-System Hydra](https://postbit.com/static/cubos/bestiario.html#l-system-hydra)

**Ramificação recursiva · 980 m**

[![L-System Hydra](img/bestiario/l-system-hydra.jpg)](https://postbit.com/static/cubos/bestiario.html#l-system-hydra)

Nove braços se dividem sete vezes. Os ângulos variam com a corrente e as 1.152 pontas seguem o movimento dos ramos que as sustentam.

### 11 · [Mandelbulb Urchin](https://postbit.com/static/cubos/bestiario.html#mandelbulb-urchin)

**Mandelbulb de potência oito · 2.700 m**

[![Mandelbulb Urchin](img/bestiario/mandelbulb-urchin.jpg)](https://postbit.com/static/cubos/bestiario.html#mandelbulb-urchin)

Os espinhos nascem na superfície estimada por um teste de escape. Uma onda de retração revela por instantes a casca violeta.

### 12 · [Binary Choir](https://postbit.com/static/cubos/bestiario.html#binary-choir)

**Sincronia coletiva · 5.100 m**

[![Binary Choir](img/bestiario/binary-choir.jpg)](https://postbit.com/static/cubos/bestiario.html#binary-choir)

São 4.608 cubos. Durante alguns segundos os trajetos se alinham e aparece o contorno de um peixe. Logo depois, o cardume se dispersa.

## Como funciona

O [gerador das espécies](3d/fauna/species.js) cria os modelos em Three.js.
O Binary Kite lê as 13.200 transformações exportadas do Sunflow Light.
As demais criaturas são construídas diretamente no navegador. O [catálogo](3d/fauna/catalog.js)
define a ficha, a cor da luz e a frequência de cada chamado. A [síntese de áudio](3d/mare-sound.js)
usa Web Audio. A [cena](3d/fauna/app.js) libera os recursos do modelo anterior a cada troca.

Para rodar a partir da raiz do repositório, com Node.js e Python 3 instalados, execute

```sh
npm ci --prefix docs/3d
node --test docs/3d/fauna/geometry.test.mjs
python3 -m http.server 8310 --directory docs
```

Abra [o bestiário local](http://127.0.0.1:8310/3d/bestiario.html) em um navegador com WebGL 2.
