# Jardim Carmesim, etapas 2 e 3

**Objetivo:** as poças, a Sanguessuga, o Acólito e a luta contra Akane, sem tela final nova.

**Projeto:** [2026-12-23-jardim-carmesim-design.md](../specs/2026-12-23-jardim-carmesim-design.md)

| Parte | Onde | Conferido por |
|---|---|---|
| Poças e espinhos | `crates/core/src/blood.rs` | `tests/blood.rs` |
| Sanguessuga e Acólito | `enemy.rs`, `trick.rs`, `data/enemies.ron` | `tests/blood.rs` |
| Sequência de golpes de qualquer chefe | `boss.rs` | `tests/boss.rs`, sem mudanças |
| Golpes de Akane | `akane.rs`, `data/akane.ron` | `tests/akane.rs` |
| Uma arena por chefe | `map.rs`, `field.rs`, `data/map.txt` | `tests/map.rs`, `tests/akane.rs` |
| Desenhos | `crates/arte/src/crimson.rs` | `roteiros/akane.txt` |
| Tela, sons e avisos | `crates/game/src` | testes do jogo e `roteiros/akane.txt` |

**Fica para a etapa 4:** Última Gota, Maré Rubra e os textos. Quem já venceu Akane (`flags.akane` no
jogo salvo) recebe a espada ao abrir.
