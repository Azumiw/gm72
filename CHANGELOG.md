# Mudanças

## 0.2.0 (31/12/2026)

Aprender aberturas e jogar contra o Stockfish.

- Nova aba Aberturas, com o Coach: 19 aulas da Defesa Escandinava, 10 de pretas e 9 de brancas. O coach explica cada lance, faz perguntas que se respondem movendo a peça e mostra erros comuns e armadilhas. Um lance fora da aula é julgado pelo Stockfish.
- As oito aulas principais, quatro de cada lado, são em partes: ver a linha uma vez, jogá-la com ajuda, jogá-la sozinho, responder a lances diferentes do adversário e seguir para uma partida. As aulas parecidas com a primeira mostram só o que muda. Dá para entrar direto em "Fazer sozinho".
- As outras onze aulas ficam em "Mais variações" e são opcionais.
- A primeira aula do dia começa relembrando até três posições das aulas anteriores, primeiro as que a pessoa errou.
- Treinador, na mesma aba: você joga a abertura e o adversário responde como jogadores iniciantes ou intermediários respondem. Só um lance muito ruim precisa ser refeito; os outros seguem, com o Stockfish como adversário quando a partida sai da aula. No fim, uma mensagem conforme a vantagem e a lista dos lances que dava para melhorar, com a explicação de cada um.
- Evolução, na mesma aba: o app lembra as aulas vistas e os treinos terminados, compara o começo com agora e lista as posições para rever, que podem ser treinadas direto dali.
- Seu nick do Chess.com e do Lichess, em Configurações: suas partidas abrem com o tabuleiro do seu lado. É opcional, fica só no seu computador, e o app pergunta uma vez se um nick que se repete é o seu.
- Nova aba Jogar: partida contra o Stockfish com escolha de cor, nível e relógio (sem relógio, 3, 3+2, 5, 10 ou 15+10 minutos). O Stockfish gasta tempo como uma pessoa, e a escolha fica lembrada.
- Na vez do adversário, dá para segurar a peça e marcar o próximo lance, que é jogado assim que ele responde. Clique direito, Esc ou outro clique desmarca. Dá para desligar em Configurações.
- O Histórico mostra o que mais te custou pontos nas suas últimas 20 partidas, com a lista dos lances; clicar em um abre a partida antes do erro. As partidas contra o Stockfish só entram se você ligar isso em Configurações.
- No fim de uma aula ou de um treino, "Continuar jogando" segue a partida contra o Stockfish, na aba Jogar, em quatro níveis, do "Primeiros passos" ao "Difícil". Dá para voltar um lance ou desistir, e a partida terminada abre direto na análise. A tela mostra as peças capturadas e quem tem mais pontos em peças, e dá para rever os lances anteriores pelos botões ou pelas setas do teclado.
- Nos textos das aberturas, passar o mouse sobre uma casa ou peça citada ("peão de e7") a mostra no tabuleiro.
- Sons, com volume de 0 a 10 em Configurações: lance, captura, roque, promoção e xeque em todos os tabuleiros; começo e resultado da partida, próximo lance marcado, alerta aos 20 segundos e um tique em cada um dos últimos 5; acerto, erro e conclusão nas aulas e no Treinador. Dá para deixar só os das peças.
- O Stockfish agora é desligado depois de 30 segundos sem uso e volta sozinho quando é preciso. Antes ele ficava ocupando centenas de MB de memória até o app ser fechado.
- Com o tabuleiro girado, as letras e os números das casas voltaram a aparecer: eles tinham a mesma cor da casa.
- A seta do cavalo agora faz um L, tanto nas sugestões quanto nas setas desenhadas com o botão direito.

## 0.1.0 (28/12/2026)

Primeira versão.

- Importação de PGN por texto ou arquivo, com escolha quando há várias partidas, posição inicial por FEN e aviso do lance com problema.
- Análise com o Stockfish 19 em três qualidades, com progresso e cancelamento.
- Classificação de cada lance e precisão por cor, na partida inteira e nos 5 primeiros lances.
- Tabuleiro com barra de avaliação, gráfico de vantagem, lista de lances e as 3 melhores continuações.
- Sugestões do motor em palavras, com os números e as sequências em "Ver detalhes".
- Linha de teste: mova uma peça para experimentar outra ideia.
- Histórico das partidas analisadas, com busca por jogador.
- Interface em português e inglês.
