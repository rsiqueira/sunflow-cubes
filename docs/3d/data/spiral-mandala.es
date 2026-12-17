set maxdepth 75

{ y -1 z -1 fy fz hue 3 sat 0.6 } Rule_Leaf
{ y -1 z -1 fy fz hue 3 sat 0.6 } Rule_Tree

rule Rule_Leaf {
  { x -0.82 z 0 y -0.34 rx 1 ry 0 rz 45 s 0.985 sat 0.98 hue 2} Rule_Leaf
  {s 1 0.06 0.1} box
}

rule Rule_Tree {
12 * {y 0. s 1 rx 1 ry 0 rz -30 sat 1 hue 1 } Rule_Leaf
}
