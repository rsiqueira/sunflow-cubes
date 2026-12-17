# Sunflow Light

**English** · [Português](README.pt-BR.md)

[Rendering showcase and project notes on Postbit (Portuguese)](https://postbit.com/@rsiqueira/sunflow-light/) · [Scene files and commands](docs/gallery.md)

Sunflow Light is an independent Rust implementation of a subset of [Sunflow](https://sunflow.sourceforge.net/).
It renders [Structure Synth](https://structuresynth.sourceforge.net/) scripts and Sunflow scenes without Java.
I wrote it in 2026 to revisit compositions I made with both tools in 2010.
See the results in [Cubes from 2010, rendered again](https://postbit.com/@rsiqueira/cubos-de-2010/) (in Portuguese).

<table>
<tr>
<td><img src="docs/img/master-cube-caos-40.jpg" alt="Orange cube surrounded by smaller rotated ivory cubes"></td>
<td><img src="docs/img/master-cube-caos-95.jpg" alt="Irregular cloud of cubes around an orange cube"></td>
<td><img src="docs/img/master-sphere.jpg" alt="Orange sphere on a carpet of smaller spheres"></td>
</tr>
<tr>
<td><img src="docs/img/spiral-over-plane.jpg" alt="Pale slats winding into a shell"></td>
<td><img src="docs/img/spiral-forest.jpg" alt="Spiral of pink blocks covered in tiny pine trees"></td>
<td><img src="docs/img/spiral-mandala.jpg" alt="Mandala of interwoven colored slats"></td>
</tr>
<tr>
<td><img src="docs/img/caixa-na-caixa.jpg" alt="Nested orange cube frames"></td>
<td><img src="docs/img/tentacular.jpg" alt="Green and pink tentacles radiating from a common center"></td>
<td><img src="docs/img/binary-kite.jpg" alt="Wall of black and white cubes unraveling into ribbons"></td>
</tr>
</table>

The renderer supports boxes, spheres, triangles, ambient occlusion (the `amb-occ` shader),
a pinhole camera, Mitchell filtering and sRGB output. For new scenes, it also supports
sun and sky lighting, glass, mirrors and [depth of field](#sun-glass-and-depth-of-field).
Compared with the original 2010 Sunflow PNGs, the new renders differ by about
2 levels out of 255 per pixel on average, consistent with ambient occlusion noise.

## Sunflow in the browser

[Download the static studio](docs/sunflow-light-web.zip). Unzip and upload the contents
of the folder containing `index.html`, preserving the paths. The studio works in a
subdirectory. Use HTTP or HTTPS with JavaScript modules, Web Workers, WebGL 2 and
WebAssembly enabled. Opening the HTML directly from the filesystem may block modules.
Visitors need only their browser. No terminal or rendering server is required.

- **Preview quality** has five levels from Fast to Super detailed. Detailed is the default.
  The browser remembers the setting. Higher levels increase resolution and shadow detail,
  with ambient occlusion on compatible GPUs. This slider only affects navigation.
- **Render PNG** runs Rust in the browser for all 13 examples. Try 256 × 256 for a square
  icon or 3840 × 2160 for a 16:9 image. Larger renders start with a coarse pass, then
  refine tiles from the center out. Click the image to inspect individual pixels.
  **Cancel** keeps the partial view until you return to 3D. Use **Download PNG** before closing.
- Keep the tab open. Large images can take minutes and use considerable memory. The scene
  is processed locally. Preview shadows and wireframe are display controls. The render
  uses scene lighting and materials to calculate shading and shadows.

To rebuild the package after changing the code, use these commands from the project root.
The ZIP includes both WebAssembly modules, Three.js, the scenes and engine sources.

```sh
npm ci --prefix docs/3d
rustup target add wasm32-unknown-unknown
sh tools/editor.sh
sh tools/web-render.sh
node --test docs/3d/*.test.mjs
python3 tools/package-web.py
```

## Explore in 3D

The local gallery includes Master Cube · Chaos 40, Master Sphere, Spiral Mandala, Spiral Forest,
Interval, Stonehenge and seven views of Binary Kite. The repository includes both the images and the compressed scenes.
With npm and Python 3 installed, run these commands from the repository root.

```sh
npm ci --prefix docs/3d
python3 -m http.server 8310 --bind 127.0.0.1 --directory docs
```

Open the [local gallery](http://127.0.0.1:8310/3d/) in a WebGL 2 browser.
Select a thumbnail to open its interactive view. Drag to orbit, scroll or pinch to zoom,
and drag with the right mouse button or two fingers to pan. Turn off **Floor** to look
underneath. **Reset camera** stops the rotation and restores the original framing.
The gallery, Maré and the bestiary follow your browser language. Use the language menu to switch between English and Portuguese.

Open [Interval looking up](http://127.0.0.1:8310/3d/#intervalo-perspectiva)
or the [landscape Kite](http://127.0.0.1:8310/3d/#kite-reflexo-horizontal).
**Shadows** toggles approximate floor shadows in the 3D preview. It starts on for Interval and off for Kite.
Sunflow calculates the final lighting. In Interval, try height 5 and distance 21 to see more of the floor.
By default, the Interval command keeps the portrait framing at 560 × 644. For the original resolution, use `--size 1600x1840 --aa 4`.

Adjust the height above the floor, horizontal field of view and horizontal distance to the target.
Left-drag to orbit or adjust **Azimuth** (the angle from +X to the camera around the target).
Positive pitch means the camera looks up. The panel shows both eye and target coordinates.
**Camera settings** in the upper left of the image updates as you move, including in full screen.
Click the heading to hide or show the values before taking a screenshot.
Right-drag to move the target. **Save angle** stores one view per scene in this browser.
Use **Recall angle** to compare views and **Copy Sunflow command** to render the current view
from the project root after `cargo build --release`. The preview approximates lighting, texture and reflection.

Try [Stonehenge](http://127.0.0.1:8310/3d/#stonehenge), a study of 65 granular stone blocks
on sandstone. The [EisenScript source](docs/3d/data/stonehenge.es) is editable in the browser.
The studio lighting and materials can differ from the original photos.

**Atmosphere · Fog** blends distant surfaces toward the chosen color. Try 15% on a Kite
or 25% on Stonehenge. **Clear fog** restores the default of zero. The sky stays unchanged.
Saved views, PNGs and copied commands include fog. For example, 20% gives `--fog 0.01 '#eeeeee'`.
This is a depth effect. It does not simulate light shafts or scattering between objects.

**Enter VR** appears when the browser reports immersive WebXR support in a secure context.
For a standalone headset, open the hosted gallery over HTTPS on the headset itself.
Choose your camera position and direction first. The horizon stays level and the headset
controls the view. Exit through the headset menu. This mode has no controller navigation.

Use **Save scene** to name a view of any work. In **My scenes**, click a thumbnail to restore
the camera, lights, material, floor, framing, PNG settings and applied edits. Rename or delete
entries, inspect or copy their JSON, or download one scene or the whole list as JSON.
Exports omit thumbnails. There is no import yet. Clearing site data removes saved scenes.
**Save angle** remains a separate shortcut.

**Copy Sunflow command** also displays the full command below the button.
Choose a frame by its shape under **Aspect ratio**. Changing it preserves horizontal field of view and changes how much fits above and below the scene.
**Sculpture material** defaults to **Concrete** except in Stonehenge and exports `--texture concrete`.
Use **Fine grain** to reproduce `--texture .09 32`. Polished and granular stone finishes
use the original sculpture colors as material selectors. If you change the colors in the code,
update the `--material` selectors in the command. The preview is approximate.
In sunlight mode, adjust the sun azimuth relative to the camera
and its elevation. **Save angle** also stores those settings, material and aspect ratio.
With sunlight, **PNG render quality** defaults to 16 light samples. Choose **64 samples · Lower noise**
for smoother shadows and indirect light. This takes longer and affects only the PNG and copied command.
Use **Preview quality** for interactive detail.

Under **Sky**, try Mist, Graphite or Night. Choose a solid color or set the top and bottom
of a vertical gradient. The background updates in the preview, PNG and copied command
(`--bg` and optionally `--bg-bottom`). Light settings stay the same. The mirror can reflect
the new color. **Scene default** restores the original background. Saved scenes include both settings.

**Match preview lights** is the sunlight default. The preview, PNG and copied command
share four directional lights and ambient light. Set each color independently. The sun
and overhead light cast shadows. The PNG uses ray tracing and one diffuse bounce at reduced
strength, so shadows and contrast can still differ. Interval also offers **Soft** and **Contrast**.

For both Kite reflection views, choose **Sun · Sandstone** and **Match preview lights**
for darker concrete, lighter sandstone and more defined shadows. **Soft** keeps wider shadows.
When adapting an older landscape Kite command, remove `--ao .5` in sunlight mode.
That multiplier halves the requested light samples.

In **Floor settings**, choose matte white or the sandstone used for the tetrominoes.
Adjust width and depth with the floor visible. Both reflection views of Kite start in Studio
with an infinite mirror. Moving the sun switches to sunlight and sandstone.
The copied command uses `--studio` for the same ambient and camera lights as the preview.
Local occlusion preserves detail between rows. The PNG traces reflections and contact
shadows, so these may differ from the interactive view. For older Studio commands,
replace `--linear --bg '#f9f9f9'` with `--studio --bg '#f2f2f2'` after rebuilding.
The copied command carries custom floors through `--floor` and `--floor-size`.

#### EisenScript editor

Choose **Edit .es** and **Apply** on Interval, Stonehenge, Master Cube, Master Sphere,
Spiral Mandala, Spiral Forest, Binary Kite or [Binary Kite · Structure Synth](http://127.0.0.1:8310/3d/#kite-ss).
The two editable Kites use `--seed 2`. Structure Synth includes 8,000 cubes and 96,000 grid edges.
The other five Kite views use Rust generators without corresponding EisenScript files.

The editor accepts `box`, `sphere` and `grid`. Each grid adds 12 edges. Limits are 50,000 source
objects, 110,000 visible parts, 256 KiB of source and five seconds for generation.
Camera, floor and sky are separate. Applying unchanged code preserves the view.
On error, the last valid preview stays on screen. Use **Download .es** and save the file
under its suggested name in the project root before running the copied command.
For older scenes the gallery adapts the original axes and uses `--es-srgb` for box colors.
To register an editable example, place its matching `.es` next to the `.cub` in
`docs/3d/data/` and run `python3 tools/package-web.py` to rebuild the script list and ZIP.

Only the original Interval floor is included when visible. For edited Interval scenes the copied
command uses `--interval-floor on` or `--interval-floor off`. This works both with the
script pasted from the editor and with the standalone download. It recognizes only
the exact final floor line exported by the editor. Rebuild older binaries with
`cargo build --release` before using this option.

The gallery includes the WebAssembly interpreter. To rebuild it and verify the geometry:

```sh
rustup target add wasm32-unknown-unknown
sh tools/editor.sh
node --test docs/3d/editor.test.mjs
```

Three.js loads on demand and draws instanced geometry with simple lighting.
For the two EisenScript views of Binary Kite, the preview keeps all 8,000 cubes
and skips the 96,000 bars that outline them. The exporter handles boxes and spheres.
Try exporting a scene with this command.

```sh
cargo run -- render "exemplos/Master Cube chaos-40.es" --preview3d -o cena.cub
```

To rebuild the gallery, run `cargo build && sh tools/preview3d.sh` with the local archive in
`scenes/` and the JPEGs from `postbit/gerar.py` in `postbit/post/`. The script uses the same
camera and seed settings as the article. The third field of each entry in `docs/3d/gallery.js`
is the zero-based floor index, or -1 for scenes without a floor.

## Scene formats

- **`.es` (EisenScript)** is the program that Structure Synth runs. Recursive rules move, rotate,
  shrink and recolor the next generation of shapes. Sunflow Light follows the same rules and
  construction order and uses the same random number generator (Mersenne Twister).
  The same seed produces the same cubes.
- **`.sc`** is the scene that Structure Synth exported to Sunflow. It contains the camera, shaders
  and the computed geometry, with one `instance` and transformation matrix per cube.

This example comes from `exemplos/Master Cube chaos-40.es`.

```
set maxdepth 9

// floor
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

Each cube draws itself (`box`) and spawns eight children at half its size, shifted sideways
and slightly upward, rotated and recolored. The process stops at the Structure Synth depth
or object limit. This scene contains 4,682 cubes including the floor. The `exemplos/` directory
holds the 29 scripts for the 2010 compositions.

## Installation

Install [Rust](https://rustup.rs/) first, then run the following command.

```
cargo install --git https://github.com/rsiqueira/sunflow-light
```

This installs `sunflow-light` and the equivalent `cubos` command for older scripts.
To build from a local clone, run `cargo build --release`. The binary is at `target/release/sunflow-light`.

## Usage

```
sunflow-light render "exemplos/Master Cube chaos-40.es" -o master-cube.png
sunflow-light render "exemplos/Master Cube chaos-40.es" --az -55 --el 30 --zoom 1.4 --size 3840x2160
sunflow-light render cena.sc                        # scene exported to Sunflow
sunflow-light render cena.es --camera-from cena.sc  # reuse the camera from an older export
sunflow-light render cena.es --quick                # quick preview
sunflow-light kite --seed 3 --twist 2               # Binary Kite generator
```

An `.es` file leaves the camera to the Structure Synth viewport. If you omit `--camera-from` and
the `--eye` and `--look` pair, Sunflow Light frames the scene automatically. Adjust the view with
`--az`, `--el` and `--zoom`. Run `sunflow-light` without arguments to list the options.

The `sunflow-light kite` command turns a grid of black and white cubes into a bundle of tentacles.
It draws on the Structure Synth BinaryKite example and
[smart-page.net’s Cinema 4D version](https://www.smart-page.net/blog/2010/06/25/the-binary-kite-even-more-cubes-with-py4d/).

### Binary Kite

| [Front view · 16×16](docs/3d/data/kite-frontal.png) | [Nine ribbons · 3×3](docs/3d/data/kite-3x3.png) | [Structure Synth · 10×10](docs/3d/data/kite-ss.png) |
| --- | --- | --- |
| ![Front grid and curling ribbons](docs/3d/data/kite-frontal.png) | ![Nine ribbons trailing from a block](docs/3d/data/kite-3x3.png) | ![Black outlines around cubes seen from above and to one side](docs/3d/data/kite-ss.png) |

The first two images use the Rust generator. The third uses an [adaptation](exemplos/novos/BinaryKite.es)
of `Examples/BinaryKite.es` from [Structure Synth 1.5.0](https://deb.debian.org/debian/pool/main/s/structure-synth/).
The [original screenshot](https://structuresynth.sourceforge.net/images/ss1.jpg) shows seed 2.
I estimated the camera position from the grid corners, widened the field of view slightly and adjusted
the contrast of the outlines. The cube sequence can vary across interpreter versions.

#### Binary Kite · Fog

[![A block of black and white cubes hovers over sandstone. The curling ribbons fade into pale fog on the left.](docs/3d/data/kite-nevoa.png)](docs/gallery.md#kite-nevoa)

[Explore in 3D locally](http://127.0.0.1:8310/3d/#kite-nevoa) · [Render settings](docs/gallery.md#kite-nevoa)

```sh
sh tools/demos.sh kite-nevoa
```

#### Reflection

<a href="docs/3d/data/kite-reflexo.png"><img src="docs/3d/data/kite-reflexo.png" width="440" alt="A hundred black and white Binary Kite ribbons curling over a reflective floor"></a>

The portrait view uses 100 ribbons of 132 cubes each. Their size decreases geometrically to 4.5%
of the initial size. [Simon Chorley’s photograph](https://www.flickr.com/photos/mylaboratory/2638460623/)
inspired the camera angle and soft reflection.

In ambient occlusion scenes, `--floor Z` adds a horizontal floor at height Z below the camera.
The floor takes the background color, receives occlusion shadows and reflects the scene
with increasing blur over distance. Use a light background and place the floor below the structure.
The interactive preview shows only the geometry.

After `cargo build --release`, run `sh tools/demos.sh kite-frontal kite-3x3 kite-ss kite-reflexo`
to write the PNGs to `renders/demos/`. To update the interactive scenes, run
`cargo build && PREVIEW3D=1 sh tools/demos.sh kite-frontal kite-3x3 kite-ss kite-reflexo`.

To check the results, `sunflow-light compare a.png b.png --diff d.png` measures image differences.
Use `sunflow-light es-vs-sc x.es x.sc` to compare the generated cubes with an exported scene.

#### Surface texture

The `--texture charcoal` preset gives black and dark gray surfaces a `#3c3c3c` base
with fine concrete grain. It selects neutral shades from `#000000` through `#404040`
on `amb-occ`, `diffuse` and `shiny` materials. White pieces stay smooth.
See the [landscape Kite](docs/gallery.md#kite-reflexo-horizontal).

For close-ups, `--texture concrete` combines three scales of noise on rotated axes
and adds lighter grain to pale surfaces. See the [Kite detail](docs/gallery.md#kite-concrete).
Use `--material '#434343=grit:5'` to give a `#434343` floor a granular stone finish.
With sun lighting, small variations in surface orientation also affect direct light.
Higher frequencies produce smaller grains. Use `--material '#333333=diffuse'` for
a matte finish. The [tetromino scene](docs/gallery.md#tetrominos) combines both materials.

Use `--floor sandstone` or `--floor default` to add the studio floor from the
tetromino scene. This matte sandstone slab measures 360 × 238 units and has a fine
grain and a faint sepia tint. The surface sits at Z = 0. Use `--floor sandstone:-2`
to lower it by two units. Omit the option to keep the original scene floor.
The numeric form `--floor Z` still creates a reflective floor in ambient occlusion mode.
Use `--floor-color '#c9c5c1'` to lighten the sandstone for linear output as in the
[low-angle Kite](docs/gallery.md#kite-sandstone). The default material color is `#575451`.

In [Textured Binary Kite 3 × 3](docs/gallery.md#kite-3x3-textura), `--texture .38 72`
varies the color of both black and white blocks. The background fades from `--bg` to `--bg-bottom`.
Run `sh tools/demos.sh kite-3x3-textura` to reproduce the image.

#### Film grain

| [Pair](docs/img/dupla.png) | [Ascent](docs/img/ascensao.png) |
| --- | --- |
| ![Two Binary Kites with 5×5 grids at different distances](docs/img/dupla.png) | ![Binary Kite seen from below with curling ribbons](docs/img/ascensao.png) |

Two studies inspired by Syntopia’s Flickr compositions,
[the pair](https://www.flickr.com/photos/syntopia/2060892830/) and
[the view from below](https://www.flickr.com/photos/syntopia/2060113009/).
After a release build, run `sh tools/demos.sh dupla ascensao`.

The `--grain 0.32` option adds monochrome grain to the final image, most visible in the midtones.
Intensity ranges from 0 (default) to 1. The pattern is repeatable and independent of the geometry seed.
Remove `--grain` and its value to compare.

#### Maré

[View the school](docs/3d/mare-school.jpg) · [View the long tentacles](docs/3d/mare-long.jpg)

With the [local gallery](#explore-in-3d) running, open [Maré](http://127.0.0.1:8310/3d/mare.html).
This WebGL animation reuses the 100 ribbons from Reflection. A wave travels from the base of each
ribbon to its tip. The camera follows the body as suspended particles drift past.
Drag to orbit, scroll or pinch to zoom, and pause to inspect the curves.

In **School**, the adult swims alongside a creature with 218 links per ribbon, a 5 × 5 swimmer
and a 10 × 10 baby at 34% of the adult’s scale. Choose **Original** or **Long tentacles**
to follow one of them up close. The **Surface – Abyss** slider adjusts lighting and fog.
Changing depth redraws the light shafts on the background texture.

**Enable sound** starts the stereo soundscape. The Web Audio API synthesizes currents, bubbles
and animal calls in the browser. The water sounds more muffled at depth, and the baby calls
as it approaches. Audio starts muted and pauses with the animation.
[Listen to a 32-second stereo sample](docs/3d/mare.mp3).

#### The Algorithmic Abyss

[Explore the 3D bestiary](https://postbit.com/static/cubos/bestiario.html) · [Field guide to all twelve species](docs/bestiary.md)

| [Menger Medusa](https://postbit.com/static/cubos/bestiario.html#menger-medusa) | [Möbius Ray](https://postbit.com/static/cubos/bestiario.html#mobius-ray) | [Fibonacci Nautilus](https://postbit.com/static/cubos/bestiario.html#fibonacci-nautilus) |
| --- | --- | --- |
| ![Jellyfish with a perforated bell](docs/img/bestiario/menger-medusa.jpg) | ![Ray with a checkered wing](docs/img/bestiario/mobius-ray.jpg) | ![Spiral shell made of cubes](docs/img/bestiario/fibonacci-nautilus.jpg) |

Eleven creatures join Binary Kite. Each follows a geometric rule and has a distinctive call.
Open [the bestiary](http://127.0.0.1:8310/3d/bestiario.html) in the local gallery.

## Sun, glass and depth of field

For new scenes, Sunflow Light offers these features in addition to the original ambient occlusion renderer.

- **Sun and sky** (`--sun AZ EL`) replaces ambient occlusion with direct sunlight, soft shadows,
  a blue sky and light bouncing between cubes. AZ is relative to the camera (0 behind the camera,
  90 to the right, 180 for backlighting). EL is elevation. In `.sc` scenes, use the `sunsky` light.
- **Second light** (`--fill AZ EL POWER DIAMETER`) adds a white directional light to `--sun`.
  It uses the same angles. The angular diameter in degrees controls shadow softness.
- **Local light** (`--point X Y Z P R`) adds a white source to `--sun`. Intensity falls
  with the square of the distance. P is power and R is the radius in scene units.
  Use zero radius for hard shadows. See [Black stone](docs/gallery.md#charcoal).
- **Glass and mirrors** (`--material "#rrggbb=glass"`, `--material "#rrggbb=mirror"`) turn objects
  of the chosen color into tinted glass or mirrors. Use the `glass` and `mirror` shaders in `.sc` files.
  If the color is missing, a warning lists the most common colors in the scene.
- **Shiny Diffuse** (`--material "#ed925c=shiny:0.35"`) adds reflection to a diffuse base.
  Reflectivity ranges from 0 to 1 (default 0.5) and increases at grazing angles.
  It works with ambient occlusion and sun and sky lighting. In `.sc` files, use
  `shader { name esmalte type shiny diff 0.8 0.3 0.1 refl 0.35 }`. The shader’s `texture` field is unsupported.
- **Depth of field** (`--dof 1`) sets the lens radius as a percentage of the focus distance.
  Focus defaults to the center of the image. Override it with `--focus D`. In `.sc` files, use the `thinlens` camera.

<table>
<tr>
<td><img src="docs/img/novo-cidade.jpg" alt="White city with blue glass towers, long shadows and miniature-style blur"></td>
<td><img src="docs/img/novo-menger-tunel.jpg" alt="Sunlit openings inside a Menger sponge under a blue sky"></td>
</tr>
<tr>
<td><img src="docs/img/novo-menger.jpg" alt="Corner of a Menger sponge with openings at several scales and a blurred background"></td>
<td><img src="docs/img/novo-kite-4k.jpg" alt="Checkered wall of cubes unraveling into out-of-focus tentacles"></td>
</tr>
</table>

#### Stained glass

[![Glass panels and spheres cast turquoise, amber and coral light](docs/img/vitrais.png)](docs/gallery.md#vitrais)

The largest sphere acts as a lens. From this angle, the coral panel behind it fills almost
the entire sphere. See the [scene file](exemplos/novos/vitrais.es) and
[render command](docs/gallery.md#vitrais).

#### Porcelain

| Matte porcelain | Shiny Diffuse |
| --- | --- |
| ![Matte spheres](docs/img/fosca.png) | ![Glazed spheres on a reflective blue floor](docs/img/porcelana.png) |

After a release build, run `sh tools/demos.sh porcelana` to reproduce the second image.
For the first, omit the `--material` options from the render command.

[Inside the Menger sponge](docs/menger-tunnel.md) covers the camera, sunlight and sky colors.

The scripts in `exemplos/novos/` use these features. See `tools/demos.sh` for the full commands.
On an eight-core laptop, the 16,000-cube city took about 1.5 minutes and the 410,000-cube kite
took 5 minutes at 4K. The Menger sponge contains 160,000 cubes.

```
sunflow-light render exemplos/novos/cidade.es --az -40 --el 24 --zoom 1.8 \
  --sun 120 30 --material "#d4ecff=glass" --dof 2
sunflow-light render exemplos/novos/menger.es --eye 0.38 0.40 0.47 --look 1.0 0.58 0.42 --up 0 0 1 \
  --fov 72 --sun 160 25 --sun-size 1
sunflow-light kite --grid 32 --length 400 --size 3840x2160 --dof 1
```

## Limitations

Point and area lights declared in Sunflow scene files, metal shaders, image textures, photons and caustics are unsupported.
Unknown shaders fall back to diffuse shading with a warning. For Structure Synth, `grid` produces thin
edges and the renderer skips `line` and `point`. Older Structure Synth versions used a different random
number generator, so scripts with random choices can produce different cubes.

## Credits and license

The EisenScript interpreter (`src/es.rs`) is a Rust port of Mikael Hvidtfeldt Christensen’s
GPL 3 Structure Synth code. The implementation in `src/mt.rs` reproduces Richard J. Wagner’s MTRand,
the Mersenne Twister used by Structure Synth. The scene format and rendering follow Christopher Kulla’s
Sunflow. This project is licensed under the [GPL 3](LICENSE).
