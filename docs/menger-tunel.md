# Por dentro da esponja de Menger

[English](menger-tunnel.md) · **Português**

![Paredes perfuradas da esponja de Menger vistas de dentro, com céu azul ao fundo](img/novo-menger-tunel.jpg)

Esta é a receita da [imagem publicada no Postbit](https://postbit.com/@rsiqueira/sunflow-light/).
O [arquivo menger.es](../exemplos/novos/menger.es) define a geometria e o tom marfim
dos cubos (`#efe6d6`). A posição da câmera e a luz vêm do comando de renderização.

## Gerar o PNG

Com Git e Rust instalados, baixe o projeto e entre na pasta.

```sh
git clone https://github.com/rsiqueira/sunflow-light.git
cd sunflow-light
```

Execute o comando a seguir na raiz do projeto.

```sh
cargo run --release -- render exemplos/novos/menger.es \
  --eye 0.38 0.40 0.47 --look 1.0 0.58 0.42 --up 0 0 1 \
  --fov 72 --sun 160 25 --sun-size 1 --light-samples 12 --bounces 2 \
  -o renders/demos/menger-tunel.png
```

O PNG sai em 1920 × 1080. Para testar outro ângulo mais depressa, acrescente
`--quick --size 640x360`. O [script de demonstrações](../tools/demos.sh) contém
a mesma receita com o nome `menger-tunel`.

## De onde vêm a luz e o azul

- A regra de Menger divide o cubo em 27, retira sete e repete o processo quatro
  vezes. A câmera fica dentro de uma das passagens, cercada por 160 mil cubos.
  O campo de visão horizontal de 72° deixa as paredes laterais no quadro.
- `--sun 160 25` coloca o sol quase em contraluz, a 25° acima do horizonte.
  `--sun-size 1` define um disco solar de 1° e deixa as sombras bem marcadas.
- `--light-samples 12 --bounces 2` amostra a iluminação indireta e permite que
  a luz rebata duas vezes, revelando detalhes nas cavidades.
- O céu clareia em direção ao horizonte. A [função sky](../src/scene.rs) mistura
  o azul do alto com o azul mais claro do horizonte conforme a direção do raio.
  Esse degradê produz a impressão de névoa. A cena não usa névoa volumétrica.

Para experimentar outras cores, acrescente estas opções ao comando e altere os valores.
Aqui estão as cores padrão usadas na imagem.

```sh
--zenith '#7fa8e6' --horizon '#cfdaec' --ground '#8a8580' --sun-color '#fff0d8'
```
