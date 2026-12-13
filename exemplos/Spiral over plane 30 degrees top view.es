
set maxdepth 40

// floor
{x 1 s 1 280 280 color #ffffff } box

{hue 228 sat 0.5 } Rule_Leaf
{hue 228 sat 0.5 } Rule_Tree

rule Rule_Leaf {
  { x -0.3 z 0 y 0.05 rx 0 ry 0 rz 9 s 0.9 sat 0.8  hue -4} Rule_Leaf
  {s 0.4 1 0.2} box
}

rule Rule_Tree {

80 * {y 0.6 s 0.95 rx 30  sat 0.93 hue -3 } Rule_Leaf

}
