<script lang="ts">
  /** `compact` deixa só a seta quando o tabuleiro é pequeno. */
  let { label, compact = false, onclick }: { label: string; compact?: boolean; onclick: () => void } = $props();
</script>

<button {onclick} class={{ compact }} aria-label={label} title={compact ? label : undefined}>
  <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15 5l-8 7 8 7" /></svg><span>{label}</span>
</button>

<style>
  button {
    display: flex;
    flex: none;
    align-items: center;
    gap: 4px;
    margin-left: -6px;
    padding: 4px 8px 4px 4px;
    border-radius: var(--radius);
    color: var(--text-muted);
    font-weight: 600;
  }

  button:hover {
    background: var(--panel-raised);
    color: var(--text);
  }

  @container (width < 610px) or (height < 680px) {
    .compact span {
      display: none;
    }
  }

  svg {
    width: 17px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
