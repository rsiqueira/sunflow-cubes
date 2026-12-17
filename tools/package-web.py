"""Bundle the interactive gallery for a static site, with no external imports."""
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

root = Path(__file__).resolve().parents[1]
gallery = root / 'docs/3d'
three = gallery / 'node_modules/three'
out = root / 'docs/sunflow-light-web.zip'


def put(name, data):
    entry = ZipInfo(str(name))
    entry.external_attr = 0o100644 << 16
    archive.writestr(entry, data, compress_type=ZIP_DEFLATED, compresslevel=9)


def bundled(file):
    return file.read_text().replace('./node_modules/three/', './vendor/three/')


with ZipFile(out.with_suffix('.tmp'), 'w') as archive:
    html = bundled(gallery / 'index.html').replace('<html lang="en">', '<html lang="en" data-studio>')
    html = html.replace('three.module.js', 'three.module.min.js')
    start, end = html.index('<title'), html.index('<link rel=')
    html = html[:start] + '<title>Sunflow Light</title>\n' + html[end:]
    start, end = html.index('<header>'), html.index('<select id="language"')
    html = html[:start] + '<header><strong>Sunflow Light</strong><a href="https://github.com/rsiqueira/sunflow-light">GitHub</a>' + html[end:]
    put('index.html', html)
    for name in ('appearance', 'editor', 'editor-worker', 'gallery', 'kite-camera', 'language', 'library',
                 'quality', 'render-core', 'render-panel', 'render-worker', 'viewer'):
        put(name+'.js', bundled(gallery / (name+'.js')))
    for name in ('render.wasm', 'editor.wasm', 'style.css', 'data/intervalo-sem-piso.es', 'data/stonehenge.es'):
        put(name, (gallery / name).read_bytes())
    for cub in sorted((gallery / 'data').glob('*.cub')):
        put('data/'+cub.name, cub.read_bytes())
        if cub.stem != 'intervalo-perspectiva':
            photo = cub.with_suffix('.png' if cub.stem.startswith('kite-') or cub.stem=='stonehenge' else '.jpg')
            put('data/'+photo.name, photo.read_bytes())
    put('data/intervalo-perspectiva.png', (root/'docs/img/intervalo-perspectiva.png').read_bytes())
    for name in ('LICENSE', 'build/three.module.min.js', 'build/three.core.min.js',
                 'examples/jsm/controls/OrbitControls.js', 'examples/jsm/math/SimplexNoise.js',
                 'examples/jsm/postprocessing/Pass.js', 'examples/jsm/postprocessing/SSAOPass.js',
                 'examples/jsm/shaders/CopyShader.js', 'examples/jsm/shaders/SSAOShader.js'):
        put('vendor/three/'+name, (three/name).read_bytes())
    put('LICENSE', (root/'LICENSE').read_bytes())
    for file in sorted((root/'src').rglob('*.rs')):
        put('source/'+str(file.relative_to(root)), file.read_bytes())
    for name in ('tools/editor.sh', 'tools/web-render.sh', 'exemplos/novos/intervalo-sem-piso.es',
                 'Cargo.toml', 'Cargo.lock'):
        put('source/'+name, (root/name).read_bytes())
    put('source/BUILD.txt', """Sunflow Light · GPL-3.0-only · https://github.com/rsiqueira/sunflow-light
Run these commands inside source/ to rebuild the two WebAssembly modules.
Execute estes comandos dentro de source/ para recompilar os dois módulos WebAssembly.

rustup target add wasm32-unknown-unknown
mkdir -p docs/3d/data
sh tools/editor.sh
sh tools/web-render.sh
cp docs/3d/*.wasm ../
""")
out.with_suffix('.tmp').replace(out)
print(out, out.stat().st_size)
