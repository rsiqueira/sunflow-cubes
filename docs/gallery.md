# Sunflow Light rendering gallery

**English** · [Português](galeria.md)

[Read the article on Postbit (Portuguese)](https://postbit.com/@rsiqueira/sunflow-light/)

With Git and Rust installed, set up the project once.

```sh
git clone https://github.com/rsiqueira/sunflow-light.git
cd sunflow-light
cargo build --release
```

Run each command from the repository root. The `.es` files contain Structure Synth rules.
A `.sc` file specifies objects, materials, lighting and camera. Some scenes use the Rust
`kite` generator directly. The [demo script](../tools/demos.sh) accepts the section names
below, so you can run a single scene with a command such as `sh tools/demos.sh observatorio`.

## caos-40

**Master Cube · Chaos 40** · [Source](../exemplos/Master%20Cube%20chaos-40.es)

<img src="img/master-cube-caos-40.jpg" width="480" alt="Master Cube · Chaos 40">

```sh
target/release/sunflow-light render "exemplos/Master Cube chaos-40.es" --size 1920x1080 \
  --eye -1.0436 5.41484 -1.30581 --look 5.10415 -11.7233 7.24862 \
  --up .17213 -.390217 -.90449 --fov 55.1814 -o renders/demos/caos-40.png
```

## intervalo

**Interval** · [Source](../exemplos/novos/intervalo.es)

Each row has 16 cubes and 15 gaps, each one cube wide. Repeating the pattern along all three axes gives the sculpture 4,096 cubes.

<img src="img/intervalo.jpg" width="480" alt="Golden cubes suspended in evenly spaced rows against a dark blue background">

```sh
target/release/sunflow-light render exemplos/novos/intervalo.es --eye 62 -116 46 --up 0 0 1 --look 0 0 0 --fov 23 \
  --bg '#31465b' --bg-bottom '#09121f' --sun -50 48 --sun-size 9 --exposure .44 \
  --light-samples 6 --bounces 1 --size 1600x1600 --aa 3 -o renders/demos/intervalo.png
```

## intervalo-branco

**Interval in white** · [Source](../exemplos/novos/intervalo-branco.es)

In this 6 × 6 × 6 version, each gap is still one cube wide. The 216 lightly textured white cubes cast soft shadows on the pale floor.

<img src="img/intervalo-branco.jpg" width="480" alt="White cubes suspended in six layers casting soft shadows on a pale floor">

```sh
target/release/sunflow-light render exemplos/novos/intervalo-branco.es --eye 24 -43 20 --up 0 0 1 --look 0 0 -0.8 --fov 24 \
  --sun -33 56 --sun-size 34 --sun-power 2.5 --zenith '#ffffff' --horizon '#ffffff' \
  --ground '#bcbcbc' --sun-color '#ffffff' --exposure .44 --texture .09 32 \
  --bounces 1 --light-samples 16 --size 1600x1600 --aa 4 -o renders/demos/intervalo-branco.png
```

## intervalo-perspectiva

**Interval in white · Looking up** · [Source](../exemplos/novos/intervalo-branco.es) · [Explore in 3D](http://127.0.0.1:8310/3d/#intervalo-perspectiva)

The camera sits near a corner, just above the floor and below the first layer. Moving in close exaggerates the apparent size difference between the cubes. A 78° field of view keeps the entire sculpture in frame.

Only the background changes between images, from neutral gray on the left to blue-gray on the right.

<a href="img/intervalo-perspectiva.png"><img src="img/intervalo-perspectiva.png" width="360" alt="Rows of white cubes seen from below against a gray background"></a> <a href="img/intervalo-perspectiva-azul.png"><img src="img/intervalo-perspectiva-azul.png" width="360" alt="Rows of white cubes seen from below against a blue-gray background"></a>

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

**Interval in white · Concrete** · [Open 3200 × 3680 PNG](img/intervalo-concrete.png)

Close view with the camera 0.69 units above the floor and a 78° horizontal field of view. The `--texture concrete` finish adds subtle grain to the white faces.

<img src="img/intervalo-concrete.png" width="400" alt="Looking up between the white concrete cubes of Interval.">

```sh
sh tools/demos.sh intervalo-concrete
```

## intervalo-noturno

**Interval in white · Night preview** · [Source](../exemplos/novos/intervalo-visitantes.es)

This 560 × 644 preview uses the same camera as [Looking up](#intervalo-perspectiva). Each cube is 3 m wide, with 3 m gaps. The sculpture spans 33 m along each axis and the person on the right stands about 1.76 m tall. The lower sample count makes shadows grainier.

<img src="img/intervalo-noturno.png" width="560" alt="A lone silhouette on the right looks up at the white cubes suspended above the pale floor">

```sh
target/release/sunflow-light render exemplos/novos/intervalo-visitantes.es --eye 8.1 -9.5 -5.64 --up 0 0 1 --look 0 0 2 --fov 78 \
  --bg '#010101' --bg-bottom '#6d6d6d' --sun -62 38 --sun-size 13 --sun-power 3.3 --fill 180 74 1.8 3 \
  --zenith '#ffffff' --horizon '#ffffff' --ground '#222222' --sun-color '#ffffff' \
  --exposure .28 --texture .09 32 --bounces 1 \
  --size 560x644 --aa 2 --light-samples 9 -o renders/demos/intervalo-noturno.png
```

## menger-tunel

**Inside the Menger sponge** · [Source](../exemplos/novos/menger.es)

<img src="img/novo-menger-tunel.jpg" width="480" alt="Inside the Menger sponge">

```sh
target/release/sunflow-light render exemplos/novos/menger.es --eye 0.38 0.40 0.47 --look 1.0 0.58 0.42 --up 0 0 1 \
  --fov 72 --sun 160 25 --sun-size 1 --light-samples 12 --bounces 2 -o renders/demos/menger-tunel.png
```

## cidade

**City** · [Source](../exemplos/novos/cidade.es)

<img src="img/novo-cidade.jpg" width="480" alt="City">

```sh
target/release/sunflow-light render exemplos/novos/cidade.es --az -40 --el 24 --zoom 1.8 \
  --sun 120 30 --material "#d4ecff=glass" --dof 2 --bounces 1 --light-samples 8 -o renders/demos/cidade.png
```

## menger

**Menger sponge exterior** · [Source](../exemplos/novos/menger.es)

<img src="img/novo-menger.jpg" width="480" alt="Menger sponge exterior">

```sh
target/release/sunflow-light render exemplos/novos/menger.es --eye 2.4 -1.6 2.1 --look 0.5 0.5 0.5 --up 0 0 1 --fov 30 \
  --sun 120 30 --sun-size 1 --dof 1 --light-samples 8 --bounces 1 -o renders/demos/menger.png
```

## fosca

**Matte porcelain** · [Source](../exemplos/novos/porcelana.es)

<img src="img/fosca.png" width="480" alt="Matte porcelain">

```sh
target/release/sunflow-light render exemplos/novos/porcelana.es --eye 1 -8.6 3.6 --look .5 .5 .8 --up 0 0 1 \
  --fov 41 --sun 125 35 --sun-size 7 --light-samples 8 --bounces 1 --size 1280x720 -o renders/demos/fosca.png
```

## porcelana

**Shiny Diffuse** · [Source](../exemplos/novos/porcelana.es)

<img src="img/porcelana.png" width="480" alt="Shiny Diffuse">

```sh
target/release/sunflow-light render exemplos/novos/porcelana.es --eye 1 -8.6 3.6 --look .5 .5 .8 --up 0 0 1 \
  --fov 41 --sun 125 35 --sun-size 7 --light-samples 8 --bounces 1 --size 1280x720 \
  --material '#405467=shiny:0.7' --material '#ed925c=shiny:0.35' \
  --material '#8bc6bd=shiny:0.42' --material '#ece5d1=shiny:0.25' -o renders/demos/porcelana.png
```

## observatorio

**Observatory** · [Source](../exemplos/novos/observatorio.sc)

<img src="img/observatorio.png" width="480" alt="Observatory">

```sh
target/release/sunflow-light render exemplos/novos/observatorio.sc -o renders/demos/observatorio.png
```

## vitrais

**Stained glass** · [Source](../exemplos/novos/vitrais.es)

<img src="img/vitrais.png" width="600" alt="Light passes through colored glass panels and a sphere magnifies the coral panel.">

The color before `=glass` selects the objects and tints the transmitted light.
The number after `glass:` is the refractive index. Change just the largest sphere’s
index from `1.52` to `1.0` and watch how the panels appear through it.
The renderer computes refraction and Fresnel reflections. For shadows, it estimates
transmission along straight rays, without focusing light into caustics.

```sh
target/release/sunflow-light render exemplos/novos/vitrais.es --eye 4 -10 5 --look .36 .55 1.83 --up 0 0 1 --fov 46 \
  --material '#41c5d9=glass:1.51' --material '#ffc34e=glass:1.51' \
  --material '#ff7151=glass:1.51' --material '#f4fcff=glass:1.52' \
  --sun 135 34 --sun-size 7 --sun-power 2.7 --exposure .42 --zenith '#154381' --horizon '#adc4da' \
  --bounces 1 --aa 6 --light-samples 9 --size 1920x1200 -o renders/demos/vitrais.png
```

## kite-4k

**Depth of field** · [Source](../src/kite.rs)

<img src="img/novo-kite-4k.jpg" width="480" alt="Depth of field">

```sh
target/release/sunflow-light kite --grid 32 --length 400 --size 3840x2160 --dof 1 -o renders/demos/kite-4k.png
```

## dupla

**Pair** · [Source](../exemplos/novos/dupla.es)

<img src="img/dupla.png" width="480" alt="Pair">

```sh
target/release/sunflow-light render exemplos/novos/dupla.es --eye -32 .5 .5 --look 0 .5 .5 --up 0 0 1 \
  --fov 41 --size 1920x1440 --seed 14 --bg '#999999' --linear --grain .32 --ao .5 -o renders/demos/dupla.png
```

## ascensao

**Ascent** · [Source](../exemplos/novos/ascensao.es)

<img src="img/ascensao.png" width="480" alt="Ascent">

```sh
target/release/sunflow-light render exemplos/novos/ascensao.es --eye -32 .5 .5 --look 0 .5 .5 --up 0 0 1 \
  --fov 49 --size 1600x1520 --seed 28 --bg '#bbbbbb' --linear --grain .38 --ao .5 -o renders/demos/ascensao.png
```

## kite-3x3-textura

[Full resolution](img/kite-3x3-textura.png) · [Compare with the original](3d/data/kite-3x3.png)

<img src="img/kite-3x3-textura.png" width="720" alt="Nine ribbons of stone-textured cubes against a blue gradient">

The [Rust generator](../src/kite.rs) keeps the same seed, nine ribbons and framing as the original 3 × 3.
Side lighting separates the faces. The base stays in focus and the distant tips soften slightly.

```sh
target/release/sunflow-light kite --grid 3 --seed 6 --length 32 --twist 15 --freq-across .29 \
  --freq-along .055 --end-scale .16 --ramp 3 --eye -10 -8 6 --look 5 1 .5 --fov 49 \
  --texture .38 72 --bg '#94bdcb' --bg-bottom '#102c40' --sun -46 44 --sun-size 28 \
  --sun-power 2.25 --zenith '#a4bdd5' --exposure .54 --dof .43 --focus 14 \
  --size 2400x1600 --aa 5 --light-samples 9 --bounces 1 \
  -o renders/demos/kite-3x3-textura.png
```

In `--texture .38 72`, the first number sets intensity from 0 to 1. The second sets the noise
frequency per scene unit. Increase it for a finer grain. The pattern varies in three dimensions
and modulates the diffuse color before lighting. The geometry stays smooth.

The backdrop fades from `--bg` at the top to `--bg-bottom` at the bottom. These colors leave sky
lighting unchanged. Omit `--dof .43` to keep the tips as sharp as the front.

## kite-reflexo

**Reflection** · [Source](../src/kite.rs)

<img src="3d/data/kite-reflexo.png" width="480" alt="Reflection">

```sh
target/release/sunflow-light kite --grid 10 --length 132 --seed 70 --cube .99 --white .46 \
  --end-scale .045 --ramp 1 --twist 7.5 --freq-along .081 --freq-across .155 \
  --eye -13.076 29.544 29.691 --look 12.076 9.664 5.771 --up .41756 -.43293 .79889 \
  --fov 48 --floor -9 --linear --bg '#f9f9f9' --size 1280x1920 --aa 6 --ao .75 -o renders/demos/kite-reflexo.png
```

## kite-reflexo-horizontal

**Reflection · Landscape view** · [Source](../src/kite.rs)

The camera looks up from just above the floor. This 16:9 preview keeps all 13,200 cubes from the portrait view and reduces their edge length to leave small gaps between them.

The `charcoal` preset adds grain to the dark pieces. With the local gallery server running, [try different camera angles](http://127.0.0.1:8310/3d/#kite-reflexo-horizontal).

<img src="3d/data/kite-reflexo-horizontal.png" width="768" alt="Black and white ribbons of cubes trail from a block on the right, reflected softly on the floor.">

```sh
target/release/sunflow-light kite --grid 10 --length 132 --seed 70 --cube .89 --white .46 \
  --end-scale .045 --ramp 1 --twist 7.5 --freq-along .081 --freq-across .155 \
  --eye -10 22 -5.35 --look 16 12 2.8 --up 0 0 1 --fov 104 \
  --floor -5.95 --texture charcoal --linear --bg '#f9f9f9' --size 768x432 --aa 3 --ao .5 -o renders/demos/kite-reflexo-horizontal.png
```

## charcoal

**Black stone** · [Source](../exemplos/novos/charcoal.sc)

A local light creates a glow behind the cube. The `charcoal` preset adds grain to the faces and leaves the floor smooth.

<img src="img/charcoal.png" width="672" alt="Black stone cube lit from above with a shadow stretching to the left">

```sh
target/release/sunflow-light render exemplos/novos/charcoal.sc --texture charcoal --sun 137 46 --sun-size 10 --sun-power 1.45 \
  --fill 65 12 .59 10 --sun-color '#ffffff' --point 58 94 21 2350 2 \
  --zenith '#949494' --horizon '#555555' --ground '#303030' \
  --exposure .54 --bounces 1 --light-samples 4 --aa 3 -o renders/demos/charcoal.png
```

[Compare the more frontal fill light](img/charcoal-fill.png). Replace `--fill 65 12 .59 10` with `--fill 3 12 .59 26` to reveal grain on the left face at the same power.

## charcoal-grit

**Black stone · Textured floor** · [Source](../exemplos/novos/charcoal.sc)

The `grit` material gives the floor a fine grain under the same light as the [front fill version](img/charcoal-fill.png).

<img src="img/charcoal-grit.png" alt="Black stone cube on a grainy dark floor with light in the background.">

```sh
sh tools/demos.sh charcoal-grit
```

## tetrominos

**Stone tetrominoes** · [Source](../exemplos/novos/tetrominos.es)

A T on the left and an L on the right frame a single Z at the back. An S lies flat in the foreground. All four pieces rest on the sandstone floor created with `--floor sandstone`.

<img src="img/tetrominos.png" alt="Four dark stone tetrominoes in a diamond arrangement on a grainy, pale sepia floor.">

```sh
sh tools/demos.sh tetrominos
```

[Relief wall](img/tetrominos-wall.png) · [Plaster wall](img/tetrominos-plaster.png) · [Generator](../tools/tetromino-wall.py)

On the relief wall, 84 tetrominoes fill a 28 × 12 grid. The pale stones vary in depth and have narrow joints. Both versions keep the original floor, camera and lighting.

<img src="img/tetrominos-wall.png" alt="Four dark stone pieces in front of a wall of interlocking pale tetrominoes in relief.">

```sh
sh tools/demos.sh tetrominos-wall tetrominos-plaster
```

## kite-concrete

**Concrete · Detail** · [Source](../src/kite.rs)

Detail of the [close-up view](#kite-angulo) with `--texture concrete`. The image shows a 512 × 384 region at the scale of the 4K render.

[View the texture from another angle](img/kite-alto-detalhe.png)

<img src="img/kite-concrete.png" alt="Fine grain on dark faces and a subtler texture on white faces.">

```sh
sh tools/demos.sh kite-concrete
```

## kite-angulo

**Reflection · Close up** · [Source](../src/kite.rs)

The camera sits 2.98 units above the floor and 23.5 units from the target in the horizontal plane. The horizontal field of view is 104°.

<img src="img/kite-angulo.png" width="768" alt="The entire block seen from below, with its upper corner in view and ribbons of cubes extending to the left">

```sh
target/release/sunflow-light kite --grid 10 --length 132 --seed 70 --cube .89 --white .46 \
  --end-scale .045 --ramp 1 --twist 7.5 --freq-along .081 --freq-across .155 \
  --eye -5.9336217 20.4360084 -2.97 --look 15.550964 10.914319 6.3 --up 0 0 1 --fov 104 \
  --floor -5.95 --texture charcoal --linear --bg '#f9f9f9' --size 768x432 --aa 3 --ao .5 -o renders/demos/kite-angulo.png
```

[Open the 4K PNG](img/kite-angulo-4k.png) (3840 × 2160). To render the same framing with 25 samples per pixel, run

```sh
sh tools/demos.sh kite-angulo-4k
```

## kite-alto

**Reflection · High angle** · [Preview](img/kite-alto.png) · [Open 4K PNG](img/kite-alto-4k.png)

The camera sits 16.74 units above the floor, at a horizontal distance of 20.74 from the target, with an 87° horizontal field of view.

<img src="img/kite-alto.png" width="768" alt="Black and white ribbons of cubes from above, with the block in the foreground on the right.">

```sh
sh tools/demos.sh kite-alto
sh tools/demos.sh kite-alto-4k
```

## kite-curva

**Reflection · At the bend** · [Concrete 4K](img/kite-curva-concrete-4k.png) · [Concrete](img/kite-curva-concrete.png) · [Charcoal](img/kite-curva-charcoal.png)

The camera follows the ribbons up close with a 104° horizontal field of view and a pitch of −8.22°. Compare the fine grain of `concrete` with the larger patches of `charcoal` on the foreground cubes.

<img src="img/kite-curva-concrete.png" width="768" alt="Rows of black and white cubes curve upward and taper into the distance.">

```sh
sh tools/demos.sh kite-curva-charcoal kite-curva-concrete
sh tools/demos.sh kite-curva-concrete-4k
```

## kite-nevoa

**Binary Kite · Fog** · [PNG · 768 × 432](3d/data/kite-nevoa.png) · [Explore in 3D locally](http://127.0.0.1:8310/3d/#kite-nevoa)

The 13,200 concrete cubes cast a shadow on sandstone. The low camera and 104° horizontal field of view keep the nearest corner sharp as the distant ribbons fade.

<img src="3d/data/kite-nevoa.png" width="768" alt="A block of black and white cubes hovers over sandstone. The curling ribbons fade into pale fog on the left.">

The gallery opens with **Atmosphere · Fog** at 27%, equivalent to `--fog 0.018225 '#eeeeee'`.
The demo writes `renders/demos/kite-nevoa.png`.

```sh
sh tools/demos.sh kite-nevoa
```

## kite-sandstone

**Kite over sandstone** · [Open 4K PNG](img/kite-sandstone-4k.png)

The camera sits 0.36 units above the floor with a 78° horizontal field of view. The sandstone from the [tetromino scene](#tetrominos) uses a lighter tint with `--floor-color '#c9c5c1'` to preserve the sepia tone in linear output.

<img src="img/kite-sandstone.png" width="768" alt="Kite suspended above a sandstone floor with the undersides of the cubes visible.">

```sh
sh tools/demos.sh kite-sandstone kite-sandstone-4k
```

## kite-interior

**Between the ribbons** · [Source](../src/kite.rs)

The camera sits 11.05 units above the floor, at a horizontal distance of 0.42 from its target. The field of view is 104°.

<img src="img/kite-interior.png" width="768" alt="Black and white ribbons seen from within, with large cubes on the right.">

```sh
target/release/sunflow-light kite --grid 10 --length 132 --seed 70 --cube .89 --white .46 \
  --end-scale .045 --ramp 1 --twist 7.5 --freq-along .081 --freq-across .155 \
  --eye 14.807 11.798 5.1 --look 15.1911369 11.6281799 5.2033287 --up 0 0 1 --fov 104 \
  --floor -5.95 --texture charcoal --linear --bg '#f9f9f9' --size 768x432 --aa 3 --ao .75 -o renders/demos/kite-interior.png
```

## kite-interior-srgb

**Between the ribbons · sRGB** · [Source](../src/kite.rs)

The same camera with sRGB output to reveal detail in the shadows.

<img src="img/kite-interior-srgb.png" width="768" alt="Black and white ribbons seen from within, with large cubes on the right.">

```sh
target/release/sunflow-light kite --grid 10 --length 132 --seed 70 --cube .89 --white .46 \
  --end-scale .045 --ramp 1 --twist 7.5 --freq-along .081 --freq-across .155 \
  --eye 14.807 11.798 5.1 --look 15.1911369 11.6281799 5.2033287 --up 0 0 1 --fov 104 \
  --floor -5.95 --texture charcoal --bg '#f2f2f2' --size 768x432 --aa 3 --ao .75 -o renders/demos/kite-interior-srgb.png
```
