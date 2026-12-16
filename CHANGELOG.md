# Changelog

Todas as mudanças notáveis do AgentHub ficam neste arquivo, da versão mais nova para a mais antiga.

O formato segue o [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e as versões seguem o [Versionamento Semântico](https://semver.org/lang/pt-BR/).

Ao mesclar um PR, adicione uma linha em `## [Não lançado]`, na categoria certa (Adicionado, Alterado, Corrigido, Desempenho). Ao lançar, renomeie essa seção para `## [X.Y.Z] - AAAA-MM-DD`: o texto dela vira o corpo da release no GitHub.

## [Não lançado]

### Adicionado

- Dialog do card ganhou a seção "Fluxo": autonomia (só responde, planeja, supervisionado, autônomo), do que o card espera (adicionar e tirar dependências) e as execuções, com "Aprovar merge" para o que espera revisão e "Reabrir" / "Do zero" para o que falhou ou deu conflito.
- Ferramenta `handoff_assist`: um colega faz uma parte pequena do trabalho dentro da worktree do run de quem pediu. Antes salva um checkpoint e, em cards supervisionados, pede a sua aprovação; em modo Ask ou sem worktree é recusado. O gasto vai para a tarefa de quem pediu (#181).
- Proposta de grafo de cards: o CEO propõe vários cards que dependem uns dos outros (ferramenta `propose_dag`, skill `dag_proposal`) e o quadro avisa com um botão "Revisar", que abre um diálogo para ajustar títulos, responsável e autonomia de cada card, tirar cards e criar tudo de uma vez, com as dependências. Nada vira card antes da sua aprovação (#180).
- `report_back` validado: aceita `summary`, `filesTouched`, `decisionsMade`, `openQuestions`, `verificationStatus` e `nextStepAcceptanceCriteria` além dos campos de antes, e um relatório inválido volta ao agente com a lista do que corrigir (#180).
- Playbooks (`bugfix`, `feature-tdd`, `refactor`, `testes-headless`, `exe-de-teste`): aperte Ctrl+K (ou Cmd+K), escolha um, diga sobre o quê e ele cria a cadeia de cards já ligada por dependências (#180).
- Paleta de comandos (Ctrl+K em qualquer tela, ou o campo "Buscar comandos" na barra de cima): ir para uma tela do projeto, conversar com um agente (inclusive o CEO) ou rodar um playbook. A logo do app agora aparece ao lado do nome na barra de título (#180).
- Motor de fluxo da v2: dependências entre cards (com recusa de ciclos e "Bloqueado por #N" no card), modo de autonomia por card (`Ask` responde sem worktree nem gates), reabertura de execuções que falharam (na mesma worktree ou numa nova), detecção de agente travado e agendador com limite de execuções simultâneas.
- Merge Queue local: a execução aprovada é rebaseada na branch do projeto, roda os gates de novo e entra por fast-forward. Conflito pausa a execução; gate que falha devolve o card a "Em andamento". O merge automático é opt-in por projeto (`auto_merge_enabled`, desligado por padrão).
- Colaboração entre agentes: a ferramenta `ask_peer` deixa um agente fazer uma pergunta curta a um colega e receber a resposta na hora, sem card nem tarefa. O colega responde numa sessão própria que não altera nada; o gasto conta na tarefa de quem perguntou (relatório e limite de custo do ciclo), com no máximo 4 perguntas por tarefa e sem perguntar a si mesmo. Cada agente começa sabendo quem são os colegas. As regras do `handoff_assist` (precisa de worktree; pede aprovação em Plan/Supervised e faz checkpoint antes em Autonomous) estão prontas, mas a ferramenta só chega quando o motor da v2 for ligado às tarefas (#181).
- Fluxo da v2 ligado às tarefas, opt-in por projeto (`save_workflow_enabled`, desligado por padrão): com ele, cada tarefa sobre um card ganha um run e trabalha numa worktree própria (cards em modo `Ask` leem no diretório do projeto), tarefas seguintes do mesmo card continuam no mesmo run, e um run termina como falho ou cancelado junto com a tarefa. Se a worktree não puder ser criada (pasta fora do git, sem commits), a tarefa falha dizendo por quê. Ainda sem gates nem fila de merge no fim da tarefa, e sem tela para ligar.
- A tela de ajustes do projeto (clique no nome do projeto) agora tem abas: Geral (descrição e time), Limites (custo por ciclo, retomada após o limite, renovação do contexto), Agentes (permissões e repasse do CEO) e Fluxo, onde se liga o trabalho de cada card numa worktree e o merge automático dos cards autônomos.
- Com o fluxo da v2 ligado no projeto, ao fim da tarefa os gates rodam na worktree: se um gate obrigatório falha, o agente recebe o resultado compactado e corrige (até `max_fix_attempts`, padrão 3); se ainda falha, a tarefa falha e o run fica para reabrir. Passando, o trabalho é commitado com o título do card (respeitando `protected_paths`) e o run vai para a revisão. Só um card `Autonomous` num projeto com merge automático entra na fila de merge e é mesclado sozinho; trabalho sem mudanças encerra o run sem revisão. Um `config.toml` inválido falha a tarefa em vez de ser ignorado (#179).

## [1.34.1] - 2026-12-16

### Alterado

- Interface: seletor de runner em cascata, aprovação de ferramentas e visualização de diff, medidores de uso (blocos e anel) e controles de zoom agora usam os componentes do kit hamasakis-ui (v0.7.1), sem mudança de comportamento.

## [1.34.0] - 2026-12-16

### Adicionado

- Configurações > Geral: escolha da paleta de cores (Escritório, Galáxia, Game Boy, Sakura, Brasa) e janela de Acessibilidade com alto contraste, fonte legível nos títulos, links sublinhados, menos animações e tamanho do texto (100%, 115%, 130%).

## [1.33.5] - 2026-12-16

### Alterado

- Os botões de zoom do escritório e do organograma usam o `ZoomControls` do hamasakis-ui (v0.7.1).
- Os medidores de plano e o anel de contexto usam `BlockMeter` e `RingMeter` do hamasakis-ui (cor do kit em vez da cor de cada CLI).
- O pedido de permissão e os diffs de arquivo usam os componentes `ToolApproval` e `DiffView` do hamasakis-ui.
- O kit hamasakis-ui sobe para a v0.7.0. O seletor "Executado por" (CLI, modelo e esforço) usa o `CascadeSelect` do kit, com barrinhas de nível para o esforço.
- Os avisos de trabalho, o pedido de aprovação e o relatório do ciclo abrem com o `Dialog` do hamasakis-ui (Esc fecha o aviso e não fecha o pedido de aprovação; o aviso de reunião mantém a moldura dourada).
- O kit hamasakis-ui sobe para a v0.5.0 (título de `Window` aceita nós). O painel do arquivo na Revisão usa `Window` com o botão "Prévia" dentro do título.
- As abas do painel do agente (Conversa, Histórico, Perfil) e os botões "Apagar a conversa?" e "Permitir tudo neste projeto" usam `Tabs` e `Button` do hamasakis-ui.
- A aba Skills e plugins, o uso do plano e a oferta de download das vozes usam `Window`, `Checkbox`, `Button` e `Notice` do hamasakis-ui.
- O pedido de aprovação e o relatório do ciclo usam `Button`, `Textarea` e `Notice` do hamasakis-ui.
- Os ajustes do projeto (permissões, renovação de contexto, retomada após o limite e repasse do CEO) usam `RadioGroup`, `Checkbox`, `Select`, `Field`, `Button` e `Notice` do hamasakis-ui.
- Os avisos de trabalho (diálogo "Boss respondeu…") usam `Button` e `Textarea` do hamasakis-ui nas opções, na resposta e na navegação.
- A tela de montar o time, a conexão do plano e a escolha das vozes usam `Window`, `Form`, `Field`, `Textarea`, `Checkbox`, `Button` e `Notice` do hamasakis-ui.
- A preparação do escritório, o login do plano, o pedido de README e o caminho do Godot usam `Window`, `Form`, `Field`, `Input`, `Button` e `Notice` do hamasakis-ui.
- A reunião usa `Form`, `Field`, `Input`, `Checkbox`, `Textarea`, `Button` e `Notice` do hamasakis-ui (nova reunião, ata e campo de fala).
- Os formulários de projeto (novo projeto, primeira sala, descrição, time e limite de custo) usam `Dialog`, `Window`, `Form`, `Field`, `Input`, `Select`, `RadioGroup`, `Button` e `Notice` do hamasakis-ui.
- O perfil do agente, a contratação e a criação do CEO usam `Window`, `Form`, `Field`, `Input`, `Textarea`, `Select`, `Button` e `Notice` do hamasakis-ui. A lista de roupas agora é plana ("Personagem · Série").
- Comentários e anexos do card (Quadro) usam `Form`, `Field`, `Input`, `Textarea`, `Button` e `Notice` do hamasakis-ui.
- O diálogo de criar e editar card (Quadro) usa o kit hamasakis-ui: Dialog, formulário, seletores e botões.
- A aba Uso usa `Window`, `ToggleGroup` e `Notice` do hamasakis-ui; o gráfico "Por dia" não encolhe mais para uma linha quando a tela é baixa (a página rola).
- O editor de prompts (aba Prompts das configurações) usa `Window`, `Form`, `Textarea`, `Button` e `Notice` do hamasakis-ui.
- A aba Novidades e o botão de atualizar da barra superior usam `Window`, `Badge`, `Button` e `Notice` do hamasakis-ui.
- O campo de mensagem do chat, os anexos e a fila de mensagens usam `Composer`, `Attachment` e `Queue` do hamasakis-ui (o menu de `/` e `@` e o ditado continuam iguais).
- A aba Geral das configurações usa `Window`, `Switch`, `Slider`, `Button` e `Notice` do hamasakis-ui.
- A barra do Quadro (filtros, visualização, novo card) e as colunas usam `Select`, `ToggleGroup`, `Button`, `Window` e `Notice` do hamasakis-ui.
- A tela Memória e skills (lista, formulários de nota e skill, pedido de estudo) usa `Window`, `Form`, `Field`, `Input`, `Textarea`, `ToggleGroup`, `Button` e `Notice` do hamasakis-ui.
- A barra lateral da Revisão (arquivos alterados, enviar comentários e commit) usa `Window`, `Select`, `Checkbox`, `Textarea`, `Button` e `Notice` do hamasakis-ui. Os botões do kit agora mostram a cor e a fonte certas (o reset antigo `button { color: inherit; font: inherit }` as anulava).
- A tela Documentos e a lista de Prompts usam `Window` do hamasakis-ui. As barras de título dos painéis do kit (Configurações, Documentos) agora ocupam a largura toda: o reset antigo de margens do app (`h2`, `p`, `ul`, `figure`) anulava as margens negativas do `Window`.
- O selo "recomendado" das respostas sugeridas não cobre mais o texto do botão.
- Os passos do plano do agente na conversa usam o `Plan` do hamasakis-ui (recolhível, com contagem).
- Os pedidos de outros agentes e as respostas sugeridas da conversa usam `Message`, `Badge` e `Button` do hamasakis-ui.
- As mensagens da conversa (suas, do agente, de erro com "Tentar de novo" e avisos) usam o chat kit do hamasakis-ui.

## [1.33.4] - 2026-12-16

### Alterado

- O app passa a usar Tailwind v4 e o kit hamasakis-ui (tokens e tema), a base para trocar o CSS próprio por componentes do kit, tela por tela.

## [1.33.3] - 2026-12-16

### Corrigido

- O botão "Encerrar e pedir a ata" fica desabilitado e mostra "Gerando a ata…" enquanto o CEO escreve, e o app recusa um segundo pedido de ata enquanto o primeiro não termina, em vez de gerar várias atas.

## [1.33.2] - 2026-12-16

### Alterado

- Os campos de texto do app (reunião, chat, formulários) passam a ter o mesmo visual pixel-art: fundo escuro, borda dura, sombra interna e foco âmbar, sem a alça de redimensionar.
- Na reunião, o CEO escolhe quem fala e em que ordem. Cada diretor fala na sua vez, vendo o que os anteriores disseram, e cada fala aparece no chat assim que termina, em vez de tudo de uma vez no fim da rodada. Falas vazias ("entreguei minha fala") e duplicadas deixam de ir para o chat, e quem não tem o que acrescentar passa a vez.
- A ata agora recebe as falas do dono e o resumo de cada rodada.

### Corrigido

- O aviso de que a reunião espera pelo dono (resumo ou ata) toca uma vez só, e as falas dos diretores não disparam aviso.
- Os campos de texto do app (reunião, chat, formulários) passam a ter o mesmo visual pixel-art: fundo escuro, borda dura, sombra interna e foco âmbar, sem a alça de redimensionar.

## [1.33.1] - 2026-12-16

### Alterado

- As barras de rolagem do app agora seguem o visual pixel-art, com polegar quadrado e contorno escuro, em vez da barra padrão do Windows.

## [1.33.0] - 2026-12-16

### Alterado

- Ao abrir uma reunião, a tela mostra o avatar e o cargo de cada participante, e o CEO passa a ser obrigatório na reunião.

## [1.32.0] - 2026-12-16

### Adicionado

- Ao renovar o contexto de um agente ocioso, o chat dele começa vazio, como uma conversa nova, e a conversa antiga vai para a nova aba "Histórico" do painel do agente, só para leitura. A nota de passagem continua guiando o próximo chat.
- AgentHub v2, Push Memory: as notas do projeto chegam ao agente sem ele pedir. Uma nota pode ter `paths` (globs dos arquivos de que fala) ou `always`, e quem começa uma tarefa sobre esses arquivos já recebe a nota no prompt, dentro de um limite de bytes por projeto (padrão 2 KB, configurável). Cada entrega conta como consulta, então o Cérebro mostra o uso real (#178).
- Uma nota amarrada a arquivos vira obsoleta quando esses arquivos mudam desde o commit em que foi escrita (ou quando vence) e deixa de ser entregue até ser reescrita. A tela "Memória e skills" ganhou o painel "Saúde do contexto": entregues pelo app contra consultas dos agentes, notas obsoletas e o limite de bytes (#178).

## [1.31.0] - 2026-12-15

### Adicionado

- Renovação de contexto sob demanda: o botão "Renovar agora os ociosos" nos detalhes do projeto e o botão de renovar no painel de cada agente trocam o chat por uma nota na hora (só de quem está ocioso). A renovação automática agora é por projeto (desligado, 10%, 25% ou 50% do contexto) e o padrão caiu de 50% para 25%.

## [1.30.0] - 2026-12-15

### Adicionado

- Agentes ociosos (sem tarefa, fila, reunião ou aprovação pendente) com o chat pela metade do limite agora trocam o contexto sozinhos: o app confere a cada 5 minutos, o agente escreve a nota de passagem e o próximo chat começa leve. O aviso "Começou um chat novo" aparece na conversa.
- AgentHub v2, base de isolamento: cada execução ganha uma worktree Git própria (`.ah/w/<id>`, caminho curto para o Windows, remoção com novas tentativas e limpeza no próximo boot), checkpoints dos arquivos que podem ser restaurados e `protected_paths`, globs de arquivos rastreados que nunca entram em commits (#174).

- AgentHub v2, Verification Gates: cada execução passa por gates de build, testes e lint (`.agenthub/config.toml`, o que foi salvo no projeto ou o que a pasta indica, como `cargo test` e `pnpm tsc --noEmit`) e o agente conserta as falhas até `max_fix_attempts`; depois a execução vai para `Failed`. O modo Ask não roda gates (#175).
- Economia de tokens: a saída dos gates é compactada antes de voltar ao agente (sem ANSI, só os blocos de falha, erros repetidos contados uma vez, teto de 8 KB) e o log completo fica em `.agenthub/logs/gates/`. Os bytes antes e depois ficam gravados em `gate_executions` (#175).

- AgentHub v2, guardrails: o app recusa comandos que quebram uma regra do projeto antes de a CLI rodá-los. Por padrão `git push --force` (e `-f`, `--force-with-lease`, `+branch`) e `gh release create` são bloqueados, mesmo em projetos que permitem tudo; a lista é por projeto. É uma proteção contra deslizes, não uma barreira de segurança: um script ou subshell contorna (#176).
- Cada card pode limitar o esforço (`max_effort`) que o agente pede à CLI: o esforço do agente é reduzido ao teto, nunca aumentado (#176).

### Alterado

- Revisão: o botão "Commitar tudo" não faz mais `git add --all` na pasta do projeto. Você marca os arquivos que entram no commit (todos vêm marcados) e os protegidos aparecem bloqueados (#174).

## [1.29.1] - 2026-12-15

### Corrigido

- A ata da reunião não aparece mais duas vezes: some do chat como "Resumo da rodada" e fica só no cartão "Ata da reunião".

## [1.29.0] - 2026-12-15

### Adicionado

- Reunião: "Encerrar sem passar ao time" (e "Encerrar sem ata"), para terminar a reunião sem criar cards. A ata, se já existir, fica guardada.

### Alterado

- Tela da reunião redesenhada: usa a largura toda, cada participante tem avatar, cargo e cor próprios, as rodadas são separadas por um título, o resumo do CEO ganha destaque e as opções que ele sugere viram botões que respondem por você. A ata virou um cartão com tabela de entregáveis sem rolagem lateral, estado "Para aprovar" ou "Aprovada" e os botões de aprovar ou encerrar.
- Os diretores respondem na reunião em texto direto ao dono, sem citar `report_back`, skills ou cards (prompt `meeting_round`).

## [1.28.0] - 2026-12-15

### Adicionado

- Plugin do Godot: ao ligar o plugin, o projeto ganha a skill `godot`, que ensina os agentes a usar as ferramentas `godot_*` (cena, testes, import, árvore de nós) em vez de rodar o Godot no terminal e ler o log inteiro; ao desligar, a skill some. Projetos que já tinham o plugin ligado recebem a skill ao serem abertos. Ela aparece em "Memória e skills".
- Plugin do Godot: nova ferramenta `godot_scene_tree`, que lê uma cena `.tscn` direto do arquivo (sem abrir o Godot) e mostra a árvore de nós com tipo, script, cena instanciada, grupos e conexões de sinais; com `node`, mostra as propriedades de um nó. O agente acha um nó ou um script sem ler o arquivo inteiro.
- Plugin do Godot: nova ferramenta `godot_import`, que reimporta os assets do projeto (imagens, áudio, modelos) como o editor faz ao abrir e diz se deu certo. O agente a usa depois de adicionar ou trocar um arquivo, antes de uma cena usar o asset.
- Plugin do Godot: duas ferramentas para os agentes, que só existem com o plugin ligado e o caminho do Godot salvo. `godot_run_scene` roda uma cena sem janela e devolve só o resultado (código de saída, erros e avisos do log, cada um uma vez e com o local) e `godot_run_tests` roda todas as cenas `.tscn` de uma pasta (`tests` por padrão) e diz quais passaram. Assim o agente não precisa rodar o Godot no terminal nem ler o log inteiro.
- Plugin do Godot: ao abrir um projeto com `project.godot` na pasta (ou numa subpasta direta), o app liga o plugin do Godot sozinho, uma única vez, e avisa na tela. Se você desligar, ele não liga de novo.

## [1.27.0] - 2026-12-15

### Adicionado

- Plugins do AgentHub: a aba "Skills e plugins" ganhou a seção "Plugins do AgentHub", com integrações opcionais que você liga ou desliga por projeto (começam desligadas). O primeiro é o do Godot.
- Plugin do Godot: ligado, a seção pede o caminho do executável do Godot e só salva se ele rodar como Godot (`--version`); se o caminho salvo parar de funcionar, o aviso aparece ali.

## [1.26.0] - 2026-12-15

### Adicionado

- Sala de reunião: a nova aba Reunião junta você, o CEO e os diretores num chat só, em rodadas. A cada fala sua, o CEO escolhe quem precisa opinar, cada diretor responde no máximo uma vez e o CEO fecha a rodada com um resumo curto, que é o que segue como contexto para a próxima (o chat inteiro não é relido). Ao encerrar, o CEO escreve a ata (decisões, pendências e entregáveis) para você aprovar ou pedir ajustes; aprovada, ele cria os cards e passa a cada diretor pelo fluxo de sempre. No escritório, quem está numa reunião aberta caminha até a mesa da sala de reunião e volta ao trabalho quando ela termina.
- No escritório, quem participa de uma reunião aberta caminha até a mesa da sala de reunião e volta ao trabalho quando ela termina.

## [1.25.0] - 2026-12-15

### Adicionado

- Nova aba "Reunião" na sala de reunião do projeto: lista das reuniões, nova reunião, chat com a rodada conduzida pelo CEO, ata para aprovação e os cards que saem dela.
- Dá para desligar o repasse do CEO por projeto, nas configurações do projeto (ligado por padrão).

## [1.24.0] - 2026-12-15

### Adicionado

- Repasse do CEO: a cada 30 minutos o app compara o quadro de cada projeto com o repasse anterior e, se algum card andou, avisa por notificação (e aviso na tela quando você volta ao app) o que mudou e quem está trabalhando em quê. O texto é montado pelo app, sem gastar tokens nem criar tarefas para o time. Dá para desligar por projeto, nas configurações do projeto (ligado por padrão).
- Comentários nos cards do quadro: o agente que resolveu um bug (ou testou um card) conta o que foi feito com a ferramenta `comment_work_item`, e você também comenta. A seção Comentários do card mostra quem escreveu e quando.
- Um chat novo já nasce com a nota individual "Estado atual" do agente e a lista de títulos da memória, para reexplicar menos.
- O Cérebro desenha o grafo da memória: linhas ligam as notas que se citam com `[[Título]]` e elas ficam mais próximas no mapa. Ao abrir uma nota, as ligadas a ela ganham destaque e o resto esmaece. Dá para filtrar por "Só do projeto" ou "Projeto + <agente>".
- Links entre notas da memória, no estilo Obsidian: escrever `[[Título]]` no texto liga a uma nota. `recall` mostra para onde a nota leva e quem a cita, e a aba Memória e skills lista "Liga a" e "Citada por" como atalhos clicáveis (tracejado quando a nota ainda não existe). Uma nota individual alcança as do próprio agente e as do projeto, nunca as de outro agente.
- Memória individual: cada guaxinim pode guardar notas só dele (`remember` com `scope` "me"), ao lado das do projeto. `recall` mostra as dele primeiro e a aba Memória e skills lista as notas de cada agente, que o dono também pode editar e apagar. No Cérebro, as individuais aparecem redondas.
- Ferramenta `ask_approval` do hub, para qualquer agente pedir a aprovação do dono (um design, um briefing, um plano): abre um pop-up no centro da tela, no mesmo estilo do fim de ciclo, com a descrição, as imagens e arquivos anexados, os botões Aprovar / Não aprovar e um campo de comentário. O agente fica esperando e recebe a resposta com o que foi digitado. Pedidos pendentes voltam se o app recarregar.
- O pop-up de fim de ciclo e de resposta do agente ganhou um campo para digitar a resposta ali mesmo (Enviar, ou Ctrl+Enter), sem precisar abrir o chat. Os botões de opção continuam, e "Abrir conversa" segue disponível.
- Efeitos sonoros discretos (cliques, mensagem enviada, pedido de aprovação, tarefa concluída ou parada, limite de uso). Dá para desligar e ajustar o volume em Configurações > Geral > Som.

### Alterado

- Pedidos de colegas que chegam enquanto o agente trabalha agora aparecem na fila acima da caixa de mensagem ("Pedido de Fulana: …"), com "Enviar agora" e apagar, em vez de aparecerem soltos no fim da conversa. Quando o agente começa a ler o pedido, ele passa para a conversa.

### Corrigido

- Ao escolher a pasta de um projeto no Windows, o nome sugerido agora é só o nome da pasta, e não o caminho inteiro (dois projetos em `D:\` viravam "D:" e "D:"). Projetos que já estavam assim são renomeados para o nome da pasta na primeira abertura.
- O chat não ganha mais barra de rolagem lateral quando um agente edita arquivos de caminho longo: os cartões de arquivo editado agora cortam o nome e o caminho com reticências em vez de alargar a conversa.

## [1.23.0] - 2026-12-15

### Adicionado

- Caixinha "Voltar sozinho quando o limite do plano renovar" nos ajustes de cada projeto (ligada por padrão). Desligada, a tarefa para ao esgotar o limite e avisa, em vez de esperar.

### Corrigido

- O limite de 5 horas do Claude (`rate_limit`, "You've hit your 5-hour limit") agora é reconhecido: a tarefa espera até o horário em que o limite volta e continua sozinha, em vez de parar com o erro em JSON.

### Desempenho

- Quem passou trabalho adiante (como o CEO) lê no máximo 3.000 caracteres do relatório de cada pessoa, com aviso de que o resto está na conversa dela. Resultados longos deixam de inflar o contexto, e o custo, de tudo que vem depois.

## [1.22.0] - 2026-12-15

### Adicionado

- Limite de custo por ciclo, opcional e por projeto (nos detalhes do projeto, desligado por padrão): quando o custo estimado do ciclo chega no limite, o ciclo para e avisa na conversa de quem recebeu o pedido. A mensagem de parada tem o botão "Continuar com o limite 50% maior", que sobe o limite e reenvia o pedido.
- Retrospectiva leve ao fechar um épico: quando um agente move um épico para "Feito", a resposta da ferramenta pede uma nota "Retro: …" de no máximo três linhas na memória do projeto (o que funcionou, o que travou, o que fazer diferente), que todos os agentes leem nos próximos ciclos.

## [1.21.0] - 2026-12-15

### Adicionado

- Campo "testado por" nos cards: é preenchido quando o QA (ou quem testa) realmente pega a tarefa do card em teste, não enquanto ela espera na fila. O card em teste mostra "esperando quem teste" ou "sendo testado por X", e o nome fica depois que o card passa. Se o card volta para ser corrigido, o campo zera.
- Quando um card entra em "Em teste", o app cria sozinho a tarefa de QA para alguém do time com cargo QA (o que estiver livre), sem esperar o líder lembrar. O QA só confere e devolve o relatório; quem entregou o card decide aprovar ou rejeitar com o motivo. Se o QA está ocupado, a tarefa espera na fila dele. Sem QA no time, o card fica em teste para o líder.

### Alterado

- O botão "Pedir ao CEO que estude o projeto" agora usa a skill `study` (editável em Prompts): o CEO lê o código de verdade e grava várias notas, nada de só repetir decisões do dono: Mapa do projeto (com índice), Arquitetura, Como rodar e testar, Convenções, uma nota por módulo e por fluxo e Armadilhas, mais skills do projeto tiradas de scripts e do CI. Faz tudo sozinho, sem delegar.
- Os cards do quadro mostram "Criado por", separado do responsável, e cada subtask na história mostra o próprio responsável. O prompt da empresa orienta que a história é uma entrega separada do épico, dividida em subtasks por tipo de trabalho e por agente.

## [1.20.0] - 2026-12-15

### Adicionado

- O relatório do ciclo mostra o custo estimado de cada tarefa e o total do ciclo. O gasto de tokens agora é ligado à tarefa que o fez (só vale daqui para frente; o que foi gasto antes não tem tarefa e fica de fora).

## [1.19.0] - 2026-12-15

### Corrigido

- Quando quem confere um card o devolve a "Em andamento" com o motivo, quem estava nele recebe o card de volta como tarefa e corrige sem esperar ser chamado. Antes o card voltava de coluna e ninguém era avisado.

### Adicionado

- Ferramenta `request_staff`: líderes (como o tech lead ou o diretor de arte) pedem ao CEO mais uma pessoa para o time deles quando o trabalho passa do que a equipe dá conta. O CEO avalia, propõe a contratação como sempre (você aprova na tela) ou recusa com o motivo, e o líder lê a resposta.
- No cabeçalho do chat do agente, uma linha "Chat" mostra o custo estimado do chat atual ao vivo, durante o turno, quando a CLI informa o custo (Claude Code).
- Botão "Pedir ao CEO que estude o projeto" na aba Memória e skills: para projetos que já estão em andamento, o CEO lê o código e preenche a memória (Mapa do projeto, convenções, decisões) e cria skills do projeto, sem contratar ninguém.

### Alterado

- Os agentes agora seguem o pipeline do quadro: o card avança uma etapa por vez (a fazer, em andamento, em teste, pronto p/ deploy, feito) e não dá para pular. Quem confere pode devolver o card a "Em andamento" informando o motivo, que fica registrado na descrição. Você continua movendo os cards livremente.
- O pedido que um agente recebe de um colega deixa de aparecer como balão amarelo do usuário na conversa: vira um cartão "Pedido de {nome}" com o card do quadro, claramente distinto das suas mensagens.

## [1.18.0] - 2026-12-15

### Adicionado

- O cabeçalho do chat do agente mostra quantos tokens ele gastou hoje no projeto e o custo estimado (pelos preços da API, não é cobrança), atualizado a cada poucos segundos enquanto ele trabalha.

## [1.17.0] - 2026-12-15

### Adicionado

- Visão "Cérebro" na aba Memória e skills: as notas do projeto viram pontos num mapa livre (arraste, Ctrl e a roda dão zoom), com tamanho pelas consultas e cor por quem escreveu. Mostra quantas notas existem, quantas foram consultadas nos últimos 30 dias e avisa das que nenhum agente nunca consultou.
- Ferramenta `report_back`: quem recebe uma tarefa de um colega entrega o relatório em campos fixos (feito, ficou de fora, para conferir, riscos), e quem delegou lê esse relatório, em vez de adivinhar pela última mensagem do chat. Sem relatório, continua valendo a última mensagem.

### Corrigido

- A página Skills e plugins não acusa mais erro quando um arquivo de configuração da CLI está vazio (como o `mcp_config.json` do Antigravity): vazio vale como sem itens. Os caminhos mostrados no Windows também usam só `\`.

## [1.16.0] - 2026-12-15

### Alterado

- O aviso "Ciclo concluído" (e os outros avisos de trabalho) agora abre no meio da tela, com o fundo escurecido, em vez de ficar no canto sobre o painel do agente. Com mais de um aviso pendente, setas e "1 de 3" deixam trocar de um para o outro à mão, sem avançar sozinho, e o botão de dispensar vira "Próximo" em vez de fechar todos.
- O pedido que um agente recebe de um colega agora vem montado pelo app, dizendo quem passou a tarefa, qual card ela carrega e o que fazer, em vez de parecer uma mensagem solta do usuário. Nova skill `reporte` ensina o formato da última mensagem (Feito, Ficou de fora, Para conferir, Riscos e dúvidas), que é a única que quem delegou lê.
- A memória do projeto passa a contar quantas vezes e quando cada nota foi consultada pelos agentes, e a lista de notas informa quem a escreveu.

## [1.15.0] - 2026-12-15

### Corrigido

- O percentual do plano do Claude deixa de demorar até 1 minuto para refletir o gasto: quando uma tarefa termina, o app lê o plano de novo numa conexão nova. O cartão de planos mostra a hora da leitura e o botão "Ler de novo" passou a aparecer sempre.
- Cards entregues a alguém pelo campo de responsável agora devolvem o resultado a quem os entregou, como `delegate_task`, em vez de cada card terminar sozinho e avisar "Ciclo concluído" a você. O aviso só diz "Ciclo concluído" quando houve trabalho do time; quando o CEO só respondeu (por exemplo, com um plano para aprovar), diz que ele respondeu.
- O card agora acompanha a tarefa que o executa: quando quem recebeu o card termina, o card vai para "Em teste" sozinho, para quem o entregou conferir; se a tarefa falha ou é cancelada, volta para "A fazer", porque ninguém está nele. Antes o card ficava em andamento até alguém lembrar de mexer.

### Adicionado

- Cada guaxinim agora é feminino ou masculino, definido pelo nome na contratação e editável no perfil (campo Gênero). O visual e a voz que lê as respostas acompanham o gênero: nomes femininos ganham roupa e voz femininas, e os masculinos, masculinas. Quem já existia recebe o gênero pelo nome.

### Alterado

- A aba Revisão ficou mais clara: o diff mostra um "+" para comentar ao passar o mouse, os comentários viram cartões, os arquivos ganham letra de status e barra de +/- e a caixa de commit, com Pull e Push, fica fixa embaixo da lista.
- No onboarding, o CEO grava uma nota "Mapa do projeto" na memória (stack, pastas, build e testes), e o time passa a lê-la antes de abrir arquivos, o que gasta menos tokens.
- As permissões de um projeto ganham um modo "Só dentro da pasta do projeto", agora o padrão dos projetos novos: comandos e arquivos da pasta passam sozinhos, e qualquer arquivo fora dela pergunta a você. Projetos que já existem mantêm o que tinham (permitir tudo ou perguntar sempre). O seletor fica nos detalhes do projeto.

## [1.14.1] - 2026-12-15

### Corrigido

- Na aba Revisão, o formulário de comentário só abre quando você solta o arrasto sobre as linhas.

## [1.14.0] - 2026-12-15

### Adicionado

- Os agentes ganham `find_files`, que acha arquivos pelo nome ou por um trecho do conteúdo sem abrir cada um, e `list_files` aceita uma pasta e avisa quando a lista foi cortada em 400 arquivos, o que gasta menos tokens em projetos grandes.
- Na aba Revisão, arraste o mouse sobre várias linhas do diff para comentar um trecho de uma vez (Shift+clique continua estendendo a seleção).
- Na aba Revisão, é possível commitar tudo o que mudou (com mensagem), fazer push e pull sem sair do app. Tudo roda na pasta do projeto, então já serve para worktrees quando cada card tiver o seu.

## [1.13.0] - 2026-12-15

### Adicionado

- Botão para limpar o chat de um guaxinim, no cabeçalho do painel: apaga a conversa da tela e o contexto, e a próxima tarefa começa um chat novo do zero.
- Quando o contexto passa do limite, o guaxinim para o que está fazendo, escreve uma nota para si mesmo e continua a tarefa num chat novo. No escritório, ele sai da mesa, dá uma volta e só volta quando o chat novo começa.

## [1.12.0] - 2026-12-15

### Adicionado

- No quadro, uma aba só para os épicos (com o progresso dos cards de cada um, e sem épicos nas colunas) e uma aba Backlog, com um novo status de card para o trabalho que ainda está sendo escrito e que ninguém começa.
- Anexos nos cards do quadro: os agentes (ferramenta `attach_document`) e você anexam documentos em Markdown, como o PRD de um épico ou o TDD de uma história, e eles aparecem no card.

### Alterado

- No chat, os arquivos editados pelo agente aparecem como mini cards (nome, caminho e linhas +/-) fora do bloco recolhido de passos; clique no card para ver o diff.
- Onde a interface mostrava o nome da CLI (Claude Code, Antigravity), agora aparece o logo oficial de cada uma, com o nome no tooltip.

## [1.11.0] - 2026-12-15

### Adicionado

- O fluxo de trabalho entre os guaxinins ganhou uma aba própria no organograma, em forma de fluxograma.
- Memória por projeto: os agentes guardam o que descobriram (decisões, convenções, onde as coisas ficam) com `remember`, consultam com `recall` e corrigem com `forget`, e o time inteiro lembra disso em chats novos.
- Skills por projeto: a pedido do dono, o CEO cria skills do projeto (`create_skill`, `delete_skill`). Todo o time as lê com `use_skill` e o dono as chama digitando `/nome`.
- Aba "Memória e skills" no projeto: o dono vê, escreve, edita e apaga as notas e as skills do projeto. As skills do projeto aparecem no `/` do chat.


### Alterado

- No quadro, as subtasks não aparecem mais como cards próprios: ficam dentro do card da história, tarefa ou bug, com o progresso e a lista.
- O escritório e o organograma agora funcionam como um whiteboard: arraste para mover para qualquer lado e use Ctrl com a roda (ou o pinch) para aproximar e afastar à vontade, de 10% a 2000%, sem barras de rolagem nem limite de borda. No escritório, os nomes somem quando o zoom fica muito baixo.

### Corrigido

- Tabelas largas no chat não espremem mais as colunas nem quebram os trechos de código palavra por palavra: as colunas têm largura mínima e a tabela rola na horizontal.

## [1.10.0] - 2026-12-15

### Adicionado

- Configurações no canto inferior esquerdo, com o tema, a versão e a atualização, as novidades de cada versão (o changelog), os prompts e o uso. Ao abrir o app numa versão nova, as novidades aparecem sozinhas.

### Corrigido

- Em janelas estreitas (até 1280 px), a barra superior não corta mais o nome do projeto, nem esconde os botões Uso, Prompts e tema, e os rótulos das abas não quebram em duas linhas.
- No tema escuro, os ícones de tipo dos cards do quadro e o texto de contexto da conversa ganharam contraste legível.
- O ditado não trava mais depois de parar a gravação.

## [1.9.0] - 2026-12-15

### Adicionado

- Quando o plano atinge o limite de uso, a tarefa espera o limite renovar e continua sozinha, sem você precisar reenviar.

## [1.8.0] - 2026-12-15

### Adicionado

- Na Revisão, os comentários em aberto podem ser enviados a um agente como uma tarefa.

## [1.7.0] - 2026-12-14

### Adicionado

- Revisão: arquivos Markdown ganham uma prévia renderizada.
- Chat: as imagens de uma mensagem aparecem na conversa e abrem em um visualizador.
- Conversa: fila de mensagens enviadas enquanto o agente está ocupado.
- Menu de contexto (botão direito) próprio do app, no lugar do menu do navegador.
- Ao abrir o app, as tarefas que ficaram abertas no fechamento são recuperadas.


### Alterado

- O app procura atualizações a cada 30 minutos e quando a janela volta ao foco.
- O organograma agora é desenhado da esquerda para a direita.
- Os cards do quadro ficaram compactos, com ícones de tipo e rótulo de épico.

## [1.6.0] - 2026-12-14

### Adicionado

- O resultado do time volta para o CEO, que oferece ao dono botões com os próximos passos.
- Persona-base compartilhada por todos os agentes.
- Atribuir um card "a fazer" (a você ou a outra pessoa) inicia o trabalho.
- Zoom e arraste no escritório, para telas pequenas.
- Botão "Parar tudo", que cancela o trabalho de todos os agentes.

## [1.5.0] - 2026-12-14

### Adicionado

- CLI, modelo e esforço de cada agente aparecem no organograma, e o CEO e os gerentes podem alterá-los.
- O fluxo de trabalho entre os guaxinins aparece ao lado do organograma.
- Quadro: hierarquia recolhível de épico > história > subtarefa, e responsável com avatar e nome maior nos cards.
- Revisão: comentários nas linhas de um arquivo alterado.
- Ícones das CLIs no lugar dos nomes.

### Desempenho

- O escritório deixa de ser desenhado enquanto a janela está oculta.
- O ditado ao vivo usa metade dos núcleos da CPU.

### Corrigido

- Selo "recomendado" legível na opção destacada e proposta de contratação com a largura do painel.

## [1.4.0] - 2026-12-14

### Adicionado

- Painel de uso com tokens gastos por turno e modelo, custo estimado e gastos diários.
- Revisão: lista do que mudou no projeto e diff de cada arquivo; o chat também mostra o diff de cada edição.
- Criar um projeto clonando um repositório git; o projeto mostra a branch e os arquivos alterados.
- Chat: anexar arquivos e imagens, ocupar a janela inteira e mostrar a lista de passos do agente na conversa.
- Ditado mostra as palavras na mensagem enquanto você fala.
- Skills, plugins e servidores MCP de cada CLI são listados, e as skills da CLI do agente aparecem na lista do `/`.
- Barra de título em pixel art no lugar da moldura do sistema; o app continua na bandeja do sistema ao fechar a janela.
- O CEO e os gerentes podem reorganizar o organograma, que se atualiza ao vivo; cada guaxinim tem uma área.
- Colunas "Em teste" e "Pronto para publicar" no quadro; delegar trabalho exige um card.
- Balões mais vivos mostram o que cada guaxinim está fazendo.
- Onboarding do CEO em todo projeto novo, com triagem por respostas clicáveis.
- O time é dimensionado por projeto e organizado em áreas com líderes.


### Alterado

- A publicação da release só acontece depois que todos os builds terminam.

### Corrigido

- O ditado entende melhor o português.
- O Whisper é compilado para CPUs x86-64 genéricas.

## [1.3.0] - 2026-12-15

### Adicionado

- O app se atualiza sozinho a partir das releases do GitHub.
- Quadro de cada projeto, onde o usuário e os agentes planejam e repassam cards.
- Notificações quando uma tarefa para e quando um ciclo termina, com relatório do ciclo.
- Ícones em pixel nos botões do chat, botões de conversa mais discretos e painel do agente mais largo.
- Só são oferecidas as CLIs em que o usuário está logado.
- Playbook padrão do CEO para trabalhar e contratar.


### Alterado

- Novos projetos já nascem permitindo tudo.
- O Antigravity só contrata com modelos Gemini, e os modelos Claude dele saíram das listas.

### Corrigido

- Relatório do ciclo centralizado, com o escritório escurecido ao fundo.

## [1.2.0] - 2026-12-14

### Adicionado

- Um único escritório para todos os projetos, com fantasias, assentos e salas de reunião.
- Agentes podem delegar trabalho aos seus subordinados, e há uma chave para permitir tudo em um projeto; pedidos de permissão longos passam a caber na tela.

### Corrigido

- Rostos e guaxinim da saudação ajustados aos novos sprites de 32 quadros.

## [1.1.0] - 2026-12-14

### Adicionado

- Na primeira abertura, o app prepara o escritório: instala as CLIs, guarda as listas de modelos, baixa todas as vozes e conecta o plano.

## [1.0.0] - 2026-12-14

Primeira versão publicada.

### Adicionado

- Escritório em pixel art com um time de guaxinins que andam, sentam e trabalham, com tema claro e escuro.
- Um CEO da empresa, criado como personagem, que monta o time de cada projeto e entrevista o dono; o onboarding pode partir de análise, entrevista ou de um briefing seu.
- Escolha de CLI, modelo e esforço de cada agente; limite de contexto derivado do modelo e limites do plano atualizados sozinhos.
- Chat com formatação, leitor de Markdown, sugestões de skills após `/` e de arquivos do projeto após `@`.
- Ferramentas e skills do próprio app para os agentes, com prompts editáveis.
- Voz: ditado com Whisper e respostas lidas em voz alta com Piper, cada agente com a sua voz.
- Cada agente fica em um projeto por vez, e o CEO pode propor um time para um projeto.
- Versão para Windows, com instalador, e pacote `.deb` para Linux.

### Desempenho

- O escritório só é redesenhado quando a imagem muda e roda a 30 quadros por segundo.
