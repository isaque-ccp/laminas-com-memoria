# Reinos, etapa 1: as portas, o pântano e o Ninho de Escamas

**Objetivo:** visitar o Pântano de Murasaki e o castelo dela, cada um em um mapa próprio.
**Desenho:** [2026-12-23-reinos-e-serpente-design.md](../specs/2026-12-23-reinos-e-serpente-design.md)
**Execução:** direta, nesta sessão.

## Decisões
- `Place` diz o lugar: `World`, `Swamp`, `Nest`. Cada um tem um mapa em `data/`.
- `World.map`, `World.seen` e `World.drops` são sempre os do lugar atual. Os outros ficam em
  `World.lands` e trocam de posição ao passar por uma porta.
- `Marker::Exit(lugar)` é a porta: pisar nela leva ao outro mapa, ao lado da porta que volta.
- O pântano fica atrás de um espinheiro (`Tile::Briar`), que some quando Akane cai.
- Entrar em um castelo acende a fogueira da entrada. Entrar em qualquer lugar salva.
- O arquivo salvo ganha só um campo novo, com valor padrão. Os antigos continuam abrindo.
- O cenário dos três lugares é pintado ao abrir o jogo, para a porta não travar. A tela clareia aos
  poucos do outro lado.

## Tarefas
- [x] Regras: lugares, portas, espinheiro, fogueiras em qualquer mapa, arquivo salvo.
- [x] Mapas `data/swamp.txt` e `data/nest.txt`, e a trilha no oeste do mapa atual.
- [x] Artes: chão, água de veneno, árvores, ossos, fachada, muros e pilares do castelo.
- [x] Jogo: luz, névoa, troca de lugar, mapa do M, avisos e textos.
- [x] Conferir: caminhos possíveis, salvos antigos, robô, fotos e quadros por segundo.

## O que pode dar errado e precisa de teste
1. Cair no pântano e acordar em outro mapa.
2. Abrir um jogo salvo cuja última fogueira está no castelo.
3. Voltar pela porta e ser levado de novo na mesma hora.
4. Perder os amuletos deixados no chão do outro lugar.
5. Um jogo salvo que já venceu Akane: o espinheiro precisa estar aberto.
