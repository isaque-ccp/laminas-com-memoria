# Espadas com personalidade (parte 1)

## Por quê
As seis espadas usavam só três jeitos de lutar, e cada técnica era um botão de dano. Quem joga
deve sentir a diferença ao trocar de espada e reconhecer o antigo dono no jeito de lutar.

## Fora desta parte
Esquiva perfeita, finalizações, combos com pesado e ataques novos dos inimigos ficam para a parte 2.
O mapa, a história e o formato do jogo salvo não mudam.

## Caminhos considerados
1. **Um medidor próprio por espada (escolhido):** cada uma guarda algo diferente e gasta de um
   jeito diferente. Usa os botões que já existem.
2. Uma árvore de habilidades por espada: mais escolhas, mas longe da luta e com mais telas.
3. Só trocar números e efeitos: barato, mas as espadas continuariam iguais na mão.

## As espadas
| Espada | O que guarda | Como gasta |
|---|---|---|
| Vento Raso | Vento, até 5: um por acerto, dura 2 s | +6% de passo e golpes leves 4% mais rápidos por ponto. Parar ou apanhar zera |
| Quebra-Muro | Carga do pesado: nível 2 em 0,5 s, nível 3 em 1 s, solta sozinho em 1,5 s | Força 1,8 / 2,6 / 3,6. Carregando ou cortando, leva o dano mas não é interrompido |
| Agulha | Pontos no inimigo, até 6, por 6 s: um por acerto leve ou de técnica | O pesado estoura todos a até 140 px: 0,35 de força por ponto, e puxa o inimigo |
| Lua Partida | Lua, até 3: uma fase por terceiro golpe do combo que acerta | Cheia: o pesado corta tudo em volta e é sempre crítico |
| Espinho da Rainha | Rosas, até 3: uma por aparo | O próximo acerto gasta todas: 4 pulsos de 0,45 por rosa, um a cada 1/3 s |
| Juramento | Força dos golpes bloqueados, até 60 | O pesado devolve: +1 de força a cada 25, mais alcance e empurrão |

## As técnicas
| Técnica | Regra |
|---|---|
| Passo Cortante | Se acertar, a técnica apertada de novo emenda outro passo sem gastar carga, até 3. Força 1,6 / 1,6 / 2,4. Sem direção, vira para o inimigo mais próximo |
| Tremor | A onda de antes e um muro de três pedras à frente por 6 s. Segura inimigos e quem anda. Pesado ou técnica o quebra em 5 estilhaços de força 0,8. Bragar o quebra ao atacar e fica aberto |
| Mil Pontos | Costura o alvo a até 3 inimigos a 80 px por 5 s: metade do dano de um passa aos outros |
| Crescente | Vai 120 px, ou até a parede, e volta para a mão, cortando nos dois caminhos com força 1,4 |
| Roseira | Responde aos golpes por 1 s e prende quem atacou por 2 s. Com a Espinho, cada resposta guarda uma rosa. Bragar só descansa |
| Investida | Carrega quem estiver na frente. Contra uma parede, esmaga: mais 1,5 de força e 40 de postura. Bragar é pesado demais para ser carregado |

## O que se vê e se ouve
Um medidor por espada acima dos espaços das espadas, efeitos no corpo do jogador e dos inimigos,
e um som de golpe para cada espada. Medidor cheio avisa com som e brilho.

## Limites
Nada disso entra no jogo salvo. O robô precisa terminar o jogo com as três classes, sem ficar muito
mais rápido que antes. 60 quadros por segundo.
