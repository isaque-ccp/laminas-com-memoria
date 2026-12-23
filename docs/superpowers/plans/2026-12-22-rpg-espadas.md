# Lâminas com Memória: plano de construção

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Construir a primeira versão jogável de um RPG de ação em pixel art, da escolha da classe até vencer o Mestre Bragar.

**Architecture:** `core` (pacote `laminas-core`, porque `core` é nome reservado do Rust) guarda todas as regras, avança em passos fixos de 1/60 s e recebe os comandos como dados. `game` desenha, toca sons e lê teclado e controle. `arte` gera as imagens e os sons iniciais. Números e mapa ficam em `data/`.

**Tech Stack:** Rust estável, macroquad 0.4, gilrs 0.11, serde 1, ron 0.12. A ferramenta `arte` usa também a biblioteca `png`.

**Spec:** `docs/superpowers/specs/2026-12-22-rpg-espadas-design.md`. Leia os dois documentos; os valores não repetidos aqui estão lá.

## Global Constraints

- Tela interna de 320×180, ampliada só em múltiplos inteiros; blocos de 16×16; 60 quadros por segundo.
- `core` não depende de macroquad, gilrs, relógio nem arquivos. Sorteios usam uma semente guardada em `World`.
- Tempos do design viram passos com `ticks(s) = (s * 60.0).round() as u32`.
- Identificadores em inglês; textos do jogo em português, com acentos.
- Pixel art original, paleta única de até 32 cores, em PNG. `arte` só grava arquivos que não existem.
- Classes, espadas, inimigos e mapa vêm de `data/`, nunca de números no código.
- Alvo: macOS com Apple Silicon. Sem versão de navegador, música, lojas ou missões.
- O jogo abre e pode ser jogado ao fim de cada tarefa a partir da 4.
- Antes de cada commit: `cargo test --workspace` e `cargo clippy --workspace -- -D warnings` sem erros.

## Review Focus

1. **Quadro muito longo** (janela arrastada, Mac acordando): o jogo avança no máximo 5 passos e não teleporta ninguém. Tarefa 4.
2. **Morrer na arena do chefe:** a saída reabre, Bragar volta com vida cheia na fase 1 e o jogador acorda na fogueira. Tarefa 11.
3. **Trocar equipamento no inventário durante um golpe:** o golpe é cancelado sem causar dano com a espada nova. Tarefa 8.
4. **Jogo salvo com espada que não existe mais nos dados:** o jogo avisa e guarda uma cópia, sem fechar. Tarefa 12.
5. **Imagem redesenhada com tamanho errado ou ausente:** aparece um quadrado magenta e um aviso com o nome do arquivo. Tarefa 4.

## Arquivos

| Caminho | Responsabilidade |
|---|---|
| `crates/core/src/math.rs` | `Vec2`, `Rect`, `Dir8`, `ticks` |
| `crates/core/src/data.rs` | Estruturas e leitura de `data/*.ron` |
| `crates/core/src/input.rs` | Comandos de um passo |
| `crates/core/src/player.rs` | Movimento, fôlego, esquiva, golpes, defesa e troca |
| `crates/core/src/combat.rs` | Dano, postura e alcance dos golpes |
| `crates/core/src/technique.rs` | As seis técnicas |
| `crates/core/src/progress.rs` | Níveis, pontos e domínio das espadas |
| `crates/core/src/enemy.rs`, `boss.rs` | Comportamento dos inimigos e de Bragar |
| `crates/core/src/map.rs` | Leitura do mapa, colisão e caminhos |
| `crates/core/src/world.rs` | Junta tudo em `World::step` e emite eventos |
| `crates/core/src/save.rs` | Conversão entre `World` e texto salvo |
| `crates/game/src/` | `main`, `render`, `camera`, `controls`, `font`, `hud`, `screens`, `audio`, `storage`, `capture` |
| `crates/arte/src/` | `main`, `sprites`, `sounds` |
| `data/` | `swords.ron`, `classes.ron`, `enemies.ron`, `map.txt`, `texts.ron` |
| `assets/` | `sprites/*.png`, `sfx/*.wav` |

---

### Tarefa 1: Base do projeto e dados

**Files:** Create `Cargo.toml`, `.gitignore`, `crates/core/{Cargo.toml,src/lib.rs,src/math.rs,src/data.rs,src/input.rs}`, `data/{swords,classes,enemies}.ron`. Test: `crates/core/tests/data.rs`.

**Interfaces — Produces:**

```rust
pub fn ticks(seconds: f32) -> u32;
pub enum SwordKind { Katana, Greatsword, Rapier }
pub enum SwordId { VentoRaso, QuebraMuro, Agulha, LuaPartida, EspinhoDaRainha, Juramento }
pub enum ClassId { Ronin, Knight, Berserker }
pub enum EnemyKind { Slime, Wolf, Skeleton, Duelist, Bragar }
pub struct SwordDef { pub id: SwordId, pub kind: SwordKind, pub name: String, pub base: f32,
    pub light_s: f32, pub posture: f32, pub reach: f32, pub guard_s: f32, pub block: f32 }
pub struct GameData { /* swords, classes, enemies */ }
impl GameData {
    pub fn parse(swords: &str, classes: &str, enemies: &str) -> Result<Self, String>;
    pub fn sword(&self, id: SwordId) -> &SwordDef;
    pub fn class(&self, id: ClassId) -> &ClassDef;   // base_hp
    pub fn enemy(&self, kind: EnemyKind) -> &EnemyDef; // hp, damage, posture, xp
}
pub struct Input { pub mv: Vec2, pub light: bool, pub heavy: bool, pub technique: bool,
    pub dodge: bool, pub guard: bool, pub swap: bool, pub interact: bool }
```

`light`, `technique`, `dodge`, `swap` e `interact` valem só no passo em que o botão desce. `heavy` e `guard` ficam verdadeiros enquanto segurados.

Valores das espadas que o design deixa em aberto:

| Espada | base | light_s | posture | reach | guard_s | block |
|---|---|---|---|---|---|---|
| Vento Raso | 10 | 0,30 | 8 | 22 | 0,30 | 0 |
| Lua Partida | 11 | 0,36 | 8 | 29 | 0,30 | 0 |
| Quebra-Muro | 20 | 0,60 | 20 | 28 | 0 | 0,80 |
| Juramento | 20 | 0,60 | 14 | 28 | 0 | 0,90 |
| Agulha | 8 | 0,24 | 6 | 32 | 0,20 | 0 |
| Espinho da Rainha | 8 | 0,24 | 6 | 32 | 0,30 | 0 |

- [ ] **1. Teste:** `ticks(0.30) == 18`; os três arquivos reais são lidos; há 6 espadas, 3 classes e 5 inimigos; vida 100, 125 e 110 para Ronin, Cavaleiro e Berserker; Slime 30/8/20/12, Lobo 45/14/35/22, Esqueleto 110/24/80/55, Duelista 220/22/120/150 e Bragar 700/30/250; uma espada repetida ou faltando devolve `Err` com o nome dela.
- [ ] **2.** `cargo test -p laminas-core --test data` falha por falta dos tipos.
- [ ] **3.** Criar o repositório (`git init`), o workspace e os módulos.
- [ ] **4.** O mesmo comando passa.
- [ ] **5.** Commit: `cria base do projeto e dados do jogo`.

### Tarefa 2: Andar, fôlego e esquiva

**Files:** Create `crates/core/src/{player,world}.rs`. Test: `crates/core/tests/movement.rs`.

**Interfaces — Consumes:** `Input`, `GameData`. **Produces:**

```rust
// AttackState começa vazio aqui e ganha os campos na Tarefa 3
pub enum Action { Free, Dodge { t: u32 }, Attack(AttackState), Guard { t: u32 }, Technique { t: u32 }, Hurt { t: u32 }, Dead }
pub struct Player { pub pos: Vec2, pub facing: Dir8, pub hp: f32, pub max_hp: f32,
    pub stamina: f32, pub max_stamina: f32, pub action: Action, pub class: ClassId, /* ... */ }
impl Player { pub fn invulnerable(&self) -> bool; }
pub enum Event { Hit { pos: Vec2, amount: i32, heavy: bool }, Blocked, Dodged, PlayerHurt, /* cresce por tarefa */ }
impl World {
    pub fn arena(data: GameData, class: ClassId, sword: SwordId, seed: u64) -> Self; // sala de 20×11 blocos
    pub fn step(&mut self, input: &Input) -> Vec<Event>;
}
```

Velocidade de 80 pixels por segundo, normalizada na diagonal; esquiva de 56 pixels na direção do movimento, ou para onde o personagem olha se estiver parado.

- [ ] **1. Testes:** andar na diagonal cobre a mesma distância que em linha reta; ninguém atravessa parede, nem esquivando; a esquiva dura 21 passos e só os 12 primeiros são invencíveis; gasta 20 de fôlego e não sai com 19; o fôlego fica parado por 30 passos e depois volta 35 por segundo, sem passar do máximo.
- [ ] **2.** `cargo test -p laminas-core --test movement` falha.
- [ ] **3.** Implementar, com colisão resolvida em um eixo por vez.
- [ ] **4.** O teste passa. **5.** Commit: `adiciona movimento, fôlego e esquiva`.

### Tarefa 3: Golpes, dano e slime

**Files:** Create `crates/core/src/{combat,enemy}.rs`. Modify `player.rs`, `world.rs`. Test: `crates/core/tests/combat.rs`.

**Interfaces — Produces:**

```rust
pub struct DamageInput { pub base: f32, pub mv: f32, pub level: u32, pub strength: u32,
    pub sword_level: u32, pub class_mult: f32, pub posture_broken: bool, pub crit: bool }
pub fn damage(d: &DamageInput) -> i32;
pub type EntityId = u32;
pub struct AttackState { pub heavy: bool, pub combo: u8, pub t: u32, pub hit: Vec<EntityId> }
pub struct Enemy { pub id: EntityId, pub kind: EnemyKind, pub pos: Vec2, pub hp: f32,
    pub posture: f32, pub state: EnemyState, pub home: Vec2 }
pub enum EnemyState { Idle, Chase, Windup { t: u32 }, Strike { t: u32 }, Recover { t: u32 }, Stunned { t: u32 }, Return }
impl World { pub fn spawn(&mut self, kind: EnemyKind, pos: Vec2) -> EntityId; }
```

Cada golpe tem 30% de preparação, 30% ativo e 40% de recuperação. A esquiva cancela só a recuperação. O pesado dura 1,6 vez o leve. Um ataque pedido na recuperação fica guardado e emenda o combo.

- [ ] **1. Testes:**

```rust
assert_eq!(damage(&DamageInput { base: 10.0, mv: 1.0, level: 1, strength: 0, sword_level: 1,
    class_mult: 1.0, posture_broken: false, crit: false }), 10);
assert_eq!(damage(&DamageInput { base: 10.0, mv: 1.0, level: 10, strength: 0, sword_level: 5,
    class_mult: 1.0, posture_broken: false, crit: false }), 21);
assert_eq!(damage(&DamageInput { base: 20.0, mv: 1.8, level: 1, strength: 0, sword_level: 1,
    class_mult: 1.0, posture_broken: true, crit: true }), 108);
```

  Também: o terceiro leve causa ×1,5; cada golpe acerta o mesmo alvo uma vez; esquivar na preparação não cancela; o pesado gasta 25; katana solta no brilho (de 0,5 a 0,65 s segurando) causa crítico, e fora dele não; o slime avisa por pelo menos 24 passos antes de causar dano; esquivar no momento do golpe evita o dano; três leves da Vento Raso (10 + 10 + 15) vencem um slime de 30 de vida.
- [ ] **2.** `cargo test -p laminas-core --test combat` falha. **3.** Implementar.
- [ ] **4.** O teste passa. **5.** Commit: `adiciona golpes, dano e slime`.

### Tarefa 4: Arte e arena jogável

**Files:** Create `crates/arte/`, `crates/game/{Cargo.toml,src/{main,render,camera,controls,capture}.rs}`, `assets/sprites/`. Test: módulos `tests` em `crates/arte/src/main.rs` e `crates/game/src/main.rs`.

**Interfaces — Consumes:** `World`, `Event`, `Input`. **Produces:**

```rust
pub fn write_if_missing(path: &Path, bytes: &[u8]) -> io::Result<bool>;  // arte
pub fn steps_for(accumulated: &mut f32, frame_time: f32) -> u32;          // game, no máximo 5
pub struct Sprites; impl Sprites { pub fn load(dir: &Path) -> (Self, Vec<String>); } // avisos
pub fn read_input() -> Input;
```

Sprites em folhas de 16×16 por quadro: jogador (parado, 4 quadros de caminhada, ataque, defesa, esquiva e dano, em 3 direções, com espelho para a esquerda), slime, espadas, blocos e efeitos. `game --captura <pasta> --roteiro <arquivo>` executa comandos gravados e salva quadros em PNG, para conferir a tela sem jogar.

- [ ] **1. Testes:** `write_if_missing` não muda um arquivo existente e devolve `false`; um quadro de 2 s gera 5 passos e descarta o resto; em tela de 120 Hz, um botão apertado num quadro sem passo continua valendo até o próximo passo; uma folha ausente ou com largura que não é múltipla de 16 gera um aviso com o nome do arquivo e o substituto magenta.
- [ ] **2.** `cargo test -p arte -p game` falha. **3.** Implementar arte, janela, desenho por ordem vertical, "!" de aviso, congelamento de 3 quadros por acerto e barras de vida e fôlego.
- [ ] **4.** Os testes passam. Rodar `cargo run -p arte` e a captura com um roteiro que anda, esquiva e vence o slime; abrir as imagens e conferir.
- [ ] **5.** Commit: `abre arena jogável com katana e slime`. **Entregar ao usuário para sentir o combate.**

### Tarefa 5: Três espadas, defesa e postura

**Files:** Modify `player.rs`, `combat.rs`, `enemy.rs`, `render.rs`, `crates/arte/src/sprites.rs`. Test: `crates/core/tests/defense.rs`.

**Interfaces — Produces:** `pub enum GuardResult { None, Blocked { taken: f32 }, Parried, Countered }` e `pub fn resolve_guard(player: &mut Player, sword: &SwordDef, incoming: f32) -> GuardResult`.

- [ ] **1. Testes:** montante bloqueia 80% e gasta 15 de fôlego por golpe, e sem fôlego a defesa quebra; a rapieira apara nos primeiros 12 passos e tira 50% da postura máxima do atacante; a katana contra-ataca nos primeiros 18; defender de costas não funciona; postura leve de 8, 20 e 6, em dobro no pesado; ao zerar, o alvo fica atordoado por 90 passos e recebe 50% a mais; a postura volta depois de 180 passos sem golpes; o arco da katana acerta dois alvos lado a lado e a estocada da rapieira só o da frente.
- [ ] **2.** Falha. **3.** Implementar golpes, defesas e desenhos; as teclas 1, 2 e 3 trocam a espada na arena.
- [ ] **4.** Testes e captura conferidos. **5.** Commit: `adiciona montante, rapieira, defesas e postura`.

### Tarefa 6: Troca de espadas e cargas

**Files:** Modify `player.rs`, `world.rs`, `render.rs`. Test: `crates/core/tests/swap.rs`.

**Interfaces — Produces:** `Player.equipped: [Option<SwordId>; 2]`, `Player.active: usize`, `Player.charges: u8`, `Player.charge_hits: u8`, `Event::Transition { kind: SwordKind }`.

- [ ] **1. Testes:** com uma espada, trocar não faz nada; na preparação de um golpe, também não; trocar até 21 passos depois de um acerto solta a transição da espada que entra, e no 22º só troca; a recarga dura 90 passos; a transição da katana é sempre crítica, a do montante zera a postura de inimigos comuns e tira 40% da de Bragar, e a da rapieira aproxima o jogador do alvo sem atravessar paredes; seis acertos dão uma carga, com máximo de 3.
- [ ] **2.** Falha. **3.** Implementar. **4.** Passa. **5.** Commit: `adiciona troca de espadas e cargas`.

### Tarefa 7: Classes e níveis

**Files:** Create `crates/core/src/progress.rs`. Modify `player.rs`, `world.rs`. Test: `crates/core/tests/progress.rs`.

**Interfaces — Produces:**

```rust
pub fn xp_for_next(level: u32) -> Option<u32>;          // None no nível 10
pub enum Stat { Strength, Vigor, Stamina }
impl Player { pub fn gain_xp(&mut self, xp: u32) -> u32; // níveis ganhos
              pub fn spend_point(&mut self, stat: Stat) -> bool;
              pub fn class_mult(&self, heavy: bool) -> f32; }
```

- [ ] **1. Testes:** `xp_for_next` devolve 50, 141 e 260 nos níveis 1, 2 e 3, e `None` no 10; ganhar 191 de uma vez sobe dois níveis; subir dá +10 de vida, 1 ponto e cura total; Vigor dá +8 de vida, Fôlego +6, e gastar sem ponto devolve `false`; Ronin com 10 acertos tem ×1,40 e volta a ×1,0 ao levar dano ou descansar; cada defesa certa do Cavaleiro guarda um impacto, até 3, com qualquer espada; com 3 ele tem ×2,05 no pesado, ×1,0 no leve, e o pesado gasta todos mesmo se errar; Berserker tem ×1,0 com vida cheia, ×1,30 com 60% e ×1,60 com 20% ou menos.
- [ ] **2.** Falha. **3.** Implementar. **4.** Passa. **5.** Commit: `adiciona classes e níveis`.

### Tarefa 8: Memória das espadas e técnicas

**Files:** Create `crates/core/src/technique.rs`. Modify `progress.rs`, `player.rs`, `world.rs`, `render.rs`. Test: `crates/core/tests/memory.rs`.

**Interfaces — Produces:**

```rust
pub enum TechniqueId { PassoCortante, Tremor, MilPontos, Crescente, Roseira, Investida }
pub struct SwordProgress { pub level: u32, pub xp: u32 }
impl Player { pub fn mastered(&self, id: SwordId) -> bool;
              pub fn pin_technique(&mut self, t: Option<TechniqueId>) -> bool; // false se não aprendida
              pub fn current_technique(&self) -> TechniqueId;
              pub fn equip(&mut self, slot: usize, id: SwordId) -> bool; }
```

Multiplicadores: Passo Cortante ×2,2; Tremor ×1,5 e 60 de postura em raio de 48; Mil Pontos 8 × 0,5; Crescente ×2,0 por 120 pixels; Roseira ×1,8 por contra-ataque durante 60 passos; Investida ×2,0 por 72 pixels, sem receber dano.

- [ ] **1. Testes:** os níveis da espada custam 60, 120, 200 e 300; as duas espadas que acertaram o mesmo inimigo recebem a experiência inteira; no nível 5 a técnica pode ser fixada e usada com outra espada, e antes disso `pin_technique` devolve `false`; cada uso gasta uma carga, e sem carga nada acontece; cada técnica causa o dano da lista; a mesma espada não ocupa os dois espaços; trocar o equipamento no meio de um golpe o cancela, sem dano.
- [ ] **2.** Falha. **3.** Implementar. **4.** Passa. **5.** Commit: `adiciona memória das espadas e técnicas`.

### Tarefa 9: Mapa do mundo

**Files:** Create `crates/core/src/map.rs`, `data/map.txt`. Modify `world.rs`, `render.rs`, `camera.rs`, `sprites.rs`. Test: `crates/core/tests/map.rs`.

**Interfaces — Produces:**

```rust
pub enum Marker { Start, Smith, Villager(u8), Campfire(u8), Chest(u8), Stone, Arena, Spawn(EnemyKind) }
pub struct Map { pub w: usize, pub h: usize, /* blocos e marcadores */ }
impl Map { pub fn parse(text: &str) -> Result<Self, String>; // erro com linha e coluna
           pub fn solid(&self, x: i32, y: i32) -> bool;
           pub fn find(&self, m: Marker) -> Vec<Vec2>;
           pub fn reachable(&self, from: Vec2, to: Vec2) -> bool; }
impl World { pub fn new_game(data: GameData, map: Map, class: ClassId, seed: u64) -> Self; }
```

Um caractere por bloco, com a legenda no começo de `map.txt`.

- [ ] **1. Testes:** o mapa tem 160×120 e borda sólida; há 1 ferreiro, 2 moradores, 3 fogueiras, 2 baús, 1 pedra, 1 arena e 1 Duelista; todos são alcançáveis a partir do início; um caractere desconhecido devolve a linha e a coluna.
- [ ] **2.** Falha. **3.** Desenhar o mapa conforme a seção 7 do design. A câmera segue o jogador e para nas bordas; só os blocos visíveis são desenhados.
- [ ] **4.** Passa, e a captura mostra vila, floresta, ponte e ruínas. **5.** Commit: `adiciona mapa do mundo`.

### Tarefa 10: Inimigos, fogueiras e espadas pelo mundo

**Files:** Modify `enemy.rs`, `world.rs`, `render.rs`, `sprites.rs`. Create `data/texts.ron`. Test: `crates/core/tests/exploration.rs`.

**Interfaces — Produces:** `World.flags: Flags { chests: [bool; 2], stone: bool, duelist: bool, bragar: bool }`, `World.last_campfire: u8`, `World.steps: u64`, `World.deaths: u32`, `World.owned: Vec<SwordId>`, `World::choose_starter(&mut self, id: SwordId) -> bool`, `Event::{SwordFound(SwordId), Rested, LevelUp(u32), Died, Talk(u8)}`.

- [ ] **1. Testes:** escolher uma inicial coloca as outras duas nos baús, e a escolha só vale uma vez; a pedra recusa o nível 4 e entrega no 5; o Duelista entrega a Lua Partida e não volta; seguindo todos os passos, as seis espadas são obtidas em uma partida; descansar cura, zera o bônus do Ronin e traz de volta os inimigos comuns; morrer leva à última fogueira sem perder experiência; com 5 inimigos perto, no máximo 2 atacam ao mesmo tempo; o Esqueleto bloqueia leves e não pesados; quem perde o jogador de vista volta para casa com a vida cheia.
- [ ] **2.** Falha. **3.** Implementar. **4.** Passa. **5.** Commit: `povoa o mundo com inimigos, fogueiras e espadas`.

### Tarefa 11: Mestre Bragar

**Files:** Create `crates/core/src/boss.rs`. Modify `world.rs`, `render.rs`, `sprites.rs`. Test: `crates/core/tests/boss.rs`.

**Interfaces — Produces:** `pub struct Boss { pub phase: u8, pub move_: BossMove, pub t: u32 }`, `pub enum BossMove { TripleSlash, Guard, Charge, Tremor, Rest }`, `World.arena_locked: bool`, `Event::{BossPhase(u8), BossDefeated}`.

- [ ] **1. Testes:** entrar na arena fecha a saída; com 350 de vida começa a fase 2, uma única vez; a fase 1 nunca usa Tremor; toda sequência termina em `Rest` de pelo menos 60 passos; cada ataque avisa por pelo menos 24; se o jogador morre, a saída reabre e Bragar volta com 700 de vida na fase 1; vencê-lo entrega a Juramento e ele não reaparece.
- [ ] **2. Testes de equilíbrio, com sementes 1 a 20 no nível 7:** um jogador automático que esquiva dos avisos e ataca nas pausas vence pelo menos 16 vezes com cada classe; outro que só repete o ataque leve perde pelo menos 18 vezes.
- [ ] **3.** Falham. **4.** Implementar e ajustar os números em `data/` até passar. **5.** Commit: `adiciona o Mestre Bragar`.

### Tarefa 12: Jogo salvo

**Files:** Create `crates/core/src/save.rs`, `crates/game/src/storage.rs`. Test: `crates/core/tests/save.rs` e módulo `tests` em `storage.rs`.

**Interfaces — Produces:**

```rust
pub const SAVE_VERSION: u32 = 1;
pub fn to_text(world: &World) -> String;
pub fn from_text(text: &str, data: GameData, map: Map) -> Result<World, SaveError>;
pub enum SaveError { Unreadable(String), Version(u32), UnknownContent(String) }
pub enum LoadOutcome { None, Loaded(Box<World>), Damaged { backup: PathBuf } }  // storage
pub fn store(dir: &Path, text: &str) -> io::Result<()>;
```

Pasta `~/Library/Application Support/laminas-com-memoria/`, arquivo `save.ron`. A gravação usa `save.ron.tmp` e depois renomeia.

- [ ] **1. Testes:** salvar e ler mantém nível, experiência, pontos, espadas, domínio, técnica fixada, baús, pedra, Duelista, Bragar, última fogueira, tempo e mortes; o jogador volta na última fogueira; texto cortado, versão 99 e espada desconhecida devolvem o erro certo; um arquivo danificado é copiado para `save.danificado.ron` sem fechar o jogo; se a gravação do `.tmp` falhar, o arquivo anterior continua intacto. Usar pastas temporárias, nunca a real.
- [ ] **2.** Falha. **3.** Implementar, salvando ao descansar, subir de nível, achar espada, vencer Duelista ou Bragar e sair.
- [ ] **4.** Passa. **5.** Commit: `adiciona jogo salvo`.

### Tarefa 13: Telas e fonte

**Files:** Create `crates/game/src/{font,hud,screens}.rs`. Modify `main.rs`, `sprites.rs`, `data/texts.ron`. Test: módulos `tests` em `font.rs` e `screens.rs`.

**Interfaces — Produces:** `pub enum MenuAction { Up, Down, Confirm, Back, Inventory, Pause }`, `pub struct MenuCtx { pub has_save: bool, pub cursor: usize }`, `pub enum Screen { Title, ConfirmNewGame, ClassSelect, Playing, Inventory, Paused, Dialog(String), Victory }`, `pub fn next(screen: &Screen, action: MenuAction, ctx: &MenuCtx) -> Screen`, `pub fn wrap(text: &str, width_px: u32) -> Vec<String>`.

- [ ] **1. Testes:** a fonte tem todos os caracteres usados em `texts.ron`, inclusive `áàâãéêíóôõúçÁÉÍÓÚÇ`; `wrap` nunca passa da largura; "Novo jogo" com jogo salvo pede confirmação e "Continuar" só aparece se houver um; o mundo não avança em pausa, inventário ou diálogo.
- [ ] **2.** Falha. **3.** Implementar as telas da seção 8 do design, os textos das seis memórias em duas partes, o bônus da classe na tela e a vitória com tempo, mortes e espadas.
- [ ] **4.** Passa, e a captura de cada tela não tem texto cortado. **5.** Commit: `adiciona telas, inventário e textos`.

### Tarefa 14: Som e impacto

**Files:** Create `crates/arte/src/sounds.rs`, `crates/game/src/audio.rs`. Modify `render.rs`. Test: módulo `tests` em `sounds.rs`.

**Interfaces — Produces:** `pub enum Sfx { Swing, Hit, Block, Dodge, Hurt, LevelUp, SwordFound }`, `pub fn wav(samples: &[i16]) -> Vec<u8>` (22.050 Hz, mono) e `pub fn sound_for(event: &Event) -> Option<Sfx>`.

- [ ] **1. Testes:** os sete sons do design são gerados, duram menos de 1 s e não estouram o volume; o WAV tem cabeçalho e tamanho corretos; os eventos de corte, acerto, bloqueio, esquiva, dano, nível e espada têm som.
- [ ] **2.** Falha. **3.** Implementar som, volume, tremor só nos golpes pesados e opção para desligá-lo. Sem saída de áudio, o jogo segue mudo.
- [ ] **4.** Passa. **5.** Commit: `adiciona sons e impacto`.

### Tarefa 15: Controle e partida completa

**Files:** Modify `controls.rs`, `main.rs`, `data/*.ron`. Create `README.md`. Test: módulo `tests` em `controls.rs`.

**Interfaces — Produces:** `pub fn merge(keyboard: Input, pad: Input) -> Input` e `pub fn dead_zone(v: Vec2) -> Vec2` (0,2).

- [ ] **1. Testes:** o analógico abaixo de 0,2 não move; teclado e controle funcionam juntos; desconectar o controle durante o jogo abre a pausa.
- [ ] **2.** Falha. **3.** Implementar o mapa de botões do design e escrever o `README.md` com controles, como abrir e como trocar uma imagem.
- [ ] **4.** `cargo build --release` e uma partida real do título até Bragar com cada classe, anotando duração, travamentos e trechos injustos. Medir se fica em 60 quadros por segundo. Ajustar os números para 30 a 45 minutos. Declarar o que não puder ser testado, como um controle físico.
- [ ] **5.** Conferir os sete itens da seção 12 do design. Commit: `adiciona controle e fecha a primeira versão`.
