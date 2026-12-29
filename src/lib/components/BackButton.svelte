<script lang="ts">
  let { label, onclick }: { label: string; onclick: () => void } = $props();
</script>

<button {onclick}>
  <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15 5l-8 7 8 7" /></svg>{label}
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

  svg {
    width: 17px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
