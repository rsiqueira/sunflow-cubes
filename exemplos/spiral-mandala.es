
set maxdepth 75

// floor
//{x 0 y 0 z -6.5 rx 15 ry 0 rz 0 s 280 280 10 color #ffffff } box
{x 0 y 0 z 1.1 rx 0 ry 0 rz 0 s 280 280 1 color #ffffff } box

{hue 3 sat 0.6 } Rule_Leaf
{hue 3 sat 0.6 } Rule_Tree

rule Rule_Leaf {
  { x -0.82 z 0 y -0.34 rx 1 ry 0 rz 45 s 0.985 sat 0.98 hue 2} Rule_Leaf
  {s 1 0.06 0.1} box
}

rule Rule_Tree {
12 * {y 0. s 1 rx 1 ry 0 rz -30 sat 1 hue 1 } Rule_Leaf
}
