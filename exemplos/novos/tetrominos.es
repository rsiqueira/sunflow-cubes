{ x -0.5 y -0.5 z 3.5 color #333333 s 7 } Exhibition
rule Exhibition {
  { x -0.35 y -3.55 rz -38 } Zigzag
  { x -4.1 y 0.9 rz -28 } Tee
  { x 3.75 y -0.55 rz 44 } Elbow
  { x 0.25 y 3.8 rz -35 } Step
}

rule Zigzag {
  { x -0.5 y -0.5 s 2 1 1 } box
  { x 0.5 y 0.5 s 2 1 1 } box
}
rule Tee {
  { z 1 s 1 1 3 } box
  { x 1 z 1 } box
}
rule Elbow {
  { x 0.5 z 1 s 1 1 3 } box
  { x -0.5 } box
}
rule Step {
  { x 0.5 s 2 1 1 } box
  { x -0.5 z 1 s 2 1 1 } box
}
