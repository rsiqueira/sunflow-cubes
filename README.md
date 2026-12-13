# sunflow-cubes

Renderiza de novo, sem Java, as cenas de cubos feitas em 2010 com Structure Synth + Sunflow
(Dropbox: `software/sunflow` e `software/old.Structure Synth/rods`).

- `cubos render cena.sc`: lê o `.sc` exportado e renderiza com oclusão de ambiente, como o shader
  `amb-occ` do Sunflow (câmera pinhole, filtro Mitchell, saída sRGB). Contra os PNGs de 2010 o erro
  médio fica em ~2/255 (é o ruído da oclusão).
- `cubos render cena.es`: interpreta o EisenScript (tradução fiel do Structure Synth: mesmas regras,
  mesma ordem de construção e mesmo Mersenne Twister) e renderiza. `--camera-from x.sc` reaproveita a
  câmera de uma exportação antiga; sem ela, a câmera enquadra sozinha (`--az --el --zoom`).
- `cubos kite`: gerador de "binary kite" (grade de tentáculos de cubos pretos e brancos com rotação
  por ruído suave), inspirado no BinaryKite.es e na versão Py4D do smart-page.net.
- `cubos compare a.png b.png --diff d.png` e `cubos es-vs-sc x.es x.sc` para conferência.

Build: `cargo build --release`. No dragon, render pesado vai para o sunfyre:
`pesado_em_sunfyre target/release/cubos render ...` (as cenas ficam em `scenes/`, fora do git:
são cópias do Dropbox; `tools/refs.sh` renderiza e compara as três referências).
