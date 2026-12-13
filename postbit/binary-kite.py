"""Gera o documento de Binary Kite com as mídias já publicadas em @rsiqueira."""
import json

base = 'https://postbit.com/@rsiqueira/'
repo = 'https://github.com/rsiqueira/sunflow-light/blob/main/'


def p(*runs):
    return {'t': 'p', 'c': [{'s': s} if isinstance(s, str) else {'s': s[0], 'a': s[1]} for s in runs]}


def h(title):
    return {'t': 'h', 'l': 2, 'c': [{'s': title}]}


def img(media, caption, alt):
    return {'t': 'img', 'id': media, 'alt': alt, 'cap': caption}


blocks = [
    p('Quantos cubos são necessários para fazer uma criatura nadar? Comecei com uma grade de dez por dez. '
      'De cada quadrado sai uma fita de 132 cubos. Bastou dar a cada fita um tempo ligeiramente diferente para que o conjunto parecesse respirar.'),
    p(('Abrir Maré em tela ampliada', 'https://postbit.com/static/cubos/mare.html')),
    p('Experimente girar a criatura até ficar de frente para ela. A cabeça parece um tabuleiro. '
      'Agora arraste de lado e acompanhe uma faixa branca até a ponta. Pause a animação no meio de uma curva.'),
    h('Nove fitas bastam para ver o truque'),
    img('5085f5e1943f2b56', 'Três por três. Aqui dá para seguir cada uma das nove fitas desde a base.',
        'Nove fitas de cubos pretos e brancos com textura fina se curvam sobre um fundo azul em degradê.'),
    p(('Gerador das fitas em Rust', repo + 'src/kite.rs'), ' · ',
      ('Receita do 3 × 3 com textura, luz e câmera', repo + 'docs/galeria.md#kite-3x3-textura')),
    p('O ponto de partida foi o ', ('Binary Kite de Syntopia', 'https://www.flickr.com/photos/syntopia/2058406738/'),
      ', um dos exemplos que acompanham o Structure Synth. Cada cubo dá um passo, gira um pouco e chama a mesma regra de novo. '
      'O cubo seguinte herda a direção do anterior. Um giro pequeno, repetido muitas vezes, muda o rumo da fita inteira.'),
    img('d085ebbe111f8fa8', 'Dez por dez. As linhas pretas deixam ver onde acaba um cubo e começa o seguinte.',
        'Uma grade de cubos com arestas pretas se desfaz em fitas à direita.'),
    p(('Ver a adaptação em EisenScript', repo + 'exemplos/novos/BinaryKite.es'), ' · ',
      ('Ver a captura do Structure Synth', 'https://structuresynth.sourceforge.net/images/ss1.jpg')),
    h('De onde vem o movimento'),
    p('Na versão que escrevi em Rust, os cubos vão encolhendo até que o último tenha só 4,5% da largura do primeiro. '
      'Foi a curva dessas pontas na ', ('imagem de Simon Chorley', 'https://www.flickr.com/photos/mylaboratory/2638460623/'),
      ' que me deu vontade de experimentar também um piso com reflexo.'),
    img('5dfedb0feec06d5d', 'Reflexo. Os mesmos 13.200 cubos que nadam no começo da página.',
        'Cem fitas afiladas sobem sobre um piso claro que reflete a forma da criatura.'),
    p('Em Maré, mantive a cor e o tamanho de cada cubo. Uma onda percorre as fitas da base para a ponta. '
      'Os cubos perto do corpo quase não se desviam. Os da ponta fazem curvas largas. '
      'Como cada trecho começa onde o anterior terminou, a fita continua inteira mesmo quando muda de direção.'),
    p('A câmera acompanha o corpo. Quem passa por ele são as partículas suspensas na água. '
      'As que estão longe se confundem com o azul do fundo.'),
    p(('Ver o gerador das fitas em Rust', repo + 'src/kite.rs'), ' · ',
      ('Ver a animação em JavaScript', repo + 'docs/3d/mare.js')),
    h('Quando aparece outra'),
    img('8db7454a218b3b9a', 'Dupla. As duas criaturas têm o mesmo tamanho. Uma está mais longe da câmera.',
        'Dois blocos quadriculados deixam rastros de cubos em um fundo cinza granulado.'),
    p('Na ', ('composição com duas criaturas', 'https://www.flickr.com/photos/syntopia/2060892830/'),
      ' e na ', ('vista de baixo', 'https://www.flickr.com/photos/syntopia/2060113009/'),
      ' de Syntopia, gostei do grão no fundo cinza. Acrescentei esse efeito ao Sunflow Light. '
      'A granulação fica mais visível nos meios-tons e quase desaparece no preto e no branco.'),
    img('2e2bb2d6e7d658f0', 'Ascensão. A câmera desceu e a criatura parece subir.',
        'A frente do bloco aponta para o alto à direita. As fitas se abrem para baixo e para a esquerda.'),
    p(('Receita de Dupla', repo + 'docs/galeria.md#dupla'), ' · ', ('Receita de Ascensão', repo + 'docs/galeria.md#ascensao'),
      ' · ', ('Receita de Reflexo', repo + 'docs/galeria.md#kite-reflexo')),
    p('Dá para explorar outros ângulos em ', ('Cubos de 2010', base + 'cubos-de-2010/'),
      ' e ver como a luz, a lente e os materiais mudam uma mesma cena na ', ('galeria do Sunflow Light', base + 'sunflow-light/'), '.'),
]

print(json.dumps(dict(handle='rsiqueira', customSlug='binary-kite', area='fractais',
                      title='Binary Kite, uma criatura de 13.200 cubos',
                      summary='Uma grade em preto e branco ganha cem tentáculos. Em Maré, você pode girar a criatura enquanto ela nada e parar o movimento para ver como cada fita se curva.',
                      tags=['Binary Kite', 'Structure Synth', 'Sunflow Light', 'animação', 'galeria'],
                      doc=dict(v=1, blocks=blocks)), ensure_ascii=False))
