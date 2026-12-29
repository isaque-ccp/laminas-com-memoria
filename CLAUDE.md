# 記憶の刃 (Lâminas com Memória)

RPG de ação em pixel art, em Rust com Macroquad. Este arquivo diz onde cada coisa fica, para ninguém precisar explorar o projeto inteiro. O README é o manual do jogador (longo): procure nele com `grep -n`, não leia inteiro.

## Regras

- Comentários e textos do jogo em português simples; nomes de código em inglês. Comentário só para um porquê.
- Mudanças pequenas e locais, só no escopo do pedido. Revise o diff antes de entregar. Nunca `cargo fmt`. Sem dependência nova sem pedido.
- Nunca leia, mude ou apague `~/Library/Application Support/laminas-com-memoria/`: são os jogos salvos de verdade.
- Teste primeiro. Um teste antigo só muda se o desenho mudar a regra dele; nunca afrouxe para passar.
- Responda em português, direto: o que mudou, o que foi verificado e o que falta. Não repita o pedido, o plano nem o código já salvo.
- Commits e PRs em português, sem coautoria nem assinatura do Claude.

## Ao terminar uma tarefa

Toda tarefa pronta vai para o GitHub sem precisar pedir. O usuário só aceita.

1. Trabalhe em uma branch própria, criada a partir de `origin/main` atualizada. Se a tarefa depende de um PR ainda não aceito, parta da branch dele e diga isso no PR.
2. Com testes e clippy passando, faça o commit e `git push -u origin <branch>`.
3. Abra o PR com `gh pr create --base main`: o que mudou para quem joga, o que foi testado e o que falta. Mande o link ao usuário.
4. Quem aceita é o usuário: nunca faça o merge, nem push direto na `main`, nem push forçado.

Um PR por tarefa pedida, não por pedaço dela. Um agente que recebeu só um pedaço não faz commit nem push: quem orquestra junta, testa tudo e abre o PR. O repositório é público: nunca suba senhas, chaves, saves nem dados pessoais.

## Onde fica

`crates/core` são as regras, sem tela nem arquivos: `World::step(&Input) -> Vec<Event>`, a 60 passos por segundo. `crates/game` lê os controles, chama `step` e transforma os eventos em imagem e som. `crates/arte` gera os PNG e WAV iniciais e nunca sobrescreve um que já existe.

**core/src**
- Partida: `world` (passo, IA dos inimigos, recompensas), `player`, `enemy`, `input`, `math`, `data` (lê os `.ron`), `save`
- Golpes: `strike` (dar e levar dano), `combat` (conta do dano), `melee`, `ranged`, `branch` (pesado no combo), `finish`, `aim`, `ailment` (queimadura, veneno, sangramento), `ward` (escudo), `trick` (ataque especial dos inimigos)
- Skills: `skill`, `modifier`, `loadout`, `field` (o que elas deixam no mundo), `area`, `rain`, `shadow`, `mana`, `flask`
- Builds: `rules` (regra de cada classe), `tree`, `pillar`, `ascent`, `deeds_a` (Ronin, Cavaleiro, Berserker), `deeds_b` (as outras quatro), `stats` (soma de tudo), `soul`, `progress`, `boon`
- Peças: `gear`, `loot`, `blades`, `orb`, `workshop` (Forja), `relic` (míticas e celestiais), `charmed` (anel e amuleto), `wardrobe`, `ground` (coleta)
- Mundo: `map`, `lands`, `dens`, `horde`, `trial`, `campfire`, `doorstep`, `seen`, `blood`, `venom`
- Chefes: `boss` (comum e Bragar), `akane`, `murasaki`

**game/src**
- Base: `main`, `app` (telas e saves), `session` (partida e eventos), `controls`, `screens`, `storage`, `capture`
- Desenho: `render`, `ground`, `scenery`, `glow`, `sprites`, `art`, `camera`, `font`
- Luta: `aura`, `melee_fx`, `class_fx`, `dodges`, `wraps`, `serpent`, `farewell`
- HUD e menus: `hud`, `gauges`, `rulemark`, `emblem`, `menus`, `classpick`, `outfit`, `backpack`, `statbook`, `skillbook`, `treebook`, `ascents`, `forge`, `craft`, `chest`, `spoils` (saque), `atlas` (mapa), `naming`, `moves`, `texts`
- Som: `audio`, `music`

**data**: números em `.ron`, mapas em `.txt` (legenda no começo de `village.txt`), textos em `texts.ron`. **roteiros**: sequências para as fotos. Prefira mudar números em `data`, não no código.

**Testes**: os do núcleo em `crates/core/tests/<assunto>.rs`, com ajudas em `tests/common`; os da tela, dentro de cada arquivo de `crates/game/src` ou, nos maiores, em `<arquivo>/tests.rs`.

**Desenhos e planos**: `docs/superpowers/specs` (o que manda) e `docs/superpowers/plans`. Leia só os da sua tarefa.

## Comandos

```bash
cargo test -q --release -p laminas-core --test loot --test gear   # só os testes que a mudança toca
cargo test -q --release -p laminas-com-memoria skillbook          # testes de um arquivo da tela
cargo clippy --workspace --all-targets
cargo run --release -- --captura capturas --roteiro roteiros/telas.txt   # fotos sem jogar
```

Sempre com `--release`: sem ele, o projeto compila de novo em outro modo. A suíte inteira (`cargo test -q --release --workspace`) roda depois de juntar as tarefas e antes de dar algo por pronto. Quem faz uma tarefa isolada roda só os testes dela.

## Gastar menos tokens

Cada passo relê a conversa inteira, então o que entra nela é pago muitas vezes.

- Ache antes de ler: `grep -n "fn nome"` e depois só o trecho (`sed -n '120,180p'`). Não abra inteiro um arquivo com mais de 400 linhas.
- Não liste o repositório inteiro nem leia `target/`, binários ou logs completos. Em um erro, comece pela mensagem e pelo trecho dela.
- Não releia o que já está na conversa e não mudou.
- Junte em um comando só as leituras que não dependem umas das outras.
- Diff: `git diff --stat` primeiro, depois só os arquivos que importam.
- Fotos: abra só as telas que a mudança afeta.
- Economia nunca é motivo para pular teste, revisão ou conferência.

**Quem orquestra**
- Uma conversa por etapa. Ao fechar a etapa, ou perto de 200 mil tokens, grave em `.superpowers/sdd/<etapa>/progress.md` o que está pronto, o commit, as decisões e o próximo passo, e sugira ao usuário abrir uma conversa nova a partir dele.
- Tarefas que caibam em uns 200 mil tokens. O briefing cita os arquivos, as funções e os testes exatos, e o agente devolve um resumo de até 12 linhas.
- Modelo e esforço conforme a tarefa: os menores para mapas, textos e README; os maiores para regras do núcleo, equilíbrio e revisão.
