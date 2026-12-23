# Jardim Carmesim, etapa 1 (o lugar): plano

> **Para quem executa:** use superpowers:executing-plans, tarefa por tarefa. As caixas marcam o andamento.

**Objetivo:** uma região nova a leste das ruínas, atrás de um portal que abre quando Bragar cai, com
fogueira e visual próprios e os inimigos de hoje.

**Estrutura:** `crates/core` ganha o bloco do portal e sabe quais blocos são do Jardim. `crates/game`
usa isso para escolher chão, árvores, água, luz e névoa. `crates/arte` cria quatro folhas novas.

**Tecnologia:** Rust 2024, Macroquad 0.4. Nenhuma dependência nova.

**Design:** `docs/superpowers/specs/2026-12-23-jardim-carmesim-design.md`, seções 4, 9 e 10.

## Regras gerais
- As colunas 0 a 157 do mapa não mudam. Só abre passagem em 158 e 159, nas linhas 37 e 38.
- O jogo salvo continua na versão 1, e salvamentos antigos abrem.
- Nenhuma imagem existente é redesenhada. Só entram arquivos novos.
- Sem poças, inimigos novos, chefe ou espada: são das próximas etapas.
- 60 quadros por segundo.

## Atenção na revisão
- Salvamento em que Bragar já caiu: o portal abre ao carregar, sem precisar lutar de novo.
- Morrer ou descansar depois de abrir: o portal continua aberto.
- Descansar no Jardim, sair e voltar: acorda na fogueira 3.
- Editar `map.txt` sem portal ou sem a fogueira nova: o jogo diz o que falta, em vez de travar.
- Portal fechado: nem esquiva nem investida atravessam.

## Tarefas

### 1. O portal e a fogueira nas regras
**Arquivos:** `crates/core/src/map.rs`, `world.rs`; teste novo `crates/core/tests/garden.rs`

**Oferece:** `Tile::Portal` (`*`), `Marker::Portal` (`Q`), `Marker::Campfire(3)` (`G`),
`Map::open_portal(&mut self)`, `Map::portal_open(&self) -> bool`, `Map::in_garden(&self, Vec2) -> bool`,
`Event::PortalSealed`.

- [x] Testes em um mapa pequeno: `the_portal_is_solid_until_it_opens`,
  `the_garden_is_what_lies_behind_the_portal`, `touching_the_sealed_portal_only_talks`,
  `dodging_does_not_cross_the_sealed_portal`, `a_map_without_the_portal_says_what_is_missing`
- [x] Ver falhar, implementar e ver passar
- `Marker::Portal` não ocupa o bloco: quem barra é o bloco. Ele só responde com o portal fechado.
- O Jardim é o que se alcança da fogueira 3 com o portal fechado, calculado ao montar o mapa.
- `Map::problems` confere os caminhos com o portal aberto.
- `World::populate` ajusta o portal por `flags.bragar`, e a queda de Bragar o abre na hora.

### 2. O mapa
**Arquivos:** `data/map.txt`, `crates/core/tests/map.rs`, `garden.rs`, `journey.rs`

- [x] Testes: tamanho 208×120, borda sólida, tudo alcançável com o portal aberto,
  `the_garden_is_out_of_reach_until_bragar_falls`, `an_old_save_with_bragar_beaten_opens_the_portal`,
  `resting_in_the_garden_survives_a_save`, `dying_keeps_the_portal_open`
- [x] Crescer 48 colunas. Pátio nas linhas 34 a 38, portal na linha 33 voltado para o sul, fogueira
  logo acima, dois lagos e uma clareira ao norte, onde a arena de Akane entra na etapa 3
- [x] O robô não caça quem está atrás do portal fechado

### 3. As imagens
**Arquivos:** `crates/arte/src/land.rs`, `sprites.rs`; `crates/game/src/sprites.rs`

- [x] `garden.png` (128×128, musgo pálido e terra vinho), `blood.png` (128×128, oito quadros),
  `garden_trees.png` (96×128, duas copas vermelhas e duas árvores nuas), `portal.png` (240×176, o
  portal e quatro quadros do véu)
- [x] As funções de água, árvore e portal passam a receber as cores. As folhas de hoje saem idênticas:
  comparar os PNGs gerados antes e depois

### 4. O Jardim na tela
**Arquivos:** `crates/game/src/scenery.rs`, `ground.rs`, `render.rs`, `glow.rs`, `hud.rs`, `texts.rs`,
`session.rs`, `app.rs`, `capture.rs`, `main.rs`; `data/texts.ron`; `roteiros/jardim.txt`; `README.md`

- [x] Testes: a fogueira 3 fica em `Region::Garden`, a pedra e o pátio não; árvores do Jardim só em
  bloco sólido; `closing_the_victory_screen_tells_about_the_portal`; os textos novos cabem na tela
- [x] Blocos sólidos pertencem à região do bloco livre mais próximo, para o vermelho não vazar
- [x] Véu animado com o portal fechado, "E  Tocar o portal" e a fala curta
- [x] Comando `portal` nos roteiros, para fotografar sem vencer Bragar

### 5. Conferir
- [x] `cargo test --workspace`, `cargo clippy --workspace --all-targets` e `cargo fmt --check`
- [x] Fotos do Jardim vistas uma a uma, e as antigas sem mudança
- [x] `medir` no Jardim: 60 quadros por segundo
