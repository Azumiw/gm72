# gm72

Analisador de partidas de xadrez para Windows. Você cola ou abre um PGN, e o gm72 mostra, lance a lance, o que foi bom, o que foi erro e o que era melhor. Tudo roda no seu computador, com o Stockfish 19, sem internet.

*Chess game analyzer for Windows, powered by Stockfish 19. Works offline. Interface in Portuguese and English.*

## Instalar

Requer Windows 10 ou 11 de 64 bits. Baixe o `gm72-0.1.0.exe` na [página de versões](https://github.com/Azumiw/gm72/releases/latest) e execute. Não precisa de administrador.

- **O Windows pode mostrar “O Windows protegeu o computador”.** Isso acontece porque o instalador não tem assinatura digital paga. Clique em “Mais informações” e depois em “Executar assim mesmo”, mas só se você baixou o arquivo da página oficial do projeto.
- O gm72 usa o WebView2, que já vem no Windows 11. Se faltar, o instalador o baixa, e só nessa hora é preciso internet.

## Usar

| Ação | Como |
|---|---|
| Analisar | cole o PGN e clique em **Analisar** (ou Ctrl+Enter), ou use **Abrir arquivo** |
| Navegar | setas ← →, Home, End, clique na lista ou no gráfico |
| Testar um lance | mova uma peça no tabuleiro |
| Voltar à partida | Esc |
| Ver partidas antigas | **Histórico** |
| Mudar idioma, qualidade, núcleos e memória | **Configurações** |

As partidas e as configurações ficam em `%APPDATA%\io.github.azumiw.gm72`.

## Desenvolver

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

O núcleo em Rust fica em `src-tauri/src` (`pgn`, `engine`, `analysis`, `settings`, `history` e `commands`), e a interface em Svelte, em `src`. As regras de xadrez e os cálculos ficam só no Rust.

## Licença

[GPL-3.0-or-later](LICENSE). Créditos em [CREDITS.md](CREDITS.md).
