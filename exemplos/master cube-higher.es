
set maxdepth 11

// floor
{z 1.6 s 280 280 1 color white } box

{hue 18 sat 0.7 } R1

rule R1 {
  { x  1.0 z 0.5 s 0.5 sat 0.7 hue 10} R1
  { x -1.0 z 0.5 s 0.5 sat 0.7 hue 10} R1

  { y  1.0 z 0.5 s 0.5 sat 0.7 hue 10} R1
  { y -1.0 z 0.5 s 0.5 sat 0.7 hue 10} R1

   box
}

