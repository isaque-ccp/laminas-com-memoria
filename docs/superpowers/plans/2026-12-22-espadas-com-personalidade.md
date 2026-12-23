# Espadas com personalidade: plano

**Objetivo:** dar regra, técnica, efeito e som próprios a cada uma das seis espadas.
**Design:** `docs/superpowers/specs/2026-12-22-espadas-com-personalidade-design.md`
**Estrutura:** `crates/core` continua sem tela. `soul.rs` guarda os medidores, `strike.rs` os golpes
aplicados e recebidos, `field.rs` o que as técnicas deixam no mundo. A tela lê o estado e os eventos.

## Atenção na revisão
- Trocar de espada no meio de um medidor: cada espada guarda o seu, e ele não vale para as outras.
- Inimigo que morre costurado, sangrando ou carregado: sem travar e com a experiência de sempre.
- Muro erguido ao lado de uma parede ou em cima de um inimigo: ninguém fica preso.
- Técnica fixada em outra espada: funciona sem o medidor da dona.
- Morrer ou descansar com muro, fio ou medidor ativo: tudo some.

## Tarefas
- [x] 1. Medidores e pesados (`soul.rs`, `player.rs`), testes em `tests/soul.rs`
- [x] 2. Técnicas (`field.rs`, `strike.rs`), testes em `tests/techniques.rs`
- [x] 3. Desenhos (`arte`), efeitos (`render.rs`), medidores (`hud.rs`) e sons
- [x] 4. Textos do jogo e README
- [x] 5. Equilíbrio: robô antes e depois, e dano por segundo das seis espadas em `tests/balance.rs`
- [x] 6. Fotos das seis espadas e quadros por segundo
