#!/bin/sh
# Refaz, com enquadramento ajustado, os .es sem câmera.
B=target/release/sunflow-light
O=renders/final
$B render "scenes/es/Master Pyramid.es" --up 0 0 -1 --bg "#ffffff" --az -55 --el 30 --zoom 1.3 -o "$O/es-Master Pyramid.png"
$B render "scenes/es/Master Sphere.es" --az -55 --el 30 --zoom 2.0 -o "$O/es-Master Sphere.png"
$B render "scenes/es/master cube 035.es" --az -55 --el 30 --zoom 0.9 -o "$O/es-master cube 035.png"
$B render "scenes/es/Master Cube chaos-half middle.es" --az -55 --el 30 --zoom 1.6 -o "$O/es-Master Cube chaos-half middle.png"
$B render "scenes/es/master cube-higher.es" --az -55 --el 30 --zoom 1.35 -o "$O/es-master cube-higher.png"
