image { resolution 672 376 aa 0 2 }
camera {
  type pinhole
  eye -33 -66 54
  target 9 9 6.6
  up 0 0 1
  fov 42
  aspect 1.787234
}
shader { name stone type diffuse diff 0.04 0.04 0.04 }
shader { name floor type diffuse diff 0.056 0.056 0.056 }

object {
  shader floor
  type generic-mesh
  points 4
  -150 -150 0
   150 -150 0
   150  150 0
  -150  150 0
  triangles 2
  0 1 2
  0 2 3
  normals none
  uvs none
}
object {
  shader stone
  type generic-mesh
  points 8
  0 0 0
  18 0 0
  18 18 0
  0 18 0
  0 0 18
  18 0 18
  18 18 18
  0 18 18
  triangles 12
  0 2 1
  0 3 2
  4 5 6
  4 6 7
  0 1 5
  0 5 4
  1 2 6
  1 6 5
  2 3 7
  2 7 6
  3 0 4
  3 4 7
  normals none
  uvs none
}
