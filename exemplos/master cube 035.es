
set maxdepth 9

// floor
{z 1 s 280 280 1 color white } box

{hue 18 sat 0.7 } R1

rule R1 {
  { x  0.31 z 0 s 0.5 sat 0.7 hue 10} R1
  { x -0.31 z 0 s 0.5 sat 0.7 hue 10} R1

  { y  0.31 z 0 s 0.5 sat 0.7 hue 10} R1
  { y -0.31 z 0 s 0.5 sat 0.7 hue 10} R1

   box
}


