#!/bin/sh
# Confere que o modo de 2010 (oclusão de ambiente) não mudou e depois renderiza os exemplos novos.
./tools/refs.sh && ./tools/demos.sh "$@"
