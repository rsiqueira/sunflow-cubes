
set maxdepth 9

// floor
{z 1 s 280 280 1 color #ffffff } box

{hue 18 sat 0.7 } R1

rule R1 {
  { x  1 y 0 z 0.25 rz 30 s 0.5 sat 0.7 hue 10} R1
  { x -1 y 0 z 0.25 rz 30 s 0.5 sat 0.7 hue 10} R1
  { x 0 y  1 z 0.25 rz 30 s 0.5 sat 0.7 hue 10} R1
  { x 0 y -1 z 0.25 rz 30 s 0.5 sat 0.7 hue 10} R1

  { x 1 y -1 z 0.25 rz 35 s 0.5 sat 0.7 hue 10} R1
  { x -1 y -1 z 0.25 rz -35 s 0.5 sat 0.7 hue 10} R1
  { x 1 y 1 z 0.25 rz -35 s 0.5 sat 0.7 hue 10} R1
  { x -1 y 1 z 0.25 rz 35 s 0.5 sat 0.7 hue 10} R1


   box
}


