# Hordas: bandos pelo mapa

Aprovado em 29/12/2026, na conversa.

## Por quê

Orbes, status e árvore estão prontos, mas falta motivo para juntar itens: os inimigos são poucos, só voltam no descanso e quase não há fracos depois da Floresta. O usuário quer "mais inimigos fáceis (...) para criar um sentido para farm realmente".

## O que ele aprovou

- **Onde:** quatro pontos de horda em cada mundo, fora da trilha principal e longe das fogueiras.
- **Quem:** de 8 a 15 versões menores dos inimigos daquele mundo, que caem em um ou dois golpes e batem fraco. Até quatro atacam por vez.
- **Volta:** cerca de um minuto e meio depois de limpo, o bando renasce, sempre fora da tela, sem precisar descansar.
- **Líder:** um em cada quatro bandos traz um inimigo maior, que sempre deixa um orbe e uma peça rara ou melhor, e pode deixar a essência daquele mundo: Viajante, Forja, Sangue ou Veneno.
- **Prêmio:** cada pequeno deixa bem menos peças, uma ou duas por bando. A chance de orbe continua a normal, uns dois a cada três bandos.
- **Frascos e experiência:** o bando inteiro vale uns três inimigos comuns. Bandos muito abaixo do nível do jogador continuam ensinando pouco.
- Os mapas ficam do tamanho atual, e nada muda nos castelos e chefes.

## Fora desta entrega

O sino com ondas, mundos novos, mapas maiores, nível acima de 40, sinal dos bandos no mapa e mudança no save.

## O que não pode acontecer

- Um bando surgir na frente do jogador.
- O chão virar um tapete de peças comuns.
- Frascos e nível saírem de graça.
- Quem segue a trilha ser obrigado a lutar com um bando.

## Caminhos considerados

| Caminho | Troca | |
|---|---|---|
| Bandos pelo mapa | Farm solto, no ritmo de quem joga | **Escolhido por ele** |
| Cerco em ondas, com um sino | Mais tenso, mas parado em um lugar | Fica para depois |
| Os dois | Mais trabalho antes de ele jogar | Fica para depois |

## Escolhas minhas

- **Pequeno:** 80% do tamanho; vida e dano próprios em `enemies.ron`; um quarto da experiência. Não defende, não tem especial, não rodeia e dá um golpe por vez. O sapo pequeno não estoura ao cair, e o pequeno não deixa poça de sangue. A mordida da víbora pequena envenena 40% do normal.
- **Líder:** o campeão daquele tipo, com 60% da vida e 80% do dano dele, e o dobro da experiência de um comum. O nome e as barras aparecem no alto da tela, como os dos campeões. Vem além dos pequenos e conta no limite de 15.
- **Peças dos pequenos:** 30% da chance normal de arma, amuleto, armadura e gota de vida.
- **Essência:** metade dos líderes a deixa.
- **Frascos:** a cada quatro pequenos, um quarto de carga, como um inimigo comum. O líder vale um quarto.
- **Alerta:** quando um do bando vê o jogador, todos vêm.
- **Bando pela metade:** quem sobrou volta ao lugar. O relógio só começa quando o último cai. Descansar, viajar e trocar de mundo trazem todos de volta, como já é com os outros.
- **Distâncias:** 8 blocos da trilha, 20 das fogueiras, 9 dos outros lugares especiais e 25 entre bandos. Ninguém do bando nasce atrás de uma parede, nem de onde já veja a trilha ou a pedra da provação.
