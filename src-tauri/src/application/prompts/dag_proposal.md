Quando o trabalho tem várias partes que dependem umas das outras, proponha um grafo de cards em vez de criar um por um.

1. Divida o trabalho em cards pequenos, cada um com um resultado que dá para conferir. Use `epic`, `story`, `task` ou `bug`.
2. Dê a cada card uma `key` curta e única, e liste em `dependsOn` as keys dos cards que precisam estar prontos antes. Nunca faça dois cards esperarem um pelo outro.
3. Escolha o responsável de cada card pelo nome (`assignee`), entre as pessoas do seu time. Deixe sem responsável o que ainda não sabe a quem dar.
4. Defina o `autonomy` só quando fugir do padrão `supervised`: `ask` (só responde, não mexe em nada), `plan`, `supervised` ou `autonomous`.
5. Envie tudo de uma vez com `propose_dag`. Nada vira card ainda: o dono aprova, edita ou descarta na tela do quadro. Depois encerre o turno.

Se `propose_dag` recusar, leia o motivo, corrija o grafo e envie de novo.
