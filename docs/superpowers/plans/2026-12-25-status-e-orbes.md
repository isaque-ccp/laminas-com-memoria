# Status ricos e orbes: plano

> **Para agentes:** SUB-SKILL OBRIGATÓRIA: superpowers:subagent-driven-development. Os passos usam caixas (`- [ ]`).

**Objetivo:** 30 status em dois lados por peça, uma aba Status, e orbes que mudam as peças como no Path of Exile.

**Arquitetura:** uma só lista de status (`AffixKind`) e uma só soma (`Sheet`, em `stats.rs`), que o combate, a tela e, depois, a árvore de passivas leem. As regras dos orbes moram em `orb.rs`. A tela só lê e chama `use_orb` e `buy_orb`.

**Tecnologia:** Rust, Macroquad, serde e RON. Nenhuma dependência nova.

**Desenho:** `docs/superpowers/specs/2026-12-25-status-e-orbes-design.md`. Ele manda; o plano só diz como dividir.

## Regras gerais

- Textos do jogo e comentários em português; nomes no código em inglês, menos os de armas e skills. Comentário só para explicar um porquê.
- Valores, limites, chances e preços: os do desenho, um por um. Só a tarefa 7 os muda.
- O save vai para a versão 7 e só abre a 7. Um arquivo antigo é recusado com o aviso de versão e **nunca é apagado nem regravado**.
- Tela de 320×180, nada fora da área. Tudo no teclado e no controle. Nenhuma imagem ou som de hoje muda.
- Testes e capturas nunca tocam `~/Library/Application Support/laminas-com-memoria/`.
- `cargo test --workspace` passa e `cargo clippy --workspace --all-targets` não tem avisos ao fim de cada tarefa. Nunca rodar `cargo fmt`.
- Um teste antigo só muda quando o desenho muda a regra dele. Nunca afrouxar.
- Sem `git stash`, `checkout`, `restore`, `reset` ou `clean`, sem commit e sem outros agentes. Quem junta e grava é o orquestrador.

## Pontos de revisão

1. Um orbe usado, ou uma peça trocada, no meio de um golpe: o golpe termina com a força com que começou, e nada cura nem enche mana ou escudo (tarefas 2, 3 e 4).
2. Um orbe que não mudaria nada, como o Acaso em uma peça comum com o único status travado: é recusado e não é gasto (tarefa 4).
3. Uma chance de queimar fraca em um inimigo que já queima forte: não troca o fogo forte pelo fraco. Skills de muitos acertos sorteiam uma vez por ataque em cada inimigo (tarefa 2).
4. Velocidade no limite com a arma mais rápida e os ganhos de velocidade da memória: todo golpe ainda acerta uma vez, os combos emendam e a tela mostra o golpe inteiro (tarefa 2).
5. Uma peça com seis status de nomes longos, um efeito extra, selo, etérea e amaldiçoada: a ficha cabe na tela (tarefa 5).

---

### Tarefa 1: a peça e a soma

**Arquivos:** criar `crates/core/src/stats.rs`, `crates/core/tests/stats.rs`; mudar `gear.rs`, `loot.rs`, `boon.rs`, `player.rs`, `strike.rs`, `flask.rs`, `workshop.rs`, `save.rs`, `data.rs`, `data/loot.ron`, os testes de peças, e em `crates/game` só o necessário para compilar e mostrar os status.

**Produz:**
```rust
// gear.rs. Nomes, na ordem do desenho:
pub enum AffixKind {
    // Força
    Edge, Fire, Venom, Blood, Skill, Weight, Life, Ward, Mana, Breath, Guard,
    // Jeito
    Keen, Cruel, Haste, Burn, Poison, Bleed, Linger, Area, ManaHit, LifeHit, Thirst, Mend,
    FireRes, BloodRes, VenomRes, Rhythm, Light, Stride, Luck,
}
pub enum Side { Force, Way }
AffixKind::ALL: [Self; 30]; fn side(self) -> Side; fn flat(self) -> bool   // flat: Mana e Breath
Affix { kind, tier: u8, value: u32 }     // value em décimos: 13% = 130, 0,2% = 2, 7 de mana = 70
Affix::amount(&self) -> f32              // 0.13, 0.002, 7.0
Gear { .., sealed: Option<AffixKind>, cursed: bool, extra: Option<Effect> }   // serde default
Gear::effects(&self) -> impl Iterator<Item = Effect>            // effect e extra
Rarity::spaces(self) -> usize            // 1, 2, 3, 4, 5, 6, 6
Gear::room(&self, side: Side) -> usize   // espaços livres; cada lado vai até ceil(spaces / 2)
Gear::pool(&self, loot: &LootDef) -> Vec<(AffixKind, u32)>  // o que cabe agora em um espaço livre, com peso 1, ou 3 se é do reino da peça
Gear::draw(&self, kind: AffixKind, tier: u8, loot, rng) -> Affix            // arma: o dobro
AffixDef { kind, name, text, tiers: [(f32, f32); 5], spots: Vec<Spot> }     // Spot: Weapon | Slot
// stats.rs
pub struct Sheet([f32; 30]);  Sheet::{raw(kind), get(kind), add(kind, f32)}  // get respeita o limite
pub fn cap(kind: AffixKind) -> Option<f32>
Player::stat(&self, kind) -> f32                      // vestido + arma na mão + bônus de chefe, no limite
Player::stat_of(&self, sword: SwordId, kind) -> f32   // o mesmo, com outra arma
Player::stat_raw(&self, kind) -> f32                  // sem limite
Player::sources(&self, kind, &GameData) -> Vec<(Source, f32)>
pub enum Source { Affix(GearId), Power(GearId), Pair(Realm), Boon(Boon) }
```
`Bonus` fica só com o que não é status: vida fixa das peças, `veil`, `sparks`, `feast`, `venom` e a `Sheet` do que se veste. `AttackState.outfit` guarda o `Bonus` e a arma do começo do golpe, como hoje. Os poderes fixos das peças entram na `Sheet` (a luva em `Edge`, o anel em `Keen` e assim por diante), menos a vida fixa.

- [ ] Testes que falham: cada um dos 30 status com nome, texto, lado, lugares e tiers do desenho; a arma vale o dobro; números de espaços por grau e no máximo metade por lado; nenhum status repete; em 20 mil peças, da rara para cima, metade (±2 pontos) nasce com um espaço vazio; o status do reino sai 3 vezes mais (±10%); `Ward` só em peça etérea; melhorar abre o espaço, não o preenche, dá o efeito na mítica e um V na celestial; `Sheet` soma peças, poderes, pares e bônus de chefe; os limites do desenho; `sources` soma o mesmo que `stat_raw`; save 7 guarda selo, maldição, efeito extra e tier VI; saves 5 e 6 são recusados e o arquivo fica igual, byte por byte.
- [ ] `Life` é porcentagem da vida de classe, nível, Vigor e peças. `Thirst` é porcentagem da vida máxima; o amuleto e o bônus que davam pontos continuam em pontos.
- [ ] Os onze status de hoje continuam agindo no combate, lidos da `Sheet`. Os outros já somam e aparecem na ficha; as tarefas 2 e 3 os ligam.

### Tarefa 2: status de ataque

**Depende da 1.** **Arquivos:** criar `crates/core/src/ailment.rs`, `crates/core/tests/attack_stats.rs`; mudar `combat.rs`, `strike.rs`, `player.rs`, `skill.rs`, `modifier.rs`, `enemy.rs`, `area.rs`, `field.rs`, `melee.rs`, `ranged.rs`, `world.rs`, `finish.rs`.

**Liga:** `Edge`, `Fire`, `Venom`, `Blood`, `Skill`, `Weight`, `Keen`, `Cruel`, `Haste`, `Burn`, `Poison`, `Bleed`, `Linger`, `Area`.

**Produz:**
```rust
pub enum Theme { Fire, Venom, Blood }
SkillId::theme(self) -> Option<Theme>     // Bola de Fogo; Serpente Viva; Lâmina Rubra e Maré Rubra
DamageInput.cruel: f32                    // crítico = 2.0 + cruel
Player::tempo(&self, sword: SwordId) -> f32   // o tempo do ataque ÷ (1 + Haste)
```

- [ ] Testes que falham, um por status, medindo o dano ou o tempo em uma luta: iguais somam e diferentes multiplicam; os efeitos não dão crítico e guardam a força de quando pegaram; as chances valem com toda arma e skill, uma vez por ataque em cada inimigo; o efeito fraco não troca o forte; armas dos reinos, a Presa e os modificadores de efeito continuam sempre aplicando; `Linger` dá mais pulsos, com a mesma força; `Haste` encurta leves, pesados, combos e o preparo do arco, e não muda skill, esquiva nem a janela de aparar; `Area` aumenta o que a skill alcança e nada além dela; no limite de velocidade, cada arma acerta cada golpe uma vez.
- [ ] Sem nenhum status novo, todo dano e todo tempo são iguais aos de hoje, nas 22 armas e 22 skills.

### Tarefa 3: status de defesa e recursos

**Depende da 1.** **Arquivos:** criar `crates/core/tests/defense_stats.rs`; mudar `mana.rs`, `ward.rs`, `venom.rs`, `blood.rs`, `loot.rs`, `player.rs`, `progress.rs`.

**Liga:** `Life`, `Ward`, `Mana`, `Breath`, `Guard`, `ManaHit`, `LifeHit`, `Thirst`, `Mend`, `FireRes`, `BloodRes`, `VenomRes`, `Rhythm`, `Light`, `Stride`, `Luck`.

- [ ] Testes que falham, um por status, medindo na luta: `LifeHit` cura `max_hp × valor × light_s` por ataque de arma, uma vez, e skill não cura; `ManaHit` multiplica os 10 × `light_s`; resistência a fogo e a sangue nos círculos de `Burst::Fire` e `Burst::Blood` e nos disparos de sangue, e não em golpe de arma; a de veneno no medidor e na perda de vida; `Ward` multiplica o escudo da troca, e sem peça etérea não faz nada; com Corpo Etéreo, `LifeHit` e a cura não enchem o escudo; `Stride` só no andar, sem mudar a esquiva; vestir, tirar ou trocar no meio da luta nunca cura nem enche, e a proporção de vida não cresce.
- [ ] Listar no relatório todo dano inimigo e a resistência que vale para ele.

### Tarefa 4: orbes

**Depende da 1.** **Arquivos:** criar `crates/core/src/orb.rs`, `crates/core/tests/orbs.rs`, `data/orbs.ron`; mudar `loot.rs`, `dens.rs`, `blades.rs`, `workshop.rs`, `save.rs`, `data.rs`, `world.rs`.

**Produz:**
```rust
pub enum OrbKind { Chance, Growth, Measure, Void, Ether, Temper, Seal, Soul, Curse, Essence(Family) }
OrbKind::ALL: [Self; 13]
OrbDef { kind, name, text, price: Option<u32> }        // em GameData.orbs
Player.orbs: Pouch;  Pouch::{count(kind) -> u32, add(kind, u32)}
World::orb_fits(&self, orb: OrbKind, target: GearId, choice: Option<AffixKind>) -> Result<(), OrbRefusal>
World::use_orb(&mut self, orb, target, choice) -> Result<OrbChange, OrbRefusal>
pub struct OrbChange { pub before: Gear, pub after: Gear }
World::orb_choices(&self, orb, target) -> Vec<AffixKind>  // Selo: os da peça; essência: os dois do reino que cabem; os outros: vazio
World::outcomes(&self, orb, target) -> Vec<Outcome>       // Outcome { kind: AffixKind, tier: u8 (o máximo), chance: f32 }
World::buy_orb(&mut self, orb: OrbKind) -> bool
pub enum OrbRefusal { None, Cursed, NoRoom, NothingToTake, NothingChanges, TopTier, NotArmor, NoEffect, WrongPiece, NeedsChoice }  // Display em português
Event::OrbGained { orb: OrbKind, pos: Vec2 }
Reward/Treasure.orbs: Vec<OrbKind>
```
`outcomes.chance` é a chance de o status estar na peça depois do orbe.

- [ ] Testes que falham: cada orbe e essência do desenho em peça com e sem espaço, com selo, em uso, etérea, protegida e amaldiçoada; o selo vale para um orbe e se quebra, e a recusa não o quebra; orbe recusado não é gasto; Acaso mantém o número de status e enche só o que a peça tinha; Medida nunca repete todos os valores se há outro possível; Têmpera respeita o tier do grau; Alma dá um efeito diferente; Maldito: os quatro resultados em 25% (±2 pontos em 10 mil), VI = 30% acima do maior V, e depois nada mais funciona, nem melhorar; `outcomes` bate com 20 mil sorteios (±1,5 ponto); comprar gasta o preço exato; as quedas do desenho por inimigo, covil e chefe, uma vez só por vitória; Sorte só nos comuns; save guarda os orbes; o mesmo save e o mesmo orbe dão o mesmo resultado.

### Tarefa 5: aba Status e fichas

**Depende da 1**, e lê as funções das outras. **Arquivos:** criar `crates/game/src/statbook.rs`; mudar `app.rs`, `menus.rs`, `spoils.rs`, `outfit.rs`, `backpack.rs`, `naming.rs`, `controls.rs`, `capture.rs`, `hud.rs`.

- [ ] Quarta aba do Tab, depois de Skills: cinco grupos, valor final com a arma na mão, de onde vem cada parte, o texto do status e, em cinza, o que passou do limite. Os números de vida, escudo, mana, dano do crítico e dano por segundo são os que a luta usa.
- [ ] Gastar ponto em Força, Vigor e Fôlego sai da tela das armas e vem para cá. O aviso de pontos na tela do jogo aponta para a aba nova.
- [ ] A ficha mostra Força e Jeito separados, espaço vazio, tier de I a VI, selo, etérea, maldição e efeito extra; a comparação cobre os 30.
- [ ] Capturas: `status`, `peca <grau> <espaco>`; `roteiros/status.txt`. Fotografar e olhar: nível 1, nível 30, as sete classes e a pior ficha.

### Tarefa 6: a tela de criar

**Depende de 4 e 5.** **Arquivos:** criar `crates/game/src/craft.rs`; mudar `app.rs`, `forge.rs`, `menus.rs`, `spoils.rs`, `chest.rs`, `session.rs`, `audio.rs`, `capture.rs`, `crates/arte` para os ícones.

- [ ] Linha **Criar** na Forja, com a tela do desenho: peça, orbes com contagem, motivo quando não serve, comprar, "o que pode sair", escolha para o Selo e as essências, confirmação no Maldito e em peça protegida, o antes ao lado do que mudou.
- [ ] Grava o jogo no mesmo instante do uso e da compra.
- [ ] Orbe no chão e no baú, com ícone, nome e som; vem sozinho até o jogador.
- [ ] Capturas: `orbe <nome> <n>`, `criar`; `roteiros/orbes.txt`. Fotografar cada orbe antes e depois.

### Tarefa 7: equilíbrio

**Depende de 2, 3 e 4.** **Arquivos:** `crates/core/tests/stats_balance.rs`, robôs em `tests/common`, números em `data/*.ron` e constantes.

- [ ] Medir o jogo de antes (commit 44740f7) e o de agora, sem orbe. Um teste por limite da seção "Equilíbrio" do desenho. Listar cada número mudado, com o motivo. Atualizar as tabelas do desenho.

### Tarefa 8: README, revisão e entrega

- [ ] README: status, limites, orbes, essências, aba Status, Forja e o aviso dos jogos salvos. Revisão por quem não escreveu. Jogar pelos roteiros de fotos e pelos robôs.
