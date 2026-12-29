# Skills selecionáveis e modificadores (primeiro passo das builds)

Desenho para aprovação. **(proposta)** marca escolha de quem desenhou, e não pedido do usuário.

## Por quê

O usuário sente falta de pensar em escolhas: "tudo é estático, gosto de jogos com várias builds possíveis para um mesmo
personagem". Ele adora o Path of Exile, quer que todo mundo use tudo e pediu "um sistema de skills selecionáveis que vão
combinar com o planejamento da build", no lugar de habilidades presas às armas.

## O caminho inteiro

1. **Este desenho:** skills e modificadores, com as três classes de hoje.
2. Assassino, com kunais e adagas. A regra dele é a Abertura: acertar pelas costas, depois de esquivar ou durante o
   ataque do inimigo fortalece o próximo golpe.
3. Arqueiro, mago e monge, um de cada vez.
4. Ascendências.
5. Árvore de passivas, no lugar de Força, Vigor e Fôlego, com a aba própria de status que o usuário pediu.

O passo 1 precisa ser divertido sozinho. Nada dos passos 2 a 5 entra agora, mas nada aqui pode impedi-los.

## Objetivos

- Escolher até três skills entre as da classe, as aprendidas com armas e as de outras classes.
- Mudar o comportamento delas com modificadores, e não só os números.
- Dois personagens da mesma classe, com a mesma arma, lutarem de jeitos diferentes.

## Fora desta entrega

Classes e armas novas, ascendências, árvore, aba de status, mudança nos chefes e nas regras das três classes.

## O que não pode acontecer

- Mais skills virarem só mais dano, e os chefes ficarem fáceis.
- Uma combinação ser a melhor resposta para tudo, ou uma skill não ter nenhum modificador que preste.
- A tela esconder os avisos de ataque dos inimigos.
- Um personagem salvo não abrir, ou perder uma técnica que já usava.

## Caminhos considerados

1. **Skills da classe, mais as universais das armas, com modificadores. Escolhido pelo usuário**, junto com aprender as de
   outras classes no ferreiro. Dá identidade e mantém a liberdade.
2. Skills como loot, à moda das gemas: a sorte decidiria a build.
3. Só da classe: a memória das armas perderia a função.
4. Cada arma dominada vira um modificador: várias combinações só existiriam depois de zerar o jogo.

## Skills

**O que a arma mantém:** golpes, combos, defesa, esquiva, golpe final e o que ela guarda. Ela deixa de decidir a técnica.

**De onde vêm**
- **Da classe:** duas neste passo. O jogador escolhe uma ao criar o personagem e recebe a outra no nível 4.
- **Universais:** as oito técnicas de hoje. Dominar (nível 5) uma das armas que têm a técnica a ensina para sempre.
- **De outra classe:** na Forja das Memórias, depois de vencer Bragar, por 60 fragmentos cada. A Forja continua abrindo de
  qualquer lugar, como hoje. **(proposta: preço)**

**Espaços:** três. O primeiro desde o começo, o segundo no nível 6 e o terceiro no 14. A mesma skill não ocupa dois.
O espaço 1 é o da skill **principal**.

**Custo:** uma carga por uso, das mesmas três de hoje. Seis acertos de arma enchem uma. Skills, e tudo que elas causam,
não enchem carga. Emendar o Passo Cortante continua de graça, no mesmo botão. Não há mana nem espera.

**Dano:** um múltiplo do golpe leve da arma que **encheu a carga**: cada carga guarda a força dos seis acertos que a fizeram.
Assim, trocar para um montante só para soltar a skill não rende mais, e quem luta com uma arma só tem exatamente o dano de
hoje, com qualquer arma. Nível, Força, classe, raridade e Fio da arma na mão, bônus vestidos e crítico valem como hoje.
*(Mudou na construção: medir pelo dano por segundo quase dobrava a Investida nas armas rápidas e cortava pela metade a de
armas lentas.)*

| Skill | Origem | O que faz | Etiquetas |
|---|---|---|---|
| Roda | Ronin | Corta tudo em volta e empurra | golpe, área |
| Risco | Ronin | Lança um corte estreito que atravessa a fila | projétil |
| Badalada | Cavaleiro | Onda curta em cone, com muito dano na postura | área, postura |
| Desafio | Cavaleiro | Puxa inimigos comuns para a frente, fere e dá um impacto por uso, se acertar | golpe, área |
| Machadada | Berserker | Salto curto que cai com força em volta | golpe, área, movimento |
| Lâmina Rubra | Berserker | Gasta 6% da vida e lança um corte pesado, sem nunca matar | projétil, sangue |
| Passo Cortante, Investida | Universais | Como hoje | golpe, movimento |
| Mil Pontos | Universal | Como hoje | golpe |
| Roseira | Universal | Como hoje | golpe, defesa |
| Tremor | Universal | Como hoje | área, postura |
| Crescente, Serpente Viva | Universais | Como hoje | projétil |
| Maré Rubra | Universal | Como hoje | projétil, sangue |

As seis novas são **(proposta)**. Chefes e guardas não são puxados pelo Desafio, mas sofrem o golpe.

## Modificadores

Cada skill equipada leva um. Depois de Bragar, a principal leva dois: um de forma e um de efeito. O mesmo modificador não
pode estar em duas skills. São permanentes: trocar não gasta nada.

| Modificador | Tipo | O que faz | Preço | Aceita |
|---|---|---|---|---|
| Leque | forma | Três disparos abertos | 75% do dano, dois terços do alcance; cada inimigo só leva um por passagem | Risco, Lâmina Rubra, Crescente |
| Retorno | forma | Vai e volta para onde você estiver | 50% do dano em cada passagem, 30% menos alcance | Risco, Lâmina Rubra, Maré Rubra |
| Pavio | forma | Fica armada no chão, com contorno, e sai quando você solta um pesado ou depois de 3 segundos. Dá 30% a mais de dano | Você precisa atrair o inimigo; só uma por vez | Roda, Badalada, Desafio, Machadada |
| Brasa | efeito | Queima por 2,5 segundos, somando 40% do dano | 30% menos dano direto | todas |
| Peçonha | efeito | Envenena por 5 segundos, somando 45% do dano | 30% menos dano direto | todas |
| Sangria | efeito | Faz sangrar por 3 segundos, somando 20% do dano | Custa 5% da vida, sem nunca matar | todas |

Na Machadada com Pavio, o salto acontece e a queda deixa a marca armada. Fogo, veneno e sangue dos
modificadores são uma parte do dano da skill e não se misturam com os da arma; um uso novo soma ao que faltava. O custo de vida não interrompe, não aciona efeitos de "levar golpe" e se soma ao da
Lâmina Rubra. Os números são **(proposta)** e mudam no teste de equilíbrio.

**Como se ganham:** o primeiro vem na criação do personagem, junto com a primeira skill, entre os que ela aceita (escolha do
usuário: já montar uma build no nível 1). Os outros cinco vêm em momentos fixos, sem sorte. Em cada um o jogador **escolhe
qual** dos que faltam, então a ordem já é uma decisão de build. **(proposta: os momentos)**

| Momento | Quando |
|---|---|
| 1 | O primeiro baú de covil aberto na Floresta |
| 2 | Vencer Bragar |
| 3 | O primeiro baú de covil no Jardim Carmesim |
| 4 | Vencer Akane |
| 5 | O primeiro baú de covil no Pântano |

Assim há dois modificadores para dois espaços antes de Bragar, e o terceiro chega junto com o segundo encaixe da principal.

A escolha mostra todos os que faltam, com o que fazem e quais das suas skills os aceitam. Fechar o jogo antes de escolher
não perde o prêmio, como já vale para o presente dos chefes. Nos chefes, ela vem depois do baú e do presente.

## Botões

| | Teclado | Controle |
|---|---|---|
| Skill 1 | L | RB |
| Skill 2 | U | segurar LT + X |
| Skill 3 | O | segurar LT + Y |
| Mapa | M | clicar o analógico direito |

Com LT seguro, X e Y não dão golpe leve nem pesado. A esquiva e a defesa valem sempre, mesmo com LT. Nos menus, LT continua
como hoje. Sem carga, ou com o espaço vazio, o botão não faz nada além de um aviso curto na HUD.

## Telas

**Criação do personagem:** depois da classe, uma tela mostra as duas skills dela e, ao escolher uma, os modificadores que ela
aceita, cada um com uma frase do que muda. Dá para voltar atrás até confirmar. A arma continua vindo do ferreiro.

**Aba Skills**, no ciclo do Tab: mochila, equipamento, skills, jogo.

```
 SKILLS                      Ronin  Nv 9         troca liberada
 ┌──────────────────────────┐ ┌──────────────────────────────┐
 │ L  Risco       [Leque]   │ │ Risco            projétil    │
 │                [Brasa]   │ │ Lança um corte que atravessa │
 │ U  Mil Pontos  [Peçonha] │ │ a fila.                      │
 │ O  Abre no nível 14      │ │ Leque: três disparos, 75%    │
 ├──────────────────────────┤ │ Brasa: queima, -30% direto   │
 │ ícones das skills:       │ │                              │
 │ suas, e apagadas as que  │ │ Dano 84   cada               │
 │ faltam, com onde achar   │ │ E trocar  F modificar        │
 └──────────────────────────┘ └──────────────────────────────┘
```

- Dá para ver em qualquer lugar. **Trocar, só** na vila, perto de uma fogueira acesa ou na porta de um chefe; fora daí a tela
  diz onde.
- Modificador que não combina aparece apagado, com o motivo. Um que já está em outra skill avisa e troca de lugar ao confirmar.
- Skills e modificadores que faltam aparecem apagados, com o jeito de conseguir. Dá para planejar desde o nível 1.
- **Tela das armas:** no lugar de fixar a técnica, diz qual skill a arma ensina e quanto falta para dominar.
- **Forja:** ganha a ação de aprender skill de outra classe. Antes de Bragar, aparece fechada com o motivo.
- **HUD:** os três ícones ficam onde hoje está o nome da técnica, junto das cargas, com a letra do botão.
- **Efeitos:** os ataques do jogador nunca cobrem os avisos "!" e "!!" nem os círculos dos inimigos.

## Personagens salvos

- O save passa à versão 6 e continua abrindo os da versão 5, guardando uma cópia ao lado como já faz.
- Técnicas de armas dominadas viram skills aprendidas. O personagem também aprende as das duas armas equipadas, mesmo sem
  dominá-las, para ninguém perder o que já usava.
- O espaço 1 recebe a técnica fixada ou, sem fixada, a da arma na mão. A da outra arma vai para o espaço 2, se ele já
  estiver aberto; senão, fica aprendida, à espera.
- As skills de classe do nível dele chegam aprendidas, sem tirar nada do lugar. Abaixo do nível 4, ele escolhe qual das
  duas, como na criação.
- Ao abrir, ele escolhe o modificador inicial e os dos chefes já vencidos. Os de covil ele ganha abrindo um baú, já que os
  covis voltam a cada descanso.

## Equilíbrio

- Todas as skills dividem as mesmas cargas: mais opções, não mais usos.
- A comparação é com o melhor de hoje **já usando técnicas**, e não só batendo. Em um alvo parado e com o mesmo
  equipamento, o melhor conjunto novo fica no máximo 10% acima dele. Um teste mede no código de verdade todas as
  combinações permitidas.
- Com um modificador, nenhuma skill passa de 1,35 vez ela mesma em um alvo só; com dois, de 1,6. Se o limite de 10% apertar
  antes, os números do modificador descem. Leque e Pavio ganham em grupos e em preparação.
- As oito universais mantêm a força de hoje. Cada skill nova tem uma função e precisa chegar a 70% da melhor daquela função:
  Risco e Lâmina Rubra em fila (três inimigos em linha), Roda e Machadada em grupo (quatro em volta), Badalada e Desafio em
  postura (tempo até quebrar a de um guarda).
- O robô de testes termina o jogo com cada classe usando pelo menos quatro montagens diferentes. As lutas contra os três
  chefes duram entre 0,85 da técnica mais rápida e 1,15 da mais lenta que já existiam. *(Mudou na construção: as técnicas de
  hoje já variam de 0,55 a 1,25 entre si, então comparar com uma só não dizia nada.)*

## Prova de variedade

Estas seis montagens precisam existir e jogar de jeitos diferentes:

| Classe | Montagem | Como joga |
|---|---|---|
| Ronin | Risco + Leque + Brasa, Vento Raso | Escopeta de fogo, colado no inimigo |
| Ronin | Risco + Retorno + Peçonha, Lua Partida | De longe, anda para a volta cruzar o grupo |
| Ronin | Roda + Pavio + Sangria, Agulha | Arma o círculo, atrai e detona |
| Cavaleiro | Desafio + Pavio, Badalada + Brasa, Juramento | Junta todos na marca e quebra a postura |
| Berserker | Lâmina Rubra + Sangria, Última Gota | Vive na borda da morte e se cura batendo |
| Berserker | Machadada + Pavio, Risco aprendido no ferreiro, Quebra-Muro | Salta, deixa a marca e finaliza de longe |

## Como saber que ficou pronto

- Cada skill e cada par permitido de skill e modificador tem um teste do que faz.
- Um save da versão 5 abre com a mesma técnica no mesmo botão.
- Tudo se escolhe, troca e usa só com teclado e só com controle.
- As telas novas são fotografadas, nenhum texto sai da área, e o README explica tudo.
- O usuário joga e diz se é divertido. Só então vem o Assassino.

## A cargo de quem constrói

A estrutura do código, os ícones (14 de skill e 6 de modificador, gerados pelo `arte`), os efeitos na tela, os números de cada
skill nova dentro dos limites acima e o raio de "perto da fogueira". Conteúdo novo deve entrar por dados e etiquetas, para as
próximas classes não refazerem o sistema.

## Como o trabalho será feito

Agentes da Anthropic, da OpenAI e do Antigravity em paralelo, com um commit por tarefa em `arena-jogavel` e sem push até o
usuário pedir.
