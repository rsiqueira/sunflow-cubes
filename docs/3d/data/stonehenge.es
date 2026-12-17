set background #929292
{ x -0.5 y -0.5 z -0.5 color #848484 } Ring

rule Ring {
  5 * { rz 15 } Bay
  6 * { rz 15 } 1 * { rz 105 } Bay
  3 * { rz 15 } 1 * { rz 210 } Bay
  2 * { rz 15 } 1 * { rz 315 } Bay
  { rz 0 } Upright
  { rz 90 } Upright
  { rz 210 } Upright
  { rz 270 } Upright
  { rz 293 ry 6 } Upright
  { rz 312 x 9 z 1.12 ry 5 s 1.15 1.45 2.38 } box
  { x 4 y -7 z 0.47 rz -22 s 3.75 1.38 1.04 } box
  { x -6 y -6 z 0.39 rz 42 s 2.35 1.11 0.85 } box
  { x 0 y 4.55 rz 2 s 1.08 1.08 1.18 } Gate
  { x 3.84 y 1.45 rz -68 } Gate
  { x -3.84 y 1.45 rz 68 } Gate
  { x -3.65 y -2.58 rz 110 s 0.94 0.94 0.83 } Gate
  { x 0 y -0.9 z 0.32 rz 10 s 3.5 1.24 0.68 } box
  12 * { rz 18 } 1 * { x 6.62 z 0.87 s 0.64 0.72 1.8 } box
}
rule Upright { { x 9 z 2.12 s 1.16 1.48 4.34 } box }
rule Bay {
  Upright
  { rz 7.5 x 8.923 z 4.7 s 1.24 2.31 0.82 } box
}
rule Gate {
  { x -1.13 z 2.9 ry 1 s 1.53 1.37 5.93 } box
  { x 1.13 z 2.9 ry -1 s 1.56 1.38 5.93 } box
  { z 6.32 s 4.1 1.55 0.93 } box
}
