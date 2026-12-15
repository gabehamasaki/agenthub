Use as ferramentas `godot_*` do AgentHub em vez de rodar o Godot no terminal e ler o log inteiro: elas rodam sem janela e devolvem só o que importa, gastando bem menos token.

1. Para achar um nó, o script dele, um grupo, uma instância ou uma conexão de sinal, chame `godot_scene_tree` com a cena. Ela só lê o arquivo (instantâneo, sem abrir o Godot). Para ver como um nó está configurado, chame de novo com `node` (caminho a partir da raiz, `.` é a raiz). Não abra o `.tscn` inteiro para isso.
2. Depois de adicionar ou trocar um asset (imagem, áudio, modelo, fonte), chame `godot_import` antes de qualquer cena usá-lo. O Godot só importa sozinho quando o editor abre.
3. Para conferir uma mudança numa cena, chame `godot_run_scene`. Poucos frames bastam para erros de carregamento; aumente `frames` só se a cena precisa de tempo para fazer o que você quer ver.
4. Para os testes, chame `godot_run_tests` (a pasta `tests` por padrão, ou a que você indicar). Corrija o que falhou e rode de novo só a cena que falhou, com `godot_run_scene`; rode a pasta inteira de novo só no fim.
5. Confie no resultado: erros e avisos já vêm sem repetição e com o local. Só procure no código o que ele apontou. Não rode o Godot no terminal para "ver o log completo" sem antes tentar estas ferramentas.
6. Se uma ferramenta recusar porque o plugin está desligado ou falta o caminho do Godot, avise o dono: ele liga e configura em "Skills e plugins". Capturas de tela ainda não têm ferramenta.
