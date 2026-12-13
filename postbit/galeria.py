"""Gera a seção de exemplos de sunflow-light e os links para as três imagens anteriores."""
from pathlib import Path
import json
import subprocess

root = Path(__file__).resolve().parents[1]
out = root / 'renders' / 'galeria'
out.mkdir(parents=True, exist_ok=True)
github = 'https://github.com/rsiqueira/sunflow-light/blob/main/'


def paragraph(*runs):
    return {'t': 'p', 'c': [{'s': r} if isinstance(r, str) else {'s': r[0], 'a': r[1]} for r in runs]}


def links(name, source, credit=None):
    line = paragraph(('Código-fonte (' + Path(source).suffix + ')', github + source),
                     ' · ', ('Comando de renderização', github + 'docs/galeria.md#' + name))
    if credit:
        line['c'].extend(paragraph(' · ', credit)['c'])
    return line


def heading(title, level=3):
    return {'t': 'h', 'l': level, 'c': [{'s': title}]}


def example(name, source, cap, alt, credit=None):
    path = root / 'renders/demos' / (name + '.png')
    target = out / (name + '.jpg')
    subprocess.run(['convert', str(path), '-resize', '1600x1920>', '-strip',
                    '-sampling-factor', '4:4:4', '-quality', '93', str(target)], check=True)
    return [{'t': 'img', 'file': target.name, 'alt': alt, 'cap': cap}, links(name, source, credit)]


porcelain = 'exemplos/novos/porcelana.es'
kite = 'src/kite.rs'
blocks = [
    heading('Galeria de técnicas', 2),
    paragraph('O que muda quando a câmera sai do túnel? E se eu mantiver as peças no mesmo lugar e mudar só o acabamento? '
              'Em cada imagem deixei o código da cena e o comando para repetir a experiência.'),
    *example('menger', 'exemplos/novos/menger.es',
             'A mesma esponja vista de fora. Os corredores da vista interna são os furos que atravessam estas faces.',
             'Canto de um cubo marfim com aberturas quadradas que se repetem em quatro escalas.'),
    heading('Da superfície fosca ao espelho'),
    *example('fosca', porcelain, 'Seis esferas foscas. Repare na sombra da esfera laranja sobre a azul.',
             'Esferas laranja, azul-claro e marfim sobre uma base azul fosca.'),
    *example('porcelana', porcelain,
             'Mesma câmera, mesma luz. Com o Shiny Diffuse, as esferas pequenas aparecem refletidas na maior e o piso ganha brilho.',
             'Esferas esmaltadas se refletem umas nas outras e no piso azul.'),
    *example('observatorio', 'exemplos/novos/observatorio.sc',
             'Observatório. A esfera espelhada mostra o céu e o chão. A de vidro desvia a luz e distorce a esfera cor de cobre atrás dela.',
             'Uma esfera espelhada e outra transparente cercadas de esferas azuis e cor de cobre.'),
    heading('Transparência e refração'),
    *example('vitrais', 'exemplos/novos/vitrais.es',
             'Vitrais. A luz atravessa as placas e deixa três faixas de cor no chão. A esfera maior funciona como uma lente. Veja quanto espaço a placa coral ocupa dentro dela.',
             'Três placas de vidro turquesa, âmbar e coral e quatro esferas transparentes sobre uma base clara.'),
    heading('Foco, grão e reflexos'),
    *example('kite-4k', kite,
             'Binary Kite. São 409.600 cubos. A lente mantém uma faixa nítida e desfoca as fitas que se afastam da câmera.',
             'Uma parede quadriculada em preto e branco se abre em fitas que perdem o foco à distância.'),
    *example('dupla', 'exemplos/novos/dupla.es',
             'Dupla. As duas grades têm cinco cubos de cada lado. A distância da câmera faz uma parecer menor que a outra.',
             'Dois blocos quadriculados, um perto e outro longe, com fitas curvas sobre um fundo cinza granulado.',
             ('Referência de Syntopia', 'https://www.flickr.com/photos/syntopia/2060892830/')),
    *example('ascensao', 'exemplos/novos/ascensao.es',
             'Ascensão. Visto de baixo, o bloco parece subir. O grão é mais visível no fundo cinza do que nos cubos pretos e brancos.',
             'Bloco de cubos no alto à direita com fitas onduladas que descem para a esquerda.',
             ('Referência de Syntopia', 'https://www.flickr.com/photos/syntopia/2060113009/')),
    *example('kite-reflexo', kite,
             'Reflexo. Cada uma das cem fitas termina com cubos de 4,5% do tamanho inicial. O reflexo no piso perde nitidez com a distância.',
             'Fitas pretas e brancas sobem em curvas acima de um reflexo suave no piso claro.',
             ('Referência de Simon Chorley', 'https://www.flickr.com/photos/mylaboratory/2638460623/')),
]
original = [
    links('caos-40', 'exemplos/Master%20Cube%20chaos-40.es'),
    links('menger-tunel', 'exemplos/novos/menger.es'),
    links('cidade', 'exemplos/novos/cidade.es'),
]
(out / 'galeria.json').write_text(json.dumps({'original': original, 'blocks': blocks}, ensure_ascii=False, indent=2))
