# AgentHub: escritório isométrico de guaxinins para orquestrar agentes de CLI

## Context

Hoje os agentes (Claude Code, Antigravity) rodam em terminais separados: não dá para ver de relance quem está trabalhando, parado ou esperando permissão, nem fazer um passar trabalho ao outro. O AgentHub é um app desktop em Rust onde cada **projeto é uma sala** estilo Habbo, cada **agente é um guaxinim com um cargo**, e eles delegam tarefas pelo organograma, como no Paperclip.

**Decidido por você**
- Tauri + React + canvas.
- Claude Code e Antigravity (`agy`) na v1.
- Cargos com organograma; delegação livre, só para quem responde ao agente.
- Todos na mesma pasta agora; worktree no futuro.
- Todos os personagens são guaxinins, vestidos conforme o cargo.
- Sessões do Claude abertas fora do app aparecem só para visualização.
- Sprites feitos com o `noct-asset-forge`.

**Fora da v1:** worktrees, OpenCode/Cursor/Gemini, orçamento em dólar, agendamentos, agentes contratando agentes, editor de sala, multiusuário.

## Como funciona

```
React (canvas + painéis) ⇄ comandos/eventos Tauri ⇄ Rust ⇄ ACP via stdio ⇄ claude-agent-acp | agy acp
                                                     ↑ socket unix
                                        `agenthub mcp` (processo filho do agente)
                                        ferramentas: view_project, list_files, use_skill,
                                        describe_project, request_hire (só o CEO), update_team_member (CEO: todos; gerentes: só a própria equipe; muda chefe, área, cargo, CLI, modelo e esforço)
```

- **Protocolo único (ACP).** `agy acp` é nativo. O Claude usa o adaptador npm `@agentclientprotocol/claude-agent-acp` (versão fixada, 0.117.1 hoje). No Rust, o crate `agent-client-protocol`, protocolo v1. Ele entrega texto em streaming, uso de ferramentas e pedidos de permissão sem interpretar terminal.
- **Ferramentas do app (MCP).** Ao abrir ou retomar a sessão, o app passa em `mcpServers` o próprio binário (`agenthub mcp`), com o endereço local do app e um passe que identifica o guaxinim e o projeto. O processo só repassa bytes entre a CLI e o app, que responde. O passe vale só durante o turno. `delegate_task` só aparece para quem tem alguém que responde a ele.
- **Permissões.** Sempre chegam ao usuário com as opções que o agente ofereceu. O app nunca usa flags `skip-permissions`; só aprova sozinho as próprias ferramentas MCP, que não mexem em arquivos. Por escolha do usuário, um projeto pode permitir tudo: o app responde "permitir uma vez" a cada pedido, então desligar vale no pedido seguinte. Pedidos com mais de uma opção de permitir são uma escolha e ainda vão ao usuário.

### Skills e prompts
- Todo texto que o app manda aos agentes pode ser editado na tela **Prompts**: as skills (`onboarding`, `interview`, `hiring`, `readme`) e os textos fixos (quem é cada guaxinim, quem é o CEO, chat novo e nota de passagem). Os padrões vêm com o app, em `src-tauri/src/application/prompts/`; o banco guarda só o que o usuário mudou, e "Restaurar padrão" apaga a mudança.
- No chat, `/` abre a lista de skills que aquele guaxinim pode usar e `@` busca arquivos do projeto pelo caminho (até 30, os mais curtos primeiro). As CLIs tomam uma mensagem que começa com `/` por um comando delas, então o app manda antes da mensagem uma linha com as skills pedidas.
- As instruções de cada guaxinim listam as skills que ele pode usar. Ele lê o passo a passo pela ferramenta `use_skill`, então a versão editada vale na próxima vez que ele a pedir. Onboarding e contratação são só do CEO.

### Skills, plugins e MCP das CLIs
- As CLIs já carregam o que o usuário instalou nelas: o adaptador do Claude lê as configurações de usuário, projeto e local. O app só lê os mesmos arquivos para mostrar o que cada guaxinim tem, com `list_cli_extensions`.
- **Claude:** skills em `~/.claude/skills` e `.claude/skills`, comandos em `commands/` (contam como skills), plugins de `~/.claude/plugins/installed_plugins.json` ligados em `enabledPlugins` (usuário < projeto < local), e MCP de `~/.claude.json` (usuário e do projeto), `.mcp.json` e dos plugins.
- **Antigravity:** skills em `.agents/skills`, `~/.gemini/config/skills`, `~/.agents/skills`, `~/.gemini/antigravity-cli/skills` e `~/.gemini/skills`, plugins em `~/.gemini/config/plugins` (com as skills deles) e MCP em `~/.gemini/config/mcp_config.json`.
- Com o mesmo nome, vale o primeiro, na ordem acima. Um arquivo que existe mas não abre (JSON quebrado, sem permissão) é listado como ilegível, e o resto continua aparecendo.

### Harness de contexto (ciclo de sessões)
Evita que o contexto cresça sem limite, limpando-o como se abrisse novos chats.

- **O agente é permanente; a sessão da CLI é descartável.** O histórico completo fica no SQLite do app, então trocar de sessão não apaga nada para o usuário.
- **Limite automático**, sem campo na tela: 80% da janela que a CLI informa para o modelo, até o teto de 400 mil tokens. Os 20% deixam espaço para a nota antes de a CLI resumir o chat sozinha. O teto existe porque cada turno relê o chat inteiro, e a janela do Claude pode ser de 1 milhão.
- **Quando troca:** depois de uma tarefa concluída, antes da próxima da fila, se o chat passou do limite. Nunca no meio de uma tarefa, então uma tarefa longa pode ultrapassá-lo.
- **Como troca:** o agente escreve uma nota de passagem, sem poder pedir permissões; o app a salva como entrada `handoff` da conversa e esquece a sessão. O próximo turno abre uma nova com cargo + última nota. A nota acompanha o agente também na troca de CLI.
- **Se a nota falhar,** o chat continua o mesmo e a troca é tentada de novo após a próxima tarefa concluída.
- **Na tela:** um anel mostra quanto do limite foi usado, e a conversa marca o começo do chat novo, com a nota visível.

### Times
- O time tem os agentes e o organograma, e trabalha em um ou mais projetos. Cada projeto tem um time.
- Tarefas, chat e notas são do par projeto + agente (`Seat`), para não misturar projetos.
- Só se troca o time de um projeto sem tarefas abertas nele. As conversas do time anterior ficam guardadas.
- O app sugere o nome de cada guaxinim, sem repetir no time; o usuário pode mudar.

### Onboarding
- Na primeira abertura, o usuário cria o CEO, como um personagem: escolhe o nome e quem o executa. Só depois vem a primeira sala.
- Com a sala só com o CEO, o usuário escolhe como começar: **Analisar o projeto** (só aparece se a pasta tem arquivos), **Conversar** com o CEO ou explicar por escrito. É uma tarefa comum, na conversa do CEO, com a CLI, o modelo e o esforço dele. Na skill `onboarding`, ele lê o projeto, grava tipo, escopo e tags (`describe_project`) e propõe de 2 a 5 guaxinins (`request_hire`). Na skill `interview`, pergunta uma coisa por vez, confirma um resumo e só então segue o `onboarding`.
- O CEO escolhe a CLI, o modelo e o esforço de cada candidato. `view_project` lista os modelos e esforços de cada CLI disponível, e `request_hire` recusa o que não está na lista. O usuário vê e pode trocar a escolha antes de contratar.
- A proposta fica gravada por projeto e aparece na sala, junto da descrição. O usuário corrige a descrição, edita ou remove guaxinins, contrata, descarta, ou escreve o que mudar, o que vira uma nova tarefa do CEO. O time entra inteiro ou não entra.
- A proposta só usa CLIs instaladas e logadas, e passa pelas mesmas regras de um time criado à mão. Uma proposta inválida é recusada com o motivo, e o CEO corrige na hora.
- A descrição do projeto vai nas instruções de todos os guaxinins dele. Contratar não inicia um turno do CEO, para não gastar tokens.

### Foco entre projetos
Um time pode ter vários projetos em andamento, e cada guaxinim trabalha em um por vez.

- Ele termina a fila do projeto em que está, da tarefa mais antiga para a mais nova. Só pega a de outro quando ela acaba ou quando espera uma permissão do usuário (e, com a delegação, quando espera um colega).
- Se a espera acaba enquanto ele está em outro projeto, ele conclui a tarefa atual e volta. Nunca larga uma tarefa no meio.
- Nas outras salas ele aparece como "Na sala X. Volta depois.", na sala, no rodapé e no organograma. Uma permissão pendente marca o projeto na barra lateral.
- O foco fica só em memória: ao abrir o app, ninguém está trabalhando.
- Verificado com o Antigravity: uma permissão esperou enquanto ele fazia uma tarefa de outro projeto, e a escrita seguiu normalmente depois. Esperas de muitos minutos não foram testadas.

### CEO
- O primeiro guaxinim é o CEO da empresa, um só e fora dos times. Aparece em todas as salas e aceita tarefas em qualquer projeto, com conversa separada em cada um.
- O cargo é sempre CEO e ele responde ao usuário. Quem não tem gestor no time responde a ele. Nome, roupa, instruções e quem o executa podem mudar no Perfil.

### Time próprio para um projeto
- `view_project` diz ao CEO em que outros projetos o time trabalha (`teamAlsoWorksOn`). Se este pede pessoas bem diferentes, `request_hire` leva `newTeam` com o nome de um time novo, e as pessoas só respondem umas às outras ou ao CEO.
- A revisão avisa que é um time novo. Ao contratar, o time é criado com todos, o projeto passa a ele e o time anterior segue nos outros projetos. Como na troca de time, só acontece sem tarefas abertas do time anterior nesta sala.

### O que o CEO ainda vai fazer

### Voz
Tudo roda na máquina do usuário. Os modelos são baixados na primeira vez que cada recurso é usado, depois de o usuário aceitar e ver o tamanho. O download vai para um arquivo `.part` e só vale se o tamanho bater.

- **Primeira abertura.** A tela "Preparar o escritório" oferece baixar o ditado (148 MB) e as quatro vozes com o motor (281 MB). O download continua com a tela fechada, com o progresso ou o erro no topo. Quem recusou ainda pode baixar pelos botões Ditar e Ouvir.
- **Ditar.** O botão Ditar do chat grava pelo microfone da própria tela, a 16 kHz, até o usuário clicar em Parar. O Whisper (modelo `base`, 148 MB) transcreve e o texto entra na caixa, onde o cursor estava, para o usuário revisar antes de enviar. No Linux, o app liga o microfone do WebKit e libera só pedidos de áudio.
- **Ouvir.** Cada resposta terminada tem um botão Ouvir. O app tira código e formatação do Markdown, e o Piper lê o texto (cerca de 0,4 s por frase). Uma resposta toca por vez.
- **Uma voz por guaxinim.** O Piper tem quatro vozes em português, todas masculinas (Cadu, Faber, Jeff e Edresson, de 63 MB cada). Com variações de tom, viram oito vozes. Para mudar o tom sem mudar o ritmo, o Piper lê mais devagar e o app toca o áudio mais rápido, na mesma proporção. Sem escolha no Perfil, cada guaxinim recebe uma voz fixa, tirada do seu id.
- O motor do Piper é a versão 2023.11.14-2, e as vozes ficam fixadas na versão v1.0.0, a última que ele lê. As vozes mais novas do repositório pedem o Piper novo.
- A verificar: o som real no WSLg. Nos testes, o servidor de som do WSLg estava travado; o ditado foi testado com a fala do Piper no lugar do microfone, e a reprodução, pelo fim do áudio.

### README do projeto
- A página Documentos abre o README. Sem README, oferece pedir ao CEO, que segue a skill `readme`. Gravar o arquivo pede permissão ao usuário, como qualquer edição.

### Planos e login
- O painel Planos mostra os limites de 5 horas e semanal de cada CLI. Atualiza sozinho, a cada 5 s no Claude e a cada 30 s no Antigravity, e ao fim de cada tarefa. Para isso, uma conexão do Claude fica aberta enquanto o app roda (cerca de 290 MB). Sem login ou sem a CLI, as leituras param até o usuário agir.
- Cada CLI aparece como ela mesma conta: Claude em % usado, Antigravity em % disponível.
- O login é o da própria CLI: o app abre o link, recebe o código e o repassa. As credenciais ficam só na CLI.

### Modelo e esforço
- Um campo só, "Executado por": a CLI abre os modelos ao lado, e o modelo abre os esforços.
- Cada guaxinim usa o padrão da CLI ou um modelo escolhido; só um modelo escolhido pode ter esforço. As listas vêm da CLI, uma vez por abertura do app, e cada modelo traz os próprios níveis.
- A escolha é aplicada em todo turno, inclusive no da nota de passagem, e não troca o chat.
- Se a CLI deixou de oferecer o modelo ou o esforço, a tarefa falha e diz qual. O app não troca por outro em silêncio.

### Em segundo plano
- Fechar a janela só a esconde: os agentes seguem trabalhando e os avisos do sistema continuam saindo, porque a tela continua carregada. O app fica na bandeja do sistema; clicar no ícone reabre a janela, e **Sair** no menu do ícone encerra os agentes e fecha de verdade.
- Se o ícone da bandeja não puder ser criado (por exemplo, Linux sem `libayatana-appindicator`), fechar a janela fecha o app, para o usuário nunca ficar com um app escondido sem saída.

### Avisos e relatório do ciclo
- **Ciclo** é o pedido do usuário: a tarefa que ele deu e tudo o que foi delegado a partir dela.
- **Parou:** qualquer tarefa que falha (login, CLI ausente, erro, recusa) mostra um aviso no canto da tela e, com a janela sem foco, uma notificação do sistema, e o botão da janela pisca na barra de tarefas.
- **Concluído:** quando a tarefa do usuário termina, sempre há aviso no app.
- **Notificação do sistema só com a janela sem foco** (escondida na bandeja, minimizada ou com outro app na frente). Com o foco no AgentHub, só aparece o aviso na tela.
- **Quem responde ao dono é o CEO.** Quando os líderes terminam os cards, o resultado volta a quem delegou (o CEO lê tudo em um novo turno) e só a tarefa do dono, depois da conferência dele, fecha o ciclo. O aviso mostra a última mensagem do CEO, e o bloco `opcoes` dela vira botões (aprovar o plano, seguir para a próxima etapa, pedir ajustes). Escolher uma opção abre uma nova tarefa para o CEO com aquele texto; **Responder com minhas palavras** abre a conversa. Sem `opcoes`, o aviso só oferece abrir a conversa e o relatório.
- O aviso abre o **relatório do ciclo**: cada tarefa, quem fez, o estado, o resumo das ações e a última mensagem.
- Notificações de desktop do Tauri não avisam o clique, então o relatório se abre pelo aviso dentro do app.
- Nenhuma CLI tem código de erro para o limite do plano. O Antigravity repassa o HTTP 429 `RESOURCE_EXHAUSTED`; o app reconhece esse texto (e "quota", "rate limit", "usage limit") como limite de uso.

### Limite de uso esgotado
O limite do plano volta sozinho, então a tarefa **espera em vez de falhar**.
- Quando a CLI diz que o limite do plano acabou (`RuntimeError::UsageLimit`), a tarefa continua `running`, o agente fica na mesa com a atividade "esperando o limite" (balão com relógio e "Tenta de novo às 15:30") e o app tenta de novo sozinho. O turno recomeça no mesmo chat, com uma linha que pede para continuar de onde parou.
- **Quando tenta de novo:** se o erro traz o horário em que o limite volta (`...|<unix>`, `"resetsAt":<unix>` do Claude, `reset after 2h30m`, `retryDelay`), espera até ele mais 30 s. Se não traz, tenta com pausas de 2, 5, 10 e 15 minutos, e daí em diante a cada 15. Um horário além de 8 dias é descartado como engano.
- Cancelar a tarefa, **Parar tudo** ou fechar o app encerram a espera. Fechar o app a deixa `running`, e a recuperação de tarefas a retoma ao abrir.
- **Avisos:** ao entrar na espera sai um aviso na tela e, com a janela sem foco, uma notificação do sistema, dizendo quando ele tenta de novo; ao voltar ao trabalho (30 s sem cair de novo no limite) sai outro. Tentativas que falham em sequência contam como a mesma pausa.
- **Voltar sozinho** é uma caixinha por projeto (ajustes do projeto, ligada por padrão). Desligada, a tarefa falha com `LimitReached` e a mensagem da conversa explica; a escolha é lida de novo a cada limite, então vale para tarefas já em andamento.
- O limite do **turno** (`MaxTokens`, `MaxTurnRequests`) não passa por aqui: continua falhando, porque esperar não o resolve.

### Regras de domínio
- `Task`: `queued → running → (waiting → queued → running)* → done | failed | cancelled`.
- Um agente executa uma tarefa por vez, em um projeto por vez (veja Foco entre projetos). A exceção é a espera por permissão: enquanto espera, ele pode fazer uma tarefa de outro projeto.
- Só se delega a subordinado direto. No máximo 2 níveis abaixo da tarefa original.
- `reports_to` não pode formar ciclo nem cruzar times.
- Quem delegou encerra o turno e fica `waiting`, livre para outras tarefas. Quando **todas** as subtarefas terminam, volta à fila e recebe os resultados (inclusive falhas) em um novo turno, onde conclui ou delega de novo.
- Cancelar uma tarefa cancela as subtarefas.
- Se o app fechar, tarefas `running`/`waiting` viram `failed` com motivo "interrompida"; o usuário pode reenviar.

## Estrutura (um repositório, um crate)

Projeto novo, então valem Clean Architecture e Bulletproof React, sem workspace nem crates extras.

```
agenthub/
  src-tauri/src/
    domain/          agent.rs  project.rs  task.rs  repositories.rs
    application/     um arquivo por caso de uso + ports.rs
    infrastructure/  sqlite/ (rusqlite + migrations)  acp/  mcp/  claude_sessions.rs
    presentation/    commands.rs  events.rs  dto.rs
    main.rs          abre o app, ou o servidor MCP com `agenthub mcp`
  src/
    app/             composição das telas
    features/        room/  agents/  conversation/  documents/  plans/  projects/
    components/      Markdown, usado pelo chat e pelo leitor
    lib/             cliente Tauri único
  public/sprites/    PNG + JSON exportados pelo Noct
  art/               cópia versionada das fontes dos sprites
```

**SQLite:** `teams`, `projects` (com tipo e escopo) e `project_tags`, `agents` (com a voz escolhida, se houver), `hire_proposals` e `hire_candidates` (a proposta em aberto de cada projeto, com o modelo de cada candidato, e se ela pede um time novo), `edited_prompts`, `cli_models` (a última lista de modelos de cada CLI), `tasks`, `conversation_entries` (texto, ferramenta e aviso de chat perdido) e `agent_chats` (sessão atual e uso de contexto de cada agente em cada projeto). Datas em UTC. A atividade ao vivo e os pedidos de permissão ficam só em memória. Uma tarefa delegada guarda a de origem, de onde sai quem delegou.

### Execução de um turno
- `TaskRunner` (application) mantém a fila de cada agente, grava a conversa e responde às permissões.
- A porta `AgentRuntime` tem um único método, `run_turn(request, cancel, observer)`. `AcpRuntime` abre um processo por turno e retoma a sessão gravada; cancelar ou fechar o app encerra o grupo de processos.
- A tela carrega as listas por comandos (`src-tauri/src/presentation/commands.rs`) e as mantém atualizadas por eventos, cada um com o item inteiro: `task-changed`, `entry-changed`, `agent-changed` e `project-changed`. `proposal-changed` leva só o projeto, e a tela lê a proposta de novo.

## Tela e arte

- **Estrutura:** faixa de projetos à esquerda, páginas e planos no topo, sala no centro, time embaixo e painel do guaxinim à direita. Uma página só entra no menu quando funciona. Textos em pt-BR.
- **Temas:** claro (dia fora do escritório) e escuro (noite). Segue o sistema até o usuário escolher.
- **Planos:** os medidores mostram quanto **resta**, nas duas CLIs. O do topo usa a janela mais apertada e, quando a CLI separa limites por grupo de modelos, o grupo mais livre.
- **Chat:** respostas em Markdown com código colorido. As ações entre duas mensagens ficam num resumo ("Leu 3 arquivos e fez 2 buscas"), contadas pelo tipo que a CLI informa; o que falhou é contado à parte. O pedido de permissão fica fixo acima da caixa de texto. Cada edição de arquivo abre o diff (linhas iguais longas ficam recolhidas), e o pedido para mudar um arquivo mostra o diff no lugar dos argumentos crus. A lista de passos que o agente mantém (`plan` do ACP) aparece no chat como uma checklist que se atualiza no mesmo lugar.
- **Anexos:** o clipe da caixa de texto abre o seletor de arquivos; também dá para arrastar arquivos para a conversa ou colar uma imagem. Imagens coladas são gravadas em `attachments/`, na pasta de dados. A mensagem leva uma lista "Anexos:" com os caminhos, e o agente abre cada arquivo pelas próprias ferramentas, o que funciona igual nas duas CLIs. Não vão como blocos de imagem do protocolo.
- **Tela cheia:** o botão no canto do painel faz o chat ocupar toda a área de trabalho, com as linhas limitadas a 110 caracteres e centralizadas; Esc ou o mesmo botão voltam. A escolha vale para todos os guaxinins e fica guardada. Em janelas com até 900 px de largura o painel já ocupa tudo sozinho.
- **Revisão:** a página lista os arquivos que mudaram na pasta do projeto desde o último commit (os não rastreados entram como novos) e mostra o diff de cada um, com os números de linha dos dois lados. Lê do `git` do sistema e atualiza a cada 5 s, já que os agentes mexem nos arquivos a qualquer momento. Pasta que não é repositório mostra um aviso. Diffs acima de 1 MB são cortados no fim de uma linha.
- **Comentários na revisão:** clicar numa linha do diff abre uma caixa para comentar (Shift+clique estende para várias linhas). Os comentários ficam no SQLite (`review_comments`), por projeto, e guardam o texto das linhas comentadas. Se essas linhas mudarem ou saírem do diff, o comentário vai para o fim do arquivo marcado como "desatualizado". Dá para editar, resolver/reabrir e apagar.
- **Menu de botão direito:** o menu padrão do navegador não aparece em lugar nenhum. `ContextMenu` (montado na raiz) mostra o nosso, em pixel art. Cada lugar pode dar o seu com `showContextMenu(event, itens)` (guaxinim no escritório: abrir conversa; linha do diff: comentar/copiar). Onde nada é dado, o padrão oferece Copiar quando há texto selecionado e Recortar/Colar/Selecionar tudo nos campos de texto, e não abre nada se não houver o que oferecer.
- **Imagens no chat:** caminhos absolutos para imagens (png, jpg, gif, webp) citados numa mensagem, do usuário ou do agente, e os anexos colados viram miniaturas abaixo dela; o clique abre um visualizador em tela cheia (Esc fecha, clicar na imagem alterna entre ajustada e tamanho real). A imagem é lida pelo comando `read_image`, que só aceita caminho absoluto de arquivo de imagem com até 15 MB. Caminhos com espaço no nome não são detectados.
- **Prévia de markdown na Revisão:** arquivos `.md` alterados (e não apagados) ganham o botão com um olho no título. Ligado, mostra o arquivo como está na pasta, renderizado (HTML cru é removido), e atualiza a cada 5 s; desligado, volta ao diff com os comentários. A prévia não mostra comentários.
- **Enviar a revisão:** com comentários abertos, o topo da lista de arquivos mostra para quem enviar (time do projeto e CEO) e o botão "Enviar N comentários". Vira uma tarefa normal para o agente, com um bloco por comentário (arquivo, linhas, trecho citado e texto) e a instrução de só responder quando for pergunta. Depois do envio o app abre a conversa com ele. Os comentários continuam abertos até você resolver.
- **Documentos:** lista os arquivos `.md` da pasta do projeto e os mostra para leitura, até 1 MB. O caminho pode vir de um link escrito por um agente, então o núcleo só abre Markdown que esteja mesmo dentro da pasta.
- **Links e HTML:** nada que um agente escreve navega a janela do app. Páginas abrem no navegador, `.md` abre no leitor e o resto vira texto. HTML e imagens não são exibidos.
- **Comportamento:** ocioso passeia; trabalhando fica na mesa digitando; com permissão pendente mostra `!` e aceita clique; ao delegar, anda até o colega; visitante fica na entrada. O balão mostra a ação atual.
- **CLI:** identificada pela cor da plaquinha de nome. Assim não é preciso duplicar sprites.
- **Sala:** uma mesa por guaxinim, e o tamanho acompanha o time. O canvas desenha só a arte; cada guaxinim tem por cima um botão HTML com plaquinha e balão, o que dá clique, teclado e texto nítido.
- **Câmera:** quando a sala não cabe, ela rola até o guaxinim selecionado e o acompanha enquanto ele anda.
- **Custo:** a sala é desenhada no máximo 12 vezes por segundo, e só quando algo muda. Com a opção de reduzir movimento do sistema, ninguém passeia nem se mexe.
- **Sprites** (`@core/pixel`, tile 64×32, guaxinim ~48×64, arte original sem copiar Habbo):
  - Um guaxinim base com 25 roupas, inspiradas nos personagens de The Office, How I Met Your Mother, Friends e Brooklyn Nine-Nine, e o visitante (mochila).
  - Duas direções (frente e costas, espelhadas para as outras duas); animações `idle`, `walk`, `work`.
  - Piso, paredes, mesa com computador, sofá, planta, porta.
- Cargo e instruções são texto livre; a roupa é a do personagem com o mesmo nome ou uma sorteada, e o usuário pode trocar no Perfil.
- **Noct:** motor em `~/noct-asset-forge` (v2.5, com dependências). A skill não está registrada no Claude Code; as instruções estão em `/mnt/c/Users/eusou/Downloads/noct-asset-forge-v2.5/noct-asset-forge-v2.5/.agents/skills/` (`noct-setup`, `noct-asset-forge`, `noct-review`) e serão lidas de lá. O projeto fica em `projects/agenthub`, exporta com `--out-dir` para `public/sprites`, e as fontes são copiadas para `art/`.

## Git

- `git init` é a **primeira ação**, antes de qualquer código, com branch `main`. O commit inicial traz `.gitignore`, `README.md` e este plano em `docs/design.md`.
- **Commits por etapa:** cada entrega gera commits pequenos, um por parte que funciona sozinha (ex.: `feat(domain): add task delegation rules`), em inglês, no padrão Conventional Commits. Só entra commit com build e testes passando.
- Cada entrega fecha com uma tag (`step-1`, `step-2`…), para comparar ou voltar.
- Tudo local: não crio repositório remoto nem faço push sem você pedir.

## Entregas (uma por vez, parando para sua validação)

1. **Git, ambiente e prova de conceito.** `git init` e commit inicial. Depois, você roda o `apt` (pede sudo); eu instalo Rust via rustup e o adaptador do Claude. Um protótipo descartável, fora do repo, testa em cada CLI: login existente, streaming, pedido de permissão, cancelamento e **MCP injetado**. Se algo falhar, trago o resultado e revemos antes de seguir. O que for aprendido é commitado em `docs/acp-findings.md`.
2. **Base do app.** 2a: domínio de projetos e agentes com testes, SQLite e casos de uso. 2b: Tauri + React-TS e telas de cadastro com cargo e gestor. As regras de `Task` entram na entrega 3, junto de quem as usa.
3. **Executar tarefas.** Runtime ACP, fila por agente, conversa em streaming, permissões, cancelamento. *Já utilizável, sem a sala.*
4. **Harness de contexto.** Medição por sessão, limite por agente, nota de passagem e troca de sessão.
5. **Planos e login.** Limites de 5 horas e semanal de cada CLI, e login pelo app.
6. **Time compartilhado.** Um time em vários projetos, trabalhando em paralelo, com nomes sugeridos pelo app.
7. **Onboarding.** Um agente lê o projeto e propõe o time; o usuário revisa antes de criar.
8. **Sprites no Noct.** Primeiro só o guaxinim dev, para você aprovar o estilo; depois as outras roupas e os móveis.
9. **Sala isométrica.** Canvas 2D, ordenação por profundidade, animações ligadas à atividade real, clique para selecionar.
10. **Nova estrutura e temas.** Projetos, páginas, time, planos e painel no visual aprovado, claro e escuro.
11. **Chat e leitor de Markdown.** Respostas formatadas, código colorido, ações agrupadas, leitor de arquivos `.md`.
12. **Modelo e esforço por guaxinim.** Listas lidas da CLI; os níveis de esforço dependem do modelo escolhido.
13. **Criação do CEO.** Primeira tela como criação de personagem, seletor único de CLI, modelo e esforço, e limite de contexto automático.
14. **Ferramentas e skills do app.** Inclui, no chat, `/` para skills e `@` para arquivos. Servidor MCP próprio, onboarding pelo CEO com tipo, escopo e tags, contratações com aprovação, README pedido ao CEO e tela para editar todos os prompts.
15. **Foco e mais times.** Um projeto por vez para cada guaxinim, com o status nas outras salas, e o CEO propondo um time próprio para um projeto.
16. **Voz.** Ditar mensagens (Whisper) e ouvir respostas (Piper), processado na máquina do usuário. Cada guaxinim tem sua voz.
17. **Onboarding guiado.** Analisar a pasta, conversar com o CEO ou explicar por escrito. O CEO escolhe a CLI, o modelo e o esforço de cada contratação.
18. **Windows.** App nativo, com instalador NSIS (`-setup.exe`) feito no CI ao lado do `.deb`, e as CLIs instaladas no Windows. O `agenthub mcp` fala com o app por uma porta TCP local (127.0.0.1), protegida pelo passe de cada turno, no lugar do socket Unix. As CLIs são achadas no PATH com as extensões do `PATHEXT` (`claude-agent-acp.cmd`), e o Antigravity começa na pasta do projeto pelo `agenthub run-in`, que troca o `env -C`. O Piper usa o `.zip` do Windows, aberto pelo `tar` do sistema, e os programas abrem sem janela de console. A verificar: a interface no Windows, que o CI só compila, e projetos dentro de uma distro do WSL.
19. **Preparação e modelos guardados.** Na primeira abertura, antes do CEO, o usuário conecta pelo menos um plano (Claude Code ou Antigravity) e escolhe se quer as vozes. A CLI que faltar é instalada por um botão, sem administrador: o Antigravity pelo instalador oficial do Google, e o adaptador do Claude pelo npm, com um Node só do app na pasta de dados (cerca de 600 MB). Quem usa uma CLI só vê apenas ela no topo, e o CEO já nasce nela. As listas de modelos ficam no banco e aparecem na hora; o app pergunta às CLIs uma vez a cada abertura e só troca a lista que mudou.
20. **Prédio da empresa.** Um escritório só para todos os projetos: cada projeto é uma área de baias, e reunião, descanso, refeitório, sala do CEO e salas dos diretores são de todos. Cada guaxinim vai ao lugar que combina com o que está fazendo e senta na própria mesa, no sofá ou no bar. As mesas ficam frente a frente e os diretores têm sala.
21. **Servidor na sala.** Comandos em segundo plano que sobrevivem ao turno, com saída e botão de parar.
22. **Delegação.** Regras do organograma e retorno dos resultados (pronto, na 1.2.0). Falta o guaxinim andar até o colega.
23. **Quadro de tarefas.** Épicos, histórias, tasks, subtasks e bugs numerados por projeto, em A fazer, Em andamento e Concluído. O card é planejamento acima da fila: os agentes criam e movem cards (`list_work_items`, `create_work_item`, `update_work_item`) só para si e para quem responde a eles, e `delegate_task` com `item` passa o card junto da tarefa. O usuário cria e edita na página Quadro. Falta: documentos como PRD e TDD ligados ao card.
24. **Review.** Mudanças por arquivo, comentário por linha, devolver ao guaxinim, desfazer arquivo.
25. **Hub de skills e conectores.** O AgentHub vira o lugar único das skills: mostra também as que já existem no Claude Code e no Antigravity, deixa o usuário adicionar novas (de um arquivo, de uma pasta ou de um catálogo, como um marketplace) e escolher quais cada guaxinim usa. Todas aparecem no `/` do chat e chegam aos agentes pelo `use_skill`. O mesmo vale para os conectores (MCP) das duas CLIs.
26. **Pesquisador.** Pesquisa na internet com relatório e fontes.
27. **Visitantes.** Consulta periódica a `claude agents --json`, ocultando as sessões criadas pelo próprio app.

Comando da entrega 1:
```bash
sudo apt update && sudo apt install -y libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev cmake
```

## Riscos

| Risco | Tratamento |
|---|---|
| `agy acp` não aceitar MCP injetado ou não pedir permissão (não verificado) | Testado na entrega 1, antes de construir em cima |
| Login ou cobrança do Claude diferentes pelo adaptador (não verificado) | Conferido na entrega 1 |
| Dois agentes editarem o mesmo arquivo | Aceito na v1; resolvido com worktree depois |
| Canvas lento no WebKitGTK/WSLg | Medido na entrega 9, sem placa de vídeo: 12% de um núcleo com 2 guaxinins, 34% com 5 e cerca de 50% com 12; perto de zero com o organograma aberto, após alguns segundos |
| Delegação gastar muitos tokens | Limite de 2 níveis, uma tarefa por agente, cancelamento em cascata |

## Verificação

- **Domínio (`cargo test`):** ciclo no organograma, delegação a não subordinado, terceiro nível, `waiting → done` com e sem falha de subtarefa, cancelamento em cascata.
- **Runtime (`cargo test`):** agente ACP falso via stdio cobre streaming, permissão, cancelamento e queda do processo, sem gastar tokens.
- **Frontend:** `tsc`, lint e build sem erros.
- **Sprites:** `check`, `export --json` e `inspect` do Noct, mais revisão visual das imagens.
- **Ponta a ponta (`pnpm tauri dev`, em repo de teste descartável):** criar sala com Líder (Claude) e Dev (Antigravity); pedir ao Líder "delegue ao Dev a criação de um `hello.txt` e confirme"; ver o Líder andar até o Dev, aprovar a permissão, conferir o arquivo no disco e a tarefa do Líder concluída. Depois, abrir `claude` em um terminal e vê-lo chegar como visitante.
