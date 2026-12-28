<script lang="ts">
  import type { MoveClass } from '../api';
  import { classIconSvg } from '../classIcons';
  import { t } from '../i18n/index.svelte';

  let { moveClass }: { moveClass: MoveClass } = $props();
</script>

<svg viewBox="0 0 100 100" role="img" aria-label={t(`class.${moveClass}`)}>
  <!-- O conteúdo é fixo, vem do nosso próprio código. -->
  {@html classIconSvg(moveClass)}
</svg>

<style>
  svg {
    width: 18px;
    height: 18px;
    flex: none;
  }
</style>
