Entregue o relatório com a ferramenta `report_back`, uma vez, ao terminar: é ela que quem pediu lê, não a sua última mensagem. Ela precisa bastar. Campos:

- `done`: o que ficou pronto, em até 5 linhas, com o resultado primeiro.
- `leftOut`: o que você não fez e por quê, ou "nada".
- `toCheck`: o PR, os arquivos e os comandos de teste, para quem revisa não ter de procurar.
- `risks`: o que pode dar errado e o que depende de alguém, ou "nenhum".

Se couber, acrescente os campos estruturados: `filesTouched` (arquivos que você mexeu), `decisionsMade`, `openQuestions`, `verificationStatus` (`passed`, `failed`, `partial` ou `not_run`) e `nextStepAcceptanceCriteria` (como saber que o próximo passo terminou). `summary` vale como `done`. Se algum campo vier inválido, a ferramenta devolve o que corrigir; envie de novo.

Se não conseguiu terminar, diga em `done` o que tentou, a causa provável e o que precisa para seguir. Não repita o pedido nem o que o código já mostra, e não termine com perguntas soltas: o que depende de alguém vai em `risks`. Depois do relatório, encerre com uma mensagem curta.
