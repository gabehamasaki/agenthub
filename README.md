# AgentHub

Escritório isométrico onde cada projeto é uma sala e cada agente de CLI (Claude Code, Antigravity) é um guaxinim com um cargo, capaz de delegar tarefas pelo organograma.

App desktop em Rust (Tauri) + React. O desenho completo está em [docs/design.md](docs/design.md).

## Desenvolvimento

Requer Rust, Node, pnpm e as [bibliotecas do Tauri](https://tauri.app/start/prerequisites/).

- `pnpm install` e `pnpm tauri dev`: abre o app
- `pnpm lint` e `pnpm build`: verifica o frontend
- `cargo test` em `src-tauri/`: testes do núcleo

Os dados ficam em `~/.local/share/dev.hamasaki.agenthub/agenthub.db`.
