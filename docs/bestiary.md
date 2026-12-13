# The Algorithmic Abyss

**English** · [Português](bestiario.md)

[Explore the 3D bestiary](https://postbit.com/static/cubos/bestiario.html) · [Back to Maré](https://postbit.com/static/cubos/mare.html)

Select an image to open a creature. Drag to orbit, scroll or pinch to zoom,
and use the arrow keys to move through the catalog. Enable sound to hear each species’ call.

The automatic dive visits all twelve species in order of depth. It starts with the shell
of Fibonacci Nautilus at 65 m and ends inside Cantor Leviathan at 6,200 m.
The depths are fictional.

## Field guide

### 01 · [Binary Kite](https://postbit.com/static/cubos/bestiario.html#binary-kite)

**A hundred ribbons of cubes · 180 m**

[![Binary Kite](img/bestiario/binary-kite.jpg)](https://postbit.com/static/cubos/bestiario.html#binary-kite)

A wave travels along each of the hundred ribbons with a slight delay. The tips keep moving after the head changes direction.

### 02 · [Fibonacci Nautilus](https://postbit.com/static/cubos/bestiario.html#fibonacci-nautilus)

**Golden spiral · 65 m**

[![Fibonacci Nautilus](img/bestiario/fibonacci-nautilus.jpg)](https://postbit.com/static/cubos/bestiario.html#fibonacci-nautilus)

The shell radius grows by the golden ratio every quarter turn. Watch the chambers expand around the amber core.

### 03 · [Menger Medusa](https://postbit.com/static/cubos/bestiario.html#menger-medusa)

**Menger sponge · 760 m**

[![Menger Medusa](img/bestiario/menger-medusa.jpg)](https://postbit.com/static/cubos/bestiario.html#menger-medusa)

Two rounds of carving leave 400 cubes in the bell. A light pulses in the channels. From below, the jellyfish has windows where you might expect eyes.

### 04 · [Möbius Ray](https://postbit.com/static/cubos/bestiario.html#mobius-ray)

**Möbius strip · 320 m**

[![Möbius Ray](img/bestiario/mobius-ray.jpg)](https://postbit.com/static/cubos/bestiario.html#mobius-ray)

Follow the turquoise edge for two full turns. A half twist joins the sides of the wing, which folds and unfolds with every beat.

### 05 · [Hilbert Serpent](https://postbit.com/static/cubos/bestiario.html#hilbert-serpent)

**3D Hilbert curve · 1,450 m**

[![Hilbert Serpent](img/bestiario/hilbert-serpent.jpg)](https://postbit.com/static/cubos/bestiario.html#hilbert-serpent)

The golden point crosses an 8 × 8 × 8 grid without visiting the same position twice on a single pass. The body fades in its wake.

### 06 · [Voronoi Bloom](https://postbit.com/static/cubos/bestiario.html#voronoi-bloom)

**Voronoi cells · 110 m**

[![Voronoi Bloom](img/bestiario/voronoi-bloom.jpg)](https://postbit.com/static/cubos/bestiario.html#voronoi-bloom)

Each petal facet contains the points closest to one seed. Zoom in to see the flower open both rings of glass petals.

### 07 · [Cantor Leviathan](https://postbit.com/static/cubos/bestiario.html#cantor-leviathan)

**Cantor set · 6,200 m**

[![Cantor Leviathan](img/bestiario/cantor-leviathan.jpg)](https://postbit.com/static/cubos/bestiario.html#cantor-leviathan)

Each rib loses the middle third of its arcs three times in succession. Line up the camera with the spine and zoom into the tunnel.

### 08 · [Sierpinski Moth](https://postbit.com/static/cubos/bestiario.html#sierpinski-moth)

**Sierpinski triangle · 440 m**

[![Sierpinski Moth](img/bestiario/sierpinski-moth.jpg)](https://postbit.com/static/cubos/bestiario.html#sierpinski-moth)

Four generations of triangles form each wing lobe. A fold travels from root to tip like a ripple through a submerged sail.

### 09 · [Tesseract Jelly](https://postbit.com/static/cubos/bestiario.html#tesseract-jelly)

**Four-dimensional projection · 3,900 m**

[![Tesseract Jelly](img/bestiario/tesseract-jelly.jpg)](https://postbit.com/static/cubos/bestiario.html#tesseract-jelly)

Sixteen vertices and 32 edges rotate through a fourth dimension. The cubes trade places, carrying eight filaments with them.

### 10 · [L-System Hydra](https://postbit.com/static/cubos/bestiario.html#l-system-hydra)

**Recursive branching · 980 m**

[![L-System Hydra](img/bestiario/l-system-hydra.jpg)](https://postbit.com/static/cubos/bestiario.html#l-system-hydra)

Nine arms fork seven times. The angles shift with the current as 1,152 tips follow the branches that support them.

### 11 · [Mandelbulb Urchin](https://postbit.com/static/cubos/bestiario.html#mandelbulb-urchin)

**Power-eight Mandelbulb · 2,700 m**

[![Mandelbulb Urchin](img/bestiario/mandelbulb-urchin.jpg)](https://postbit.com/static/cubos/bestiario.html#mandelbulb-urchin)

Spines grow on a surface estimated by an escape test. A wave of retracting spines briefly reveals the violet shell.

### 12 · [Binary Choir](https://postbit.com/static/cubos/bestiario.html#binary-choir)

**Collective synchrony · 5,100 m**

[![Binary Choir](img/bestiario/binary-choir.jpg)](https://postbit.com/static/cubos/bestiario.html#binary-choir)

For a few seconds, the paths of 4,608 cubes align to trace the outline of a fish. Then the school disperses.

## How it works

The [species generator](3d/fauna/species.js) builds the models in Three.js.
Binary Kite reads 13,200 transformations exported from Sunflow Light.
The other creatures take shape directly in the browser. The [catalog](3d/fauna/catalog.js)
sets each profile, light color and call frequency. The [sound synthesizer](3d/mare-sound.js)
uses Web Audio. The [scene](3d/fauna/app.js) releases the previous model’s resources on each switch.

With Node.js and Python 3 installed, run these commands from the repository root.

```sh
npm ci --prefix docs/3d
node --test docs/3d/fauna/geometry.test.mjs
python3 -m http.server 8310 --directory docs
```

Open the [local bestiary](http://127.0.0.1:8310/3d/bestiario.html) in a WebGL 2 browser.
