// Cidade de cubos: quarteirões que se dividem em lotes, e em cada lote um prédio de andares
// empilhados, às vezes com recuo. Os prédios azul-claros (#d4ecff) podem virar vidro:
//   sunflow-light render cidade.es --material "#d4ecff=glass" --sun 130 28
set maxobjects 400000

// chão
{ z -1 s 400 400 1 color #d9d4cc } box

// 4 x 4 quarteirões de 8 x 8 (o "s" escala em torno do centro do cubo: o "z" antes dele
// mantém a base no chão)
{ x -16 y -16 z 3.5 s 8 } Grade
rule Grade { 4 * { x 1 } 4 * { y 1 } Quadra }

// a quadra sempre se divide; o lote às vezes
rule Quadra { Divide }
rule Divide {
  { x -0.25 y -0.25 z -0.25 s 0.5 } Lote
  { x  0.25 y -0.25 z -0.25 s 0.5 } Lote
  { x -0.25 y  0.25 z -0.25 s 0.5 } Lote
  { x  0.25 y  0.25 z -0.25 s 0.5 } Lote
}
rule Lote md 4 > Predio { Divide }
rule Lote w 0.7 { Predio }
rule Lote w 0.1 { Praca }

// cada prédio ocupa 84% do lote: o resto vira rua
rule Predio w 3 { { s 0.84 0.84 1 color #f3f0ea } Andar }
rule Predio w 2 { { s 0.84 0.84 1 color #e4ded3 } Andar }
rule Predio w 1 { { s 0.84 0.84 1 color #cfc8bd } Andar }
rule Predio w 1.2 { { s 0.84 0.84 1 color #d4ecff } Torre }

// torre de vidro: um bloco inteiro (andares de vidro empilhados escureceriam a luz que atravessa)
rule Torre w 1 { { z 0.25 s 1 1 1.5 } box }
rule Torre w 1 { { z 0.75 s 1 1 2.5 } box }
rule Torre w 1 { { z 1.25 s 1 1 3.5 } box { z 3.25 s 0.7 0.7 0.5 } box }

// um andar e o próximo: igual, com recuo, ou acabou
rule Andar md 40 {
  { z -0.375 s 1 1 0.25 } box
  { z 0.25 } Andar
}
rule Andar w 0.12 {
  { z -0.375 s 1 1 0.25 } box
  { z 0.25 s 0.8 0.8 1 } Andar
}
rule Andar w 0.14 {
  { z -0.375 s 1 1 0.25 } box
}

// praça: um gramado baixo
rule Praca { { z -0.45 s 0.84 0.84 0.1 color #c9d6b8 } box }
