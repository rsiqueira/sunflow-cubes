"""Check shared assets, links and runnable examples across the two editions."""
from pathlib import Path
import re
from urllib.parse import unquote

root = Path(__file__).resolve().parents[1]
pairs = {
    'README.md': 'README.pt-BR.md',
    'docs/gallery.md': 'docs/galeria.md',
    'docs/menger-tunnel.md': 'docs/menger-tunel.md',
    'docs/bestiary.md': 'docs/bestiario.md',
}
errors = []


def commands(text):
    for block in re.findall(r'^```[^\n]*\n(.*?)^```', text, re.M | re.S):
        # Comments can be translated. Quoted hex colors are command arguments.
        yield [re.sub(r'\s+# .*', '', line).rstrip() for line in block.splitlines()
               if not line.lstrip().startswith(('//', '# '))]


def contents(path, counterpart):
    text = (root / path).read_text()
    switch = Path(counterpart).name
    if f']({switch})' not in text[:200]:
        errors.append(f'{path} needs a link to {switch}')
    local = []
    for link in re.findall(r'\]\(([^)]+)\)|(?:href|src)="([^"]+)"', text):
        target = link[0] or link[1]
        if target == switch or target.startswith('#'):
            continue
        if target.startswith(('http:', 'https:')):
            local.append(target)
            continue
        name, _, anchor = target.partition('#')
        resolved = (root / path).parent / unquote(name)
        if not resolved.exists():
            errors.append(f'{path} has a missing file: {target}')
        if anchor and resolved.is_file() and f'## {anchor}\n' not in resolved.read_text():
            errors.append(f'{path} has a missing section: {target}')
        key = resolved.relative_to(root).as_posix()
        local.append((pairs.get(key, key), anchor))
    return {
        'links and assets': sorted(map(str, local)),
        'commands': list(commands(text)),
        'heading levels': re.findall(r'^(#+) ', text, re.M),
        'gallery IDs': re.findall(r'^## (.+)$', text, re.M) if path in ('docs/gallery.md','docs/galeria.md') else [],
    }


for en, pt in pairs.items():
    a, b = contents(en, pt), contents(pt, en)
    for check in a:
        if a[check] != b[check]:
            errors.append(f'{en} and {pt} differ in {check}')
if errors:
    raise SystemExit('\n'.join(errors))
print(f'{len(pairs)} English and Portuguese document pairs checked.')
