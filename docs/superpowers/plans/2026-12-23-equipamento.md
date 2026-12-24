# Equipamento: plano da etapa 2

> **Para agentes:** SUB-SKILL OBRIGATÓRIA: superpowers:subagent-driven-development. Os passos usam caixas (`- [ ]`).

**Objetivo:** capacete, luva, cinto, bota, anel e amuleto caem com status, e um menu mostra, compara e veste tudo.

**Arquitetura:** toda peça passa a ser `Gear`, inclusive o amuleto, e a `Bag` de contadores deixa de existir. O jogador tem seis espaços que apontam para peças. Os bônus continuam em `Bonus`, refeito quando o que está vestido muda; os status da espada ativa seguem à parte.

**Tecnologia:** Rust, Macroquad, serde e RON. Nenhuma dependência nova.

**Desenho:** `docs/superpowers/specs/2026-12-23-equipamento-design.md`. Ele manda; o plano só argumenta.

## Regras gerais

- Textos do jogo e comentários em português; nomes no código em inglês. Comentário só para explicar um porquê.
- Tier máximo por grau: I, II, III, III, IV, V, V. Número de status: 1, 2, 2, 3, 3, 4, 4. Tabelas de poder, status, efeitos e chances: as do desenho, número por número.
- Efeito só em mítica e celestial, e só na espada, no anel e no amuleto.
- Vestir nunca cura. Os máximos mudam; os valores atuais só descem se passarem do novo máximo.
- Redução de dano recebido até 50%; desconto da esquiva até 60%. Dano contínuo com o melhor equipamento, sem efeitos, até 1,16 vez o teto da etapa 1 (1,25 × 1,48 × 1,09); com o efeito contínuo de uma espada, até 1,28.
- Tela de 320×180, sem texto fora da área. Tudo funciona no teclado e no controle.
- Save na versão 5, sem ler as anteriores. Testes e capturas usam pasta temporária e nunca `~/Library/Application Support/laminas-com-memoria/`.
- Ao fim de cada tarefa, `cargo test --workspace` passa e `cargo clippy --workspace --all-targets` não tem avisos.
- Um teste antigo só muda quando o desenho muda a regra dele. Nunca afrouxar um teste para ele passar.
- Sem `git stash`, `checkout`, `restore`, `reset` ou `clean`, sem commit e sem outros agentes. Quem junta e grava é o orquestrador.

## Pontos de revisão

1. Trocar de capacete muitas vezes seguidas não cura nem tira vida (tarefa 2).
2. Reciclar, melhorar ou recusar no baú uma peça vestida não deixa o espaço apontando para o nada (tarefa 2).
3. Vestir pelo menu com a vida em 1 ou com o personagem caído não mata nem ressuscita (tarefa 2).
4. Segunda Chance e veneno, sangue gasto e vários golpes no mesmo passo: salva uma vez só (tarefa 4).
5. Abrir o menu sem nenhuma peça vestida e sem nenhuma na mochila (tarefa 7).

## Tipos comuns

```rust
// gear.rs
pub enum Slot { Helm, Glove, Belt, Boot, Ring, Amulet }            // ALL, nessa ordem
pub enum Family { Wanderer, Forge, Blood, Venom }                   // ALL; realm() -> Option<Realm>; of(Option<Realm>) -> Family
// workshop.rs
pub enum Item { Weapon(SwordId), Amulet(CharmKind), Wear(Slot, Family) }  // Wear nunca usa Slot::Amulet
impl Item { pub fn slot(self) -> Option<Slot>; pub fn realm(self) -> Option<Realm>; }
// AffixKind ganha Life, Breath, Mend, Luck (Vida, Fôlego, Cura, Sorte)
// Effect ganha RedDrop, SharpSwap, SteelBreath (anel) e SecondChance, LiveStep, ThickHide (amuleto)
impl Effect { pub fn of(item: Item) -> &'static [Effect]; }         // os seis da espada, os três do anel, os três do amuleto, ou nenhum
```

Folha de imagem das peças: `assets/sprites/wear.png`, uma linha de vinte quadros de 32×32, no índice `slot as usize * 4 + family as usize`.

---

### Task 1: tipos, tabelas e sorteio das peças vestidas

**Arquivos:** `crates/core/src/gear.rs`, `workshop.rs` (`Item`), `loot.rs` (`LootDef`), `data.rs`, `data/loot.ron`; criar `crates/core/tests/wear.rs`; nos outros arquivos, só os braços de `match` que o compilador pedir.

**Produz:** os tipos comuns acima e

```rust
pub struct WearAffixDef { pub kind: AffixKind, pub tiers: [(u32, u32); 5], pub slots: Vec<Slot> }
pub struct WearDef { pub powers: [[f32; 7]; 5], pub names: [[String; 4]; 5], pub affixes: Vec<WearAffixDef> }  // LootDef.wear
impl Gear { pub fn power(&self, loot: &LootDef) -> f32; }   // poder fixo: o do espaço, o do amuleto, ou 0 na espada
```

`Gear::roll` e `raise` sorteiam pelos status e efeitos do item: espadas só com os sete de antes; peças vestidas só com os do espaço. Os percentuais de `powers` ficam em fração, como em `charms`. `GameData::parse` recusa espaço com menos de quatro status, tabela incompleta, faixa inválida e nome vazio.

- [ ] Testes que falham, com 20.000 sorteios por espaço e grau: `each_slot_only_rolls_its_own_affixes`; `wear_follows_the_grade` (quantidade, tier e faixa); `only_rings_and_amulets_have_effects_and_only_their_own`; `swords_roll_as_before` (nenhum dos quatro novos e só os seis efeitos antigos); `raising_wear_keeps_what_it_had`; `the_tables_match_the_design` (poderes e faixas copiados do desenho no teste); em `data.rs`, as recusas acima.
- [ ] Ver falhar, implementar, ver passar, suíte inteira.

### Task 2: tudo é peça, com seis espaços e o save 5

**Arquivos:** `player.rs`, `loot.rs`, `workshop.rs`, `blades.rs`, `ground.rs`, `dens.rs`, `save.rs`, `world.rs`, `strike.rs`; em `game`, o mínimo para compilar e funcionar. Apagar `crates/core/tests/saves/` e os testes de conversão.

**Consome:** tarefa 1. **Produz:**

```rust
// Player: saem `bag` e `Bag`; entra
pub(crate) worn: [Option<GearId>; 6];
pub fn worn(&self, slot: Slot) -> Option<&Gear>;
pub fn wears(&self, id: GearId) -> bool;
pub fn set(&self, realm: Realm) -> usize;                 // de 0 a 6
// World
pub fn wear(&mut self, id: GearId) -> bool;               // veste no espaço da peça; refaz os bônus
pub fn take_off(&mut self, slot: Slot) -> bool;
pub fn collect_gear(&mut self, gear: Gear, events: &mut Vec<Event>);   // qualquer item; veste se o espaço está vazio
pub fn collect(&mut self, charm: Charm, events: &mut Vec<Event>);       // continua para os testes: sorteia e guarda
pub fn upgrade(&mut self, id: GearId) -> bool;            // sai o enum Upgrade
// workshop: `Piece` vira só `GearId`; leftovers, protected, preview_pieces e recycle_pieces valem para todo item
// Prize: Orb | Gear(Gear). Event::Looted e Event::Armed viram Event::Taken { gear: GearId, item: Item, rarity: Rarity, new: bool }
// Bonus ganha `keen: f32`; continua sendo a soma de poderes, status vestidos, conjuntos e bônus de chefe
```

Regras: `protected` = na mão, vestida, favorita, última cópia de uma espada ou de um tipo de amuleto. Sobras: de comum a rara sem proteção, de qualquer item. Conjuntos com 2 e 4 peças. A Moeda da sorte dá Fortuna enquanto vestida, pelo grau dela. O baú não veste nada: quem veste os espaços vazios é `refuse`, com o que foi guardado. O primeiro amuleto de um tipo não é reciclável do chão nem recusável no baú. Reciclar ou recusar nunca deixa `worn` ou `in_use` sem peça. `SaveError::Version` para qualquer versão diferente de 5; `storage` continua guardando cópia antes de gravar por cima de um arquivo que não abriu.

- [ ] Testes que falham: `wearing_never_heals` (200 trocas entre dois capacetes, com vida cheia, pela metade e em 1; vida e fôlego atuais nunca sobem e não caem abaixo do que o menor máximo pede); `each_slot_takes_only_its_kind`; `an_empty_slot_is_filled_on_pickup_and_a_full_one_is_not`; `worn_affixes_always_count_and_sword_affixes_only_in_hand`; `sets_count_six_slots` (2 e 4 de cada reino, e 4 + 2); `worn_and_favorite_pieces_are_never_recycled`; `the_last_amulet_of_a_kind_stays_and_armor_does_not_need_to`; `the_first_amulet_cannot_be_scrapped_or_refused`; `chest_pieces_are_worn_only_when_it_closes`; `wearing_while_down_changes_nothing_vital`; save: `everything_worn_survives_closing_the_game`, `impossible_wear_is_refused` (espaço errado, peça inexistente, status de outro espaço, efeito em capacete, número repetido), `other_versions_are_refused_and_kept`.
- [ ] Ver falhar, implementar, adaptar os testes antigos de contadores, suíte inteira. `rg "Bag|counts\b" crates/core/src` não acha a mochila de contadores.

### Task 3: vinte ícones

**Arquivos:** criar `crates/arte/src/wear.rs`; mudar `crates/arte/src/main.rs` ou `sprites.rs` (registro), `crates/game/src/sprites.rs` (`Sheet::Wear`); gerar `assets/sprites/wear.png`. Não depende das outras tarefas.

- [ ] Teste que falha: `every_icon_is_drawn_and_none_repeats`: vinte quadros, cada um com pelo menos 80 pixels pintados, nenhum encostado na borda, nenhum igual a outro.
- [ ] Desenhar no estilo de `crates/arte/src/loot.rs` (contorno, rampas de cor, luz do mesmo lado). Cada espaço se reconhece pela silhueta, e cada família, pela cor e por um detalhe: palha e corda no Andarilho; ferro e brasa na Forja; vermelho e osso no Sangue; escamas roxas e verde no Veneno.
- [ ] Montar uma folha ampliada em `/tmp`, olhar e refinar até os vinte se distinguirem em 16 pixels.

### Task 4: poderes novos na luta, efeitos e limites

**Arquivos:** `relic.rs`, `strike.rs`, `player.rs`, `trick.rs`, `loot.rs` (`Bonus`), `save.rs` (Segunda Chance usada); em `game`, `session.rs` e `render.rs` para mostrar. Testes: criar `crates/core/tests/wear_effects.rs`; `relics.rs`, `balance.rs`.

**Consome:** tarefa 2.

| Efeito | Regra exata |
|---|---|
| RedDrop | Ataque crítico que acerta: cura 2% da vida máxima; espera de 180 passos |
| SharpSwap | Ataque `Move::Transition`: dano ×1,50 |
| SteelBreath | `Parried`, `Blocked` ou contra-ataque: +20 de fôlego; espera de 180 passos |
| SecondChance | Dano que levaria a vida a 0 deixa em 1; uma vez até descansar ou acordar depois de cair; gravado no save |
| LiveStep | `PerfectDodge`: cura 3% da vida máxima; espera de 180 passos |
| ThickHide | Depois de levar dano de um golpe, o próximo em até 180 passos tira 30% menos, e acaba |

- [ ] Testes que falham: um por linha; `three_effects_work_together_and_none_sets_off_another`; `second_chance_saves_once` (dois golpes no mesmo passo, golpe com escudo, dano de sobra no bloqueio); `the_blood_set_drops_an_orb_when_a_boss_breaks`; `keen_adds_up_from_ring_and_amulet`; `damage_taken_and_dodge_cost_stop_at_their_limits`; `the_best_gear_stays_under_the_ceiling` (1,16 sem efeitos e 1,28 com Colheita ou Último Fio, medido com `blow_of` em golpes de verdade, com o melhor de cada tabela).
- [ ] Ver falhar, implementar com `FxKind` e sons que já existem, suíte inteira.

### Task 5: de onde as peças caem

**Arquivos:** `loot.rs`, `blades.rs`, `dens.rs`, `data/loot.ron` (`drops`), `crates/core/tests/journey.rs`, `loot.rs`, `dens.rs`, `castles.rs`, `workshop.rs`.

**Consome:** tarefa 2. **Produz:** `DropDef.wear: f32`; baú com `rewards` de 3 a 7: arma, amuleto se cair, peça vestida garantida, 1 a 3 do baú e até 1 extra.

Chances: inimigos comuns com `wear` de 0,12 (Slime) a 0,18 (os do Pântano) e `charm` pela metade do atual; elites 0,50, pelo menos rara, `kept`; covil, uma peça a mais; chefe, uma garantida do reino, pelo menos rara. Uma em cada cinco é anel. Família pelo reino do lugar; fora dos reinos, Andarilho. A Sorte multiplica a chance; a Fortuna promove uma vez.

- [ ] Testes que falham, com 20.000 quedas por inimigo: `wear_falls_at_the_table_rate`; `one_in_five_is_a_ring`; `the_family_follows_the_place`; `common_foes_leave_half_the_amulets`; `one_time_guards_keep_their_wear`; `a_den_leaves_three_pieces`; `every_boss_chest_has_wear_and_never_more_than_seven`.
- [ ] O robô de `journey.rs` pega e veste a peça de maior grau de cada espaço, e termina a partida com cada classe.

### Task 6: ficha, mochila e Forja para qualquer peça

**Arquivos:** `spoils.rs`, `backpack.rs`, `forge.rs`, `chest.rs`, `hud.rs` (ícone), `menus.rs` (só as funções `backpack` e `workshop`).

**Consome:** tarefas 2 e 3. **Produz:** `hud::item_icon(sprites, item, (x, y), scale)`; `spoils::item_name`, `lines` e `rival` para qualquer item.

- [ ] Testes que falham: `the_sheet_compares_wear_with_the_same_slot` (poder fixo, status, efeito perdido, conjunto da peça); `every_possible_sheet_fits` com os vinte itens, os nove amuletos e os três tamanhos de ficha; mochila com os filtros Tudo, Armas, Armadura, Anéis e Amuletos, Recicláveis; ação `Vestir`/`Tirar`; Forja passando por todas as peças, com "Criar cópia" só para espadas.
- [ ] Gênero certo: capuz épico, luva épica, anel épico.

### Task 7: o menu de equipamento

**Arquivos:** criar `crates/game/src/outfit.rs`; mudar `screens.rs` (`Screen::Charms` vira `Screen::Outfit`), `app.rs`, `menus.rs` (sai `charms`), `texts.rs` e `data/texts.ron` (conjuntos com 2 e 4), `capture.rs` (`equipa`, que enche a mochila com peças de todos os espaços).

**Consome:** tarefas 2 e 3, e `spoils::sheet`.

- [ ] Testes que falham: `arrows_walk_the_eight_slots`; `confirm_lists_only_what_fits_the_slot` (do melhor grau ao pior, a vestida marcada); `wearing_and_taking_off_from_the_menu` (pede para salvar; X não tira espada); `the_totals_match_the_bonus`; `an_empty_outfit_opens_without_trouble`; `every_label_fits`, com os valores mais largos.
- [ ] Desenhar conforme o esboço: personagem no centro com o retrato que já existe, espaços dos dois lados, ficha à direita, conjuntos, soma e bônus dos chefes embaixo. Espaço vazio mostra a silhueta apagada do ícone.
- [ ] Fotografar: vazio, cheio, lista aberta, conjunto de 4 completo. Olhar e corrigir.

### Task 8: README, roteiro e verificação final

- [ ] README: espaços, poderes, status, efeitos, conjuntos, quedas, menu, save 5 e `loot.ron`. `roteiros/equipamento.txt` fotografa tudo.
- [ ] Jogar por captura do começo ao baú de um chefe, vestir, fechar, abrir e conferir.
- [ ] Suíte, clippy, build de lançamento e revisão final por dois fornecedores que não escreveram a parte que revisam.

## Ordem e divisão

1 e 3 juntas → 2 → 4, 5, 6 e 7 juntas → 8. Cada uma em cópia própria; o orquestrador junta.

| Tarefa | Quem escreve | Quem revisa |
|---|---|---|
| 1, 2 e 5 | OpenAI | Anthropic |
| 3 e 6 | Gemini Neon | Anthropic |
| 4 e 7 | Anthropic (Sonnet 5.6) | OpenAI |
| 8 e junções | Opus 5.6 | OpenAI e Gemini |
