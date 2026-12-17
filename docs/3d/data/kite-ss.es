// Structure Synth 1.5.0 · Examples/BinaryKite.es · GPL v3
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
