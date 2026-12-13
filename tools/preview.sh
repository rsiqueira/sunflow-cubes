#!/bin/sh
B=target/release/sunflow-light
# g = 24
$B kite --size 960x540 --quick --eye -8 -22 20 --look 30 12 9 --fov 55 -o renders/prev-kite-a.png
$B kite --size 960x540 --quick --eye -4 -14 18 --look 40 14 8 --fov 60 -o renders/prev-kite-b.png
$B kite --size 960x540 --quick --eye 10 -16 26 --look 45 14 6 --fov 55 -o renders/prev-kite-c.png
