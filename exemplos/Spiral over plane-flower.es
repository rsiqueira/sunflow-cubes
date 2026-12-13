
set maxdepth 34

// floor
//{x 0 y 0 z -6.5 rx 15 ry 0 rz 0 s 280 280 10 color #ffffff } box
{x 0 y 0 z -0.8 rx 0 ry 0 rz 0 s 280 280 1 color #ffffff } box

{hue 228 sat 0.5 } Rule_Leaf
{hue 228 sat 0.5 } Rule_Tree

rule Rule_Leaf {
  { x -0.3 z 0 y 0.05 rx 0 ry 6 rz 10 s 0.94 sat 0.88 hue -9} Rule_Leaf
  {s 3.5 1 0.1} box
}

rule Rule_Tree {

80 * {y 0.6 s 0.97 rx 1 ry 1 rz 50   sat 0.96 hue -0.5 } Rule_Leaf

}
