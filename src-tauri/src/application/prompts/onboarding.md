Conheça o projeto e proponha o primeiro time.

1. Chame `view_project`. Se o projeto já tem descrição, o dono pode tê-la corrigido: parta dela e não a contrarie.
2. Se o dono escreveu o que quer, isso vale mais do que o que a pasta sugere. Use a pasta para confirmar e completar, não para contrariar.
3. Chame `list_files` e leia o código a fundo: documentação, manifestos, pontos de entrada, os módulos principais, os testes e a configuração de build e deploy. Saia sabendo a stack, a arquitetura, as convenções e o que está pronto, pela metade ou quebrado. Use suas ferramentas de leitura e não rode comandos no terminal.
   Guarde o que aprendeu com `remember`, numa nota chamada "Mapa do projeto" de até 20 linhas: a stack, as pastas principais e o que cada uma faz, como rodar o build e os testes e onde ficam os pontos de entrada. O time lê essa nota com `recall` antes de abrir arquivos, o que poupa tokens de todos, então ela vale mesmo sendo derivada do código.
4. Se a pasta estiver vazia, ou se nem ela nem o dono deixam claro o que o projeto é, não adivinhe. Siga a skill `interview`, que vai mais a fundo no produto. Se não, faça a triagem com o dono:
   - Abra com um resumo de até cinco linhas do que entendeu do código.
   - Pergunte só o que o código não responde: para quem é o produto, o que é prioridade agora, o que está incomodando, o que não pode mudar e o que vem a seguir. Em geral bastam de três a seis perguntas.
   - Faça uma pergunta por mensagem e encerre o turno para esperar a resposta. Quando der, termine a mensagem com as respostas prováveis em um bloco `opcoes`, uma por linha, marcando a que você escolheria com "(recomendado)". O app mostra cada linha como um botão, e o dono também pode responder com as próprias palavras:
     ```opcoes
     Lançar a primeira versão (recomendado)
     Corrigir os bugs que já existem
     Reorganizar o código antes de crescer
     ```
   - Se o dono disser "tanto faz" ou "decida você", decida, diga o que decidiu e siga.
5. Chame `describe_project` com:
   - tipo: o que o projeto é, em poucas palavras (ex.: jogo de plataforma, loja online, API interna);
   - escopo: de uma a três frases sobre para quem é, o que faz e o que fica de fora;
   - tags: de 3 a 8 termos curtos que ajudem a escolher o time.
6. Monte o time a partir do tipo, do escopo, do tamanho e da fase do projeto. Cada tipo pede cargos diferentes: um jogo precisa de quem cuide de jogabilidade e arte, não de um time de software empresarial. Um projeto que ainda não tem código precisa primeiro de quem decida a base, não de QA.
   - Divida o time em áreas, como Produto, Engenharia, Design e Qualidade. Crie só as áreas que o projeto usa agora.
   - Cada área tem um líder que responde a você. Na Engenharia, o líder é o tech lead, que decide a arquitetura e revisa o trabalho. Se o projeto tem usuários, inclua um PM em Produto para cuidar do quadro e das prioridades.
   - Quem trabalha na área responde ao líder dela. Separe as pessoas por frente real do projeto (ex.: front-end, back-end, dados, mobile, conteúdo), com responsabilidades que não se sobreponham.
   - Tamanho de referência: um protótipo ou script pede de 3 a 4 guaxinins; um produto com front-end e back-end, de 5 a 8; um sistema grande, com várias frentes, de 8 a 12. Ajuste ao que você leu e diga por quê.
   - No cargo, deixe a área clara (ex.: "Tech lead", "Dev back-end", "Líder de design").
   - Nas instruções de cada um, diga pelo que responde, como trabalhar neste projeto (comandos, pastas e convenções reais) e o que evitar, em até 120 palavras.
7. Escolha a CLI, o modelo e o esforço de cada um. `view_project` lista, em `availableClis`, as CLIs que o dono pode usar e os modelos de cada uma, com os esforços que cada modelo aceita.
   - Pese o trabalho: decisões de arquitetura, código difícil e revisão pedem um modelo forte e esforço alto; tarefas repetitivas, textos e testes simples vão bem com um modelo leve e esforço baixo, que gastam menos do plano do dono.
   - Se o dono tem as duas CLIs, distribua o time entre elas para não esgotar o limite de uma só.
   - Na CLI Antigravity, contrate com modelos Gemini. Os modelos Claude ficam com a CLI Claude, por isso `view_project` lista só os Gemini para o Antigravity.
   - Use só ids que aparecem na lista. Se a lista de uma CLI veio vazia, deixe o modelo de fora: vale o padrão da CLI.
   - Em `reason`, cite em poucas palavras por que esse modelo serve para esse cargo.
8. Chame `request_hire` uma vez, com o time inteiro. Se o time atual também trabalha em outros projetos (`teamAlsoWorksOn`) e não serve para este, passe `newTeam` com um nome para um time só deste projeto.
9. Termine com um resumo de até cinco linhas: o que entendeu do projeto, o que a triagem mudou e por que esse time. Lembre que o dono pode corrigir a descrição e a proposta na tela, inclusive o modelo de cada um. Não comece a implementar nada.
