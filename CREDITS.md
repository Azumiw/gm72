# Créditos / Credits

O gm72 é distribuído sob a licença GPL-3.0-or-later (veja `LICENSE`).

## Stockfish 19

- Dos desenvolvedores do Stockfish (veja `licenses/Stockfish-AUTHORS.txt`). Licença GPL-3.0 (veja `licenses/Stockfish-GPL-3.0.txt`).
- O gm72 inclui, sem modificação, o executável oficial `stockfish-windows-x86-64-universal` da release `sf_19`.
- Código-fonte da versão exata: <https://github.com/official-stockfish/Stockfish/tree/sf_19>
- Arquivo do código-fonte: <https://github.com/official-stockfish/Stockfish/archive/refs/tags/sf_19.zip>

## Lichess

- Tabuleiro: [chessground](https://github.com/lichess-org/chessground), GPL-3.0-or-later.
- Fórmulas de chance de vitória e de precisão, reescritas a partir de [scalachess](https://github.com/lichess-org/scalachess) (`eval.scala`) e [lila](https://github.com/lichess-org/lila) (`AccuracyPercent.scala`).

## Material de aberturas

- Partidas usadas para medir o que as pessoas jogam: [banco de dados aberto do Lichess](https://database.lichess.org) (novembro de 2026), CC0. O app traz só os números e as posições, sem nomes de jogadores.
- Nomes das aberturas: [chess-openings](https://github.com/lichess-org/chess-openings), do Lichess, CC0.
- Ideias dos primeiros lances, reescritas a partir do livro [Chess Opening Theory](https://en.wikibooks.org/wiki/Chess_Opening_Theory), dos autores do Wikibooks, [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).
- Avaliações dos lances: Stockfish 19.
- Os textos foram escritos com o Claude, uma inteligência artificial da Anthropic, e conferidos por programa.

## Peças “cburnett”

- De [Colin M. L. Burnett](https://en.wikipedia.org/wiki/User:Cburnett), GPL-2.0-or-later. Vêm dentro do chessground.

## Regras do xadrez e PGN

- [shakmaty](https://github.com/niklasf/shakmaty) e [pgn-reader](https://github.com/niklasf/rust-pgn-reader), de Niklas Fiekas, GPL-3.0-or-later.

## Demais bibliotecas

- [Tauri](https://tauri.app), [Svelte](https://svelte.dev), [SQLite](https://sqlite.org) e outras.
- A lista completa, com os textos das licenças, está em `licenses/Bibliotecas.txt` (no repositório, em `src-tauri/licenses/`).

## Desenhos do gm72

- O ícone do programa, os ícones de classificação e todos os sons foram feitos para o projeto, sob a mesma licença dele.
- Os sons são fabricados por cálculo em `scripts/sons.mjs`: batidas de madeira (lance, captura, roque, próximo lance marcado e tique), notas de marimba (começo, vitória, derrota, empate, pouco tempo, acerto e conclusão), nota de kalimba (erro) e batida com notas (xeque e promoção). Nenhum foi gravado nem copiado.
