# Árvore e ascendências: plano

> **Para agentes:** SUB-SKILL OBRIGATÓRIA: superpowers:subagent-driven-development. Os passos usam caixas (`- [ ]`).

**Objetivo:** uma árvore de 180 casas no lugar de Força, Vigor e Fôlego, com 12 pilares, e duas ascendências por classe.

**Arquitetura:** `tree.rs` monta a roda a partir de `data/tree.ron`; a forma (posições e ligações) é do código, o conteúdo é dos dados. Os status das casas entram na mesma `Sheet` das peças, por `Player::dressed`, com a fonte `Source::Tree`. Pilares e notáveis de ascendência são perguntas (`player.pillar(..)`, `player.deed(..)`) feitas nos ganchos que já existem: `rules.rs`, `strike.rs`, `player.rs`.

**Desenho:** `docs/superpowers/specs/2026-12-26-arvore-e-ascendencias-design.md`. Ele manda.

## Regras gerais

- Todas as de `2026-12-25-status-e-orbes.md`, com uma troca: o save vai para a versão 8 e só abre a 8.
- "A mais" e "a menos" multiplicam. Porcentagem de status soma com a mesma porcentagem das peças.
- Todo golpe usa os pilares e as notáveis do momento em que começou, como já faz com os status (`Outfit`).
- Cada pilar e cada notável tem um teste que o mede numa luta, com e sem ele, e um que mede o preço.

## Pontos de revisão

1. Devolver casas, trocar de ascendência ou pegar vida e escudo com pouca vida: nada cura nem enche; o que passa do novo máximo some, e ninguém morre por isso.
2. Um save com casas soltas, repetidas, de mais, ou com uma ascendência de outra classe: é recusado com aviso, sem estourar.
3. Dois efeitos que se alimentam (Contágio e Coração em Chamas, Terremoto e Eco, Combustão em cadeia): nenhum aciona a si mesmo nem roda sem fim.
4. Magia de Sangue com Corpo Etéreo (1 de vida), com Ki, com Quarta Palavra e com frasco de mana: a tela e a luta dizem o mesmo.
5. Golpe Certo com Tudo ou Nada, Lâmina Fantasma, Primeiro Corte e Misericórdia: Golpe Certo vence, nunca há crítico.

---

### Tarefa 1: a árvore no núcleo e o esqueleto das ascendências

**Arquivos:** criar `crates/core/src/{tree,ascent}.rs`, `data/tree.ron`, `data/ascents.ron`, `crates/core/tests/{tree,ascent}.rs`; mudar `progress.rs`, `player.rs`, `stats.rs`, `combat.rs`, `strike.rs`, `save.rs`, `data.rs`, `boon.rs`, os testes e, em `crates/game`, só o necessário para compilar.

**Produz:**
```rust
// tree.rs
pub struct NodeId(pub u8);                       // estável: sai da forma, não da ordem do arquivo
pub enum NodeKind { Gate, Small, Notable, Pillar }
pub enum Pillar { AllOrNothing, WindStep, Plague, BurningHeart, BloodMagic, Rampart, SureBlow, RedPact,
                  PhantomBlade, Fever, MindOverFlesh, PainIsPower }
pub struct Node { id, kind, style: u8, pos: (f32, f32), name: String, text: String,
                  stats: Vec<(AffixKind, f32)>, pillar: Option<Pillar> }  // f32 na medida da Sheet
pub struct Tree { nodes: Vec<Node>, links: Vec<(NodeId, NodeId)> }        // GameData.tree
Tree::{node(id), next_to(id), gate_of(ClassId)}
Player::{taken(id) -> bool, pillar(Pillar) -> bool}
World::{path_to(id) -> Option<Vec<NodeId>>, take_node(id) -> Result<usize, TreeRefusal>,   // pega o caminho todo
        can_return(id) -> Result<u32, TreeRefusal>, return_node(id), return_all_price(), return_all()}
Source::Tree                                     // uma parcela só, somando todas as casas
// ascent.rs
pub enum Ascent { Duelist, Wanderer, Bulwark, Paladin, Bloodletter, Colossus, Venomer, Shade,
                  Sharpshooter, Hunter, Pyromancer, Arcanist, KiMaster, IronFist }
pub enum Deed { .. 56, na ordem do desenho }
pub struct AscentDef { kind, class, name, text, branches: [Branch; 4] }   // Branch { stat, deed, name, text }
Ascent::of(ClassId) -> [Ascent; 2]
Player { ascent: Option<Ascent>, ascent_points: u32, .. }  Player::deed(Deed) -> bool
World::{choose_ascent(Ascent) -> bool, take_deed(branch: usize) -> bool /* pequena, depois notável */, change_ascent()}
Source::Ascent
```
- [ ] `spend_point`, `Stat`, `strength`, `vigor` e `endurance` saem. `DamageInput.strength` sai.
- [ ] Textos de todas as casas, pilares e notáveis nos dados, em português, até 45 letras por linha.
- [ ] Os robôs de `tests/common` gastam os pontos na árvore por uma lista de prioridades de status, pelo caminho mais barato. Os que gastavam em Força usam uma lista de ataque; os que gastavam em Vigor, vida.
- [ ] As regras dos pilares e das notáveis ficam para as tarefas 3, 4 e 5: aqui só existem, salvam e respondem.

### Tarefa 2: as telas

**Depende de 1.** Criar `crates/game/src/treebook.rs` e `ascents.rs`; mudar o Tab, `statbook.rs`, `hud.rs`, `capture.rs` e o que for preciso. Capturas `arvore`, `ascendencia`, `pontos <n>` e `roteiros/arvore.txt`.

### Tarefa 3: os doze pilares

**Depende de 1.** Criar `crates/core/src/pillar.rs` e `tests/pillars.rs`; ganchos pequenos nos outros arquivos.

### Tarefa 4: ascendências do Ronin, do Cavaleiro e do Berserker

**Depende de 1.** Criar `crates/core/src/deeds_a.rs` e `tests/deeds_a.rs`.

### Tarefa 5: ascendências do Assassino, do Arqueiro, do Mago e do Monge

**Depende de 1.** Criar `crates/core/src/deeds_b.rs` e `tests/deeds_b.rs`.

### Tarefa 6: equilíbrio

**Depende de 3, 4 e 5.** `tests/tree_balance.rs`, um teste por limite do desenho.

### Tarefa 7: README, revisão e entrega

Revisão por quem não escreveu. Jogar pelos roteiros de fotos e pelos robôs.
