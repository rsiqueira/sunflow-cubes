set maxdepth 75

{ y -1 z -1 fy fz hue 3 sat 0.6 } Rule_Leaf
{ y -1 z -1 fy fz hue 3 sat 0.6 } Rule_Tree

rule Rule_Leaf {
  { x -0.5 z 0 y 0 rx 9 ry 0 rz 130 s 0.97 sat 0.97 hue 2} Rule_Leaf
  {s 0.1 0.8 0.05} box
}

rule Rule_Tree {
44 * {y 0.5 s 1 rx 1 ry 0 rz -30  s 0.9 sat 1 hue 1 } Rule_Leaf
}
