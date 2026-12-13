// Duas grades 5x5 à mesma escala, em planos diferentes.
set maxobjects 9400
set background #555555
{ y 6 z 5.5 rz -21 ry 19 rx -3 } Corpo
{ x 32 y 18.4 z -9.8 rz -34 ry 19 rx -37 } Corpo

rule Corpo {
  { y -3 z -3 } Grade
}
rule Grade {
  5 * { y 1 } 5 * { z 1 } Fita
}

rule Fita { { x 1 ry 6 } Fita Quadra }
rule Fita { { x 1 ry -6 } Fita Quadra }
rule Fita { { x 1 rz 9 s 0.94 } Fita Quadra }
rule Fita { { x 1 rz -9 s 0.94 } Fita Quadra }
rule Quadra {
  { color #101010 s 1.012 } grid
  { color #060606 } box
}
rule Quadra {
  { color #101010 s 1.012 } grid
  { color #eeeeee } box
}
