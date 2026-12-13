# Inside the Menger sponge

**English** · [Português](menger-tunel.md)

![Perforated walls of the Menger sponge seen from inside, with blue sky beyond](img/novo-menger-tunel.jpg)

This recipe recreates the [image on Postbit](https://postbit.com/@rsiqueira/sunflow-light/).
The [menger.es script](../exemplos/novos/menger.es) defines the geometry and the ivory color
of the cubes (`#efe6d6`). The render command sets the camera and the lighting.

## Render the PNG

With Git and Rust installed, clone the repository and change into its directory.

```sh
git clone https://github.com/rsiqueira/sunflow-light.git
cd sunflow-light
```

Run this command from the repository root.

```sh
cargo run --release -- render exemplos/novos/menger.es \
  --eye 0.38 0.40 0.47 --look 1.0 0.58 0.42 --up 0 0 1 \
  --fov 72 --sun 160 25 --sun-size 1 --light-samples 12 --bounces 2 \
  -o renders/demos/menger-tunel.png
```

The output is a 1920 × 1080 PNG. Add `--quick --size 640x360` to try other angles faster.
The [demo script](../tools/demos.sh) includes the same recipe under `menger-tunel`.

## Light and sky color

- The Menger rule splits each cube into 27 smaller cubes and removes seven.
  After four iterations, 160,000 cubes surround the camera inside a passage.
  A horizontal field of view of 72° keeps the side walls in the frame.
- `--sun 160 25` places the sun almost behind the subject, 25° above the horizon.
  The 1° solar disk set by `--sun-size 1` gives the shadows sharp edges.
- `--light-samples 12 --bounces 2` samples indirect lighting and allows light to
  bounce twice, bringing out details inside the cavities.
- The sky brightens toward the horizon. The [sky function](../src/scene.rs) blends
  the deep blue overhead with the lighter horizon according to the ray direction.
  The gradient creates an impression of haze without volumetric fog.

To try a different palette, add these options and adjust the default colors shown here.

```sh
--zenith '#7fa8e6' --horizon '#cfdaec' --ground '#8a8580' --sun-color '#fff0d8'
```
