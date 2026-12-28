<script lang="ts">
  import type { Quality } from '../api';
  import { t } from '../i18n/index.svelte';

  let { value = $bindable(), label, onchange }: { value: Quality; label: string; onchange?: (value: Quality) => void } =
    $props();

  const QUALITIES: Quality[] = ['fast', 'normal', 'deep'];
</script>

<select class="field" bind:value aria-label={label} title={label} onchange={() => onchange?.(value)}>
  {#each QUALITIES as quality (quality)}
    <option value={quality}>{t(`quality.${quality}`)}</option>
  {/each}
</select>
