// Profundidades ficcionais, em metros. A ordem de mergulho é independente do catálogo.
export const catalog=[
  ['Binary Kite',180,'Cem fitas de cubos','Uma onda percorre cada uma das cem fitas com um pequeno atraso. As pontas continuam a se mover depois que a cabeça muda de direção.',220,'#71e3de'],
  ['Fibonacci Nautilus',65,'Espiral áurea','A cada quarto de volta, o raio da concha é multiplicado pela razão áurea. Observe as câmaras se dilatarem em torno do núcleo âmbar.',293.66,'#ffbc71'],
  ['Menger Medusa',760,'Esponja de Menger','Duas etapas de recorte deixam 400 cubos na coroa. Uma luz pulsa nos canais. Vista de baixo, a medusa tem janelas onde se esperaria encontrar olhos.',196,'#70faff'],
  ['Möbius Ray',320,'Fita de Möbius','Siga a margem turquesa durante duas voltas. Uma meia torção une os lados da asa, que dobra e se desdobra a cada batida.',261.63,'#71e3de'],
  ['Hilbert Serpent',1450,'Curva de Hilbert em 3D','O ponto dourado atravessa uma grade de 8 × 8 × 8 sem visitar duas vezes a mesma posição durante a travessia. O corpo se desfaz no rastro da luz.',146.83,'#ffc177'],
  ['Voronoi Bloom',110,'Células de Voronoi','Cada faceta da pétala reúne os pontos mais próximos de uma semente. Aproxime a câmera para ver a flor abrir as duas coroas de vidro.',329.63,'#fbb3e0'],
  ['Cantor Leviathan',6200,'Conjunto de Cantor','Em cada costela, o terço central de cada arco desaparece três vezes. Alinhe a câmera com a espinha e aproxime-se até entrar no túnel.',73.42,'#f6bc6b'],
  ['Sierpinski Moth',440,'Triângulo de Sierpinski','Quatro gerações de triângulos desenham cada lobo das asas. A dobra viaja da raiz até as extremidades, como numa vela submersa.',349.23,'#d3bbff'],
  ['Tesseract Jelly',3900,'Projeção em quatro dimensões','Dezesseis vértices e 32 arestas giram no plano de uma quarta dimensão. Os cubos trocam de lugar, levando consigo os oito filamentos.',123.47,'#ff97df'],
  ['L-System Hydra',980,'Ramificação recursiva','Nove braços se dividem sete vezes. Os ângulos variam com a corrente e as 1.152 pontas seguem o movimento dos ramos que as sustentam.',174.61,'#ff9768'],
  ['Mandelbulb Urchin',2700,'Mandelbulb de potência oito','Os espinhos nascem na superfície estimada por um teste de escape. Uma onda de retração revela por instantes a casca violeta.',110,'#c3a3ff'],
  ['Binary Choir',5100,'Sincronia coletiva','São 4.608 cubos. Durante alguns segundos os trajetos se alinham e aparece o contorno de um peixe. Logo depois, o cardume se dispersa.',98,'#a2efff']
].map(([name,depth,rule,description,hz,color],index)=>({
  name,depth,rule,description,hz,color,index,number:String(index+1).padStart(2,'0'),
  slug:name.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g,'').replaceAll(' ','-')
}))
