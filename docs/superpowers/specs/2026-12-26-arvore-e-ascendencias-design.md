# Árvore de passivas e ascendências

O usuário pediu as duas juntas em 26/12/2026: "acelere a passive tree e as ascendências, pode escolher tudo e amanhã eu avalio, siga a ideia do POE, não se preocupe com os saves". As escolhas abaixo são do Claude e esperam a avaliação dele.

## O que muda para quem joga

- Cada nível dá um ponto para uma árvore de 180 casas, igual para todas as classes. Cada classe começa em um lugar diferente dela.
- Força, Vigor e Fôlego deixam de existir. A árvore faz o papel deles.
- Cada chefe vencido dá dois pontos de ascendência. No primeiro, o jogador escolhe uma entre duas ascendências da classe.
- Jogos salvos antigos não abrem (versão 8). Nenhum arquivo é apagado.

## A árvore

### Forma

Uma roda de oito estilos. Em cada um, um portão perto do centro:

| Nº | Estilo | Quem começa ali |
|---|---|---|
| 0 | Crítico | Ronin |
| 1 | Esquiva | Assassino |
| 2 | Veneno | ninguém, por enquanto |
| 3 | Fogo | Mago |
| 4 | Magia | Monge |
| 5 | Defesa | Cavaleiro |
| 6 | Postura | Berserker |
| 7 | Sangue | Arqueiro |

- **Anel:** entre dois portões vizinhos há duas casas. O portão da própria classe é grátis; os outros custam um ponto e não dão nada, são passagem.
- **Três caminhos por estilo.** Os dos lados têm cinco casas: pequena, pequena, notável, pequena, notável. O do meio tem sete: pequena, pequena, notável, pequena, pequena, notável, pilar.
- **Arco de fora:** o fim dos caminhos dos lados se liga à quinta casa do meio.
- **Fronteira:** entre dois estilos vizinhos há três casas, pequena, notável, pequena, que misturam os dois. Elas se ligam à segunda casa dos caminhos ao lado. Em quatro das fronteiras a notável leva a um pilar.

São 8 portões, 16 casas de anel, 136 nos caminhos, 24 nas fronteiras e 4 pilares de fronteira: 188, sendo 180 além dos portões. Com 39 pontos se enche um estilo e meio, então ninguém pega tudo.

### Casas

- **Pequena:** um status, na medida desta tabela.
- **Notável:** tem nome e dá o valor de duas a três pequenas, em um a três status.
- **Pilar:** muda uma regra e cobra um preço.

| Status | Pequena | Status | Pequena |
|---|---|---|---|
| Dano | 4% | Chance de crítico | 1,5% |
| Dano de fogo, veneno ou sangue | 6% | Dano do crítico | 8% |
| Dano de skill | 5% | Velocidade de ataque | 2% |
| Dano na postura | 8% | Queimar, envenenar, sangrar | 4% |
| Vida máxima | 3% | Duração | 8% |
| Escudo máximo | 5% | Área | 4% |
| Mana máxima | 5 | Mana por acerto | 6% |
| Fôlego máximo | 5 | Vida por acerto | 0,2% |
| Menos dano recebido | 1% | Vida por derrotado | 1% |
| Volta do fôlego | 5% | Cura recebida | 5% |
| Esquiva mais barata | 3% | Resistências | 6% |
| Velocidade de andar | 2% | Sorte | 5% |

Os temas dos caminhos (esquerda, meio, direita):

| Estilo | Esquerda | Meio | Direita |
|---|---|---|---|
| Crítico | chance de crítico | dano e dano do crítico | velocidade de ataque |
| Esquiva | esquiva barata e andar | fôlego, volta do fôlego e velocidade | sorte, resistências e vida por derrotado |
| Veneno | envenenar e duração | dano de veneno | resistência a veneno e vida |
| Fogo | queimar e duração | dano de fogo e dano de skill | resistência a fogo e área |
| Magia | mana máxima e mana por acerto | dano de skill | área e escudo máximo |
| Defesa | escudo máximo e cura | vida e menos dano | resistências e fôlego |
| Postura | dano na postura | dano e dano na postura | vida e velocidade |
| Sangue | sangrar e duração | dano de sangue | vida por acerto, por derrotado e cura |

Os valores somam com os das peças, com as mesmas contas e os mesmos limites. A aba Status mostra "Árvore" entre as fontes.

### Pilares

"A mais" e "a menos" multiplicam no fim da conta, depois das somas.

| Pilar | Onde | Dá | Cobra |
|---|---|---|---|
| Tudo ou Nada | Crítico | +60% de dano do crítico | Golpe sem crítico causa 20% a menos |
| Passo de Vento | Esquiva | Esquivar custa metade | Segurar a defesa não bloqueia nem apara |
| Praga | Veneno | O limite de doses dobra | Golpe direto causa 25% a menos |
| Coração em Chamas | Fogo | Queimadura 40% mais forte; quem morre queimando passa o fogo a quem está perto | Não envenena nem sangra ninguém |
| Magia de Sangue | Magia | Skills 25% mais fortes | Não há mana: as skills custam vida |
| Muralha | Defesa | +15% de menos dano recebido, e o limite vai a 65% | Anda 10% mais devagar, e a esquiva custa 50% a mais |
| Golpe Certo | Postura | Todo golpe causa 20% a mais, em vida e postura | Nunca dá crítico |
| Pacto Rubro | Sangue | A vida por acerto dobra, e o limite também | Frasco de vida cura metade |
| Lâmina Fantasma | Crítico e Esquiva | Depois de uma esquiva perfeita, o próximo golpe é crítico | 20% a menos de vida máxima |
| Febre | Veneno e Fogo | Quem queima e está envenenado sofre pulsos 50% mais fortes | Golpe direto causa 15% a menos |
| Mente sobre Carne | Magia e Defesa | 30% do dano que chegaria à vida sai da mana | A mana recuperada cai à metade |
| Dor é Força | Postura e Sangue | Até 40% a mais de dano, conforme a vida que falta | Cura recebida 30% menor |

### Pegar e devolver

- Uma casa só pode ser pega se estiver ligada a outra já pega ou ao portão da classe.
- Escolher uma casa distante mostra o caminho mais curto e quanto ele custa. Confirmar pega o caminho todo, se houver pontos.
- Devolver uma casa custa 5 fragmentos, e só vale se nenhuma outra ficar solta. Até o nível 10 é grátis.
- "Devolver tudo" custa a soma, e pede confirmação.

## Ascendências

Cada chefe vencido dá 2 pontos, 6 hoje. Cada ascendência tem quatro ramos de duas casas: uma pequena e uma notável. Com seis pontos se pegam três das quatro notáveis.

Escolher vale para o personagem. Trocar de ascendência, na aba Árvore, devolve os pontos e custa 100 fragmentos.

A pequena de cada ramo dá o status entre parênteses, no valor de duas pequenas da árvore.

### Ronin

**Duelista**: uma luta por vez.
- Lâmina sem Fim (velocidade): a sequência de acertos vai a 15.
- Primeiro Corte (chance de crítico): o primeiro acerto em cada inimigo é crítico.
- Resposta (dano): contra-ataques causam 40% a mais e devolvem 15 de fôlego.
- Calma (dano do crítico): com a sequência cheia, 10% a mais de dano.

**Andarilho**: duas armas, um estilo.
- Troca Viva (velocidade): trocar de arma dá 20% a mais de dano por 4 segundos.
- Duas Memórias (dano): a arma guardada dá metade dos status dela.
- Corte de Passagem (mana por acerto): o golpe de troca devolve 12 de mana.
- Passo Firme (vida): levar um golpe tira só metade da sequência.

### Cavaleiro

**Baluarte**: o escudo que bate de volta.
- Porta Fechada (menos dano): bloquear gasta metade do fôlego.
- Peso Guardado (dano na postura): guarda até 5 impactos.
- Espinhos de Aço (dano): bloquear fere quem bateu, com 60% de um golpe leve.
- Pedra Viva (vida): depois de aparar, 25% menos dano por 3 segundos.

**Paladino**: o escudo de energia.
- Luz que Volta (escudo): bloquear ou aparar devolve 8% do escudo.
- Vigília (escudo): o escudo começa a voltar na metade do tempo.
- Juízo (dano de skill): com o escudo cheio, 20% a mais de dano.
- Manto (vida): 10% da vida máxima vira também escudo, sem perder a vida.

### Berserker

**Sanguinário**: perto da morte.
- Fúria Rubra (dano): a força da classe chega ao máximo com metade da vida.
- Banquete (vida por derrotado): derrotar alguém cura 6% da vida.
- Ferida Aberta (sangrar): abaixo de metade da vida, a vida por acerto dobra.
- Hoje Não (vida): um golpe fatal deixa com 1 de vida e 2 segundos sem levar dano, uma vez por descanso.

**Colosso**: cada golpe pesa.
- Terremoto (área): o pesado que acerta fere em volta com 40% do dano.
- Quebra-Ossos (dano na postura): quem está com a postura quebrada sofre 25% a mais.
- Inabalável (menos dano): nada interrompe um pesado já começado.
- Gigante (vida): 10% a mais de vida e de dano na postura.

### Assassino

**Peçonhento**: o veneno trabalha sozinho.
- Dose Dupla (envenenar): cada dose vale por duas.
- Lâmina Suja (chance de crítico): crítico sempre envenena.
- Contágio (duração): quem morre envenenado passa as doses a quem está perto.
- Mão Fria (dano de veneno): o golpe preparado causa 25% a mais em envenenados.

**Sombra**: um golpe só.
- Golpe de Misericórdia (dano do crítico): o golpe preparado é sempre crítico.
- Sem Rastro (andar): derrotar alguém prepara o próximo golpe.
- Passo Vazio (esquiva): com o golpe preparado, esquivar não gasta fôlego.
- Fim da Linha (dano): 25% a mais em quem tem menos de 30% da vida.

### Arqueiro

**Atirador**: longe e certeiro.
- Olho Distante (dano): o Olho de Falcão vai a 45%.
- Alvo Parado (chance de crítico): depois de 1 segundo sem andar, 15% a mais de dano.
- Ponta Dura (dano do crítico): longe, todo disparo tem mais 15% de chance de crítico.
- Fôlego de Caça (fôlego): acertar de longe devolve 4 de fôlego.

**Caçador**: a presa sangra.
- Presa Marcada (dano de sangue): o último inimigo ferido sofre 12% a mais.
- Rastro (andar): sangramento em alguém dá 10% de velocidade de andar.
- Ferida Velha (sangrar): o sangramento da chance dura o dobro.
- Recolher (vida por derrotado): derrotar quem sangra devolve 10 de mana e 3% da vida.

### Mago

**Piromante**: tudo queima.
- Combustão (queimar): quem morre queimando explode, com 60% de um golpe leve em volta.
- Fogo Vivo (dano de fogo): skills causam 20% a mais em quem queima.
- Brasa Fértil (mana): derrotar quem queima devolve 12 de mana.
- Pele de Cinza (resistência a fogo): com alguém queimando por perto, 12% menos dano.

**Arcanista**: a mana é tudo.
- Eco Arcano (dano de skill): a Ressonância vai a 45%.
- Fonte (mana): a mana volta 50% mais rápido.
- Quarta Palavra (área): cada quarta skill não custa mana.
- Véu Arcano (escudo): gastar mana devolve em escudo 30% do gasto, se houver escudo.

### Monge

**Mestre do Ki**: juntar e soltar.
- Ki Aceso (dano de skill): a skill paga com Ki causa 35% a mais.
- Centro (menos dano): levar um golpe tira só 1 de Ki.
- Vento que Junta (esquiva): esquiva perfeita dá 1 de Ki.
- Sopro (cura): a skill paga com Ki cura 5% da vida.

**Punho de Ferro**: o corpo como arma.
- Corpo Fechado (menos dano): cada Ki guardado dá 2% de menos dano.
- Punho Cheio (velocidade): com o Ki cheio, 15% a mais de velocidade de ataque.
- Onda (área): com o Ki cheio, o pesado que acerta fere em volta com 40% do dano.
- Osso e Vontade (vida): 10% a mais de vida, e o fôlego volta 15% mais rápido.

## Telas

- **Aba Árvore**, no Tab, entre Skills e Status. Mostra a roda inteira ou aproximada. As setas vão à casa vizinha naquela direção; o painel diz o que ela dá, o caminho e o custo.
- Casas pegas brilham na cor do estilo; as ligadas a uma pega ficam claras; as demais, apagadas. Notáveis são maiores, e pilares têm moldura própria.
- **Realçar:** percorre os 30 status e acende as casas que os dão.
- A ascendência fica no miolo da roda e abre com um comando. A escolha mostra as duas, com as quatro notáveis de cada, logo depois do bônus do chefe. Pode ser adiada.
- O aviso de pontos aponta para a aba Árvore. A aba Status fica só para ver.
- Quem escolhe a classe vê onde ela começa na árvore.

## Equilíbrio

- Gastar todos os pontos em ataque rende, no nível 30, entre 90% e 120% do que Força rendia; em vida, entre 90% e 120% do que Vigor rendia.
- Chefes com pontos gastos por um robô atento: mesmo tempo da entrega anterior, com até 10% de diferença.
- Nenhum pilar é obrigatório nem inútil: com a montagem certa, rende de 10% a 35% a mais do que gastar os mesmos pontos sem ele.
- As duas ascendências de cada classe ficam a até 20% uma da outra no que fazem de melhor. Três notáveis somam entre 15% e 45% de força.
- Quem só aperta ataque continua perdendo para Murasaki: no máximo 2 de 20.
- As sete classes terminam o jogo, com a árvore e sem ela.

## Fora daqui

Joias na árvore, terceira ascendência, classe para o portão do Veneno, armas únicas novas.
