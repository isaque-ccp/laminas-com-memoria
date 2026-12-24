# Status das espadas e coleta manual (etapa 1 do loot novo)

Aprovado em 23/12/2026. Escrito em 23/12/2026.

Os itens marcados com **(proposta)** são escolhas de quem desenhou, não pedidos do usuário.

## Por quê

O usuário quer um loot melhor: cada espada que cai é diferente, a raridade decide até onde ela pode chegar
e só as míticas e celestiais alcançam o topo. Ele também quer decidir o que pega, e quer que uma peça
épica ou melhor seja notada no instante em que cai. Mais adiante, vai planejar status mais complexos.

## Etapas

1. **Esta entrega:** a base das peças, as espadas, a coleta, a aura, o som e o fim da fusão.
2. **Depois:** armadura (capacete, luva, cinto e bota), anel e amuleto com status, e um menu novo para
   equipá-los. O rumo está no fim deste documento, e a etapa terá o seu próprio desenho.

## Objetivos

- Toda espada tem status sorteados, com tier limitado pela raridade.
- Míticas e celestiais têm, além disso, um efeito especial.
- O jogador vê a peça no chão, compara e escolhe: pegar, reciclar ou deixar.
- Aura e som próprios no chão, da épica para cima.
- Os saves atuais continuam valendo.
- Um status novo entra depois sem mudar as espadas já encontradas.

## Fora desta entrega

- Armadura, anel, menu de equipamento e status em amuletos: etapa 2. Até lá, os amuletos continuam como
  contadores por grau, com três em uso.
- O sistema de status mais complexo, que será planejado depois.
- Sortear de novo os status de uma espada.
- Armas, chefes ou mapas novos.

## O que não pode acontecer

- Não dar para saber qual de duas espadas é melhor.
- Os chefes ficarem fáceis por causa da soma de raridade e status.
- Perder uma espada, o domínio ou a arma em uso ao abrir um save antigo.
- Perder a recompensa de um chefe ou guarda porque o jogo fechou.

## Caminhos considerados

1. **Cada espada é uma peça com a lista de status gravada. Escolhido pelo usuário.** Mais trabalho agora,
   mas aceita status novos sem mexer nas peças antigas.
2. Gravar só um número de sorteio: save menor, mas mudar as tabelas mudaria espadas já guardadas.
3. Peça própria só da épica para cima: menos trabalho, mas as comuns e raras não teriam status.

Este desenho substitui, no "Loot por área", a decisão de não ter números sorteados e a de juntar três iguais.

## A peça

Cada espada guardada tem: um número próprio, a arma (`SwordId`), o grau, a lista de status (tipo, tier e
valor), o efeito, se houver, e a marca de favorita.

- O domínio, a técnica e a memória continuam sendo da arma, não da peça. Reciclar uma peça não os apaga.
- O formato da peça não supõe que ela seja uma espada: status, grau, efeito, favorita, coleta, ficha e
  gravação servem para qualquer equipamento. É o que a etapa 2 vai usar, sem refazer esta base.
- Cada mão aponta para uma peça. As duas mãos não podem ter a mesma arma, como hoje.
- Vale a peça que está na mão, e não mais a de maior grau. Uma peça nova só vai sozinha para a mão se for a
  primeira daquela arma e houver mão livre, como hoje.
- O jogo lembra a última peça usada de cada arma. Ao equipar a arma pela tela das armas, volta essa peça. Se
  ela foi reciclada, vale a de maior grau. A lembrança é gravada no save. **(proposta)**
- O sorteio acontece quando a peça cai, depois de a Fortuna decidir o grau. A peça do chão já é a final.

## Status

Sete tipos. Os números ficam em `data/loot.ron`. **(proposta: tipos e valores)**

| Status | O que faz | I | II | III | IV | V |
|---|---|---|---|---|---|---|
| Fio | Mais dano | 2–3% | 4–5% | 6–8% | 9–11% | 12–15% |
| Precisão | Chance de crítico em qualquer golpe da espada | 1% | 2% | 3–4% | 5–6% | 7–9% |
| Peso | Mais dano na postura | 4–6% | 7–10% | 11–15% | 16–21% | 22–28% |
| Ritmo | O fôlego volta mais rápido | 3–5% | 6–9% | 10–14% | 15–20% | 21–28% |
| Guarda | Menos dano recebido | 1% | 2% | 3–4% | 5–6% | 7–8% |
| Sede | Vida por inimigo derrotado | 1 | 2 | 3 | 4–5 | 6–7 |
| Leveza | A esquiva gasta menos fôlego | 2–3% | 4–5% | 6–8% | 9–11% | 12–15% |

- Uma peça nunca repete o tipo de status.
- Os valores são inteiros, sorteados por igual dentro da faixa do tier.
- Só contam os status da espada ativa. Por isso nenhum deles mexe na vida ou no fôlego máximos: trocar de
  arma não pode tirar nem dar vida.
- Fio, Peso, Guarda, Sede e Leveza somam com os amuletos e bônus que já fazem o mesmo.
- O crítico é o que o jogo já tem, com dano em dobro. Um golpe que já seria crítico não dobra de novo.

## Raridade

| Grau | Dano base hoje | Dano base novo | Status | Chance de cada tier (I/II/III/IV/V) |
|---|---:|---:|---:|---|
| Comum | 0% | 0% | 1 | 100/0/0/0/0 |
| Incomum | 5% | 3% | 2 | 60/40/0/0/0 |
| Rara | 12% | 6% | 2 | 30/45/25/0/0 |
| Épica | 20% | 10% | 3 | 10/45/45/0/0 |
| Lendária | 30% | 15% | 3 | 0/25/45/30/0 |
| Mítica | 42% | 20% | 4 + efeito | 0/0/35/45/20 |
| Celestial | 55% | 25% | 4 + efeito | 0/0/15/50/35, com pelo menos um V |

O número de status e o tier máximo foram mostrados ao usuário. As chances e o dano base novo são **(proposta)**.
Com o melhor sorteio, uma celestial causa por volta de +57% de dano (1,25 × 1,15 × 1,09), perto dos +55%
de hoje. Se nenhum status de uma celestial sair no tier V, um deles, ao acaso, sobe para V.

## Efeitos das míticas e celestiais

Cada peça tem um, sorteado entre seis. São iguais nos dois graus e usam desenhos e sons que já existem.
**(proposta)**

| Efeito | O que faz |
|---|---|
| Corte Fantasma | A esquiva perfeita solta um corte em volta, com 80% do dano de um golpe leve |
| Eco | A cada cinco golpes leves que acertam, o quinto se repete com metade do dano |
| Ruína | Quebrar a postura de um inimigo fere os outros em volta, com o dano de um golpe leve |
| Colheita | Derrotar um inimigo dá 10% a mais de dano por 4 segundos |
| Último Fio | Com menos de 30% da vida, 10% a mais de dano |
| Bastião | Aparar ou bloquear um golpe dá 40% a mais de dano no próximo acerto, em até 4 segundos |

- Um efeito nunca aciona outro nem a si mesmo.
- Com o melhor equipamento possível e Colheita ou Último Fio ativos, o dano contínuo fica no máximo 10% acima
  do melhor de hoje. Bastião vale para um acerto só e fica fora dessa conta. Um teste garante o limite.
- Os bônus de Colheita e Bastião não acumulam: acionar de novo só reinicia o tempo. Trocar de arma os encerra.

## Coleta

Armas e amuletos não voam mais até o jogador. As gotas de vida continuam automáticas.

```
        Agulha  /  Épica
   Fio          +7%    ▲ 3%
   Precisão     +3%    ▲ 3%
   Ritmo         —     ▼ 6%
   E  pegar      segure E  reciclar
```

- A ficha aparece para a peça mais próxima, a até 24 pixels. A luta não pausa.
- A comparação é com a peça equipada da mesma arma. Se não houver, é com a arma ativa, e a ficha diz qual.
  Mostra também o efeito e a diferença de dano por segundo, que junta a força da arma, a velocidade do golpe
  leve, o grau e o Fio. Assim, armas de tipos e reinos diferentes se comparam direito. Para um amuleto, compara com o melhor daquele tipo.
- Um toque em E pega, ao soltar. Segurar por meio segundo recicla e rende o valor do grau em fragmentos;
  uma barra mostra o tempo. No controle, o botão é B. Apanhar ou se afastar cancela. **(proposta: reciclar)**
- Uma arma que o jogador ainda não descobriu não pode ser reciclada do chão.
- Se houver outra coisa para usar por perto, E vale para a mais próxima.
- Uma peça deixada fica naquele mundo até o jogo fechar, como hoje.

**Covis:** já deixam as peças no chão. Só muda a coleta.

**Guardas de castelo, Duelista e Jardineira de Espinhos:** as peças caem no chão. Como eles não voltam logo,
ou nunca mais, as peças deles que ainda estiverem no chão são gravadas no save, com lugar e posição, e reaparecem ao abrir o jogo. **(proposta)**

**Chefes:** todas as peças, inclusive a arma e o amuleto garantidos, aparecem na tela do baú, até sete.
Entram na mochila no instante da vitória, como hoje, e começam marcadas para guardar. As setas escolhem,
X (Y no controle) alterna entre guardar e reciclar, e E conclui. O que foi recusado vira fragmentos nesse
momento. Se o jogo fechar antes, tudo fica guardado. A primeira cópia de uma arma não pode ser recusada.

**Missões e arma inicial:** continuam automáticas. São comuns ou do grau que já têm, com status sorteados.

## Aura e som

- **Comum, incomum e rara:** um brilho pequeno e um som curto e discreto.
- **Épica, lendária, mítica e celestial:** aura em volta da peça durante todo o tempo no chão, e um som
  próprio ao cair, mais forte a cada grau. A mítica e a celestial são as mais marcantes.
- O jogo já tem uma aura e um som para cada grau. O trabalho é tirar destaque dos três primeiros e reforçar os
  quatro últimos. A cor de cada grau não muda.
- Se várias peças caírem juntas, toca só o som do maior grau.

## Mochila e Forja

**A fusão sai do jogo por enquanto**, para armas e amuletos: regras, teclas, avisos na tela e README. O custo
extra de fusão também sai.

- **Mochila:** cada espada aparece com os seus status e a comparação com a equipada. Dá para equipar a peça
  em uma das mãos, marcar como favorita e reciclar a seleção.
- **Tela das armas:** mostra a peça em uso de cada arma. Com mais de uma, leva à mochila já filtrada nela.
- **Proteção:** peça na mão, peça favorita e última cópia de uma arma nunca são recicladas.
- **Reciclar sobras:** nas espadas, leva só comuns, incomuns e raras sem proteção. Épicas ou melhores, só à
  mão. Nos amuletos, continua como hoje. **(proposta)**
- **Melhorar peça:** a espada escolhida sobe um grau pelo preço de hoje. Mantém os status e ganha o que
  faltar: um status novo, sorteado com as chances do novo grau, o efeito ao virar mítica e, ao virar
  celestial, um status no tier V se ainda não tiver. **(proposta)**
- **Criar cópia:** custa 5 fragmentos e dá uma comum com status sorteado.

## Saves

- O formato passa para a versão 4. O jogo lê da 1 à 4.
- Antes de gravar por cima de um save antigo, guarda uma cópia do arquivo original ao lado.
- Cada cópia antiga vira uma peça do mesmo grau, com status sorteados. A arma equipada vira a peça de maior
  grau daquela arma. Se a arma era favorita, todas as peças dela ficam favoritas.
- Para saves com milhares de cópias, viram peças as 20 melhores de cada arma, e as outras viram fragmentos pelo
  valor do grau. A peça equipada está sempre entre as 20. O jogo avisa quantas foram. **(proposta)**
- Abrir o mesmo save antigo duas vezes dá as mesmas peças.
- Um save com status, tier ou valor impossível para o grau, ou com número de peça repetido, é recusado como os
  outros valores impossíveis. Mudar as faixas depois não pode invalidar peças antigas: a verificação usa
  limites fixos e largos, e não a tabela atual.

## Como saber que ficou pronto

- Em milhares de sorteios por grau, nenhum status passa do tier permitido nem se repete, e toda celestial
  tem um V.
- Passar por cima de uma peça não a pega. Tocar pega uma vez, e segurar recicla uma vez.
- Cada efeito funciona, e nenhum aciona outro.
- Fechar o jogo na cena da queda ou na tela do baú não perde nem duplica recompensa.
- Saves das versões 1, 2 e 3 abrem com o mesmo nível, domínio, armas nas mãos e amuletos.
- O teste de equilíbrio entre reinos continua passando, e o robô termina a partida com cada classe.
- As telas novas são fotografadas pelos roteiros, e nenhum texto sai da área.
- O README descreve o sistema novo, sem fusão.

## A cargo de quem constrói

A estrutura do código, o aspecto final das auras, os sons, o arranjo das telas em 320×180 e os ajustes finos
dos números para o teste de equilíbrio, sem mudar o tier máximo nem o número de status de cada grau.

## Como o trabalho será feito

O Opus 5.6 orquestra, com agentes da Anthropic. O Antigravity volta quando houver cota. A OpenAI fica de fora por
enquanto, a pedido do usuário. O plano divide as tarefas depois da aprovação.
Commits e PRs não creditam o Claude.

## Rumo da etapa 2

Pedido pelo usuário: capacete, bota, cinto, luva, anel e amuleto no loot, e um menu para colocar tudo.
O resto é **(proposta)**, a fechar no desenho da etapa 2:

- Um espaço para cada: capacete, luva, cinto, bota, anel e amuleto, além das duas espadas.
- Mesmas regras de grau, tier, coleta, aura, som, reciclagem e melhoria. Efeito especial só na espada, no
  anel e no amuleto.
- Os nove amuletos atuais continuam e ganham status, mas só um fica em uso. Os outros ficam na mochila.
- Os conjuntos de Forja, Sangue e Veneno passam a contar armadura, anel e amuleto, com 2 e 4 peças.
- O menu mostra os oito espaços em volta do personagem, as peças que cabem no espaço escolhido, a comparação
  com a peça em uso e a soma dos status. Substitui a página de amuletos de hoje.
- A armadura não aparece no corpo do personagem, só como ícone.
- O total dos status tem um teto, para os chefes continuarem difíceis.
