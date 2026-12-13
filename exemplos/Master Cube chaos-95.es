
set maxdepth 9

// floor
{z 1 s 280 280 1 color #ffffff } box

{hue 18 sat 0.7 } R1

rule R1 {
  { x  1 y 0 z 0.25 rx 30 ry 40 rz 57 s 0.5 sat 0.7 hue 10} R1
  { x -1 y 0 z 0.25 rx 20 ry 25 rz 30 s 0.5 sat 0.7 hue 10} R1
  { x 0 y  1 z 0.25 rx -10 ry 12 rz -20  s 0.5 sat 0.7 hue 10} R1
  { x 0 y -1 z 0.25 rx 35 ry 20 rz 30 s 0.5 sat 0.7 hue 10} R1

  { x 1 y -1 z 0.25 rx 10 ry 15 rz 35 s 0.5 sat 0.7 hue 10} R1
  { x -1 y -1 z 0.25 rx 19 ry -40 rz -35 s 0.5 sat 0.7 hue 10} R1
  { x 1 y 1 z 0.25 rx -15 ry -28 rz -45 s 0.5 sat 0.7 hue 10} R1
  { x -1 y 1 z 0.25 rx -16 ry 24 rz 35 s 0.5 sat 0.7 hue 10} R1


   box
}


