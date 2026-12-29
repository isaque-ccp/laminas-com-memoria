# Jardim Carmesim: a área de sangue

Data: 23/12/2026. Situação: aprovado em 23/12/2026. As quatro etapas estão prontas.

Itens marcados com **(proposta)** são escolhas minhas, ainda não confirmadas por você.

## 1. Intenção

Uma região nova, com tema de sangue e uma hemomante como chefe. Ela é o primeiro passo para o jogo
crescer aos poucos: mais áreas e mais chefes virão depois.

**Você decidiu:** tema de sangue, chefe hemomante, crescimento em etapas e nenhum final novo por
enquanto. Akane é um dos chefes, não o fim do jogo.

## 2. Objetivos e limites

**Objetivos**
- Uma área que pede um jeito novo de lutar: cuidar do sangue que fica no chão.
- Uma chefe que não pareça uma repetição do Bragar.
- Deixar o jogo pronto para receber outros chefes sem refazer a arena a cada vez.
- O jogo abre e pode ser jogado ao fim de cada etapa.

**Fora desta área**
- Tela final, créditos ou história de encerramento
- Trocar de engine
- Outras áreas e outros chefes
- Nível máximo acima de 10
- Pintar o chão só perto do jogador. Fica para quando o mundo for bem maior

**O que seria um fracasso, mesmo funcionando**
- Não enxergar os ataques porque tudo é vermelho.
- A chefe se curar sem parar, e a luta virar espera.
- A Última Gota ser simplesmente a melhor espada.

## 3. Formas de construir consideradas

| Opção | Vantagem | Desvantagem |
|---|---|---|
| **Crescer o mapa atual para leste (escolhida)** | Mundo contínuo, sem carregamento. Nada muda de lugar | O chão pintado na memória sobe de uns 80 para uns 104 MB |
| Um mapa separado, com entrada por portal | O mundo pode crescer sem limite | Exige carregar mapas, guardar em qual se está e refazer cenário e fogueiras |
| Trocar para Bevy ou Godot | Mais ferramentas prontas | Refazer tela, menus, luz, som e controles antes de ganhar algo |

O Macroquad continua. Com um mundo 64 vezes maior, as regras gastaram 0,2 ms dos 16,6 ms de cada
quadro, medidas sem a tela e com o jogador parado.

## 4. O lugar

- O mapa passa de 160×120 para 208×120 blocos. A área ocupa a parte norte das colunas novas, ao lado
  das ruínas. O resto das colunas novas é mata fechada e água.
- **Entrada (proposta):** um portal selado na borda leste das ruínas, na faixa de grama ao sul da
  última construção. Ele abre quando Bragar cai, e continua aberto. Em um jogo salvo em que Bragar já
  caiu, abre ao carregar.
- Ao tocar no portal fechado, um texto curto diz que ele espera a queda de Bragar.
- Uma fogueira logo depois do portal, a quarta do jogo.
- **Visual:** árvores de tronco branco e folhas vermelhas, lagos de sangue, névoa rosada e pétalas
  escuras. A luz é fria e pálida, para que o vermelho fique no cenário e não cubra a tela.
- **Leitura:** todo perigo no chão tem contorno claro. O "!" e o "!!" continuam iguais.

```
   ruínas            │ JARDIM CARMESIM
                     │  ┌───────────────┐
  ┌───────────┐      │  │ arena: Akane  │
  │ Bragar    │      │  └──────┬────────┘
  └────┬──────┘      │   árvores brancas
       │             │  lago ~~    ~~ lago
       │             │   inimigos
  ─────┴──────── portal ── ♨ fogueira
```

## 5. As poças

- Todo inimigo que cai no Jardim deixa uma poça por 12 s. Fora do Jardim, nada muda.
- Um golpe de espada que alcance a poça a desfaz. Não gasta nada além do próprio golpe.
- Pisar em uma poça não machuca.
- Descansar, morrer ou sair limpa todas.

## 6. Inimigos novos (números iniciais)

| Inimigo | Vida / dano / postura / experiência | Comportamento | Ataque especial |
|---|---|---|---|
| Sanguessuga | 110 / 20 / 50 / 60 | Dá o bote. Se acertar, recupera metade do dano causado | Bebe uma poça próxima por 1 s e cura 25% da vida |
| Acólito | 140 / 24 / 70 / 75 | Mantém distância e atira uma lança de sangue | Três lanças em leque |

- As lanças seguem a regra do corte do Duelista: aparar ou contra-atacar devolve, e o muro segura.
- Acertar a Sanguessuga enquanto bebe interrompe a cura.
- Continua valendo o limite de dois inimigos atacando ao mesmo tempo.
- O Jardim também tem alguns esqueletos.

## 7. Akane, a Hemomante

Pálida, de quimono branco manchado, cabelo preto comprido e sem armadura. Menor e mais rápida que
Bragar. Vida 1000, dano 30, postura 220. Nível recomendado: 8 **(proposta)**.

A luta começa ao entrar na arena, e a saída fecha até alguém vencer, como na de Bragar.

| Golpe | Fase | O que faz | Como responder |
|---|---|---|---|
| Lanças | 1 e 2 | Três lanças, uma depois da outra | Aparar para devolver, ou esquivar |
| Espinhos | 1 e 2 | Círculos marcados no chão. Espinhos sobem 0,8 s depois e deixam poças | Sair do círculo |
| Mergulho | 1 e 2 | Some em uma poça e sai em outra, com um corte | Olhar qual poça borbulha |
| Beber | 1 e 2 | Para por 1,5 s e se cura com as poças | Desfazer as poças ou quebrar a postura dela |
| Lâmina | 2 | Três cortes rápidos de perto | Aparar, bloquear ou esquivar |

- **Fase 2**, com metade da vida: cria a lâmina de sangue e emenda dois golpes antes de descansar.
- **Limite da cura:** 4% da vida por poça, no máximo três poças por vez e três vezes por luta. O
  total nunca passa de 36% da vida dela.
- Sem poças, ela não bebe nem mergulha: escolhe outro golpe.
- Há uma pausa clara depois de cada sequência.
- **Véu de sangue (mudança da etapa 3):** golpes leves não passam enquanto ela se prepara. Passam nas
  pausas, durante os golpes dela e enquanto bebe. Sem o véu, repetir o ataque leve vencia sempre.
- Vencê-la dá a Última Gota e 300 de experiência. **(proposta)**
- Se o jogador cair, a arena abre e ela volta inteira.

**Ao vencer:** ela entrega a espada, a saída abre e aparece um aviso curto. O jogo salva e continua,
**sem tela final**. A tela que já existe ao vencer Bragar fica como está; ao fechá-la, um aviso diz
que o portal a leste se abriu.

## 8. Última Gota, a sétima espada (proposta)

Katana de Akane. Base 10, golpe leve em 0,32 s, postura 8 e alcance 24.

- **O que guarda, as gotas:** o pesado gasta 8% da vida máxima e bate com força 2,6 em vez de 1,8. A
  vida gasta fica marcada na barra por 5 s, e cada golpe leve que acertar devolve um terço dela.
- O custo nunca mata. Sem vida suficiente, o pesado sai com a força comum.
- O golpe final não gasta vida.
- **Técnica, Maré Rubra:** uma onda larga à frente, com força 1,4. Devolve 20% do dano causado, até
  15% da vida máxima por uso. Dominada, funciona com qualquer espada.
- Entra no teste que compara o dano das espadas. Só pode ficar acima das outras enquanto há vida em
  risco.
- Tem memória e segredo, como as outras. O inventário passa a mostrar sete.
- **Escolhas feitas na construção (proposta):** gastar vida de novo soma ao que ainda falta buscar, o
  golpe final devolve tudo de uma vez, e sem vida suficiente o pesado sai comum, sem gastar nada.
- **Você pediu, em 23/12/2026,** que a espada desse vida de verdade, sem exagero. As três gotas agora
  trazem 12%: os 8% gastos e um lucro de 4%, que não se acumula com vários pesados seguidos.

## 9. Construção

- As regras continuam separadas da tela. Os números ficam nos arquivos de `data/`.
- Arena, portão, trava e queda deixam de citar só Bragar: cada chefe tem a sua arena, os seus golpes
  e a sua recompensa. A luta de Bragar não muda.
- O jogo salvo mantém a versão atual. O que é novo vale "ainda não aconteceu" nos salvamentos
  antigos, que continuam abrindo.
- A ferramenta de arte cria só as imagens que não existem, como hoje.

## 10. Etapas

1. **O lugar:** mapa maior, portal, fogueira e visual, com os inimigos atuais.
2. **O perigo:** poças, Sanguessuga e Acólito.
3. **A chefe:** suporte a vários chefes, arena e Akane. Até a etapa 4, vencê-la só abre a saída.
4. **A recompensa:** Última Gota, Maré Rubra e os textos. Quem já tiver vencido Akane na etapa 3
   recebe a espada ao abrir o jogo salvo.

Cada etapa tem o seu plano, e você joga antes de eu começar a próxima.

## 11. Quando está pronto

1. O portal está fechado antes de Bragar cair e aberto depois, inclusive em um salvamento antigo.
2. Um teste confirma que a fogueira e a arena novas são alcançáveis com o portal aberto e não são
   com ele fechado.
3. O robô vence Bragar e depois Akane com as três classes.
4. Vencer Akane não abre a tela final.
5. Os testes de hoje continuam passando.
6. As fotos do Jardim foram conferidas, e os ataques se destacam do chão vermelho.
7. O jogo continua a 60 quadros por segundo e foi jogado de verdade.

## 12. Livre para quem for construir

Desenho exato do mapa, posição dos inimigos, quadros de animação, sons, textos e ajuste fino dos
números.

## Caminhos

Você pediu, em 23/12/2026, caminhos mais interessantes e mais visíveis.

- Uma trilha de terra e pedras liga o começo a todos os lugares importantes, sem interrupção. O teste
  `a_path_on_the_ground_leads_to_every_important_place` confere isso no mapa.
- Lanternas marcam as estradas, toriis marcam as passagens e oito placas explicam as encruzilhadas.
- Três desvios terminam em um santuário, e a primeira prece em cada um dá 1 ponto. **(proposta)**

## Caça, amuletos e a Akane mais difícil

Você pediu, em 23/12/2026, áreas maiores para farmar, um chefe mais difícil e um sistema de loot. Os
números e os detalhes abaixo são **propostas** minhas, e valem no lugar dos números da seção 7.

- **O chefe** foi entendido como Akane. Bragar não mudou.
- **Áreas:** Campina dos Uivos (sudeste, aberta desde o começo) e Bosque Rubro (ao sul do Jardim,
  depois do portal). Cada uma tem fogueira e placa. O mapa continua com 208×120 blocos: as duas ocupam
  mata que antes era fechada. Agora são dez placas.
- **Nível máximo:** 20, antes 10.
- **Amuletos:** seis tipos, três raridades, três em uso. Três iguais viram um da raridade seguinte.
  Os números ficam em `data/loot.ron`.
- **Akane:** 1500 de vida, 36 de dano e 270 de postura (antes 1000, 30 e 220). Avisos e descansos mais
  curtos, lanças em leque e uma terceira fase, com 30% da vida, que traz a chuva carmesim.
- **Revanche:** depois da primeira vitória, ela pode ser chamada de novo na clareira. Dá experiência e
  amuleto, sem outra espada.
- **Medida:** o robô atento vence de 9 a 15 de 20 lutas no nível 8 e de 16 a 18 no nível 12. Quem só
  ataca vence no máximo 4 de 20.
