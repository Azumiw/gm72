// O chessground só desenha setas retas. Aqui, as que têm o formato de um salto
// de cavalo são trocadas por um "L", que é como a peça anda.

/** Distância entre as casas de um salto de cavalo, em casas. */
const JUMP_LENGTH = Math.hypot(1, 2);

/**
 * Caminho em "L" para uma linha do chessground, ou `null` se não for de cavalo.
 * As medidas são em casas. A linha termina um pouco antes do centro do destino,
 * para sobrar espaço para a ponta da seta.
 */
export function knightArrowPath(x1: number, y1: number, x2: number, y2: number): string | null {
  const length = Math.hypot(x2 - x1, y2 - y1);
  const margin = JUMP_LENGTH - length;
  if (margin < 0 || margin > 0.5) return null;

  // Prolonga a linha até o centro da casa de destino.
  const dx = ((x2 - x1) / length) * JUMP_LENGTH;
  const dy = ((y2 - y1) / length) * JUMP_LENGTH;
  const columns = Math.round(dx);
  const rows = Math.round(dy);
  const isJump = Math.abs(columns * rows) === 2 && Math.hypot(dx - columns, dy - rows) < 0.01;
  if (!isJump) return null;

  // Primeiro as duas casas, depois uma para o lado.
  return Math.abs(rows) === 2
    ? `M${x1} ${y1}V${y1 + rows}H${x1 + columns - Math.sign(columns) * margin}`
    : `M${x1} ${y1}H${x1 + columns}V${y1 + rows - Math.sign(rows) * margin}`;
}

/** Mantém em "L" as setas de cavalo do tabuleiro. Devolve a função que para de observar. */
export function bendKnightArrows(board: HTMLElement): () => void {
  const observer = new MutationObserver(() => {
    for (const line of board.querySelectorAll('.cg-shapes line')) {
      const [x1, y1, x2, y2] = ['x1', 'y1', 'x2', 'y2'].map((name) => Number(line.getAttribute(name)));
      const d = knightArrowPath(x1!, y1!, x2!, y2!);
      if (!d) continue;
      const path = document.createElementNS('http://www.w3.org/2000/svg', 'path');
      // Cor, espessura, transparência e ponta continuam as do chessground.
      for (const { name, value } of line.attributes) path.setAttribute(name, value);
      path.setAttribute('d', d);
      path.setAttribute('fill', 'none');
      path.setAttribute('stroke-linejoin', 'round');
      line.replaceWith(path);
    }
  });
  observer.observe(board, { childList: true, subtree: true });
  return () => observer.disconnect();
}
