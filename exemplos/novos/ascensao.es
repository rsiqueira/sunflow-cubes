// Uma grade 10x10 vista de baixo.
set maxobjects 9600
set background #888888
{ y -7.3 z 5.6 rz 29 ry 24 rx 9 } Corpo

rule Corpo {
  { y -5.5 z -5.5 } Grade
}
rule Grade {
  10 * { y 1 } 10 * { z 1 } Fita
}
rule Fita { { x 1 ry 5 } Fita Quadra }
rule Fita { { x 1 ry -5 } Fita Quadra }
rule Fita { { x 1 rz 8 s 0.947 } Fita Quadra }
rule Fita { { x 1 rz -8 s 0.947 } Fita Quadra }
rule Quadra { { color #050505 } box }
rule Quadra { { color #f9f9f9 } box }
