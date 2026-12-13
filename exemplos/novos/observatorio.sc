% Observatório. Renderizar com: sunflow-light render exemplos/novos/observatorio.sc
image { resolution 1280 720 aa 0 2 }
camera {
  type pinhole
  eye 1 -9 3.3
  target 0 0 1.15
  up 0 0 1
  fov 44
  aspect 1.777777778
}
light { type sunsky up 0 0 1 sundir -1 0.6 0.85 samples 8 }

shader { name piso type diffuse diff 0.64 0.58 0.46 }
shader { name cobre type shiny diff 0.72 0.13 0.025 refl 0.32 }
shader { name azul type diffuse diff 0.013 0.085 0.21 }
shader { name vidro type glass eta 1.5 color 0.84 0.97 1 }
shader { name prata type mirror refl 0.97 0.98 1 }

object {
  shader piso
  type generic-mesh
  points 4
  -80 -80 0
   80 -80 0
   80  80 0
  -80  80 0
  triangles 2
  0 1 2
  0 2 3
  normals none
  uvs none
}
object { shader prata type sphere c -0.65 0.35 1.52 r 1.52 }
object { shader vidro type sphere c 1.66 -0.42 1.03 r 1.03 }
object { shader cobre type sphere c -2.22 -0.92 0.66 r 0.66 }
object { shader azul type sphere c -0.34 -1.22 0.38 r 0.38 }
object { shader cobre type sphere c 0.38 -1.63 0.27 r 0.27 }
object { shader azul type sphere c 2.6 1.4 0.7 r 0.7 }
object { shader cobre type sphere c 1.28 2.45 0.8 r 0.8 }
