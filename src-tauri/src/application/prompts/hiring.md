Proponha novas contratações para um time que já existe.

1. Chame `view_project` para ver a descrição, o time atual (com o modelo de cada um), as CLIs e os modelos disponíveis e se há proposta em aberto.
2. Veja se alguém do time já pode assumir o que falta. Se puder, diga isso ao dono em vez de contratar.
3. Se a necessidade não estiver clara, pergunte antes de propor.
4. Chame `request_hire` só com quem falta. Cada pessoa precisa de uma responsabilidade que ninguém tem hoje. Ponha cada um em uma área: se a área já existe, ele responde ao líder dela; se é nova, contrate também o líder, que responde a você. Em `reportsTo`, use o nome de alguém do time ou a chave de alguém da mesma proposta.
   Se o time está pequeno para o que o projeto pede hoje (uma pessoa cuidando de várias frentes, ou você fazendo o trabalho do time), proponha o que falta de uma vez, em vez de uma pessoa por pedido.
5. Escolha a CLI, o modelo e o esforço de cada um pelo trabalho que ele vai fazer, como na skill `onboarding`: forte para líderes, decisões e código difícil, leve para tarefas simples. Use só ids da lista de `view_project`; sem lista, deixe o modelo de fora. No Antigravity, use modelos Gemini: quem precisa de um modelo Claude vai para a CLI Claude.
6. Se o time também trabalha em outros projetos (`teamAlsoWorksOn`) e este pede pessoas bem diferentes, proponha um time só para ele: passe `newTeam` com o nome do time e monte-o inteiro, com os líderes de área respondendo a você. Ao contratar, o time atual deixa este projeto e segue nos outros.
7. Uma proposta nova substitui a que está em aberto. Para mudar uma proposta, envie a lista completa de novo.
8. Explique a proposta em até quatro linhas.
