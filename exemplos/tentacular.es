
set maxdepth 65

// floor
//{x 0 y 0 z -6.5 rx 15 ry 0 rz 0 s 280 280 10 color #ffffff } box
{x 0 y 0 z 1.3 rx 0 ry 0 rz 0 s 280 280 1 color #ffffff } box

{hue -160 sat 0.7 } Rule_Leaf
{hue -160 sat 0.7 } Rule_Tree

rule Rule_Leaf {
  { x -0.5 z 0 y 0 rx 10 ry 0 rz 8 s 0.97 sat 0.97 hue -4} Rule_Leaf
  {s 0.8 0.8 0.05} box
}
rule Rule_Leaf {
  { x -0.5 z 0 y 0 rx 10 ry 0 rz 1 s 0.97 sat 0.97 hue -4} Rule_Leaf
  {s 0.8 0.8 0.05} box
}
rule Rule_Tree {
 12 * {y 0.5 s 1 rx 1 ry 0 rz -30  s 1 sat 1 hue -0.5 } Rule_Leaf
}
