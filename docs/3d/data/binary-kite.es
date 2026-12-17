// Structure Synth · BinaryKite.es
set maxobjects 8000
set background #fff
1 * { y -1 rx 90 } 10 * { y 1 } 10 * { z 1 } 1 * { a 0.8 sat 0.9 } r1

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
  { b 0.7 color #000 } box
}
rule xbox {
  { b 0.7 color #fff } box
}
