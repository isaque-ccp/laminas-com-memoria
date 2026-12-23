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
- O aviso roxo, "!!", anuncia o ataque especial, um em cada três: o slime salta, o lobo dá dois botes, o esqueleto gira, o duelista lança um corte que dá para devolver e Bragar salta na segunda fase.
- **Esquiva perfeita:** escape no último instante. O tempo fica lento por quase 1 segundo, o fôlego volta e o próximo acerto causa 50% a mais.
- **Golpe final:** quando a postura do inimigo quebrar, chegue perto e aperte o pesado. Cada espada tem o seu.
- **Combos:** um toque no pesado depois de um ou de dois golpes leves muda o golpe. A tela de pausa mostra os da espada na mão. Segurar ainda carrega.

| Espadas | Leve, pesado | Leve, leve, pesado |
|---|---|---|
| Vento Raso e Lua Partida | Saque: empurra longe | Giro: corta em volta |
| Quebra-Muro e Juramento | Ombrada: interrompe | Salto: cai com força |
| Agulha e Espinho da Rainha | Recuo: fere e se afasta | Trinca: três estocadas |

- Seis acertos enchem uma carga de técnica.
- Cada espada guarda algo durante a luta, mostrado acima dos espaços das espadas:

| Espada | O que guarda | Técnica |
|---|---|---|
| Vento Raso | Cada acerto junta vento e acelera você. Parar por 2 segundos ou apanhar zera | Passo Cortante: se acertar, repita até três vezes |
| Quebra-Muro | Segure o pesado por até três níveis. Nada o interrompe | Tremor: ergue um muro, e o pesado o quebra em estilhaços |
| Agulha | Cada acerto deixa um ponto no inimigo. O pesado estoura todos | Mil Pontos: costura os inimigos, que dividem o dano |
| Lua Partida | Três combos completos enchem a lua. O pesado corta tudo em volta | Crescente: vai e volta |
| Espinho da Rainha | Cada aparo guarda uma rosa. O próximo acerto faz sangrar | Roseira: responde aos golpes e prende quem atacou |
| Juramento | Bloquear guarda a força do golpe. O pesado a devolve | Investida: carrega e esmaga contra a parede |

- Trocar de espada logo depois de um acerto solta um golpe extra.
- No inventário, ← e → escolhem a mão da espada, e Enter fixa uma técnica aprendida ou gasta um ponto.

## Jogo salvo

O jogo salva ao descansar, subir de nível, achar uma espada, vencer Bragar e sair. O arquivo fica em `~/Library/Application Support/laminas-com-memoria/save.ron`. Se ele estragar, o jogo avisa, guarda uma cópia e deixa começar outro.

## Mudar o jogo sem programar

- **Números** (vida, dano, tempos): `data/swords.ron`, `classes.ron`, `enemies.ron` e `boss.ron`.
- **Textos:** `data/texts.ron`.
- **Mapa:** `data/map.txt`, um caractere por bloco, com a legenda no começo do arquivo.
- **Imagens:** edite qualquer PNG de `assets/sprites/`, mantendo o tamanho e a posição dos quadros. O desenho tem dois pixels para cada pixel do jogo.
- **Sons:** troque qualquer WAV de `assets/sounds/`, mantendo o nome.

As mudanças valem ao abrir o jogo de novo. Se uma imagem estiver com problema, aparece um quadrado magenta e o terminal diz qual é.

As árvores, flores, lanternas e luzes são escolhidas pelo jogo conforme a região. Se você mudar o mapa, o cenário acompanha.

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
