# Lâminas com Memória

RPG de ação em pixel art, feito em Rust com Macroquad. Você explora um mundo aberto, sobe de nível e coleciona seis espadas. Cada uma guarda a memória do antigo dono: ao dominá-la, você aprende a técnica dele e pode usá-la com qualquer lâmina.

## Abrir

Precisa do Rust instalado. Nesta pasta:

```bash
cargo run --release
```

## Controles

| Ação | Teclado | Controle |
|---|---|---|
| Mover | WASD ou setas | Analógico esquerdo ou direcional |
| Ataque leve / pesado | J / K | X / Y |
| Técnica | L | RB |
| Esquiva | Espaço | A |
| Defesa | Shift | LB |
| Trocar espada | Q | RT |
| Interagir | E | B |
| Inventário | Tab | Select |
| Pausa | Esc | Start |

Nos menus: setas ou WASD para andar, Enter para confirmar e Esc para voltar. No controle, A confirma e B volta.

## Dicas

- Um "!" aparece antes de todo ataque inimigo. Esquive ou defenda na hora do golpe.
- Seis acertos enchem uma carga de técnica.
- Trocar de espada logo depois de um acerto solta um golpe extra.
- No inventário, ← e → escolhem a mão da espada, e Enter fixa uma técnica aprendida ou gasta um ponto.

## Jogo salvo

O jogo salva ao descansar, subir de nível, achar uma espada, vencer Bragar e sair. O arquivo fica em `~/Library/Application Support/laminas-com-memoria/save.ron`. Se ele estragar, o jogo avisa, guarda uma cópia e deixa começar outro.

## Mudar o jogo sem programar

- **Números** (vida, dano, tempos): `data/swords.ron`, `classes.ron`, `enemies.ron` e `boss.ron`.
- **Textos:** `data/texts.ron`.
- **Mapa:** `data/map.txt`, um caractere por bloco, com a legenda no começo do arquivo.
- **Imagens:** edite qualquer PNG de `assets/sprites/`, mantendo o tamanho e a posição dos quadros.
- **Sons:** troque qualquer WAV de `assets/sounds/`, mantendo o nome.

As mudanças valem ao abrir o jogo de novo. Se uma imagem estiver com problema, aparece um quadrado magenta e o terminal diz qual é.

Para voltar a uma imagem ou som original, apague o arquivo e rode o comando abaixo. Ele só cria o que não existe, então nunca apaga um desenho seu.

```bash
cargo run -p arte
```

## Para quem programa

- `crates/core`: as regras, sem tela nem arquivos. Avança em passos de 1/60 s.
- `crates/game`: tela, som, controles e jogo salvo.
- `crates/arte`: gera as imagens e os sons iniciais.

`cargo test --workspace` inclui um robô que joga a partida inteira com cada classe. Para fotografar as telas sem jogar:

```bash
cargo run --release -- --captura capturas --roteiro roteiros/telas.txt
```
