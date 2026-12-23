# RPG de espadas: design da primeira versão

Nome provisório: **Lâminas com Memória**. Data: 22/12/2026.

Itens marcados com **(proposta)** são escolhas minhas, ainda não confirmadas por você.

## 1. Intenção

Um RPG de mundo aberto em pixel art, feito por diversão. O jogador sobe de nível, coleciona espadas e combina o tipo da espada com a classe do espadachim. O sucesso, por enquanto, é ter uma primeira versão jogável.

**Você decidiu:** Rust, pixel art, mundo aberto, níveis, coleção de espadas, classes de espadas e de espadachins, combate em tempo real, Macroquad e uma primeira versão jogável.

**O que torna o jogo especial (proposta):** cada espada guarda a memória do antigo dono. Ao dominá-la, você aprende a técnica dele e pode usá-la com qualquer espada. Colecionar muda o jeito de lutar, não só os números.

## 2. Objetivos e limites

**Objetivos**
- Uma partida completa, da escolha da classe até vencer o Mestre, em cerca de 30 a 45 minutos.
- As três espadas precisam parecer diferentes na mão, mesmo sem olhar os números.
- Fechar e abrir o jogo sem perder o progresso.

**Fora da primeira versão**
- Duelista, Lâmina Arcana, lâminas gêmeas e espadas rúnicas
- Técnicas secretas de classe + espada
- Outras regiões, missões, história longa, lojas, dinheiro e criação de itens
- Versão de navegador, multijogador e música

**O que seria um fracasso, mesmo funcionando**
- Vencer apertando ataque sem parar.
- Uma espada nova ser só "a mesma, com mais dano".
- Morrer sem entender o motivo.

## 3. Como se joga

Vista de cima, tela interna de 320×180 ampliada em múltiplos inteiros, blocos de 16×16. Movimento e ataque em 8 direções, com desenhos para 4 (o lado esquerdo espelha o direito). O ataque sai para onde o personagem está virado.

| Ação | Teclado | Controle |
|---|---|---|
| Mover | WASD ou setas | Analógico esquerdo |
| Ataque leve / pesado | J / K | X / Y |
| Técnica | L | RB |
| Esquiva | Espaço | A |
| Defesa | Shift | LB |
| Trocar espada | Q | RT |
| Interagir | E | B |
| Inventário | Tab | Select |
| Pausa | Esc | Start |

### Regras do combate

- **Fôlego:** 100 pontos. Volta 35 por segundo, depois de 0,5 s sem gastar. Ataque leve não gasta, pesado gasta 25 e esquiva gasta 20. Sem fôlego suficiente, a ação não sai.
- **Esquiva:** dura 0,35 s, com invencibilidade nos primeiros 0,2 s. Pode cancelar o fim de um ataque, mas não o começo.
- **Combo:** três ataques leves em sequência. O terceiro causa ×1,5 de dano. O ataque pesado causa ×1,8.
- **Postura:** todo inimigo tem uma barra de postura, que os golpes reduzem. Ao zerar, ele fica atordoado por 1,5 s e recebe 50% a mais de dano. Ela se recupera após 3 s sem golpes.
- **Aviso:** todo ataque inimigo mostra um "!" e uma pose de preparação de pelo menos 0,4 s.
- **Impacto:** cada acerto congela a ação por alguns quadros, empurra o alvo e faz um clarão. A tela treme só nos golpes pesados.
- **Técnica:** até 3 cargas. Seis acertos enchem uma carga, e cada uso gasta uma.
- **Troca:** livre a qualquer momento fora do começo de um ataque. Até 0,35 s depois de um acerto, solta um **golpe de transição**, com recarga de 1,5 s. Enquanto só houver uma espada, a troca fica desligada.
- **Cura:** só em fogueiras e ao subir de nível. Não há poções nesta versão.

### Tipos de espada

| | Katana | Montante | Rapieira |
|---|---|---|---|
| Golpe leve | Arco rápido | Arco largo e lento | Estocada longa e estreita |
| Golpe pesado | Corte carregado: soltar no brilho causa crítico (dano ×2) | Golpe de cima para baixo, com muito dano de postura | Avanço que atravessa o espaço |
| Defesa | Postura de contra-ataque por 0,3 s | Bloqueio contínuo: reduz 80% do dano e gasta fôlego | Aparar por 0,2 s: quebra 50% da postura |
| Transição | Saque rápido, sempre crítico | Pancada que quebra a postura | Estocada que se aproxima do alvo |

Dano base e tempo do golpe leve: katana 10 em 0,30 s, montante 20 em 0,60 s, rapieira 8 em 0,24 s. Dano de postura do golpe leve: 8, 20 e 6. O pesado dobra esse valor.

## 4. Classes

A classe é escolhida no começo e não muda. Qualquer classe usa qualquer espada.

| Classe | Efeito | Vida inicial |
|---|---|---|
| Ronin | Cada acerto seguido dá +4% de dano, até +40%. Levar dano ou descansar zera o bônus. | 100 |
| Cavaleiro | Defender com sucesso, com qualquer espada, guarda até 3 impactos. O próximo golpe pesado gasta todos e ganha +35% de dano por impacto. | 125 |
| Berserker | O dano sobe conforme a vida cai, até +60% com 20% de vida ou menos. | 110 |

O bônus aparece ao lado da barra de vida, para o jogador entender por que está mais forte.

## 5. Níveis (proposta)

- Nível máximo 10. Para passar do nível `n`, são necessários `50 × n^1,5` de experiência, arredondados.
- Cada nível dá +10 de vida, +8% de dano e 1 ponto para colocar em **Força** (+4% de dano), **Vigor** (+8 de vida) ou **Fôlego** (+6 de fôlego).
- Subir de nível recupera toda a vida.

Dano final = base da espada × golpe × nível do jogador × Força × nível da espada × bônus da classe × postura quebrada × crítico.

## 6. As espadas e suas memórias

As espadas vão do nível 1 ao 5. Quando um inimigo cai, cada espada que o acertou ganha a mesma experiência que o jogador, para que espadas rápidas e lentas evoluam no mesmo ritmo. Os níveis custam 60, 120, 200 e 300. Cada um dá +6% de dano. **No nível 5 a espada está dominada:** a técnica fica aprendida para sempre.

Antes disso, a técnica só funciona com a própria espada na mão. No inventário, o jogador escolhe entre usar a técnica da espada atual ou fixar uma já aprendida.

| Espada | Tipo | Antigo dono | Técnica | Onde fica |
|---|---|---|---|---|
| Vento Raso | Katana | Aiko, a mensageira | **Passo Cortante:** atravessa inimigos cortando | Inicial |
| Quebra-Muro | Montante | Doran, o pedreiro | **Tremor:** onda em volta que quebra postura | Inicial |
| Agulha | Rapieira | Celeste, a costureira | **Mil Pontos:** oito estocadas rápidas | Inicial |
| Lua Partida | Katana | Ren, o exilado | **Crescente:** corte que voa em linha reta | Duelista no cemitério da floresta |
| Espinho da Rainha | Rapieira | Rainha Ysolde | **Roseira:** por 1 s, todo golpe recebido vira contra-ataque | Cravada em uma pedra nas ruínas, exige nível 5 |
| Juramento | Montante | Mestre Bragar | **Investida:** avanço que ignora dano e empurra | Vencendo Bragar |

O ferreiro da vila deixa escolher **uma** das três iniciais. As outras duas ficam em baús da floresta, para que todas possam ser encontradas em cada partida. Cada espada tem um texto curto sobre o antigo dono, com uma segunda parte liberada ao dominá-la.

As espadas do mesmo tipo têm diferenças próprias: Lua Partida tem mais alcance e menos velocidade, Espinho da Rainha tem uma janela maior para aparar, e Juramento bloqueia melhor, mas causa menos dano de postura.

## 7. Mundo

Um mapa contínuo de 160×120 blocos, sem telas de carregamento e sem portões: dá para ir direto às ruínas no nível 1 e apanhar.

```
 ┌──────────────────────────────────────────┐
 │               RUÍNAS (nível 5 a 8)       │
 │      pedra ◆        ☠ Mestre Bragar      │
 │──────────  ponte  ───────────────────────│
 │  cemitério ☠      FLORESTA (nível 1 a 5) │
 │      baú ▣      fogueira ♨       baú ▣   │
 │                                          │
 │   VILA  ⌂ ⌂  ferreiro, fogueira ♨        │
 └──────────────────────────────────────────┘
```

- **Fogueiras:** uma na vila, uma na floresta e uma na entrada das ruínas. Descansar cura, salva e faz os inimigos comuns voltarem.
- **Morte:** volta à última fogueira com todo o progresso mantido, e os inimigos comuns reaparecem.
- **Vila:** ferreiro e dois moradores, que dão dicas sobre as espadas escondidas.

### Inimigos

| Inimigo | Região | Comportamento | Vida / dano / postura / experiência |
|---|---|---|---|
| Slime | Floresta | Pula em linha reta. Ensina a esquivar. | 30 / 8 / 20 / 12 |
| Lobo | Floresta | Rodeia o jogador e dá o bote. Ataca um por vez. | 45 / 14 / 35 / 22 |
| Esqueleto guerreiro | Ruínas | Bloqueia golpes leves. Pede golpe pesado ou aparo. | 110 / 24 / 80 / 55 |
| Duelista do cemitério | Floresta | Esqueleto mais forte, de katana. Aparece uma vez. | 220 / 22 / 120 / 150 |

No máximo dois inimigos atacam ao mesmo tempo. Quem perde o jogador de vista volta ao seu lugar.

### Mestre Bragar

Vida 700, dano 30, postura 250, nível recomendado 7. A luta começa ao entrar na arena, e a saída fecha até alguém vencer.

- **Fase 1:** três golpes lentos de montante, bloqueio e investida.
- **Fase 2, com metade da vida:** ganha o Tremor e emenda investidas. Há uma pausa clara depois de cada sequência.

Vencê-lo entrega a Juramento e mostra a tela final com tempo, mortes e espadas encontradas. Depois disso, o jogador pode continuar explorando.

## 8. Telas

- Título: continuar, novo jogo e sair. Há um único jogo salvo, e começar outro pede confirmação.
- Escolha de classe, com o efeito explicado.
- Jogo, com vida, fôlego, cargas, bônus da classe, espadas equipadas e nível.
- Inventário: coleção, duas espadas equipadas, técnica, memórias e pontos.
- Pausa: continuar, volume, tremor de tela ligado ou desligado e sair.

Textos em português, com fonte pixelada própria que inclua os acentos **(proposta)**.

## 9. Arte e som

- Pixel art original, com uma paleta única de até 32 cores, em arquivos PNG.
- Uma ferramenta do projeto cria as imagens iniciais. Ela só grava arquivos **que não existem**, para nunca apagar uma arte redesenhada por você.
- Efeitos sonoros simples gerados pelo projeto: corte, acerto, bloqueio, esquiva, dano, nível e espada encontrada **(proposta)**.

## 10. Formas de construir consideradas

| Opção | Vantagem | Desvantagem |
|---|---|---|
| **Macroquad (escolhida por você)** | Compila rápido, simples para 2D | Colisão, animação e menus feitos por nós |
| Bevy | Organiza melhor jogos enormes | Compila devagar e muda entre versões |
| Godot com Rust | Editor visual de mapas | Duas ferramentas, e parte do jogo fora do Rust |

O Macroquad venceu porque o combate depende de muitos ajustes e testes rápidos.

## 11. Construção

- **Duas partes separadas:** `core` tem todas as regras, sem depender do Macroquad. `game` cuida de tela, som e controles.
- O `core` avança em passos fixos de 1/60 s e recebe os comandos do jogador como dados. Assim, o combate pode ser testado sem abrir janela.
- Classes, espadas, inimigos e mapa ficam em arquivos de dados (RON e texto), fáceis de ajustar sem mexer no código. Os números deste documento são o ponto de partida.
- Bibliotecas: `macroquad` 0.4, `gilrs` 0.11 para controle, `serde` e `ron` 0.12.
- **Quando salva:** ao descansar, subir de nível, encontrar espada, vencer o Duelista ou Bragar e sair. Ao voltar, o jogador começa na última fogueira.
- **Jogo salvo:** arquivo com número de versão em `~/Library/Application Support/laminas-com-memoria/`. Grava em um arquivo temporário e depois substitui, para não corromper. Se estiver ilegível, o jogo avisa, guarda uma cópia e deixa começar outro.
- Alvo: macOS com Apple Silicon, a 60 quadros por segundo.

## 12. Quando está pronto

1. Dá para ir do título até vencer Bragar com cada uma das três classes.
2. As seis espadas podem ser encontradas em uma mesma partida.
3. Dominar uma espada libera a técnica com outra espada na mão.
4. Fechar e abrir mantém nível, espadas, memórias, chefe vencido e última fogueira.
5. Testes automáticos cobrem dano, fôlego, esquiva, postura, defesas, transição, classes, níveis, domínio e jogo salvo.
6. Um teste confirma que vila, baús, cemitério, pedra e arena são alcançáveis no mapa.
7. O jogo foi aberto e jogado de verdade, não apenas compilado.

## 13. Livre para quem for construir

Posição exata de árvores e casas, desenho de cada quadro, textos das memórias, duração das animações não citadas, organização dos arquivos dentro de cada parte e ajuste fino dos números.

## 14. Ordem sugerida

1. Personagem andando em uma arena, com a katana e um slime
2. Três tipos de espada, defesa, postura e troca
3. Classes, níveis e memórias
4. Mapa completo, inimigos e fogueiras
5. Mestre Bragar, telas, som e jogo salvo
6. Controle, ajustes e uma partida completa

O jogo abre e pode ser jogado ao fim de cada etapa.
