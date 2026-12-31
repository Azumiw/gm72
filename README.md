# gm72

[English](#english) | [Português](#português)

## English

Chess game analyzer for Windows. Paste or open a PGN, and gm72 shows you, move by move, what was good, what was a mistake and what would have been better. It also teaches openings and plays against you. Everything runs on your computer, with Stockfish 19, no internet needed. The interface is available in English and Portuguese.

- **Analysis:** every move rated, accuracy, an advantage graph and the best alternatives in plain words.
- **Openings:** guided lessons on the Scandinavian Defense (1. e4 d5) for both sides, a trainer whose opponent answers like real players do, and a view of your progress.
- **Play:** games against Stockfish on four levels, starting from a very easy one, with or without a clock.
- **History:** your analyzed games and the kind of mistake that has cost you the most.

### Install

Requires 64-bit Windows 10 or 11. Download `gm72-0.2.0.exe` from the [releases page](https://github.com/Azumiw/gm72/releases/latest) and run it. Administrator rights are not needed.

- **Windows may show “Windows protected your PC”.** This happens because the installer has no paid digital signature. Click “More info” and then “Run anyway”, but only if you downloaded the file from the project's official page.
- gm72 uses WebView2, which comes with Windows 11. If it is missing, the installer downloads it, and that is the only time you need internet.

### Use

| Action | How |
|---|---|
| Analyze | paste the PGN and click **Analyze** (or Ctrl+Enter), or use **Open file** |
| Navigate | ← → arrow keys, Home, End, click the move list or the graph |
| Try a move | move a piece on the board |
| Go back to the game | Esc |
| Learn an opening | **Openings** |
| Play against Stockfish | **Play** |
| See past games and your costliest mistakes | **History** |
| Change language, sounds, your username, quality, cores and memory | **Settings** |

Games, progress and settings are stored in `%APPDATA%\io.github.azumiw.gm72`.

### Develop

You need Git, Node.js LTS, Rust (`stable-msvc`) and the Microsoft C++ Build Tools with “Desktop development with C++”.

```powershell
npm install
npm run stockfish    # downloads Stockfish 19 and checks its SHA-256
npm run app          # opens gm72 in development mode
npm run instalador   # builds the installer
```

The installer is written to `instalador/gm72-<version>.exe`.

To check the code:

```powershell
npm run check        # interface types
npm test             # interface tests
cd src-tauri
cargo test           # core tests, using the real Stockfish
cargo clippy --all-targets
```

The Rust core is in `src-tauri/src` (`pgn`, `engine`, `analysis`, `openings`, `play`, `player`, `mistakes`, `progress`, `settings`, `history` and `commands`), and the Svelte interface is in `src`. Chess rules and calculations live only in Rust. Code comments are in Portuguese.

### License

[GPL-3.0-or-later](LICENSE). Credits in [CREDITS.md](CREDITS.md).

---

## Português

Analisador de partidas de xadrez para Windows. Você cola ou abre um PGN, e o gm72 mostra, lance a lance, o que foi bom, o que foi erro e o que era melhor. Ele também ensina aberturas e joga contra você. Tudo roda no seu computador, com o Stockfish 19, sem internet. A interface está disponível em português e inglês.

- **Análise:** cada lance classificado, precisão, gráfico de vantagem e as melhores alternativas em palavras simples.
- **Aberturas:** aulas guiadas da Defesa Escandinava (1. e4 d5) para os dois lados, um treinador em que o adversário responde como jogadores de verdade e uma tela com a sua evolução.
- **Jogar:** partidas contra o Stockfish em quatro níveis, a partir de um bem fácil, com ou sem relógio.
- **Histórico:** suas partidas analisadas e o tipo de erro que mais te custou pontos.

### Instalar

Requer Windows 10 ou 11 de 64 bits. Baixe o `gm72-0.2.0.exe` na [página de versões](https://github.com/Azumiw/gm72/releases/latest) e execute. Não precisa de administrador.

- **O Windows pode mostrar “O Windows protegeu o computador”.** Isso acontece porque o instalador não tem assinatura digital paga. Clique em “Mais informações” e depois em “Executar assim mesmo”, mas só se você baixou o arquivo da página oficial do projeto.
- O gm72 usa o WebView2, que já vem no Windows 11. Se faltar, o instalador o baixa, e só nessa hora é preciso internet.

### Usar

| Ação | Como |
|---|---|
| Analisar | cole o PGN e clique em **Analisar** (ou Ctrl+Enter), ou use **Abrir arquivo** |
| Navegar | setas ← →, Home, End, clique na lista ou no gráfico |
| Testar um lance | mova uma peça no tabuleiro |
| Voltar à partida | Esc |
| Aprender uma abertura | **Aberturas** |
| Jogar contra o Stockfish | **Jogar** |
| Ver partidas antigas e o que mais custou pontos | **Histórico** |
| Mudar idioma, sons, seu nick, qualidade, núcleos e memória | **Configurações** |

As partidas, o progresso e as configurações ficam em `%APPDATA%\io.github.azumiw.gm72`.

### Desenvolver

É preciso ter Git, Node.js LTS, Rust (`stable-msvc`) e o Microsoft C++ Build Tools com “Desenvolvimento para desktop com C++”.

```powershell
npm install
npm run stockfish    # baixa o Stockfish 19 e confere o SHA-256
npm run app          # abre o gm72 em modo de desenvolvimento
npm run instalador   # gera o instalador
```

O instalador sai em `instalador/gm72-<versão>.exe`.

Para verificar o código:

```powershell
npm run check        # tipos da interface
npm test             # testes da interface
cd src-tauri
cargo test           # testes do núcleo, com o Stockfish de verdade
cargo clippy --all-targets
```

O núcleo em Rust fica em `src-tauri/src` (`pgn`, `engine`, `analysis`, `openings`, `play`, `player`, `mistakes`, `progress`, `settings`, `history` e `commands`), e a interface em Svelte, em `src`. As regras de xadrez e os cálculos ficam só no Rust. Os comentários do código estão em português.

### Licença

[GPL-3.0-or-later](LICENSE). Créditos em [CREDITS.md](CREDITS.md).
