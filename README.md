# 記憶の刃

RPG de ação em pixel art, feito em Rust com Macroquad. Você atravessa portais para cinco mundos, sobe de nível, monta o caminho em uma árvore de 215 casas (constelação planar com 7 portões de classe, ramos de categorias de skills, 12 pilares e 14 ascendências), e coleciona 22 armas em sete raridades com 30 status sorteados e criação por orbes. Cada arma guarda a memória do antigo dono: ao dominá-la, você aprende a skill dele e pode usá-la com qualquer lâmina. Skills, categorias, modificadores, orbes, árvore e ascendência montam a sua build.

## Abrir

Precisa do Rust instalado. Nesta pasta:

```bash
cargo run --release
```

## As classes

Você escolhe uma ao começar. Toda classe usa toda arma e pode aprender toda skill; o que muda é a regra dela, a vida e as duas skills com que nasce.

| Classe | Vida | Portão na árvore | A regra, com qualquer arma | O ferreiro oferece |
|---|---:|---|---|---|
| Ronin | 100 | Crítico | Cada acerto seguido dá 4% de dano, até 40%. Levar um golpe ou descansar zera | Vento Raso, Quebra-Muro, Agulha |
| Cavaleiro | 125 | Defesa | Cada defesa certa guarda um impacto, até 3. O pesado gasta todos: 35% de dano a mais cada | Vento Raso, Quebra-Muro, Agulha |
| Berserker | 110 | Fúria | Quanto menos vida, mais dano, até 60% a mais | Vento Raso, Quebra-Muro, Agulha |
| Assassino | 90 | Sombra | Acertar pelas costas, logo depois de esquivar ou no aviso do ataque prepara o próximo golpe ou skill: 35% a mais | Duas Irmãs, Agulha, Vento Raso |
| Arqueiro | 95 | Caça | Quanto mais longe o alvo, mais dano, até 30% a mais | Fim de Tarde, Agulha, Vento Raso |
| Mago | 85 | Fogo | Usar uma skill diferente da última, em até 20 segundos, a deixa 30% mais forte. Já nasce com as duas da classe e dois espaços | Vela de Osso, Vento Raso, Quebra-Muro |
| Monge | 105 | Fluxo | Variar os golpes (leve, pesado, combo, contra-ataque, skill) junta Ki. Com 5, a próxima skill sai sem gastar mana. Levar um golpe tira 2 | Mãos Vazias, Caminho Longo, Quebra-Muro |

A arma da classe vem primeiro na lista do ferreiro, e as outras duas ficam nos baús da Mata Fechada e da Campina dos Uivos. O estado da regra aparece ao lado do nível, na tela do jogo.

## Os mundos

A praça ao norte da vila tem quatro portais, e cada mundo tem um portal de volta.

| Mundo | Nível | O que tem | Quando abre |
|---|---|---|---|
| Vila do ferreiro | – | Ferreiro, moradores e a praça dos portais | Sempre |
| Floresta | 1 a 5 | Cinco áreas sorteadas, da Beira da Mata ao mini chefe | Sempre |
| Ruínas | 6 a 10 | Quatro áreas sorteadas e a Fortaleza da Forja, de Bragar | Depois de vencer Galhada, o Cervo Antigo |
| Jardim Carmesim | 11 a 20 | Jardim, Bosque Rubro e o Palácio Carmesim, de Akane | Ao vencer Bragar |
| Pântano de Murasaki | 21 a 30 | Pântano e o Ninho de Escamas, de Murasaki | Ao vencer Akane |

Perto de um portal aparecem o nome e o nível do mundo. O portal da Floresta leva à área 1; o das Ruínas, à área 6, depois da queda de Galhada, o Cervo Antigo. Um portal fechado mostra qual chefe falta vencer. As áreas têm nível fixo: ele define a vida, o dano e a experiência dos inimigos, sem acompanhar o seu nível.

| Nível | Área | Quem aparece | O que tem |
|---:|---|---|---|
| 1 | Beira da Mata | Slimes e poucos javalis | Slime Ancião |
| 2 | Mata Fechada | Slimes, lobos, javalis | 1º baú do ferreiro |
| 3 | Campina dos Uivos (opcional) | Lobos | 2º baú e Alfa da Matilha |
| 4 | Bosque do Santuário | Lobos, slimes, javalis | Santuário |
| 5 | Coração da Floresta | Lobos, esqueletos, javalis | Galhada, o Cervo Antigo, mini chefe obrigatório |
| 6 | Ruínas de Fora | Esqueletos, arqueiros | Espada na pedra, santuário e Capitão dos Ossos |
| 7 | Cemitério (opcional) | Esqueletos, arqueiros | Duelista e Duelista Sem Nome |
| 8 | Estrada da Forja | Guardas, esqueletos, arqueiros, lanternas | Porta da Fortaleza |
| 9 | Fundição Velha (opcional) | Guardas, lanternas | Sentinela Perdida e bandos fortes |
| 10 | Fortaleza da Forja | Guardas | Vigia, Fole e Bragar |

O caminho principal é vila → Beira da Mata → Mata Fechada → Bosque do Santuário → Coração da Floresta → Ruínas de Fora → Estrada da Forja → Fortaleza. Há desvios para a Campina, o Cemitério e a Fundição.

Os mapas dessas áreas mudam ao passar pela vila ou fechar o jogo. Morrer, descansar ou viajar entre áreas mantém o mesmo mapa. Os lugares importantes ficam sempre presentes, embora mudem de posição. O que você já conquistou continua conquistado, mesmo quando o mapa muda.

**Covis:** há covis nas áreas 1, 3, 5, 6, 7 e 9. Um campeão, versão maior e mais forte de um inimigo dali, guarda um baú com uma arma, um amuleto e uma peça de armadura ou anel. O baú pode dar qualquer tema; todas as peças ficam no nível do campeão. Cada peça tem 40% de chance de ser rara ou épica e 5% de ser lendária ou melhor. Depois de abrir o baú, o campeão e o prêmio não voltam, mesmo quando o mapa muda. Os covis do Jardim Carmesim e do Pântano continuam voltando ao descansar.

| Mundo | Campeões |
|---|---|
| Áreas 1, 3, 5, 6, 7 e 9 | Slime Ancião, Alfa da Matilha, Galhada, Capitão dos Ossos, Duelista Sem Nome e Sentinela Perdida |
| Jardim Carmesim | Sanguessuga Inchada, Acólito Exilado e Podadora Rubra |
| Pântano | Víbora Anciã, Sapo Soberano e Escamado Renegado |

**Inimigos das áreas:**

- **Javali de Musgo:** marca uma faixa no chão e investe em linha reta. Saia do caminho; se ele bater em uma árvore ou em um muro, fica tonto.
- **Arqueiro de Ossos:** mira com uma linha fina, que engrossa e fica vermelha quando trava. Salta para trás de quem chega perto.
- **Lanterna Assombrada:** voa por cima da água e da lava. Marca um círculo onde você está, e o chão queima por alguns segundos.
- **Galhada, o Cervo Antigo:** investe como o javali, dá um coice em quem fica nas costas e faz brotar raízes embaixo e em volta de você. Vencê-lo abre a passagem para as Ruínas.

**Hordas:** há três bandos em cada área, fora da trilha; a Fundição Velha tem quatro, mais fortes. Cada um tem de 8 a 15 inimigos menores, que caem em um ou dois golpes. Quando um vê você, todos vêm; até quatro atacam por vez. Depois de limpo, o bando volta em um minuto e meio, longe da sua tela, sem precisar descansar.

Um em cada quatro bandos traz um líder, que sempre deixa um orbe e uma peça rara ou melhor; metade dos líderes também deixa uma essência de qualquer tema. As peças podem ser de qualquer tema e ficam no nível de quem as deixou. Os pequenos deixam menos peças, e o bando inteiro vale uns três inimigos comuns em experiência e frascos.

| Mundo | Quem anda nos bandos |
|---|---|
| Áreas 1 a 5 | Slimes, lobos, esqueletos e javalis |
| Áreas 6 e 7 | Esqueletos |
| Áreas 8 e 9 | Guardas da Forja e esqueletos |
| Jardim Carmesim | Sanguessugas e acólitos |
| Pântano | Sapos, víboras e guardas de escamas |

## Controles

| Ação | Teclado | Controle |
|---|---|---|
| Mover | WASD ou setas | Analógico esquerdo ou direcional |
| Ataque leve / pesado | J / K | X / Y |
| Skill 1 | L | RB |
| Skill 2 | U | Segurar LT + X |
| Skill 3 | O | Segurar LT + Y |
| Beber: vida / mana | 1 / 2 | Segurar LT + A / LT + B |
| Esquiva | Espaço | A |
| Defesa | Shift | LB |
| Trocar arma | Q | RT |
| Interagir, pegar uma peça | E | B |
| Reciclar uma peça do chão | Segurar E | Segurar B |
| Inventário | Tab | Select |
| Mapa | M | Clicar o analógico direito |
| Pausa | Esc | Start |

Nos menus: setas ou WASD para andar, Enter para confirmar e Esc para voltar. No controle, A confirma e B volta.

O jogo abre em tela cheia. Para jogar em janela, aperte Esc e mude **Tela cheia** para "não". A escolha fica guardada.

## Dicas

- **Mapa:** cada mundo tem o seu, e M mostra só o que já passou pela sua tela. Fogueiras, covis, santuários e chefes aparecem quando você os encontra. O próximo passo da trilha pisca sempre, e o nome dele fica embaixo do mapa.
- Um "!" aparece antes de todo ataque inimigo. Esquive ou defenda na hora do golpe.
- O aviso roxo, "!!", anuncia o ataque especial, um em cada três: o slime salta, o lobo dá dois botes, o esqueleto gira, o duelista lança um corte que dá para devolver, o acólito abre três lanças em leque, a víbora dispara em linha reta, o sapo incha e estoura em volta, Galhada chama as raízes, e Bragar salta na segunda fase.
- **Esquiva perfeita:** escape no último instante. O tempo fica lento por quase 1 segundo, o fôlego volta e o próximo acerto causa 50% a mais.
- **Golpe final:** quando a postura do inimigo quebrar, chegue perto e aperte o pesado. Cada arma tem o seu.
- **Combos:** um toque no pesado depois de um ou de dois golpes leves muda o golpe. A tela de pausa mostra os da espada na mão. Segurar ainda carrega.

| Armas | Leve, pesado | Leve, leve, pesado |
|---|---|---|
| Katanas | Saque: empurra longe | Giro: corta em volta |
| Montantes | Ombrada: interrompe | Salto: cai com força |
| Rapieiras | Recuo: fere e se afasta | Trinca: três estocadas |
| Lanças | Varrida: afasta todos | Carga: atravessa a fila |
| Adagas | Salto: passa por cima do alvo | Giro: corta com as duas |
| Arco | Chute: afasta | Leque: três flechas |
| Cajado | Orbe: fica girando | Onda: fere em volta |
| Bastão | Vara: salta longe | Giro: segura vários |
| Punhos | Joelhada: avança | Sequência: quatro socos |

- As skills gastam **mana**, que volta sozinha e mais rápido quando a arma acerta. Vida, mana, frascos e escudo têm a sua própria seção, mais abaixo.
- Cada espada guarda algo durante a luta, mostrado acima dos espaços das espadas:

| Espada | O que guarda | Skill que ensina |
|---|---|---|
| Vento Raso | Cada acerto junta vento e acelera você. Parar por 2 segundos ou apanhar zera | Passo Cortante: se acertar, repita até três vezes |
| Quebra-Muro | Segure o pesado por até três níveis. Nada o interrompe | Tremor: ergue um muro, e o pesado o quebra em estilhaços |
| Agulha | Cada acerto deixa um ponto no inimigo. O pesado estoura todos | Mil Pontos: costura os inimigos, que dividem o dano |
| Lua Partida | Três combos completos enchem a lua. O pesado corta tudo em volta | Crescente: vai e volta |
| Espinho da Rainha | Cada aparo guarda uma rosa. O próximo acerto faz sangrar | Roseira: responde aos golpes e prende quem atacou |
| Juramento | Bloquear guarda a força do golpe. O pesado a devolve | Investida: carrega e esmaga contra a parede |
| Última Gota | O pesado gasta 8% da sua vida e bate mais forte. Acertar três golpes leves em 5 segundos devolve 12%, um lucro de 4% que não se acumula | Maré Rubra: uma onda larga que cura com parte do dano |
| Presa | Cada golpe leve deixa uma dose de veneno no inimigo, até cinco. O pesado faz todas agirem de uma vez | Serpente Viva: a lâmina se solta, caça sozinha e morde três vezes |

| Duas Irmãs | Cada esquiva afia: o próximo leve corta o dobro. O pesado atira uma das adagas, que volta | Kunai |
| Fim de Tarde | Flechas seguidas sem errar, até cinco, aceleram o arco. Segure o pesado e solte no brilho para um tiro crítico que atravessa | Tiro Recuado |
| Vela de Osso | Orbes que acertam acendem velas. Com três, o pesado sai sem carregar. A defesa é uma barreira que gasta fôlego | Bola de Fogo |
| Caminho Longo | Alternar leve e pesado acelera os dois. O pesado derruba a postura | Palma de Vento |
| Mãos Vazias | Acertos seguidos aquecem os punhos e os aceleram. Quatro segundos sem acertar esfriam. O pesado carrega um soco que joga longe | Cem Punhos |

- As armas dos reinos e as raridades têm a sua própria seção, logo abaixo.
- Cada espada muda o jeito de esquivar: Vento Raso desliza, Quebra-Muro rola e racha o chão, Agulha dá dois saltos, Lua Partida some e reaparece, Espinho da Rainha gira entre rosas, Juramento avança de ombro, Última Gota afunda em uma poça e Presa rasteja em ondas. As nove armas novas dos reinos também têm a sua: a Lança do Portão salta com vara, a Mandíbula pula como um sapo. As cinco armas do viajante também: as adagas dão uma rasteira, o arco salta, o cajado some, o bastão pula com a vara e os punhos rolam. A distância e a proteção são iguais em todas.
- Trocar de espada logo depois de um acerto solta um golpe extra.
- **Caminhos:** a terra batida com pedras e lanternas liga as dez áreas. As placas dizem para onde segue cada trilha. Há santuários nas áreas 4 e 6 e no mundo carmesim; a primeira prece em cada um dá 1 ponto.
- **Os três castelos vêm em ordem**, um em cada mundo, no fim de uma trilha cheia de curvas e desvios: Fortaleza da Forja (Bragar), Palácio Carmesim (Akane) e Ninho de Escamas (Murasaki). Vencer um chefe abre o portal do mundo seguinte.
- **Dentro de um castelo** há capangas e dois guardas fortes. Cada guarda fecha uma grade: vencido, ela se abre e ele não volta. Entrar acende a fogueira da entrada.

| Castelo | Capangas | Guardas | Chefe |
|---|---|---|---|
| Fortaleza da Forja | Guardas da Forja | Vigia de Ferro, que gira o corpo, e Fole, que faz o fogo subir do chão | Mestre Bragar |
| Palácio Carmesim | Acólitos e sanguessugas | Ama das Sanguessugas, que bebe as poças, e Sumo Acólito, das lanças e dos espinhos | Akane |
| Ninho de Escamas | Guardas de Escamas | Boticária, dos frascos, e Capitã Escamada, das estocadas longas | Murasaki |

- **Fogueiras:** chegar perto de uma a acende, e é nela que você acorda se cair. Descansar (E) cura, salva e traz os monstros comuns de volta. Depois de descansar, dá para **viajar** na hora para a vila ou para outra fogueira acesa do mesmo mundo, contando a da entrada do castelo dele. Cada área tem duas: a da entrada, para onde se viaja, e uma no meio do caminho. A fogueira da vila leva a todos os mundos. De um mundo direto para outro, não dá. No mapa, a fogueira apagada aparece escura.
- **Checkpoint:** a porta de cada chefe guarda o seu lugar. Quem cai na luta acorda ali, de vida cheia, e escolhe: enfrentar de novo ou sair do castelo. Sair leva até a fogueira mais próxima do lado de fora, e os guardas continuam vencidos.
- **Bônus:** cada chefe vencido oferece três presentes pequenos, e você fica com um. A escolha não muda depois. Os seus aparecem no menu de equipamento.
- **Missões das espadas:** as espadas que não são de chefe têm guardião. Os dois baús do ferreiro e a espada na pedra chamam três ondas de monstros, e se afastar desfaz a provação. A pedra, na área 6, pede nível 5 e termina com a Jardineira de Espinhos. O duelista do Cemitério, na área 7, guarda a Lua Partida. Falar com os moradores da vila marca tudo isso no mapa.
- **Jardim Carmesim:** a primeira fogueira fica no caminho, a leste do portal.
- **Poças de sangue:** quem cai no Jardim deixa uma poça por 12 segundos. Ela não machuca, mas a sanguessuga e Akane a usam para se curar. Qualquer golpe de espada a desfaz.
- **Akane, a Hemomante,** espera no trono do Palácio Carmesim. O nível recomendado é 20. A luta tem três fases: as lanças passam a abrir em leque e, com 30% da vida, ela chama a chuva carmesim, então não pare de andar. Da segunda fase em diante, ela abre a lua: três rodas de lanças, cada uma nos vãos da anterior. Gotas girando em volta dela seguram os golpes leves: espere a pausa. Se ela mergulhar, corte a poça que borbulha; se ela beber, desfaça as poças ou bata nela. Para lutar de novo, aperte E no círculo de sangue que fica no meio da sala.
- **Pântano de Murasaki:** tem uma fogueira ao lado do portal. A trilha se divide: ao norte é mais curta e mais vigiada, ao sul é mais longa. As duas levam ao Ninho de Escamas.
- **Água rasa:** no pântano, dá para pisar no verde transparente, mas ele enche o medidor de veneno. A água verde mais forte é funda e barra o caminho. Há uma flor de lótus perto de cada água rasa com víbora.
- **Víbora:** espera na água rasa, só com os olhos de fora, e nada a acerta ali. Quando você chega perto, ela se ergue, avisa e dá o bote. A mordida envenena.
- **Sapo de Esporos:** quando o papo incha, saia do círculo. Ele estoura, envenena e deixa uma poça verde. Derrotado, estoura mais uma vez, depois de um aviso: não fique em cima dele.
- **A queda dos chefes:** cada um cai de um jeito. Bragar se ajoelha e vira cinzas, e a espada voa até você. Akane se desfaz em pétalas, e só a flor do cabelo cai. Murasaki murcha do rabo à cabeça e deixa a pele vazia. A arma e os bônus aparecem quando a cena acaba, mas o jogo já salvou no instante da queda.
- **Verde e roxo:** o veneno verde fica no chão e enche um medidor devagar. Cheio, ele tira um pouco de vida por alguns segundos, mas nunca mata. Sair do verde esvazia o medidor, e cortar uma flor de lótus o zera. O roxo com borda clara é ataque: machuca na hora.
- **Murasaki, a Serpente,** espera no trono do Ninho de Escamas. O nível recomendado é 30. O corpo dela segue a cabeça e fecha caminhos. Bater na cabeça causa o dano todo; no corpo, metade.

| Golpe | O aviso | O que fazer |
|---|---|---|
| Bote | Uma faixa roxa no chão | Saia da faixa e bata: a cabeça fica presa um instante |
| Cuspe | A garganta brilha em verde | Saia dos círculos, que viram poças |
| Sopro | Um leque no chão, com uma linha verde do lado em que ele começa | Vá para o lado da linha e esquive por dentro quando ele chegar |
| Rabada | A ponta do rabo treme e uma meia-lua aparece | Esquive através do rabo ou apare |
| Cerco | Ela corre em volta de você | Saia antes de fechar, ou bata no trecho que brilha |
| Mergulho | O chão racha onde ela vai sair | Saia do círculo |

  Com 60% da vida ela troca de pele: a antiga vira uma parede na sala, e ela fica mais rápida. Com 30%, o verde sobe das bordas e o cerco vem logo depois do bote. Vencida, ela deixa uma arma de qualquer tema ou a Presa, a exclusiva dela, um amuleto no mínimo lendário e a escolha de um bônus. Para lutar de novo, aperte E no círculo do trono.
- **Áreas de caça:** a Campina dos Uivos, o Cemitério e a Fundição Velha são desvios opcionais. Cada área tem duas fogueiras; descansar traz os inimigos comuns de volta, e os bandos voltam sozinhos depois de um minuto e meio.
- **Níveis:** o máximo é 40. Cada chefe tem um nível recomendado, que aparece na porta dele: Bragar 10, Akane 20 e Murasaki 30. Dá para entrar antes, mas fica bem mais difícil. Um inimigo muito abaixo do seu nível ensina menos, então cace no reino do próximo chefe.
- No inventário, as setas andam pelas armas. Enter põe a arma em uma mão e, de novo, na outra. X (Y no controle) abre a mochila só com as cópias dela, F (X no controle) mostra os status da peça em uso. A ficha diz qual skill a arma ensina e quanto falta para dominá-la. **Tab** percorre as cinco abas: **Inventário → Equipamento → Skills → Árvore → Status**.

## Árvore de passivas e ascendências

Aperte **Tab quatro vezes** para abrir a **aba Árvore** (o aviso de pontos no canto aponta para ela). A constelação planar tem **215 casas** no lugar dos antigos atributos de Força, Vigor e Fôlego: **sete portões de classe** (Crítico, Sombra, Fogo, Fluxo, Defesa, Fúria e Caça), um anel interno ligando todos, estradas duplas, anéis e asas temáticas em cada setor, fronteiras híbridas, **ramos de categorias de skill** (marcados com losango ciano), ramos de vida/resistência e **12 pilares** na borda externa.

- Você ganha **1 ponto por nível** (até 39 no nível 40) e **1 ponto na primeira prece em cada um dos três santuários** (até 42 pontos no total).
- **Controles na Árvore:** setas ou WASD vão à casa vizinha naquela direção; **Q** e **R** (**LB** e **RB** no controle) giram pelos ramos ligados ao redor da casa atual no zoom perto, ou saltam entre os sete portões de classe no zoom da roda; **mouse** também funciona (passar o cursor mira a casa, clique esquerdo pega/devolve, arrastar com botão direito ou do meio move a câmera e a rodinha alterna o zoom); **E** ou **Enter** pega a casa (e o caminho mais curto até ela, se houver pontos) ou devolve uma ponta já pega; **V** alterna o zoom entre perto e a roda inteira; **F** realça na constelação qualquer um dos 30 status ou das 9 categorias de skill; **M** abre a tela da ascendência; **X** devolve tudo (com confirmação).
- Devolver casas é **grátis até o nível 10** e custa **5 fragmentos por casa** do nível 11 em diante. Mudar a árvore ou a ascendência salva na hora e nunca cura nem enche escudo ou mana.

### Os doze pilares

Cada pilar dá uma regra forte em troca de um preço real. Todo golpe usa os pilares e notáveis do momento em que começou.

| Pilar | O que dá | O que cobra |
|---|---|---|
| Tudo ou Nada | +60% de dano do crítico | Golpe sem crítico causa 20% a menos |
| Passo de Vento | Esquivar custa metade | Segurar a defesa não bloqueia nem apara |
| Praga | Limite de doses de veneno dobra (até 10) | Golpe direto causa 25% a menos |
| Coração em Chamas | Queimadura 40% mais forte e espalha ao morrer (40 px) | Não envenena nem sangra ninguém |
| Magia de Sangue | Skills 25% mais fortes | Mana zera; skills custam vida (ou escudo com Corpo Etéreo) |
| Muralha | +15% de redução de dano e limite sobe para 65% | Anda 10% mais devagar e esquiva custa 50% a mais |
| Golpe Certo | +20% de dano em vida e em postura | Nunca dá crítico (vence qualquer fonte de crítico) |
| Pacto Rubro | Vida por acerto e o limite dela dobram (até 8%/s) | Frasco de vida cura metade |
| Lâmina Fantasma | Esquiva perfeita garante crítico no próximo golpe | 20% a menos de vida máxima |
| Febre | Pulsos 50% mais fortes em quem queima e está envenenado | Golpe direto causa 15% a menos |
| Mente sobre Carne | 30% do dano que chegaria à vida sai da mana | Recuperação de mana cai à metade |
| Dor é Força | Até 40% a mais de dano conforme a vida que falta | Cura recebida 30% menor |

### Ascendências

Cada chefe vencido (Bragar, Akane e Murasaki) dá **2 pontos de ascendência** (até 6). A escolha entre as duas ascendências da classe abre automaticamente depois do bônus do chefe, pode ser adiada com **Esc** e reaberta por **M** na aba Árvore. Cada ascendência tem quatro ramos (uma casa pequena e uma notável; com 6 pontos você completa até três). Trocar de ascendência devolve os pontos por **100 fragmentos** (**X** na tela de ascendência).

| Classe | Ascendência | Notáveis |
|---|---|---|
| Ronin | Duelista / Andarilho | Lâmina sem Fim, Primeiro Corte, Resposta, Calma / Troca Viva, Duas Memórias, Corte de Passagem, Passo Firme |
| Cavaleiro | Baluarte / Paladino | Porta Fechada, Peso Guardado, Espinhos de Aço, Pedra Viva / Luz que Volta, Vigília, Juízo, Manto |
| Berserker | Sanguinário / Colosso | Fúria Rubra, Banquete, Ferida Aberta, Hoje Não / Terremoto, Quebra-Ossos, Inabalável, Gigante |
| Assassino | Peçonhento / Sombra | Dose Dupla, Lâmina Suja, Contágio, Mão Fria / Golpe de Misericórdia, Sem Rastro, Passo Vazio, Fim da Linha |
| Arqueiro | Atirador / Caçador | Olho Distante, Alvo Parado, Ponta Dura, Fôlego de Caça / Presa Marcada, Rastro, Ferida Velha, Recolher |
| Mago | Piromante / Arcanista | Combustão, Fogo Vivo, Brasa Fértil, Pele de Cinza / Eco Arcano, Fonte, Quarta Palavra, Véu Arcano |
| Monge | Mestre do Ki / Punho de Ferro | Ki Aceso, Centro, Vento que Junta, Sopro / Corpo Fechado, Punho Cheio, Onda, Osso e Vontade |

## Músicas

Cada lugar tem a sua, e ela muda enquanto você anda. O tema do chefe entra quando a saída se fecha, para quando alguém cai e volta na revanche. Nos menus a música fica mais baixa, e na tela inicial há silêncio. O volume é o mesmo da pausa.

| Música | Onde toca |
|---|---|
| Vila | Vila do ferreiro |
| Floresta | Beira da Mata, Mata Fechada, Campina dos Uivos, Bosque do Santuário e Coração da Floresta |
| Ruínas | Ruínas de Fora, Cemitério e Estrada da Forja |
| Forja | Fundição Velha, Fortaleza da Forja e o pátio na porta dela |
| Carmesim | Jardim Carmesim, Bosque Rubro e Palácio |
| Pântano | Pântano e Ninho de Escamas |
| Bragar, Akane, Murasaki | A luta contra cada um |

## Armas e raridades

Cada tema diz o efeito da peça, os status que ela puxa e o conjunto a que pertence. As armas de tema têm força parecida no mesmo nível. As do ferreiro e as das missões são mais fracas que as de tema do mesmo nível.

| Tema | O que as armas fazem | Katana | Montante | Rapieira | Lança |
|---|---|---|---|---|---|
| Forja | Queimam e quebram a postura | Fio da Forja | **Juramento** | Atiçador | Lança do Portão |
| Sangue | Devolvem um pouco de vida, no máximo a cada 4 segundos | **Última Gota** | Podadeira | Ferrão Rubro | Haste Carmesim |
| Veneno | Envenenam aos poucos | Língua Bífida | Mandíbula | **Presa** | Cauda Longa |

As três em negrito são exclusivas: só o chefe correspondente as deixa. O golpe da **lança** alcança longe e atravessa a fila, e o terceiro varre em volta.

### Armas do viajante

Duas Irmãs, Fim de Tarde, Vela de Osso, Caminho Longo e Mãos Vazias caem em qualquer lugar, para qualquer classe. Podem nascer em qualquer um dos quatro temas, com a cor e o efeito dele, e o nome diz qual, como "Fim de Tarde da Forja". As do Andarilho têm a força das armas do ferreiro. Assim elas servem até o fim do jogo.

- Metade das armas que caem é das famílias que o ferreiro oferece à sua classe.
- Armas, armaduras, anéis e essências de qualquer tema podem cair em qualquer lugar, com a mesma chance. Cada peça fica no nível de quem a deixou; esse nível aparece na peça, determina a força da arma e limita o tier.
- No nível 10, uma arma de tema tem a força que a Forja tinha antes; no 20, a que Sangue tinha; no 30, a que Veneno tinha. Entre esses níveis, a força sobe aos poucos. Melhorar peça e usar orbes não mudam seu nível.
- Melhorar uma peça muda o grau, e não o tema. Criar cópia na Forja mantém o tema e o nível da peça copiada.
- Arco e cajado batem mais fraco, cerca de 70% de uma arma de perto igual. Flechas e orbes não atravessam paredes nem escudos erguidos.

### Raridades

| Raridade | Cor | Dano da arma | Status | Tier máximo | Fragmentos ao reciclar |
|---|---|---:|---:|---:|---:|
| Comum | Branco | Base | 1 | I | 1 |
| Incomum | Verde | +3% | 2 | II | 3 |
| Rara | Azul | +6% | 3 | III | 10 |
| Épica | Roxo | +10% | 4 | III | 30 |
| Lendária | Laranja | +15% | 5 | IV | 100 |
| Mítica | Vermelho | +20% | 6 e um efeito | V | 350 |
| Celestial | Dourado | +25% | 6 e um efeito, com pelo menos um tier no limite do nível | V | 1.000 |

### Nível dos itens

Toda peça tem o nível de quem a deixou. No baú de covil, vale o nível do campeão; no baú de chefe, o do chefe. O tier máximo de cada status é o menor entre o limite do nível e o da raridade:

| Nível da peça | Tier máximo pelo nível |
|---|---|
| 1 a 4 | I |
| 5 a 9 | II |
| 10 a 17 | III |
| 18 a 25 | IV |
| 26 em diante | V |

Esse limite também vale para orbes e para a Forja. Uma peça celestial garante um status no limite do nível dela. A maldição pode levar um status um tier além desse limite, até VI a partir do nível 26.

- Inimigos comuns têm de 10% a 15% de chance de deixar uma arma. O Duelista tem 40% e a Jardineira de Espinhos, 45%. Do ferreiro e das missões, só caem cópias de armas que você já conquistou.
- Cada um dos seis guardas de castelo deixa no chão uma arma pelo menos rara. Depois que o chefe cai, os guardas voltam a cada descanso.
- Cada chefe concede uma arma pelo menos rara, um amuleto, uma armadura ou anel pelo menos raro e até um equipamento extra. As peças podem ser de qualquer tema e ficam no nível do chefe. A arma garantida tem 25% de chance de ser a exclusiva daquele chefe. Se passar quatro vitórias sem ela, a quinta garante a entrega. As revanches também contam. Aperte E no círculo do trono para a revanche: o chefe volta no nível do chefe mais alto que você já venceu, com vida, dano e prêmio desse nível. A experiência também sobe, até perto da que dá o chefe daquele nível.
- O baú abre depois da queda do chefe e mostra todos os prêmios: a arma, o amuleto, a armadura ou anel, mais 1 a 3 peças de qualquer tema, o extra e 12 a 25 fragmentos: no máximo sete peças. ← e → escolhem, X (Y no controle) marca para reciclar, E conclui e Esc guarda tudo. A vitória já guarda tudo antes da animação. A primeira cópia de uma arma ou amuleto não pode ser recusada. As peças guardadas preenchem os espaços vazios quando você conclui.
- O domínio e a skill são da arma, e não da cópia: reciclar uma cópia não os apaga.

### Os 30 status e a aba Status

Cada peça sorteia status divididos entre **Força** (quanto ela dá) e **Jeito** (como você joga), sem repetir na mesma peça. Em armas, os valores de status valem o dobro e só contam com a arma na mão (exceto com *Duas Memórias*, do Andarilho). Da rara para cima, metade das peças nasce com um espaço vazio para um orbe preencher. Cada tema puxa três vezes mais os status próprios dele.

- **Força (11):** Dano, Dano de fogo, Dano de veneno, Dano de sangue, Dano de skill, Dano na postura, Vida máxima, Escudo máximo (só em peças etéreas), Mana máxima, Fôlego máximo, Menos dano recebido.
- **Jeito (19):** Chance de crítico, Dano do crítico, Velocidade de ataque, Chance de queimar, Chance de envenenar, Chance de sangrar, Duração dos efeitos, Área das skills, Mana por acerto, Vida por acerto, Vida por inimigo derrotado, Cura recebida, Resistência a fogo, Resistência a sangue, Resistência a veneno, Volta do fôlego, Esquiva mais barata, Velocidade de andar, Sorte.
- **Limites somados:** Menos dano recebido 50% (65% com Muralha), resistências 75% cada, chance de crítico 60%, velocidade de ataque 50%, vida por acerto 4%/s (8%/s com Pacto Rubro), esquiva mais barata 60%, área 60%, velocidade de andar 25%.
- **Aba Status** (Tab cinco vezes): mostra os 30 status em cinco grupos, o que passou do limite em cinza e de onde vem cada parcela (peças, pares de reino, bônus de chefe, Árvore e ascendência). A aba Status é só de consulta; pontos são gastos na aba Árvore.

Míticas e celestiais trazem também um destes efeitos:

| Efeito | O que faz |
|---|---|
| Corte Fantasma | A esquiva perfeita solta um corte em volta, com 80% do dano de um golpe leve |
| Eco | O quinto golpe leve que acerta se repete com metade do dano |
| Ruína | Quebrar a postura de um inimigo fere os outros em volta como um golpe leve |
| Colheita | Derrotar um inimigo dá 10% a mais de dano por 4 segundos |
| Último Fio | Com menos de 30% da vida, 10% a mais de dano |
| Bastião | Aparar ou bloquear dá 40% a mais de dano no próximo acerto, por 4 segundos |

### Pegar, deixar ou reciclar

- Armas, armaduras, anéis e amuletos ficam no chão. Chegue perto para ver a ficha, que compara a peça com a que você usa. **Um toque em E** pega. **Segurar E** por meio segundo recicla ali mesmo. Só as gotas de vida vêm sozinhas.
- Uma arma ou um tipo de amuleto que você nunca teve não pode ser reciclado do chão.
- Da épica para cima, a peça tem uma aura no chão e um som próprio, mais forte a cada grau.
- O que você deixar fica no mapa enquanto ele durar: nas áreas, até passar pela vila; nos outros mundos, até fechar o jogo. As peças dos guardas de castelo, do Duelista, da Jardineira de Espinhos e dos covis das áreas ficam salvas no chão. Se o mapa da área mudar, elas esperam perto da fogueira da entrada.

## Forja das Memórias e Fortuna

Volte ao ferreiro depois da primeira espada ou use **Tab, Tab, M** durante o jogo. No controle, use Select, Select e LT. Escolha a peça com ← e → e a ação com ↑ e ↓. Confirme com E ou Enter. Os sete contadores seguem a ordem de cores da tabela.

- **← e →** passam por cada espada e, depois, por armaduras, anéis e amuletos, da melhor à pior. **X** (Y no controle) protege ou libera a peça escolhida.
- **Reciclar sobras** leva só peças comuns, incomuns e raras. As que estão em uso, as protegidas e a melhor cópia de cada arma ou tipo de amuleto sempre ficam. Épicas ou melhores, só à mão, na mochila.
- **Melhorar peça** sobe um grau e custa o dobro do valor de reciclagem do próximo. A peça mantém os status e ganha o que faltar: um status novo e o efeito ao virar mítica (só espada, anel e amuleto). Ao virar celestial, garante um status no limite do nível da peça.
- **Criar cópia** custa 5 fragmentos e dá uma comum, com status sorteado, mantendo o tema e o nível da arma copiada.
- **Criar com orbes:** na Forja, escolha **Criar** para alterar os status de qualquer peça usando orbes que caem dos inimigos e baús (ou comprados por fragmentos na própria tela). O nível da peça não muda, e os tiers respeitam o limite desse nível e da raridade. **Acaso** (10) sorteia todos os status de novo; **Acréscimo** (25) preenche um espaço vazio; **Medida** (30) re-sorteia os valores mantendo status e tier; **Vazio** (40) remove um status ao acaso; **Éter** (50) torna uma armadura etérea ou desfaz; **Têmpera** (60) sobe o tier de um status ao acaso; **Selo de Cera** (80) trava um status escolhido contra o próximo orbe; **Alma** (150) troca o efeito de uma mítica/celestial; **Essências** (60, uma por tema) garantem um status do tema no maior tier permitido pelo grau e pelo nível; e **Orbe Maldito** (só cai) faz uma última transformação irreversível: pode levar um status um tier além do limite do nível, até VI a partir do nível 26, ou somar um segundo efeito. Todo uso de orbe salva na hora.
- **Mochila** (Tab): F (X no controle) filtra por armas, armadura, anéis e amuletos ou recicláveis. E em uma peça abre as ações: pôr em uma das mãos ou vestir, marcar para reciclar ou proteger. X recicla as marcadas, depois de confirmar.
- **Fortuna** dá a cada peça sorteada uma chance de subir um grau. Com 50, 100, 250, 500 e 1.000 pontos, as chances são 5%, 10%, 20%, 30% e 40%. Entre esses valores, a chance aumenta proporcionalmente. O limite é 40%.
- A primeira vitória sobre cada chefe concede 25 pontos. Cada cinco tipos diferentes de equipamento dão mais 10. A Forja vende aumentos permanentes de 25 pontos por personagem. A Moeda da sorte equipada soma de 50 a 250 conforme o grau, além de aumentar a quantidade de drops.

## Vida, mana, frascos e escudo

| Barra | O que faz | Como volta |
|---|---|---|
| Vida, vermelha | Acabou, você cai | Frasco, gotas, vida roubada, descansar, subir de nível |
| Escudo, azul-claro | Apanha antes da vida. Só aparece com peças etéreas | Sozinho, depois de 6 segundos sem levar golpe |
| Fôlego, verde | Esquiva, pesado e bloqueio | Sozinho, rápido |
| Mana, azul | Skills | A cada ataque da arma que acerta. Sozinha, devagar na luta e depressa fora dela |

A reserva de mana é da classe, e não cresce com o nível: Mago 130, Monge 115, Ronin, Assassino e Arqueiro 100, Cavaleiro e Berserker 90. Depois de 4 segundos sem inimigo acordado por perto, ela enche em uns 12 segundos.

**Frascos.** Você tem um de vida (**1**) e um de mana (**2**), com três usos cada. O de vida cura 35% da vida e o de mana devolve metade da mana, em 2 segundos.

- Beber leva meio segundo, andando devagar, e não dá para esquivar no meio. Um golpe interrompe: você perde o gole, mas não o uso.
- **Derrotar inimigos os recarrega:** quatro comuns devolvem um uso aos dois; um elite, guarda de castelo ou campeão devolve um sozinho. Na luta contra um chefe, nada recarrega.
- Descansar e acordar enchem os dois.

**Escudo de energia.** Uma em cada três peças de armadura cai **etérea**: além do poder e dos status dela, troca 15% da sua vida máxima por escudo, e o escudo rende mais do que a vida que saiu.

| Grau | Comum | Incomum | Rara | Épica | Lendária | Mítica | Celestial |
|---|---:|---:|---:|---:|---:|---:|---:|
| Escudo pela vida que sai | 110% | 115% | 120% | 127% | 135% | 145% | 155% |

- Nenhuma cura enche o escudo, e **o veneno passa por ele** e tira vida direto.
- Pagar com vida (Lâmina Rubra, Sangria, Última Gota) conta sobre vida e escudo somados. Quando a vida chega a 1, o resto sai do escudo.
- Uma peça etérea brilha em azul e nunca se veste sozinha: ela espera na mochila. A ficha diz quanto de vida sai e quanto de escudo entra.
- O amuleto mítico ou celestial com **Corpo Etéreo** deixa você com 1 de vida, troca todo o resto por escudo e o livra do veneno.

## Skills e modificadores

Aperte **Tab três vezes** para abrir a aba Skills. Ela mostra os três espaços, todas as skills e os modificadores, inclusive os que faltam e como conseguir cada um. Dá para ver em qualquer lugar; **trocar, só** na vila, perto de uma fogueira acesa ou na porta de um chefe.

Você escolhe a primeira skill e o primeiro modificador ao criar o personagem. O segundo espaço abre no nível 6 e o terceiro, no 14. Todas gastam da mesma mana, cada uma com o seu custo, que aparece no botão dela e na aba Skills. A força vem do dano por segundo da arma que está na mão, então uma skill rende parecido com adaga, punho ou montante do mesmo degrau.

**Categorias de skills:** toda skill pertence a até três das **9 categorias** (**Golpe**, **Projétil**, **Área**, **Movimento**, **Emboscada**, **Elemental**, **Postura**, **Sangue** e **Defesa**), exibidas na aba Skills e na Forja. A árvore de passivas traz casas pequenas (+8%) e notáveis (+8% a +16%) para cada categoria — por exemplo, nós de **Emboscada** no setor do Assassino fortalecem *Passo Sombrio*, *Kunai*, *Passo Cortante*, *Mil Pontos* e *Tiro Recuado*, e nós **Elementais** nos setores do Mago e do Monge fortalecem *Bola de Fogo*, *Prisão de Gelo*, *Palma de Vento* e *Serpente Viva*. Se uma skill tiver duas categorias (como *Passo Sombrio*: Golpe, Movimento, Emboscada), os bônus de todas se somam.

| Skill | De quem é | O que faz |
|---|---|---|
| Roda | Ronin | Corta e empurra tudo em volta |
| Risco | Ronin | Lança um corte estreito que atravessa a fila |
| Badalada | Cavaleiro | Abala a postura com ondas à frente |
| Desafio | Cavaleiro | Puxa inimigos comuns, golpeia e dá um impacto se acertar |
| Machadada | Berserker | Salta e golpeia em volta ao cair |
| Lâmina Rubra | Berserker | Gasta 6% da vida e lança um corte pesado, sem nunca matar você |
| Kunai | Assassino | Um disparo muito rápido, que prende inimigos comuns por 1 segundo |
| Passo Sombrio | Assassino | Surge atrás do inimigo mirado e corta |
| Chuva de Flechas | Arqueiro | Flechas caem cinco vezes em volta do inimigo mirado |
| Tiro Recuado | Arqueiro | Salta para trás e dispara uma flecha forte |
| Bola de Fogo | Mago | Um disparo lento, que explode no primeiro inimigo |
| Prisão de Gelo | Mago | Congela por 1,5 segundo os inimigos comuns em volta e abala a postura dos outros |
| Palma de Vento | Monge | Uma rajada curta e larga que empurra. Bater na parede fere mais |
| Cem Punhos | Monge | Dez golpes seguidos, que avançam com o alvo |
| Passo Cortante, Tremor, Mil Pontos, Crescente, Roseira, Investida, Maré Rubra e Serpente Viva | De todos | As memórias das armas: domine (nível 5) uma que a ensine |

"Mirado" é o inimigo mais próximo para onde você aponta. A outra skill da sua classe chega no nível 4, menos a do Mago, que já começa com as duas. As das outras classes se aprendem na Forja, em **Aprender skill**, por 60 fragmentos cada, depois de vencer Bragar. Dominar uma das cinco armas do viajante também ensina a skill dela.

**Modificadores** mudam o que a skill faz. Cada uma leva um, e a do primeiro espaço leva dois depois de Bragar: um de forma e um de efeito. O mesmo não pode estar em duas skills.

| Modificador | O que dá | O que cobra | Serve em |
|---|---|---|---|
| Leque | Três disparos abertos | 75% do dano, dois terços do alcance, um acerto por inimigo em cada passagem | Risco, Lâmina Rubra, Crescente, Kunai, Tiro Recuado, Bola de Fogo, Palma de Vento |
| Retorno | O disparo volta para você | 50% do dano em cada passagem, 30% menos alcance | Risco, Lâmina Rubra, Maré Rubra, Kunai, Tiro Recuado, Palma de Vento |
| Pavio | Fica armada no chão e sai com 30% mais dano quando você solta um pesado, ou em 3 segundos | Você precisa atrair os inimigos; só uma por vez | Roda, Badalada, Desafio, Machadada, Chuva de Flechas, Prisão de Gelo |
| Brasa | Queima por 2,5 segundos, somando 40% do dano | 30% menos dano direto | Todas |
| Peçonha | Envenena por 5 segundos, somando 45% do dano. O pesado da Presa faz tudo agir de uma vez | 30% menos dano direto | Todas |
| Sangria | Faz sangrar por 3 segundos, somando 20% do dano | 5% da vida, sem nunca matar você | Todas |

Você ganha mais um, à sua escolha, no primeiro baú de covil da Floresta, do Jardim Carmesim e do Pântano, e ao vencer Bragar e Akane. Na Floresta, os covis ficam nas áreas 1, 3 e 5.

## Equipamento

Além das duas espadas, você veste seis peças: capacete, luva, cinto, bota, anel e amuleto. Elas caem com raridade e status sorteados, como as espadas, e valem o tempo todo.

**O menu:** aperte Tab duas vezes. As setas andam pelos oito espaços, E abre a lista do que cabe ali, comparado com o que você usa, e E de novo veste. X (Y no controle) tira, F (X no controle) mostra os conjuntos e a soma completa, M (LT) abre a Forja e Esc volta. A primeira peça de um espaço vazio já vem vestida. Trocar de peça não cura.

Cada peça tem um poder fixo, que cresce com o grau:

| Peça | Poder | Comum | Incomum | Rara | Épica | Lendária | Mítica | Celestial |
|---|---|---|---|---|---|---|---|---|
| Capacete | Vida | 8 | 12 | 17 | 23 | 30 | 38 | 46 |
| Luva | Dano | 1% | 1,5% | 2% | 3% | 4% | 5% | 6% |
| Cinto | Fôlego | 6 | 9 | 12 | 16 | 20 | 25 | 30 |
| Bota | Esquiva mais barata | 1% | 2% | 2% | 3% | 4% | 5% | 6% |
| Anel | Chance de crítico | 1% | 1% | 1% | 2% | 2% | 3% | 3% |

O amuleto tem o poder do seu tipo, na tabela mais abaixo. O número de status e os espaços de Força e Jeito seguem a seção dos 30 status; o tier máximo é o menor entre o limite do nível e o da raridade. Nas armas, os valores valem o dobro.

Somando tudo, o dano recebido cai no máximo 50% (65% com Muralha), e o custo da esquiva, 60%.

Anéis e amuletos míticos e celestiais trazem um efeito:

| Peça | Efeito | O que faz |
|---|---|---|
| Anel | Gota Rubra | Um crítico cura 2% da vida máxima, no máximo uma vez a cada 3 segundos |
| Anel | Troca Afiada | O golpe de troca de espada causa 50% a mais |
| Anel | Fôlego de Aço | Aparar ou bloquear devolve 20 de fôlego, no máximo uma vez a cada 3 segundos |
| Amuleto | Segunda Chance | Um golpe que derrubaria deixa você com 1 de vida, uma vez por descanso |
| Amuleto | Passo Vivo | A esquiva perfeita cura 3% da vida máxima, no máximo uma vez a cada 3 segundos |
| Amuleto | Corpo Etéreo | A vida vira 1, e toda ela, escudo a 130%. O veneno não faz nada |
| Amuleto | Casca Grossa | Depois de levar um golpe, o próximo em até 3 segundos tira 30% menos |

### Conjuntos

O capacete, a luva, o cinto, a bota, o anel e o amuleto do mesmo tema formam um conjunto. As peças do Andarilho não têm conjunto. Os quatro temas podem cair em qualquer lugar.

| Conjunto | Amuletos | Com 2 peças | Com 4 peças |
|---|---|---|---|
| Forja | Costela antiga, Pena do vento, Brasa eterna | 4% menos dano recebido | Aparar solta brasas em volta |
| Sangue | Presa rubra, Frasco de sangue, Lágrima carmesim | 3% mais dano | Muito mais gotas de vida, e quebrar a postura de um chefe solta uma |
| Veneno | Coração de musgo, Moeda da sorte, Escama roxa | 8 de fôlego | O pesado envenena |

### De onde caem

- Inimigos comuns têm de 12% a 18% de chance de deixar uma armadura ou um anel; essas peças podem ser de qualquer tema. Um em cada cinco é anel.
- Guardas de castelo, o Duelista e a Jardineira têm 50%, sempre raro ou melhor, e a peça fica salva no chão.
- Covis e baús de chefe sempre trazem uma peça de qualquer tema, no nível do campeão ou do chefe. A Sorte e a Moeda da sorte também aumentam essas chances nos inimigos.

## Amuletos

Inimigos deixam amuletos e gotas de vida ao cair. Aperte E para pegar um amuleto; as gotas vêm sozinhas. Metade dos amuletos é do tipo preferido do inimigo; metade pode ser de qualquer tema. Cada inimigo tem o seu preferido:

| Amuleto | O que faz | Comum | Incomum | Raro | Épico | Lendário | Mítico | Celestial | Quem costuma deixar |
|---|---|---|---|---|---|---|---|---|---|
| Presa rubra | Mais dano | 5% | 7% | 10% | 14% | 18% | 22% | 26% | Acólitos, duelistas e Arqueiros de Ossos |
| Costela antiga | Menos dano recebido | 5% | 7% | 10% | 13% | 16% | 19% | 22% | Esqueletos, Vigia de Ferro e Bragar |
| Coração de musgo | Mais vida | 12 | 18 | 26 | 35 | 45 | 56 | 68 | Slimes, Sapos de Esporos, Javalis de Musgo e Galhada |
| Pena do vento | Mais fôlego | 10 | 15 | 20 | 27 | 35 | 44 | 54 | Lobos |
| Frasco de sangue | Vida a cada inimigo derrotado | 2 | 3 | 5 | 7 | 9 | 11 | 14 | Sanguessugas |
| Moeda da sorte | Mais chance de cair equipamento | 20% | 30% | 40% | 55% | 70% | 85% | 100% | Akane |
| Brasa eterna | Mais dano na postura | 10% | 14% | 18% | 24% | 30% | 37% | 45% | Guardas da Forja, Fole e Lanternas Assombradas |
| Lágrima carmesim | Toda cura rende mais | 12% | 17% | 22% | 28% | 35% | 43% | 52% | Sumo Acólito |
| Escama roxa | Esquiva gasta menos fôlego | 8% | 11% | 14% | 18% | 22% | 26% | 30% | Guardas de Escamas, Víboras e Boticária |

- Metade dos amuletos de um inimigo é do tipo preferido dele. A outra metade pode ser de qualquer tema.
- Só um fica em uso. No menu de equipamento, a lista mostra também os que faltam e de onde vêm.
- Para subir o grau de um amuleto, use **Melhorar peça** na Forja.
- As gotas curam 10% da vida e somem depois de 25 segundos. Os amuletos esperam no chão até você pegar ou sair do jogo.

## Treinar contra um chefe

```bash
cargo run --release -- --treino
```

```bash
cargo run --release -- --treino bragar
```

```bash
cargo run --release -- --treino murasaki
```

O primeiro abre no trono de Akane. Você luta com a arma exclusiva do chefe na mão e, no mínimo, no nível recomendado dele. O personagem é o do seu jogo salvo. A luta recomeça quando você cai ou vence. O jogo salvo não muda.

## Jogo salvo

São três saves independentes, todos com os mesmos mundos e áreas. Em "Saves", na tela inicial, você escolhe, começa ou apaga um deles (X, ou Y no controle). "Continuar" abre o último usado. Saves das versões 8 e 9 abrem; se o save já tinha visitado as Ruínas, o portal continua aberto.

O jogo salva sozinho ao descansar, atravessar um portal, entrar em um castelo, vencer um guarda, chegar à porta de um chefe, entrar na luta, escolher um bônus, subir de nível, achar uma arma, vencer um chefe e sair. Os arquivos `save.ron`, `save-2.ron` e `save-3.ron` ficam em `~/Library/Application Support/laminas-com-memoria/`. Apagar um save só muda o nome dele para `save.apagado.ron` (ou `save-2.apagado.ron`, `save-3.apagado.ron`); para recuperar, volte o nome antigo. O jogo grava a versão 10 e ainda abre a 8 e a 9; as anteriores não abrem. Ao abrir uma versão 8, peças da Forja passam ao nível 10, de Sangue ao 20, de Veneno ao 30 e as demais ao 1, preservando a força e os status que já tinham. Se um arquivo for de outra versão ou estragar, o jogo avisa, guarda uma cópia intocada ao lado e deixa começar outro.

## Mudar o jogo sem programar

- **Números** (vida, dano, tempos): `data/swords.ron`, `classes.ron`, `origins.ron` (força das armas por nível), `enemies.ron`, `boss.ron` (Bragar), `akane.ron`, `murasaki.ron`, `rematches.ron` (vida, dano e experiência dos chefes nas revanches), `loot.ron` (amuletos, armaduras, anéis, chances, os 30 status, orbes e efeitos), `skills.ron` (nomes, textos e força das skills), `tree.ron` (casas e pilares da árvore) e `ascents.ron` (ascendências e notáveis).
- **Textos:** `data/texts.ron`, com as placas do mapa.
- **Mapas:** `data/village.txt`, `pieces.txt` (lugares desenhados à mão para as áreas sorteadas), `crimson.txt` e `swamp.txt` (os mundos), `forge.txt`, `palace.txt` e `nest.txt` (os castelos), um caractere por bloco, com a legenda no começo dos arquivos.
- **Áreas:** `data/areas.ron` guarda vida, dano e experiência dos inimigos por nível de área.
- **Imagens:** edite qualquer PNG de `assets/sprites/`, mantendo o tamanho e a posição dos quadros. O desenho tem dois pixels para cada pixel do jogo.
- **Sons:** troque qualquer WAV de `assets/sounds/`, mantendo o nome.
- **Músicas:** troque qualquer WAV de `assets/music/`, mantendo o nome. A faixa se repete, então o fim precisa emendar no começo. Se faltar uma, aquele lugar fica em silêncio. Estas não são recriadas pelo comando abaixo.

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

`roteiros/mundos.txt` passa pelos cinco mundos, pelos portais e pelos covis, `roteiros/classes.txt`, pelas quatro classes novas, `roteiros/recursos.txt`, pela mana, pelos frascos e pelo escudo, `roteiros/status.txt` e `roteiros/orbes.txt`, pela aba Status e pela criação com orbes, `roteiros/arvore.txt`, pela árvore de passivas e pelas ascendências, e `roteiros/hordas.txt`, por um bando com líder em cada mundo.
