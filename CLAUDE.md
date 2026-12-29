# 記憶の刃 (Lâminas com Memória)

RPG de ação em pixel art, em Rust com Macroquad. As regras ficam em `crates/core`, sem tela; `crates/game` desenha e toca o som.

## Comandos

```bash
cargo test -q --release -p laminas-core --test loot --test gear   # assuntos do núcleo
cargo test -q --release -p laminas-com-memoria skillbook          # um arquivo da tela
cargo test -q --release --workspace                               # tudo, antes de abrir o PR
cargo clippy --workspace --all-targets
cargo run --release -- --captura capturas --roteiro roteiros/telas.txt   # fotos das telas, sem jogar
```

Use sempre `--release` nos testes: sem ele, o projeto inteiro compila de novo em outro modo.

## O que o código não mostra

- `~/Library/Application Support/laminas-com-memoria/` guarda os jogos salvos de verdade do usuário. Não leia, mude nem apague nada ali.
- Não rode `cargo fmt`: o projeto não segue o formato padrão, e ele mudaria mais de cem arquivos.
- `cargo run -p arte` só cria imagens e sons que não existem. Para um desenho novo aparecer, apague antes só o PNG dele.
- Números, textos e mapas ficam em `data/`. Mude ali, e não no código, quando der.
- O README é o manual do jogador e é longo: procure o trecho em vez de abrir inteiro.
- `docs/superpowers/specs` guarda os desenhos aprovados pelo usuário. Se um teste antigo falhar, ele só muda se o desenho mudou a regra.
- O usuário pode estar jogando na pasta principal. Trabalhe em uma cópia separada (`git worktree`).

## Fluxo de trabalho

Vale para todos os modelos. Ele substitui as skills do Superpowers, que só entram se o usuário pedir.

- **Tarefa pequena** (um ajuste, um bug, algo já bem descrito): faça direto, sem desenho nem plano escrito.
- **Tarefa grande** (sistema novo, regra nova do jogo ou várias partes): entreviste o usuário até conseguir escrever o desenho. Grave um desenho curto em `docs/superpowers/specs`, com o que conta como pronto, e espere ele aprovar. Depois, sugira uma conversa nova para construir e escreva a mensagem que ele deve colar nela.
- **No final de qualquer tarefa no código:** a suíte completa e uma única revisão do resultado inteiro, não de cada etapa. Se mexeu em `crates/core`, prefira um modelo de outro fornecedor para revisar.

## Quem faz o quê

Em toda conversa nova, o Opus orquestra e escolhe o modelo de cada parte, sem o usuário precisar pedir. Ao abrir uma conversa para construir algo, abra com o Opus, em esforço médio.

- **Antes de começar,** o Opus divide a tarefa, escolhe o modelo mais barato que dá conta de cada parte e mostra a divisão em uma tabela curta. Não espera resposta para seguir.
- **Ele não escreve as partes:** delega com `delegate_task`, em paralelo e em cópias separadas quando der. Depois junta, confere, testa e abre o PR. Se a tarefa for tão pequena que explicar custa mais que fazer, ele mesmo faz.
- **Ponto de partida,** que ele muda conforme a dificuldade e a cota: núcleo e equilíbrio no GPT Astra, telas no Gemini Carbon, textos e tarefas fáceis no GPT Luna, revisão final no Gemini Neon.
- **Se uma parte falhar,** sobe o modelo só dela. Se a cota de um fornecedor acabar, avisa e troca.
- **No final,** diz qual modelo fez cada parte.
- Quem recebeu só um pedaço faz o pedaço e não delega.

## Como o usuário trabalha

- Textos do jogo, comentários, commits e PRs em português simples; nomes de código em inglês. Commits e PRs sem coautoria nem assinatura do Claude.
- Toda tarefa pronta vira um PR para a `main`, sem precisar pedir: branch própria a partir de `origin/main`, testes e clippy passando, push e `gh pr create`. No PR, diga o que muda para quem joga, o que foi testado e o que falta. Só ele aceita, então não faça merge nem push na `main`.
- Um PR por tarefa pedida. Quem recebeu só um pedaço dela entrega a quem orquestra, sem commit nem push.
- O repositório é público: nada de senhas, chaves, saves ou dados pessoais.
- Ele quer gastar menos tokens, sem pular testes: uma conversa por etapa, com o que falta anotado para a próxima, e modelos menores nas tarefas fáceis.
