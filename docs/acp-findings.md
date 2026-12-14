# Achados do protótipo ACP

Testado em 2026-12-14 com `claude-agent-acp` 0.117.1 (Claude Code 2.1.346) e `agy` 1.5.24, protocolo v1, via stdio.

| Capacidade | Claude | Antigravity |
|---|---|---|
| Usa o login já existente | sim | sim |
| Texto em streaming e eventos de ferramenta | sim | sim |
| MCP injetado em `session/new`, com token por variável de ambiente | sim | sim |
| Permissão negada impede a ação (comando e arquivo) | sim, no modo `default` | sim, no modo `default`, fora de `/tmp` |
| `session/cancel` encerra com `cancelled` e a sessão continua utilizável | sim | sim |
| `session/resume` em um processo novo mantém o contexto | sim | sim |

## O que o runtime precisa fazer

- **Forçar o modo manual.** O Claude abriu a sessão em `auto`, sem perguntar nada. Chamar `session/set_mode` com `default` logo após `session/new`, nos dois.
- **Instruções do cargo** vão no `session/new`, em formatos diferentes:
  - Claude: `systemPrompt: { mode: "append", content: [{ type: "text", text }] }`
  - Antigravity: `_meta: { antigravity: { systemPrompt: { append: text } } }`. O formato do Claude é ignorado sem erro.
- **Ferramentas MCP próprias.** O Antigravity pede permissão para elas, com `toolCall.name` igual a `mcp_agenthub_<ferramenta>`. O app aprova só esses nomes.
- **Opções de permissão variam.** O Claude oferece `allow_always` em alguns casos; o Antigravity só ofereceu `allow_once` e `reject_once`. A tela deve mostrar as opções recebidas.
- **Títulos de ferramenta** podem faltar em `tool_call_update`. Guardar o último título por `toolCallId`.
- **Notificações extras** (`quota/status_update`, `auth/status_update`) devem ser ignoradas sem erro.
- **Visitantes.** Sessões abertas pelo adaptador aparecem em `claude agents --json` como `interactive`. Filtrar pelo `sessionId`.

## Cuidados

- O Antigravity grava arquivos em `/tmp` sem pedir permissão. Não usar `/tmp` como pasta de projeto nem para testar permissões.
- Regras de permissão que o usuário já salvou em cada CLI continuam valendo: o que está liberado lá não gera pedido no app.
- O primeiro turno do Claude carregou cerca de 62 mil tokens de contexto antes de qualquer trabalho. Cada agente Claude novo paga esse custo.

## Não verificado

- Como o uso pelo adaptador é cobrado na conta Claude.
- Formato do pedido de permissão do Claude para ferramentas MCP no modo `default`.
