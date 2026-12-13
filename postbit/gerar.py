#!/usr/bin/env python3
"""Monta a pasta do post do Postbit (post.json + JPEGs) a partir de renders/final.
Uso: python3 -I postbit/gerar.py   (precisa do ImageMagick)
Depois: node scripts/import-post.js --dry-run rsiqueira postbit/post/post.json (no postbit-api)."""
import json, pathlib, re, subprocess, unicodedata

RAIZ = pathlib.Path(__file__).resolve().parent.parent
FONTE = RAIZ / 'renders' / 'final'
SAIDA = RAIZ / 'postbit' / 'post'
BASE = 'https://postbit.com/@rsiqueira/'

def p(*runs):
    return {'t': 'p', 'c': [{'s': r} if isinstance(r, str) else {'s': r[0], 'a': r[1]} for r in runs]}

def h(texto):
    return {'t': 'h', 'l': 2, 'c': [{'s': texto}]}

def slug(s):
    s = unicodedata.normalize('NFKD', s).encode('ascii', 'ignore').decode().lower()
    return re.sub(r'[^a-z0-9]+', '-', s).strip('-')

imagens = []
def img(arquivo, cap, alt):
    nome = slug(cap) + '.jpg'
    imagens.append((arquivo, nome))
    return {'t': 'img', 'file': nome, 'alt': alt, 'cap': cap}

blocos = [
    p('Em 2010 eu desenhava fractais de cubos com o Structure Synth. Cada cena é um pequeno programa em EisenScript, '
      'com regras que chamam a si mesmas, e o Structure Synth exportava o resultado para o Sunflow, um renderizador em '
      'Java que dava a essas formas a luz suave da oclusão de ambiente. Uma dessas imagens virou ',
      ('Da Ordem ao Caos', BASE + 'da-ordem-ao-caos/'), '.'),
    p('Os arquivos ficaram guardados desde então, e o Java foi sumindo do meu computador. Em dezembro de 2026, com a '
      'ajuda do Claude, reescrevi em Rust só o que essas cenas usam: o leitor das cenas do Sunflow, um interpretador de '
      'EisenScript que gera os mesmos cubos que o Structure Synth gerava e o renderizador. Comparadas às imagens de '
      '2010, as novas diferem em média 2 tons em 255 por pixel: são as mesmas imagens.'),
    p('Aqui estão 36 imagens, entre elas as cenas que exportei na época, alguns scripts que nunca tinham passado pelo Sunflow e quatro novas variações do Binary Kite.'),
    p('Escolha “Explorar em 3D” em qualquer uma das 36 imagens. Arraste para girar e use a roda do mouse ou dois dedos para aproximar. Para ver a estrutura por baixo, experimente ocultar o piso. “Ver imagem” traz de volta o render original.'),

    h('Do cubo mestre ao caos'),
    p('Todas partem da mesma regra: um cubo com cubos menores ao redor, que por sua vez têm os seus, nove gerações '
      'abaixo. Mudar um ângulo ou uma distância no script basta para levar a grade ordenada ao caos.'),
    img('rods-master cube with 8 black.png', 'Master Cube',
        'Um cubo alaranjado no centro de uma grade de cubos claros que diminuem em direção às bordas.'),
    img('rods-master cube chaos-20.png', 'Master Cube · Caos 20',
        'A mesma grade de cubos, com as bordas levemente onduladas.'),
    img('rods-master cube with 8 - angle chaos-10.png', 'Master Cube · Ângulo 10',
        'Grade de cubos em torno de um cubo alaranjado, com os cubos menores girados e desalinhados nas bordas.'),
    img('es-Master Cube chaos-40.png', 'Master Cube · Caos 40',
        'Cubos claros girados em vários ângulos se amontoam ao redor de um cubo alaranjado.'),
    img('rods-master cube chaos-90.png', 'Master Cube · Caos 90',
        'Cubos inclinados se espalham em várias direções a partir de um cubo alaranjado.'),
    img('es-Master Cube chaos-95.png', 'Master Cube · Caos 95',
        'Uma nuvem irregular de cubos claros cerca um cubo alaranjado, com grandes blocos tombados.'),
    img('rods-master cube chaos-fine.png', 'Master Cube · Placas',
        'Placas finas e quadradas, alaranjadas e claras, formam uma grade plana vista de cima.'),
    img('rods-master cube - four legs.png', 'Master Cube · Quatro pernas',
        'Um cubo alaranjado grande sobre degraus de cubos claros que diminuem até uma base plana.'),

    h('Outras formas da mesma regra'),
    p('Com outras distâncias, outra direção de crescimento ou esferas no lugar dos cubos, a regra gera pirâmides, '
      'tapetes e cachos.'),
    img('rods-output5.png', 'Master Cube · De cima',
        'Visto do alto, um cubo alaranjado sobre losangos de cubos claros que se repetem em escalas menores.'),
    img('rods-output4.png', 'Master Sphere',
        'Uma esfera laranja no centro de um tapete de esferas claras, cada vez menores.'),
    img('es-Master Pyramid.png', 'Master Pyramid',
        'Uma pirâmide invertida de cubos claros, com cavidades em forma de pirâmide alaranjadas.'),
    img('es-master cube 035.png', 'Master Cube 035',
        'Um cubo alaranjado grande com quadrados claros encaixados uns nos outros em duas faces.'),

    h('Espirais'),
    p('Uma lâmina gira um pouco e encolhe a cada passo; repetida em leque, forma conchas, florestas e redemoinhos.'),
    img('spiral over plane.png', 'Spiral over Plane',
        'Lâminas claras e azuladas se curvam em espirais que nascem de um centro e se abrem como uma concha.'),
    img('es-Spiral over plane 30 degrees top view.png', 'Spiral over Plane · 30 graus',
        'Dezenas de arcos claros, cada um terminando num gancho, giram em torno de um funil.'),
    img('spiral-forest-deep-outside.png', 'Spiral Forest · Deep',
        'Uma espiral de blocos rosados e cremes, coberta de pequenos pinheiros escalonados.'),
    img('spiral-forest-deep.png', 'Spiral Forest · Dentro',
        'Vista de perto, a espiral de blocos e pinheiros se enrola até um centro pequeno.'),
    img('spiral-forest.png', 'Spiral Forest',
        'Um caminho de tábuas rosadas sobe em espiral, ladeado por pinheiros escalonados.'),
    img('spiral-over-plane-blocos-convergencia.png', 'Blocos em convergência',
        'Blocos azulados grandes giram em espiral e diminuem até um centro escuro.'),
    img('spiral-over-plane-flower.png', 'Spiral Flower',
        'Camadas de lâminas claras formam uma flor aberta sobre uma base de placas azuis.'),

    h('Mandalas'),
    img('spiral-mandala.png', 'Spiral Mandala',
        'Uma mandala circular de ripas cremes, verdes e alaranjadas que se cruzam em polígonos concêntricos.'),
    img('spiral-mandala-zoom.png', 'Spiral Mandala · Zoom',
        'Vista de cima, as ripas se entrelaçam em anéis de muitos lados em torno de um centro rosado.'),
    img('es-spiral-mandala aztec.png', 'Spiral Mandala · Asteca',
        'Lâminas escalonadas verdes e alaranjadas formam um disco de pontas, como uma roseta asteca.'),
    img('spiral-over-plane-mandala.png', 'Spiral over Plane · Mandala',
        'Placas azuis em camadas formam uma flor da qual saem braços claros enrolados nas pontas.'),
    img('tentacular.png', 'Tentacular',
        'Tentáculos finos verdes e rosados saem de um centro e se torcem em todas as direções.'),

    h('Caixas dentro de caixas'),
    p('A cena que deu origem a Think inside the box: molduras de cubo, cada uma girada e menor que a anterior.'),
    img('caixa-na-caixa.png', 'Caixa na caixa',
        'Molduras de cubo alaranjadas, uma dentro da outra, cada uma girada em relação à anterior.'),
    img('cube-spiral-side.png', 'Cube Spiral',
        'Molduras de cubo alaranjadas saem de uma caixa grande e se enrolam numa espiral cada vez menor.'),
    img('cube-top.png', 'Cube Top',
        'Vista de dentro, molduras alaranjadas giradas formam um túnel que se afunila até um ponto.'),
    img('examples-tmp.png', 'Caixa no escuro',
        'Uma moldura de cubo alaranjada inclinada, com outras menores dentro, sobre fundo preto.'),

    h('Toros'),
    img('examples-rods-torus2.png', 'Toro',
        'Anéis de blocos azuis, lilases e verdes formam uma rosca vista de lado.'),
    img('examples-rods-torus3.png', 'Toro · De dentro',
        'Vista pelo furo da rosca: anéis verdes e amarelos concêntricos cercados de blocos.'),

    h('Binary Kite'),
    p('O Binary Kite é um dos exemplos que acompanham o Structure Synth: uma grade de cubos pretos e brancos que se '
      'desfaz em tentáculos. Em 2010, o smart-page.net mostrou ',
      ('uma versão com 450 mil cubos', 'https://www.smart-page.net/blog/2010/06/25/the-binary-kite-even-more-cubes-with-py4d/'),
      ', feita no Cinema 4D. Fiz uma parecida, com 80 mil cubos, vista de perto.'),
    img('BinaryKite-seed2.png', 'Binary Kite',
        'Um bloco de cubos pretos e brancos se desfaz em dezenas de fitas que ondulam para a direita.'),
    img('kite-close.png', 'Binary Kite · De perto',
        'De perto, uma parede de cubos brancos e pretos se curva e se desfaz em fitas ao fundo.'),

    img('kite-frontal.png', 'Binary Kite · Frontal',
        'Uma grade de 16 por 16 cubos vista de frente, com fitas curvas que se abrem em leque atrás dela.'),
    img('kite-3x3.png', 'Binary Kite · 3×3',
        'Nove fitas de cubos saem de uma grade de três por três e se curvam para a direita.'),
    img('kite-ss.png', 'Binary Kite · Structure Synth',
        'Vista em perspectiva de um bloco quadriculado com cubos contornados de preto e fitas que se abrem à direita.'),
    img('kite-reflexo.png', 'Binary Kite · Reflexo',
        'Cem fitas afiladas se curvam para cima e para a esquerda sobre um piso que reflete os cubos em preto e branco.'),

    *json.loads((RAIZ / 'postbit/codigo.json').read_text()),
    p('Outras séries estão na ', ('Galeria de fractais', BASE + 'galeria-de-fractais/'), '.'),
]

post = {
    'handle': 'rsiqueira',
    'title': 'Cubos de 2010, renderizados de novo',
    'summary': 'Composições de cubos que criei em 2010 com o Structure Synth e o Sunflow, renderizadas de novo '
               'dezesseis anos depois, sem Java.',
    'tags': ['fractais', 'Structure Synth', 'Sunflow', 'galeria', 'arte digital'],
    'area': 'fractais',
    'customSlug': 'cubos-de-2010',
    'doc': {'v': 1, 'blocks': blocos},
}

SAIDA.mkdir(parents=True, exist_ok=True)
nomes = [n for _, n in imagens]
assert len(nomes) == len(set(nomes)), 'nome repetido'
for arq, nome in imagens:
    dest = SAIDA / nome
    origem = RAIZ / 'docs/3d/data' / arq
    if not origem.is_file():
        origem = FONTE / arq
    assert origem.stat().st_size > 10_000, f'render vazio: {arq}'
    if not dest.exists() or dest.stat().st_mtime < origem.stat().st_mtime:
        subprocess.run(['convert', str(origem), '-resize', '1600x>', '-strip', '-sampling-factor', '4:2:0',
                        '-quality', '88', str(dest)], check=True)
(SAIDA / 'post.json').write_text(json.dumps(post, ensure_ascii=False, indent=1) + '\n')
print(len(imagens), 'imagens,', sum((SAIDA / n).stat().st_size for n in nomes) // 1024, 'KB')
