set background #ffffff
{ x -7 y -7 z -7 color #ffffff } Lattice

rule Lattice {
  6 * { x 2 } 6 * { y 2 } 6 * { z 2 } box
}

{ z -7.195 s 240 240 1 color #cecece } box

{ color #050505 x 5.85 y -4.35 z -6.395 rz 70 s 0.60 } Standing

rule Standing { Body Legs Arms }
rule Body {
  { z 0.073 } Torso
  { z 0.241 } Torso
  { z 0.298 s 0.078 } sphere
  { z 0.345 y -0.012 s 0.070 } sphere
  { z 0.425 y -0.027 s 0.113 } sphere
  { z 0.405 y 0.008 s 0.099 } sphere
  { z 0.435 y 0.044 s 0.032 } sphere
}
rule Torso {
  { x -0.037 } Chest
  { x 0.037 } Chest
}
rule Chest {
  { z 0.012 s 0.123 } sphere
  9 * { z -0.015 s 0.992 } Rib
}
rule Legs {
  { x -0.046 ry 4 } Leg
  { x 0.046 ry -4 } Leg
}
rule Leg {
  12 * { z -0.015 s 0.981 } Thigh
  { z -0.167 } Shin
  { z -0.469 s 0.062 } sphere
  { z -0.473 y 0.035 s 0.054 } sphere
  { z -0.476 y 0.071 s 0.048 } sphere
}
rule Shin {
  23 * { z -0.014 s 0.992 } Calf
}
rule Arms { Arm { fx } Arm }
rule Arm {
  { x 0.098 z 0.241 s 0.076 } sphere
  { x 0.098 z 0.241 } Sleeve
  { x 0.132 z 0.086 y 0.001 } Forearm
  { x 0.111 y 0.064 z -0.06 s 0.046 } sphere
  { x 0.111 y 0.064 z -0.078 s 0.038 } sphere
}
rule Sleeve {
  11 * { x 0.0035 z -0.016 s 0.979 } UpperArm
}
rule Forearm {
  11 * { x -0.002 y 0.006 z -0.014 s 0.976 } Wrist
}
rule Rib { { s 0.123 } sphere }
rule Thigh { { s 0.100 } sphere }
rule Calf { { s 0.077 } sphere }
rule UpperArm { { s 0.072 } sphere }
rule Wrist { { s 0.056 } sphere }
