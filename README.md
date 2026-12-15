<p align="center">
  <img src="docs/assets/logo.png" alt="Três guaxinins trabalhando num pedaço de escritório isométrico" width="320">
</p>

<h1 align="center">AgentHub</h1>

<p align="center">Um escritório isométrico onde cada agente de CLI é um guaxinim com cargo, mesa e voz.</p>

Rodar vários agentes ao mesmo tempo, cada um no seu terminal, não deixa ver quem está trabalhando, quem está parado e quem espera uma permissão. No AgentHub, cada projeto é uma sala e cada agente (Claude Code ou Antigravity) é um guaxinim do time. Você conversa com ele, aprova as permissões e acompanha o trabalho pela sala.

![A sala do projeto Pulo, com o time e a conversa da Nina aberta](docs/assets/screenshot.png)

## O que já faz

- **Salas e times.** Cada projeto é uma sala. Um time pode atender vários projetos, mas cada guaxinim trabalha em um por vez, e as outras salas mostram onde ele está.
- **CEO e onboarding.** O primeiro guaxinim é o CEO. Ele lê o projeto, entrevista você ou parte do que você escreveu, e propõe o time, com a CLI, o modelo e o esforço de cada um. Você revisa antes de contratar.
- **Conversa.** Respostas em Markdown, código colorido, ações agrupadas, `/` para skills e `@` para arquivos.
- **Permissões.** Todo pedido do agente chega a você, com as opções que ele ofereceu. Se preferir, dá para permitir tudo em um projeto: ali ninguém pergunta, até você desligar.
- **Delegação.** O CEO e os líderes passam tarefas a quem responde a eles, esperam o resultado e conferem antes de responder.
- **Quadro.** Épicos, histórias, tasks, subtasks e bugs por projeto. O CEO e os líderes planejam ali e passam os cards a quem responde a eles; você também cria e move cards.
- **Contexto e planos.** Uso de contexto por guaxinim, troca de sessão com nota de passagem, e os limites de 5 horas e semanal de cada CLI.
- **Voz.** Dite mensagens (Whisper) e ouça as respostas (Piper), cada guaxinim com sua voz. Tudo roda na sua máquina; os modelos são baixados na primeira vez, depois de você aceitar.

O plano completo, com as próximas entregas, está em [docs/design.md](docs/design.md).

## Instalar

Baixe o instalador da [última versão](../../releases/latest):

- **Linux**: o `.deb`, instalado com `sudo apt install ./AgentHub_*_amd64.deb`
- **Windows**: o `AgentHub_*_x64-setup.exe`. Os agentes usam as CLIs instaladas no próprio Windows, não as do WSL.

## Agentes

O app usa as CLIs instaladas na sua máquina. O login pode ser feito nelas ou pelo painel Planos:

- **Claude Code**, pelo adaptador `@agentclientprotocol/claude-agent-acp` 0.117.1
- **Antigravity**, pelo comando `agy`

Se faltar alguma, a primeira abertura tem um botão que instala e depois pede o login. Uma das duas já basta.

## Desenvolvimento

Requer Rust, Node, pnpm, as [bibliotecas do Tauri](https://tauri.app/start/prerequisites/) e o `cmake`, para compilar o Whisper (`sudo apt install cmake`).

- `pnpm install` e `pnpm tauri dev`: abre o app
- `pnpm lint`, `pnpm test` e `pnpm build`: verifica o frontend
- `cargo test` em `src-tauri/`: testes do núcleo
- `AGENTHUB_VOICE_DIR=<pasta> cargo test --test voice -- --ignored`: baixa os modelos de voz (cerca de 400 MB) e confere que o que o Piper fala o Whisper entende

Os dados ficam em `~/.local/share/dev.hamasaki.agenthub/agenthub.db`, e os modelos de voz em `voice/`, na mesma pasta. Os sprites e a logo são desenhados com o NoctAssetForge; as fontes estão em [art/](art/).

## Publicar uma versão

1. Atualize a versão em `package.json`, `src-tauri/Cargo.toml` e `src-tauri/tauri.conf.json`.
2. Crie e envie a tag com a mesma versão:

```bash
git tag v0.2.0 && git push origin v0.2.0
```

O workflow [release](.github/workflows/release.yml) compila o app no Linux e no Windows e cria a release como rascunho, com o `.deb` e o `-setup.exe` anexados. Revise e publique pelo GitHub. Se a tag não bater com a versão do app, o workflow para antes de compilar. Para só compilar, sem release, rode o workflow pela aba Actions; os instaladores ficam nos artefatos da execução.
