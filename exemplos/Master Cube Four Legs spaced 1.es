
set maxdepth 9

// floor
{z 1.1 s 280 280 1 color #ffffff } box

{hue 18 sat 0.7 } R1

rule R1 {
  { x 0.74 y 0.74 z 0.25 rx 0 rz 0 s 0.5 sat 0.7 hue 10} R1
  { x 0.74 y -0.74 z 0.25 rx 0 rz 0 s 0.5 sat 0.7 hue 10} R1
  { x -0.74 y -0.74 z 0.25 rx 0 rz 0 s 0.5 sat 0.7 hue 10} R1
  { x -0.74 y 0.74 z 0.25 rx 0 rz 0 s 0.5 sat 0.7 hue 10} R1

   {s 1 1 1} box

}


