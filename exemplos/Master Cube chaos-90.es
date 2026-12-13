
set maxdepth 9

// floor
{z 1 s 280 280 1 color #ffffff } box

{hue 18 sat 0.7 } R1

rule R1 {
  { x  1 y 0 z 0.25 rx 30 ry 20 rz 10 s 0.5 sat 0.7 hue 10} R1
  { x -1 y 0 z 0.25 rx 20 ry 5 rz 30 s 0.5 sat 0.7 hue 10} R1
  { x 0 y  1 z 0.25 rx 10 ry 12 rz 20  s 0.5 sat 0.7 hue 10} R1
  { x 0 y -1 z 0.25 rx 5 ry 20 rz 30 s 0.5 sat 0.7 hue 10} R1

  { x 1 y -1 z 0.25 rx 10 ry 15 rz 35 s 0.5 sat 0.7 hue 10} R1
  { x -1 y -1 z 0.25 rx 9 ry -10 rz -35 s 0.5 sat 0.7 hue 10} R1
  { x 1 y 1 z 0.25 rx -5 ry -8 rz -35 s 0.5 sat 0.7 hue 10} R1
  { x -1 y 1 z 0.25 rx -16 ry 4 rz 35 s 0.5 sat 0.7 hue 10} R1


   box
}


