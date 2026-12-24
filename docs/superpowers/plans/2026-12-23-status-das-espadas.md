# Status das espadas e coleta manual: plano da etapa 1

> **Para agentes:** SUB-SKILL OBRIGATÓRIA: superpowers:subagent-driven-development ou superpowers:executing-plans, tarefa por tarefa. Os passos usam caixas (`- [ ]`).

**Objetivo:** cada espada vira uma peça com status sorteados e limitados pela raridade, que o jogador escolhe pegar, reciclar ou deixar no chão.

**Arquitetura:** um tipo novo, `Gear`, guarda uma peça de qualquer equipamento. O jogador tem uma lista de peças e, para cada arma, a peça em uso; `equipped` continua dizendo só qual arma está em cada mão, porque as duas nunca são iguais. As regras ficam em `crates/core`; telas, controles e som, em `crates/game`.

**Tecnologia:** Rust, Macroquad, serde e RON. Nenhuma dependência nova.

**Desenho:** `docs/superpowers/specs/2026-12-23-status-das-espadas-design.md`. Quem executa lê os dois.

## Regras gerais

- Textos do jogo e comentários em português; nomes no código em inglês, como já é. Comentário só quando explica um porquê.
- Tier máximo por grau: I, II, III, III, IV, V, V. Número de status: 1, 2, 2, 3, 3, 4, 4. Não mudam.
- Dano por grau (`EDGE`): `[1.0, 1.03, 1.06, 1.10, 1.15, 1.20, 1.25]`.
- Tela de 320×180. Nenhum texto sai da área.
- Save na versão 4; lê da 1 à 4. Nunca usar nem alterar os saves reais em `~/Library/Application Support/laminas-com-memoria/`: testes usam pasta temporária.
- Ao fim de cada tarefa, `cargo test --workspace` passa inteiro e o jogo compila sem avisos novos.
- Um teste antigo só muda quando o desenho muda aquela regra. Nunca afrouxar um teste para ele passar.
- A árvore tem trabalho do usuário ainda não gravado. Não usar `git stash`, `checkout`, `restore`, `reset` nem `clean`. Só gravar commits se o usuário autorizar, e sem creditar o Claude.
- Quem executa uma tarefa não inicia outros agentes.

## Pontos de revisão

Casos que o desenho não cita e que mais atrapalhariam quem joga. Cada um tem teste na tarefa indicada.

1. Chegar a uma peça já segurando E não a recicla: o toque precisa começar nela (tarefa 5).
2. Duas peças no mesmo ponto: um toque leva só uma (tarefa 5).
3. Cair ou atravessar um portal com E apertado cancela, sem pegar nem reciclar (tarefa 5).
4. Marcar todas as cópias de uma arma para reciclar: uma sempre fica (tarefa 2).
5. Save antigo com milhões de cópias abre rápido e sem estourar a conta dos fragmentos (tarefa 2).

## Arquivos

| Arquivo | Papel |
|---|---|
| `crates/core/src/gear.rs` (novo) | A peça, os status, o sorteio, a melhoria e a comparação |
| `crates/core/src/relic.rs` (novo) | Os seis efeitos durante a luta |
| `crates/core/src/ground.rs` (novo) | Coleta: foco, toque, segurar, peças que ficam salvas |
| `crates/core/src/blades.rs`, `workshop.rs`, `loot.rs`, `save.rs`, `player.rs`, `strike.rs`, `world.rs` | Passam a usar a peça |
| `crates/game/src/spoils.rs`, `hud.rs`, `audio.rs`, `session.rs`, `controls.rs` | Ficha, aura, som e tecla |
| `crates/game/src/backpack.rs`, `menus.rs`, `screens.rs`, `app.rs`, `storage.rs` | Mochila, armas, Forja, baú e cópia do save |
| `data/loot.ron` | Faixas, chances e textos |

---

### Task 1: a peça e o sorteio

**Arquivos:** criar `crates/core/src/gear.rs` e `crates/core/tests/gear.rs`; mudar `lib.rs`, `loot.rs` (`LootDef`), `data.rs` (validação) e `data/loot.ron`.

**Produz:**

```rust
pub enum AffixKind { Edge, Keen, Weight, Rhythm, Guard, Thirst, Light } // Fio, Precisão, Peso, Ritmo, Guarda, Sede, Leveza; com ALL
pub struct Affix { pub kind: AffixKind, pub tier: u8, pub value: u32 }  // tier de 1 a 5; Copy
pub enum Effect { GhostCut, Echo, Ruin, Harvest, LastThread, Bastion }  // com ALL
pub type GearId = u32;
pub struct Gear { pub id: GearId, pub item: Item, pub rarity: Rarity, pub affixes: Vec<Affix>, pub effect: Option<Effect>, pub favorite: bool }
impl Gear {
    pub fn plain(id: GearId, item: Item, rarity: Rarity) -> Self;            // sem status nem efeito
    pub fn roll(id: GearId, item: Item, rarity: Rarity, loot: &LootDef, rng: &mut Rng) -> Self;
    pub fn raise(&mut self, loot: &LootDef, rng: &mut Rng) -> bool;           // sobe um grau; false na celestial
    pub fn value(&self, kind: AffixKind) -> u32;                             // 0 se não tem
    pub fn sword(&self) -> Option<SwordId>;
    pub fn pace(&self, data: &GameData) -> f32;                              // base / light_s * EDGE * (1 + Fio/100); 0 se não é arma
}
impl Rarity { pub fn top_tier(self) -> u8; pub fn affixes(self) -> usize; }
pub struct Comparison { pub pace: i32 /* % */, pub rows: Vec<(AffixKind, u32, u32)> }  // rows: (tipo, nova, atual), só tipos presentes em uma das duas
pub fn compare(new: &Gear, old: Option<&Gear>, data: &GameData) -> Comparison;
```

`LootDef` ganha `affixes: Vec<AffixDef { kind, name, tiers: [(u32, u32); 5] }>`, `odds: [[u32; 5]; 7]` e `effects: Vec<EffectDef { kind, name, text }>`. Valores: tabelas do desenho. `GameData::parse` recusa faixa vazia ou invertida, tipo faltando, linha de `odds` que não some 100 e chance acima do `top_tier` do grau.

- [ ] **Passo 1: testes que falham**, com 20.000 sorteios por grau:
  - `no_grade_passes_its_top_tier`: todo tier é `<= rarity.top_tier()` e todo valor está na faixa do tier.
  - `affixes_never_repeat_and_match_the_grade`: tipos distintos e `len() == rarity.affixes()`.
  - `only_mythic_and_celestial_reach_tier_five_or_have_effects`: nos graus abaixo, `effect == None` e nenhum tier 5; em mítica e celestial, `effect.is_some()` e os seis efeitos aparecem.
  - `every_celestial_has_a_tier_five`.
  - `odds_follow_the_table`: a frequência de cada tier fica a até 2 pontos da tabela, menos na celestial, em que o V só pode ficar acima.
  - `raising_keeps_what_the_piece_had`: de comum até celestial, os status antigos continuam na lista (na celestial, um pode ter virado V), as quantidades batem com o grau, o efeito surge na mítica e continua o mesmo; `raise` na celestial devolve `false`.
  - `comparison_covers_weapons_of_different_speeds`: `compare` de uma comum do Veneno contra uma rara do ferreiro dá `pace > 0`; contra si mesma, 0.
  - em `tests/data.rs`: `loot_tables_that_break_the_ceiling_are_refused`.
- [ ] **Passo 2:** `cargo test -p laminas-core --test gear` falha por falta do módulo.
- [ ] **Passo 3: implementar.** O sorteio: tipos sem repetição, tier por `odds`, valor uniforme na faixa. Celestial sem V: um status ao acaso sobe para o tier 5 com valor novo.
- [ ] **Passo 4:** `cargo test --workspace` passa.

### Task 2: o jogador guarda peças, a fusão sai e o save vira 4

**Arquivos:** `player.rs`, `blades.rs`, `workshop.rs`, `loot.rs`, `save.rs`, `world.rs`, `dens.rs`; em `game`, `storage.rs`, `session.rs`, `app.rs`, `backpack.rs`, `menus.rs` (só o necessário para compilar e funcionar). Testes: `blades.rs`, `workshop.rs`, `loot.rs`, `save.rs`, `memory.rs`, `balance.rs`.

**Produz:**

```rust
// Player: sai `blades`; entram
pub(crate) gear: Vec<Gear>, pub(crate) in_use: [Option<GearId>; SwordId::ALL.len()], pub(crate) next_gear: GearId, pub(crate) dice: Rng
pub fn gear(&self) -> &[Gear];
pub fn gear_by(&self, id: GearId) -> Option<&Gear>;
pub fn gear_of(&self, sword: SwordId) -> Option<&Gear>;       // a em uso; se sumiu, a de maior grau
pub fn equip_gear(&mut self, slot: usize, id: GearId) -> bool; // marca como em uso e chama equip
pub fn edge(&self, sword: SwordId) -> f32;                    // EDGE do grau em uso, sem o Fio
pub fn copies(&self, sword: SwordId, rarity: Rarity) -> u32;  // continua, contando peças

// World
pub fn roll_gear(&mut self, item: Item, rarity: Rarity) -> Gear;               // usa player.dice, não `luck`
pub fn collect_gear(&mut self, gear: Gear, events: &mut Vec<Event>);
pub fn collect_blade(&mut self, blade: Blade, events: &mut Vec<Event>);         // continua: sorteia e guarda
pub fn upgrade(&mut self, target: Upgrade) -> bool;  // enum Upgrade { Gear(GearId), Charm(CharmKind) }
pub melted: u32                                       // cópias que viraram fragmentos ao abrir um save antigo

// workshop: Piece vira
pub enum Piece { Gear(GearId), Charm { kind: CharmKind, rarity: Rarity, index: u32 } }
pub fn toggle_favorite(&mut self, piece: Piece); pub fn protected(&self, piece: Piece) -> bool;
pub fn preview_pieces(&self, &[Piece]) -> Option<Salvage>; pub fn recycle_pieces(&mut self, &[Piece]) -> Option<Salvage>;
pub fn leftovers(&self) -> Vec<Piece>;                // o que "Reciclar sobras" levaria

// save
pub const SAVE_VERSION: u32 = 4; pub fn version_of(text: &str) -> Option<u32>;
```

`Prize::Blade` passa a levar `Gear`, já sorteada; `Prize` deixa de ser `Copy`. `Event::Armed` ganha `gear: GearId` e mantém `blade` e `new`. Saem `forge_*`, `forgeable*`, `Rarity::fee`, `FORGE`, `fuse_hint` e as teclas de fusão, para armas e amuletos. `dice` nasce da semente da partida, sem consumir `luck`, para não mudar os sorteios atuais.

Regras da migração (versões 1 a 3): cada contador vira peças com `Gear::roll`, usando um `Rng` próprio semeado por `steps`, classe e arma. No máximo 20 por arma, das de maior grau para as de menor; o resto rende `rarity.value()` em fragmentos, com soma que não estoura e sem percorrer cópia por cópia. Em uso fica a de maior grau. Favorito de arma marca todas as peças dela, e `workshop.favorites` fica só com amuletos. Arma conhecida sem nenhuma cópia ganha uma comum.

- [ ] **Passo 1: testes que falham:**
  - `the_piece_in_hand_counts_and_not_the_best_one`: com uma celestial e uma comum da mesma arma, `equip_gear` na comum faz `gear_of` devolver a comum e `edge == 1.0`.
  - `a_new_copy_never_takes_the_place_of_the_one_in_use`.
  - `a_weapon_remembers_its_last_piece`: equipar outra arma na mesma mão e voltar com `equip` traz a peça anterior.
  - `the_last_copy_the_favorites_and_the_hands_stay`: `preview_pieces` com todas as cópias de uma arma fora das mãos devolve `None`; sem uma delas, aceita. Vale também para a peça na mão e para a favorita.
  - `leftovers_stop_at_rare`: épica ou melhor nunca entra; amuletos seguem a regra de hoje.
  - `upgrading_a_piece_charges_once`: preço `2 * value` do próximo grau; sem fragmentos, nada muda.
  - save: `gear_survives_closing_the_game` (status, efeito, favorita, em uso, próximo número); `old_saves_become_pieces` para as versões 1, 2 e 3, com o mesmo nível, domínio, armas nas mãos, amuletos e quantidade por grau; `opening_an_old_save_twice_gives_the_same_pieces`; `an_old_save_with_millions_of_copies_keeps_twenty` (contador `u32::MAX`, abre em menos de 1 s, fragmentos saturam e `melted` diz o número, também saturado); `impossible_pieces_are_refused` (número repetido, tier acima do grau, status repetido, status demais, valor fora de 1 a 100, efeito abaixo da mítica, em uso que não existe).
  - `storage.rs`: `an_old_save_is_copied_before_it_is_replaced`: `store` sobre um arquivo de versão menor cria `save.versao-3.ron` (ou `save.versao-3-2.ron` se já houver) com o texto original; se a cópia falha, `store` devolve erro e o original fica intacto; sobre a versão 4, não cria cópia.
- [ ] **Passo 2:** os testes novos falham.
- [ ] **Passo 3: implementar.** Ao abrir um save com `melted > 0`, a sessão avisa: `"{n} cópias antigas viraram fragmentos"`. A mochila lista peças da mais alta para a mais baixa e mantém os filtros.
- [ ] **Passo 4:** adaptar os testes antigos de fusão e de contadores; apagar só os que testam a fusão. `a_better_rarity_hits_harder` usa `Gear::plain` e os números do `EDGE` novo.
- [ ] **Passo 5:** `cargo test --workspace` passa, e `rg -i "forjar|forgeable|fuse_hint" crates` não acha a fusão.

### Task 3: os status na luta

**Arquivos:** `player.rs`, `strike.rs`, `loot.rs`, `trick.rs`. Teste: criar `crates/core/tests/affixes.rs`.

**Consome:** `gear_of`, `Gear::value`, `player.dice`. **Produz:** `Player::affix(&self, kind: AffixKind) -> f32`, da arma na mão: fração nos percentuais e pontos em `Thirst`.

- [ ] **Passo 1: testes que falham.** Cada um põe na mão uma `Gear::plain` com um status só e compara com a mesma peça sem ele:
  - `edge_adds_to_the_fang`: o dano usa `1 + bonus.damage + Fio`, somados, e não multiplicados.
  - `weight_shakes_more`, `guard_softens`, `light_dodges_cost_less`, `thirst_heals_on_defeat`: somam com o amuleto do mesmo papel.
  - `rhythm_brings_breath_back_sooner`: com 28%, recuperar o mesmo fôlego leva 1/1,28 do tempo, sem mudar a espera depois de gastar.
  - `keen_doubles_about_its_share_of_the_blows`: com 9%, entre 7% e 11% de 5.000 golpes saem críticos; um golpe já crítico continua valendo o dobro, nunca o quádruplo.
  - `only_the_weapon_in_hand_counts`: trocar de arma troca os status e não muda `hp`, `max_hp` nem `max_stamina`.
- [ ] **Passo 2:** falham.
- [ ] **Passo 3: implementar.** O crítico é sorteado uma vez por ataque, quando ele começa, em um ponto só por onde passam todos os ataques do jogador (leve, pesado, técnica, troca, contra-ataque e golpe final).
- [ ] **Passo 4:** `cargo test --workspace` passa, inclusive `balance`.

### Task 4: os efeitos das míticas e celestiais

**Arquivos:** criar `crates/core/src/relic.rs` e `crates/core/tests/relics.rs`; mudar `player.rs`, `strike.rs`, `world.rs`, `trick.rs` e, em `game`, `session.rs` e `render.rs` para mostrar.

**Produz:** `Player::relic(&self) -> Option<Effect>` (da arma na mão); `RelicState { lights: u8, harvest: u32, bastion: u32 }` em `Player`; `Echo::Relic`; `Event::Relic { effect: Effect, pos: Vec2 }`.

| Efeito | Regra exata |
|---|---|
| GhostCut | Em cada `PerfectDodge`, fere quem estiver a até 34 px com 0,8 de um golpe leve |
| Echo | Conta ataques leves que acertam alguém, uma vez por ataque; o 5º fere os mesmos alvos com metade do dano e zera a conta |
| Ruin | Em cada `PostureBroken`, fere os outros a até 40 px com um golpe leve |
| Harvest | Em cada `EnemyDefeated`, 240 passos com dano ×1,10 |
| LastThread | Com vida abaixo de 30% da máxima, dano ×1,10 |
| Bastion | Em `Parried`, `Blocked` ou contra-ataque, 240 passos em que o próximo ataque que acertar causa ×1,40; depois acaba |

- [ ] **Passo 1: testes que falham:** um por linha da tabela, com os números acima, e mais:
  - `an_effect_never_sets_off_itself_or_another`: o dano dos efeitos usa `wound` com `Echo::Relic`, não conta como leve, não abala postura e, se derrubar alguém, não aciona Harvest nem Ruin.
  - `bonuses_restart_instead_of_stacking` e `changing_weapons_ends_them`.
  - `the_best_gear_stays_near_todays_ceiling`: com celestial, Fio 15, Precisão 9, Presa rubra celestial, par do Sangue, Braço de Bigorna e ×1,10, o dano médio fica `<= 1,10 ×` o teto de hoje, `1,55 × 1,33`.
- [ ] **Passo 2:** falham.
- [ ] **Passo 3: implementar.** `session.rs` mostra `Event::Relic` com um `FxKind` e um som que já existem; Harvest, LastThread e Bastion ativos aparecem no HUD com o ícone que já existe para o medidor da arma ou um ponto colorido.
- [ ] **Passo 4:** `cargo test --workspace` passa.

### Task 5: coleta manual

**Arquivos:** criar `crates/core/src/ground.rs` e `crates/core/tests/ground.rs`; mudar `loot.rs`, `input.rs`, `world.rs`, `lands.rs`, `save.rs`; em `game`, `controls.rs`, `capture.rs` (palavra `segura`), `hud.rs`. Testes: `loot.rs`, `dens.rs`, `castles.rs`, `serpent.rs`, `akane.rs`, `journey.rs`.

**Produz:**

```rust
// Input ganha `interact_held: bool`; `interact` continua sendo só o passo do toque.
pub struct Drop { pub id: u32, pub pos: Vec2, pub prize: Prize, pub age: u32, pub kept: bool }
pub enum Focus { Marker(Marker), Drop(u32) }
pub const RECYCLE_HOLD: u32 = 30;
pub struct Picking { pub drop: u32, pub held: u32 }
impl World { pub fn focus(&self) -> Option<Focus>; pub fn can_scrap(&self, drop: &Drop) -> bool; pub picking: Option<Picking> }
Event::Scrapped { fragments: u32, pos: Vec2 }
```

- [ ] **Passo 1: testes que falham:**
  - `walking_over_a_piece_leaves_it_there`: 120 passos em cima de uma arma e de um amuleto, e nada entra na mochila; a gota de vida continua automática.
  - `a_tap_takes_one_piece`: com duas no mesmo ponto, um `INTERACT` leva uma, e um segundo leva a outra.
  - `holding_scraps_once`: 30 passos segurando rendem `rarity.value()` uma vez, a peça some e nada entra na mochila; soltar no passo 29 pega.
  - `a_press_that_began_elsewhere_does_nothing`: chegar segurando E não pega nem recicla.
  - `being_hit_leaving_dying_or_crossing_a_portal_cancels`: os quatro casos zeram `picking`, e a peça fica.
  - `an_unknown_weapon_cannot_be_scrapped`: segurar não faz nada, e soltar pega.
  - `the_nearest_thing_wins`: entre peça e marcador, vale o mais próximo; no empate, a peça.
  - `one_time_guards_leave_kept_pieces`: guardas de castelo, Duelista e Jardineira não entregam direto; a peça cai com `kept` e volta depois de `to_text`/`from_text`, no mesmo lugar e posição, com os mesmos status. Peças de inimigos comuns e covis não são gravadas. Uma peça gravada em lugar ou posição impossível é recusada.
- [ ] **Passo 2:** falham.
- [ ] **Passo 3: implementar.** Alcance: `INTERACT_REACH` (24 px), e a peça só pode ser tocada depois de `POP`. Um toque curto, com `interact` e sem `interact_held` no mesmo passo, pega na hora. As peças gravadas cobrem todos os lugares, não só o atual. `Dropped` de peça `kept` pede para salvar. Os controles leem E e B segurados.
- [ ] **Passo 4:** o robô de `journey.rs` pega as armas que lhe interessam com `INTERACT` e continua terminando a partida com cada classe.
- [ ] **Passo 5:** `cargo test --workspace` passa.

### Task 6: o baú do chefe com escolha

**Arquivos:** `loot.rs`, `blades.rs`, `session.rs`, `app.rs`, `screens.rs`, `menus.rs` (`chest`). Testes: `workshop.rs`, `boss.rs`, `akane.rs`, `serpent.rs`, `session.rs`, `app.rs`.

**Produz:**

```rust
pub struct Reward { pub piece: Piece, pub item: Item, pub rarity: Rarity, pub lucky: bool, pub first: bool }
pub struct Treasure { pub boss: EnemyKind, pub rewards: Vec<Reward>, pub fragments: u32 }  // de 3 a 7: arma, amuleto, 1 a 3 do baú, até 2 de bônus
impl World { pub fn refuse(&mut self, treasure: &Treasure, refused: &[usize]) -> Salvage; }
```

- [ ] **Passo 1: testes que falham:**
  - `every_boss_prize_is_in_the_chest_and_already_saved`: para os três chefes, tudo em `rewards` já está na mochila logo depois da vitória e em um save feito ali; não há `Armed`, `Looted` nem `Dropped` do chefe.
  - `refusing_pays_the_value_of_each_piece_once`: a segunda chamada com os mesmos índices não rende nada.
  - `the_first_copy_cannot_be_refused`: `first` é verdade para arma ou tipo de amuleto que o jogador não tinha; `refuse` ignora esses índices.
  - `closing_on_the_chest_screen_keeps_everything`.
  - na tela: setas mudam o cursor, X alterna só quando `!first`, E conclui, grava e volta ao jogo; Esc conclui guardando tudo.
- [ ] **Passo 2:** falham.
- [ ] **Passo 3: implementar.** O baú mostra as sete peças em uma fila de ícones e, embaixo, a ficha da escolhida: nome, grau, status, efeito, comparação e "Guardar" ou "Reciclar +N". Recusar um amuleto refaz os bônus (`dress`).
- [ ] **Passo 4:** `cargo test --workspace` passa.

### Task 7: a ficha no chão

**Arquivos:** `spoils.rs`, `hud.rs`, `session.rs`, `texts.rs`. Teste no próprio `spoils.rs`.

**Consome:** `World::focus`, `can_scrap`, `picking`, `compare`. **Produz:** `spoils::sheet(...)`, uma função que desenha a ficha de uma peça e que a mochila e o baú também usam; `spoils::lines(gear: &Gear, against: Option<&Gear>, data: &GameData) -> Vec<Line { text, delta: Option<i32> }>`, pura e testável.

- [ ] **Passo 1: testes que falham:**
  - `the_sheet_compares_with_the_same_weapon_or_the_one_in_hand` e diz com qual.
  - `gains_and_losses_have_the_right_sign`, inclusive um status que só a peça atual tem.
  - `every_possible_sheet_fits`: para todas as armas, os status mais largos e os seis efeitos, a ficha cabe em 320×180 sem cobrir o jogador no centro da tela.
- [ ] **Passo 2:** falham.
- [ ] **Passo 3: implementar** conforme o esboço do desenho: nome e grau, dano por segundo em %, status com seta para cima ou para baixo, efeito e a linha `E  pegar     segure E  reciclar +N`, com a barra de `picking.held`. Seta e cor juntas, nunca só cor. Para amuletos: o poder contra o melhor daquele tipo.
- [ ] **Passo 4:** `cargo test --workspace` passa.

### Task 8: aura e som da épica para cima

**Arquivos:** `spoils.rs` (`aura`, `show`), `audio.rs`, `session.rs`, `crates/arte/src/sounds.rs`, `assets/sounds/drop_*.wav`.

- [ ] **Passo 1: testes que falham:**
  - em `session.rs`, `pieces_that_fall_together_ring_once`: quatro `Dropped` no mesmo passo, de graus diferentes, dão um som só, o do maior.
  - em `sounds.rs`, `epic_and_above_stand_out`: comum, incomum e rara têm menos de 0,35 s e pico menor que o da épica; da épica à celestial, duração e energia só aumentam.
- [ ] **Passo 2:** falham.
- [ ] **Passo 3: implementar.** Comum a rara: um brilho pequeno e fixo, sem raio de luz alto. Épica a celestial: aura animada enquanto a peça estiver no chão, mais rica a cada grau, com a mítica e a celestial visíveis de longe. As cores de `rarity_color` não mudam.
- [ ] **Passo 4:** os WAV só são recriados se não existirem. Antes de apagar cada `drop_*.wav`, conferir que ele é igual ao que o gerador atual produz; se não for, é do usuário: parar e avisar.
- [ ] **Passo 5:** fotografar os sete graus lado a lado e conferir que a diferença entre rara e épica se vê de imediato.

### Task 9: mochila, armas e Forja

**Arquivos:** `backpack.rs`, `menus.rs`, `screens.rs`, `app.rs`. Testes nos mesmos arquivos.

- [ ] **Passo 1: testes que falham:**
  - mochila: `confirm_opens_equip_mark_and_protect`: E em uma espada abre as ações Mão 1, Mão 2, Marcar para reciclar e Proteger; em um amuleto, as que fazem sentido. Equipar troca a peça em uso e pede para salvar.
  - armas: `a_weapon_with_many_copies_leads_to_the_filtered_backpack`: X abre a mochila só com as peças daquela arma, e Esc volta à tela das armas.
  - Forja: `the_forge_works_on_one_piece`: ← e → passam por cada espada, não por tipo; Melhorar age na escolhida; Reciclar sobras mostra a conta de `leftovers`.
  - `every_label_fits` nas três telas, com os nomes mais longos.
  - com 2.000 peças, montar a lista da mochila leva menos de 5 ms.
- [ ] **Passo 2:** falham.
- [ ] **Passo 3: implementar**, com `spoils::sheet` na metade direita da mochila.
- [ ] **Passo 4:** `cargo test --workspace` passa, e nenhuma tela cita fusão.

### Task 10: README, roteiro e verificação final

**Arquivos:** `README.md`, criar `roteiros/status.txt`, mudar `roteiros/loot.txt` e o que mais citar a coleta antiga; `capture.rs`, se faltar um comando para soltar uma peça de grau escolhido.

- [ ] **Passo 1:** README: tabelas de status, graus e efeitos; coleta; baú; Forja sem fusão; save versão 4 e o nome da cópia antiga; onde mudar os números em `loot.ron`.
- [ ] **Passo 2:** `roteiros/status.txt` fotografa a ficha (arma igual, arma diferente e amuleto), as sete auras, a barra de reciclar, o baú com sete peças, a mochila, a tela das armas e a Forja. Rodar com `cargo run --release -- --captura <pasta temporária> --roteiro roteiros/status.txt` e olhar cada foto.
- [ ] **Passo 3:** copiar os saves reais para uma pasta temporária e abrir as cópias com `from_text`: nível, armas, domínio e amuletos iguais. Os originais não são tocados.
- [ ] **Passo 4:** `cargo test --workspace`, `cargo clippy --workspace --all-targets` sem avisos novos em relação ao começo, e `cargo build --release`.
- [ ] **Passo 5:** revisão final do conjunto contra o desenho por um agente que não escreveu o código.

## Ordem e divisão

1 → 2 → 3 → 4 → 5 → 6 → 7 → 8 → 9 → 10. As tarefas mexem nos mesmos arquivos, então uma só escreve por vez. Quem revisa nunca é quem escreveu. Por enquanto tudo com a Anthropic, a pedido do usuário: a cota do Antigravity acabou e a OpenAI está de fora.

| Tarefas | Quem escreve | Quem revisa |
|---|---|---|
| 1 a 5, regras e saves | Anthropic (outro agente) | Anthropic |
| 6, 7 e 9, telas | Anthropic | Anthropic (outro agente) |
| 8, aura e som | Anthropic (outro agente) | Anthropic |
| 10 e a integração | Opus 5.6, que orquestra | Anthropic (outro agente) |
