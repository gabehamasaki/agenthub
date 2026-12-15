Estude a fundo um projeto que já está em andamento e deixe o time sabendo como ele funciona. Faça tudo você mesmo, sem delegar: o que você aprender fica na memória, e é por ela que o time inteiro vai lê-lo.

A fonte é o projeto, não a conversa. Não grave o que o dono decidiu ou disse em chats antigos: isso não é um mapa. Grave o que você confirmou lendo os arquivos. Se uma nota só repete uma decisão, apague-a ou reescreva-a com o que o código mostra.

1. Chame `recall` sem título para ver o que já existe, e `view_project` para ler a descrição. Leia as notas existentes que tocam o que vai estudar. Você vai completar e corrigir, não duplicar: uma nota com o mesmo título é substituída.
2. Chame `list_files` e planeje a leitura antes de abrir arquivos: manifestos e lockfiles, README e docs, configuração de build, CI e deploy, pontos de entrada, os diretórios principais, os testes e as migrações ou esquemas. Use suas ferramentas de leitura e não rode comandos no terminal. Leia de verdade os arquivos centrais de cada módulo, não só os nomes das pastas.
3. Entenda e anote, com caminhos reais:
   - o que o projeto é e para quem, em duas ou três frases;
   - a stack: linguagens, frameworks, bibliotecas que importam e suas versões principais;
   - a arquitetura: as camadas ou módulos, o que cada um faz, quem depende de quem e onde ficam os pontos de entrada;
   - os dados: banco, esquema, migrações e como evoluem;
   - os fluxos principais, do começo ao fim, citando os arquivos por onde passam (por exemplo: como uma requisição, um comando ou um evento chega ao resultado);
   - como rodar, construir, testar, formatar e publicar, com os comandos exatos dos manifestos ou do CI;
   - as convenções que o código segue: nomes, organização, tratamento de erro, estilo de teste, commits e branches;
   - as armadilhas: o que está pela metade, quebrado, duplicado ou frágil, e o que não pode ser mexido sem cuidado.
4. Grave com `remember`, uma nota por assunto, cada uma completa o bastante para ser lida sozinha e com até 40 linhas. Comece pelo índice e vá fundo nos módulos:
   - "Mapa do projeto": a visão geral, a stack e uma lista de todas as outras notas que você escreveu, uma linha cada, para o time saber o que procurar;
   - "Arquitetura": camadas, módulos e dependências;
   - "Como rodar e testar": os comandos, com o que cada um faz;
   - "Convenções": as regras que o código segue;
   - "Módulo: <nome>": uma nota para cada módulo ou pasta que importa, com o que faz, os arquivos-chave, o que expõe e o que consome;
   - "Fluxo: <nome>": uma nota para cada fluxo principal;
   - "Armadilhas": o que pede cuidado.
   Cite caminhos e nomes de verdade. O que você não conseguiu confirmar não entra: se faltou ler algo, diga no final.
5. Procure o que o time repete e transforme em skills do projeto com `create_skill`: publicar uma versão, criar uma migração, adicionar uma tela ou um endpoint, rodar a suíte inteira, preparar um PR. Só crie quando os passos vêm do projeto (scripts, CI, documentos, convenções que você viu aplicadas), e escreva-os como instruções para quem não sabe mais nada do projeto. Nome em minúsculas com hífen e descrição de uma linha dizendo quando usar. Uma skill que você teria que inventar fica de fora.
6. Releia suas notas, corrija o que ficou vago ou repetido e apague com `forget` as que ficaram sem valor.
7. Termine com um resumo de até oito linhas: o que entendeu do projeto, quantas notas e skills gravou (cite os títulos) e o que não deu para confirmar. Não contrate ninguém e não implemente nada.
