set background #ffffff
{ x -7 y -7 z -7 color #ffffff } Lattice

rule Lattice {
  6 * { x 2 } 6 * { y 2 } 6 * { z 2 } box
}

{ z -6.75 s 240 240 1 color #cecece } box

{ color #050505 } Visitors
rule Visitors {
  { x -2.4 y -8.4 z -5.65 rz -8 s 1.20 } Standing
  { x -1.3 y -8.4 z -5.72 rz -22 s 1.06 } Coat
  { x 5.0 y -10.2 z -5.65 rz 45 s 1.20 } Pointing
  { x 8.4 y -3.8 z -5.68 rz 70 s 1.14 } Standing
  { x 9.15 y -3.4 z -5.72 rz 63 s 1.06 } Coat
}

rule Standing { Body Legs Arms }
rule Coat {
  { s 0.9 1 1 } Body
  { x -0.047 } Leg
  { x 0.047 } Leg
  { s 0.90 1 1 } Arms
  { z -0.022 } Hem
  { z -0.067 } Hem
  { z -0.112 } Hem
  { y -0.065 z 0.433 s 0.062 } sphere
}
rule Hem {
  { x -0.04 s 0.13 } sphere
  { x 0.04 s 0.13 } sphere
}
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
rule Pointing {
  Body Legs Arm
  { x -0.098 z 0.241 s 0.076 } sphere
  { x -0.111 y 0.024 z 0.26 s 0.060 } Reach
}
rule Reach {
  sphere
  21 * { x -0.066 y 0.177 z 0.141 s 0.982 } sphere
  { x -1.33 y 3.55 z 2.82 s 0.68 } sphere
  { x -1.46 y 3.94 z 3.14 s 0.35 } sphere
}
rule Rib { { s 0.123 } sphere }
rule Thigh { { s 0.100 } sphere }
rule Calf { { s 0.077 } sphere }
rule UpperArm { { s 0.072 } sphere }
rule Wrist { { s 0.056 } sphere }
