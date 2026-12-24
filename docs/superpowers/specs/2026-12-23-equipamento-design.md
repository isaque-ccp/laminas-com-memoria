# Armadura, anel, amuleto e o menu de equipamento (etapa 2 do loot novo)

Aprovado em 23/12/2026, com uma mudança: o usuário mandou apagar os saves, então não há conversão. Continua o desenho "Status das espadas e coleta manual".

O que está marcado com **(proposta)** é escolha de quem desenhou, não pedido do usuário.

## Por quê

O usuário quer que armadura, anel e amuleto também façam parte do loot, e que exista um menu para equipar tudo.
Hoje só há espadas com status e três amuletos sem status, e não há onde vestir mais nada.

## Objetivos

- Capacete, luva, cinto, bota, anel e amuleto caem, têm raridade e status e podem ser vestidos.
- Um menu mostra o personagem com tudo o que usa, compara e troca as peças.
- Montar um conjunto de um reino vira um objetivo.

## Fora desta entrega

- Peitoral: a armadura tem quatro peças, como o usuário pediu.
- Desenhar a armadura no corpo do personagem. Ela aparece como ícone. **(proposta)**
- O sistema de status mais complexo, que será planejado depois.
- Mudar vida ou dano dos chefes, armas novas, mapas novos e a volta da fusão.

## O que não pode acontecer

- Os chefes ficarem fáceis pela soma de seis peças a mais.
- A tela virar uma confusão de efeitos especiais.
- Perder uma peça, ou a vida e o fôlego atuais, ao trocar de peça ou fechar o jogo.
- O chão e a mochila se encherem tanto que olhar o loot canse.

## Caminhos considerados

1. **Um espaço de amuleto e um de anel, com conjuntos no equipamento todo. Escolhido pelo usuário.** Montar um
   conjunto vira um objetivo, mas dois dos três amuletos em uso vão para a mochila.
2. Manter os três amuletos e somar o resto: ninguém perde nada, mas são dez espaços e poder demais.

## Os espaços

Oito: duas espadas (como hoje), capacete, luva, cinto, bota, anel e amuleto. Uma peça de cada espaço por vez.
Vestir a primeira peça de um espaço vazio é automático, como já acontece com espadas e amuletos. A exceção é o baú do
chefe: as peças entram na mochila na vitória, e só as que o jogador guardar preenchem espaços vazios, quando ele
conclui a tela. Se o jogo fechar antes, elas ficam na mochila.

As espadas podem ser trocadas, mas não tiradas: sempre há uma na mão. Os outros espaços podem ficar vazios.

## As peças

Todas são `Gear`, como as espadas: grau, status, tier, favorita, aura, som, coleta com E, reciclagem e melhoria.
Número de status, tier máximo e chances por grau são os mesmos.

Cada peça tem ainda um **poder fixo**, que depende do espaço e cresce com o grau. **(proposta)**

| Espaço | Poder fixo | Comum | Incomum | Rara | Épica | Lendária | Mítica | Celestial |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| Capacete | Vida | 8 | 12 | 17 | 23 | 30 | 38 | 46 |
| Luva | Dano | 1% | 1,5% | 2% | 3% | 4% | 5% | 6% |
| Cinto | Fôlego | 6 | 9 | 12 | 16 | 20 | 25 | 30 |
| Bota | Esquiva mais barata | 1% | 2% | 2% | 3% | 4% | 5% | 6% |
| Anel | Chance de crítico | 1% | 1% | 1% | 2% | 2% | 3% | 3% |
| Amuleto | O de hoje, conforme o tipo | – | – | – | – | – | – | – |

Vinte peças novas. O reino define o conjunto e a aparência, e não a força. **(proposta: nomes)**

| | Andarilho (Floresta) | Forja | Sangue | Veneno |
|---|---|---|---|---|
| Capacete | Chapéu de Palha | Elmo do Guarda | Capuz do Acólito | Capuz de Escamas |
| Luva | Luvas Gastas | Manoplas de Brasa | Luvas da Podadora | Luvas da Boticária |
| Cinto | Corda Trançada | Cinto do Fole | Faixa Rubra | Cinto de Frascos |
| Bota | Sandálias | Botas de Ferro | Sapatos do Palácio | Botas do Brejo |
| Anel | Anel de Corda | Anel de Brasa | Anel de Rubi | Anel da Serpente |

## Status

Aos sete das espadas somam-se quatro: **Vida** (vida máxima), **Fôlego** (fôlego máximo), **Cura** (toda cura rende
mais) e **Sorte** (mais chance de loot). As espadas continuam só com os sete.

Fora das espadas os valores são menores, porque são seis peças. **(proposta)**

| Status | I | II | III | IV | V | Onde sai |
|---|---|---|---|---|---|---|
| Fio | 1% | 1% | 2% | 2% | 3% | Luva, anel |
| Precisão | 1% | 1% | 1% | 2% | 2% | Anel, amuleto |
| Peso | 1–2% | 2–3% | 4% | 5–6% | 7–8% | Luva, anel |
| Ritmo | 1% | 2% | 3% | 4–5% | 6–7% | Luva, cinto, bota |
| Guarda | 1% | 1% | 2% | 2% | 3% | Capacete, cinto, amuleto |
| Sede | 1 | 2 | 3 | 4 | 5 | Capacete, luva, anel |
| Leveza | 1% | 1% | 2% | 3% | 4% | Bota, amuleto |
| Vida | 2–3 | 4–5 | 6–7 | 8–10 | 11–14 | Capacete, cinto, bota, amuleto |
| Fôlego | 2 | 3–4 | 5–6 | 7–8 | 9–11 | Luva, cinto, bota, amuleto |
| Cura | 2–3% | 4–5% | 6–8% | 9–11% | 12–15% | Capacete, cinto, amuleto |
| Sorte | 3–4% | 5–6% | 7–9% | 10–12% | 13–16% | Capacete, bota, anel, amuleto |

- O dano da luva e o Fio se somam aos outros bônus de dano, e não se multiplicam entre si.
- Os status de tudo o que está vestido valem sempre, somados aos da espada ativa e aos bônus dos chefes.
- Vestir não cura: ao mudar de peça no menu, ou ao pegar a primeira peça de um espaço vazio, só os máximos de vida e
  fôlego sobem. Os valores atuais ficam como estão, e só descem se passarem do novo máximo. Um golpe que já saiu não muda.
- Não há mais de um efeito por espaço nem status repetido na mesma peça.

## Efeitos especiais

Só em míticas e celestiais, e só na espada, no anel e no amuleto: no máximo três ao mesmo tempo. **(proposta)**

| Peça | Efeito | O que faz |
|---|---|---|
| Anel | Gota Rubra | Um crítico cura 2% da vida máxima, no máximo uma vez a cada 3 segundos |
| Anel | Troca Afiada | O golpe de troca de espada causa 50% a mais |
| Anel | Fôlego de Aço | Aparar ou bloquear devolve 20 de fôlego, no máximo uma vez a cada 3 segundos |
| Amuleto | Segunda Chance | Um golpe que derrubaria deixa você com 1 de vida, uma vez por descanso |
| Amuleto | Passo Vivo | A esquiva perfeita cura 3% da vida máxima, no máximo uma vez a cada 3 segundos |
| Amuleto | Casca Grossa | Depois de levar um golpe, o próximo em até 3 segundos tira 30% menos |

Um efeito não aciona outro. A Segunda Chance volta ao descansar em uma fogueira ou ao acordar depois de cair.

## Conjuntos

Contam as seis peças que não são espadas. O Andarilho não tem conjunto.

| Conjunto | Com 2 | Com 4 |
|---|---|---|
| Forja | 4% menos dano recebido | Aparar solta brasas em volta |
| Sangue | 3% mais dano | Muito mais gotas de vida, e quebrar a postura de um chefe solta uma |
| Veneno | 8 de fôlego | O pesado envenena |

São os bônus de hoje, que pediam 2 e 3 amuletos, mais a gota nos chefes: eles não deixam gotas, e o conjunto do Sangue
não servia para nada contra eles. Com seis espaços, dá para ter um conjunto de 4 e outro de 2.

## Amuletos

Os nove tipos continuam, com o mesmo poder por grau, e cada amuleto vira uma peça com status. Vale o que está vestido,
e não mais o melhor do tipo. Só um por vez. A Moeda da sorte mantém o bônus de Fortuna enquanto vestida.

## De onde caem

- **Inimigos comuns:** 12% a 18% de chance de uma peça de armadura ou anel, do reino onde caem; na Floresta, do
  Andarilho. Uma em cada cinco é anel. A chance de amuleto cai pela metade, porque agora só um fica em uso. Assim, o
  total de peças no chão continua perto do de hoje. A chance de arma não muda. **(proposta)**
- **Guardas de castelo, Duelista e Jardineira:** 50% de chance, pelo menos rara, e a peça fica salva no chão.
- **Covis:** mais uma peça de armadura ou anel.
- **Chefes:** o baú garante uma peça de armadura ou anel do reino, pelo menos rara. Os extras passam de até dois para
  até um, para o baú continuar com no máximo sete peças. O resto do baú sorteia entre arma, armadura, anel e amuleto.
- A chance de loot da Sorte e da Moeda vale também para armadura e anel. A Fortuna vale para todas.

## O menu de equipamento

Substitui a página de amuletos.

```
 EQUIPAMENTO                               Fortuna 50   47 frag.
 [Capacete]            [Espada 1]  │ Manoplas de Brasa / épica
 [Luva]     personagem [Espada 2]  │ contra a sua, rara
 [Cinto]               [Anel]      │ Dano      +3%   ↑ 1%
 [Bota]                [Amuleto]   │ Fio       +2%   ↑ 2%
 Forja ●●○○  Sangue ○○○○  Veneno ● │ Ritmo      –    ↓ 3%
 Vida 230  Dano +18%  Guarda 9% ...│ E  vestir
```

- As setas andam pelos oito espaços. E abre a lista das peças que cabem ali, com a ficha comparada à peça vestida;
  E veste, X tira, Esc volta.
- Mostra a soma do que está vestido e os conjuntos, com quantas peças faltam.
- Os bônus dos chefes, que hoje ficam na página de amuletos, continuam visíveis aqui.
- As espadas têm a sua tela completa; aqui dá para trocar a peça de cada mão.
- Chega-se por Tab, onde hoje estão os amuletos. Funciona inteiro no teclado e no controle.
- A mochila ganha filtros para armadura e anel. A lista de ações de uma peça tem "Vestir" ou "Tirar".

## Mochila, Forja e reciclagem

- A primeira cópia de um tipo de amuleto não pode ser reciclada do chão, como já vale para as espadas.
- Peça vestida e favorita nunca são recicladas. A última cópia só é protegida nas espadas e nos amuletos: a armadura não
  guarda domínio.
- **Reciclar sobras** leva só comuns, incomuns e raras sem proteção, agora também dos amuletos, da armadura e dos anéis.
- **Melhorar peça** vale para tudo, pelo mesmo preço. **Criar cópia** continua só para espadas.
- No baú, só a primeira cópia de uma espada ou tipo de amuleto não pode ser recusada.

## Saves

- Versão 5, e só ela. O usuário apagou os saves antigos, então a leitura das versões 1 a 4 e a conversão saem do código.
- Um arquivo de outra versão não abre: o jogo avisa a versão e guarda uma cópia, como já faz com um save que não consegue
  ler. Nunca apaga nem grava por cima sem a cópia.
- Peças, espaços vestidos, efeitos já usados (Segunda Chance) e peças guardadas no chão são gravados e conferidos.

## Equilíbrio

- Com o melhor equipamento possível, sem efeitos, o dano contínuo fica no máximo 16% acima do melhor de hoje. A conta
  dá +15,1%. Com o efeito contínuo de uma espada, no máximo 28%. Um teste mede no código de verdade.
- A redução de dano recebido para em 50%; o melhor equipamento chega a 48%. O desconto da esquiva para em 60%, e só quem
  investe tudo nele alcança o limite.
- O robô dos testes continua terminando a partida com cada classe, agora vestindo o que acha.

## Arte e som

- Vinte ícones de 32×32 no estilo dos amuletos, gerados pelo `arte`. Cada reino se reconhece pela cor e pela forma.
- As auras e os sons de queda por grau são os que já existem.

## Como saber que ficou pronto

- Milhares de sorteios por espaço: só saem status daquele espaço, dentro do tier do grau.
- Trocar qualquer peça nunca cura nem mata, e repetir a troca não muda a vida nem o fôlego atuais.
- Cada poder, status, efeito e conjunto funciona em teste. Os limites de dano, guarda e esquiva são respeitados.
- Fechar e abrir o jogo devolve tudo igual: peças, espaços, status, efeitos e o que ficou no chão.
- Dá para vestir, comparar e tirar tudo só com o teclado e só com o controle.
- As telas novas são fotografadas, nenhum texto sai da área, e o README explica tudo.

## A cargo de quem constrói

A estrutura do código, o aspecto final dos ícones e do menu em 320×180 e o ajuste fino dos números dentro dos limites.

## Como o trabalho será feito

O Opus 5.6 orquestra agentes da Anthropic, da OpenAI e do Antigravity, com o máximo de tarefas em paralelo. Um commit
por tarefa em `arena-jogavel`, sem creditar o Claude e sem enviar ao GitHub.
