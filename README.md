# AgentHub

Escritório isométrico onde cada projeto é uma sala e cada agente de CLI (Claude Code, Antigravity) é um guaxinim com um cargo, capaz de delegar tarefas pelo organograma.

App desktop em Rust (Tauri) + React. O desenho completo está em [docs/design.md](docs/design.md).

## Agentes

O app usa as CLIs instaladas na sua máquina. O login pode ser feito nelas ou pelo painel Planos:

- **Claude Code**: precisa também do adaptador, `npm install -g @agentclientprotocol/claude-agent-acp@0.117.1`
- **Antigravity**: o comando `agy` no PATH

## Desenvolvimento

Requer Rust, Node, pnpm, as [bibliotecas do Tauri](https://tauri.app/start/prerequisites/) e o `cmake`, para compilar o Whisper (`sudo apt install cmake`).

- `pnpm install` e `pnpm tauri dev`: abre o app
- `pnpm lint`, `pnpm test` e `pnpm build`: verifica o frontend
- `cargo test` em `src-tauri/`: testes do núcleo
- `AGENTHUB_VOICE_DIR=<pasta> cargo test --test voice -- --ignored`: baixa os modelos de voz (cerca de 400 MB) e confere que o que o Piper fala o Whisper entende

Os dados ficam em `~/.local/share/dev.hamasaki.agenthub/agenthub.db`, e os modelos de voz em `voice/`, na mesma pasta.
