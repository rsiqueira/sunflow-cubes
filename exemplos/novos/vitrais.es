// Vitrais. O índice de refração e as cores dos vidros estão em tools/demos.sh.
// A superfície da bancada está em z = 0.
{ z -1 s 500 500 1 color #cfd5de } box
// Três lâminas de vidro com bordas desencontradas.
{ x -2.6 y 1.1 z 1.05 rz 18 s 1.32 0.38 3.1 color #41c5d9 } box
{ x -1.25 y 1.5 z 1.54 rz -12 s 1.03 0.45 4.08 color #ffc34e } box
{ x -0.14 y 1.9 z 0.86 rz 28 s 1.44 0.36 2.72 color #ff7151 } box
// Uma lente esférica e três pequenas esferas de vidro.
{ x 0.55 y -0.45 z 0.83 s 2.66 color #f4fcff } sphere
{ x -1.66 y -0.9 z 0.18 s 1.36 color #ffc34e } sphere
{ x 2.3 y -1.1 z 0.05 s 1.1 color #41c5d9 } sphere
{ x -0.66 y -1.72 z -0.17 s 0.66 color #ff7151 } sphere
// Rebatedores fora do quadro para dar contorno ao vidro.
{ x -7 y -3 z 3 rz 24 s 0.2 5 7 color #091127 } box
{ x 7 y -2 z 3 rz -18 s 0.2 4 7 color #152038 } box
{ x -5 y -6 z 3 s 1.6 0.2 7 color #ffffff } box
{ x 6 y -6 z 3 s 1 0.2 7 color #ffffff } box
