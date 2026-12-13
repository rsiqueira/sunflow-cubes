// Adaptado de Examples/BinaryKite.es do Structure Synth 1.5.0 (GPL v3).
// Câmera inspirada em structuresynth.sourceforge.net/images/ss1.jpg
// Reproduzir com a semente 2 e a câmera de tools/demos.sh (kite-ss).
// O cinza escuro deixa visível a aresta preta mesmo na face sem luz direta.
set maxobjects 16000
set background #aaa
10 * { y 1 } 10 * { z 1 } r1

rule r1 {
  { x 1 ry 4 } r1
  xbox
}
rule r1 {
  { x 1 ry -4 } r1
  xbox
}
rule r1 {
  { x 1 rz -8 s 0.95 } r1
  xbox
}
rule r1 {
  { x 1 rz 8 s 0.95 } r1
  xbox
}

rule xbox {
  { s 1.015 color #000 } grid
  { color #393939 } box
}
rule xbox {
  { s 1.015 color #000 } grid
  { color #efefef } box
}
