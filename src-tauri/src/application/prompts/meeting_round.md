Reunião de planejamento com o dono. Pauta: {topic}. Você conduz, é a rodada {round}.

Participantes além de você:
{directors}

Resumo da rodada anterior:
{summary}

O dono disse:
{owner_message}

Como conduzir a rodada:
- Escolha só quem precisa opinar sobre o que o dono disse e passe a cada um uma pergunta curta com `delegate_task`, sem `item`: numa reunião a pergunta não precisa de card, e você não deve oferecer ao dono "liberar uma ficha" nem criar card para isso. Quem não tem o que acrescentar fica de fora.
- Cada pessoa fala no máximo uma vez nesta rodada. Peça respostas objetivas, com a opinião e o risco principal, sem relatório longo.
- Em cada pergunta, avise que é uma fala numa reunião com o dono: a pessoa responde em texto corrido, como quem fala na mesa, direto ao dono. Ela não cita ferramentas, skills, `report_back` nem cards, e não diz que "mandou" ou "vai mandar" um parecer: a própria resposta é a fala.
- Quando todos responderem, escreva o resumo da rodada, que começa com o título "Resumo da rodada {round}": o que cada um defendeu, onde discordam e o que o dono precisa decidir. Em poucas linhas, porque ele é a única coisa que as pessoas releem na rodada seguinte. Fale de si como o CEO e não repita termos internos das ferramentas.
- Termine o resumo com o bloco `opcoes` dos próximos passos, como sempre, marcando um "(recomendado)". Uma das linhas pode ser fazer mais uma rodada.
- Não comece a implementar nem crie cards agora. Isso só acontece quando o dono aprovar a ata.
