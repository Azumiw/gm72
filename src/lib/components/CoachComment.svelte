<script lang="ts">
  import { tick } from 'svelte';
  import type { Comment } from '../api';
  import { inLanguage, t } from '../i18n/index.svelte';
  import CommentParagraph from './CommentParagraph.svelte';

  let { comment, onmention }: { comment: Comment; onmention: (path: string[]) => void } = $props();

  const text = $derived(inLanguage(comment));
  let expanded = $state(false);
  let button = $state<HTMLElement>();

  async function toggle() {
    expanded = !expanded;
    await tick();
    // O texto novo pode ficar abaixo da parte visível do painel.
    button?.scrollIntoView({ block: 'nearest' });
  }

  // Outro lance começa com a explicação curta.
  $effect(() => {
    void comment;
    expanded = false;
  });
</script>

<CommentParagraph segments={text.text} {onmention} />
{#if text.care}
  <div class="care">
    <h3>{t('coach.care')}</h3>
    <CommentParagraph segments={text.care} {onmention} />
  </div>
{/if}
{#if comment.principle}
  <p class="principle"><strong>{t('coach.principle')}.</strong> {t(`coach.principle_${comment.principle}`)}</p>
{/if}
{#if text.more}
  {#if expanded}<CommentParagraph segments={text.more} {onmention} />{/if}
  <button class="more" aria-expanded={expanded} onclick={toggle} bind:this={button}>
    {t(expanded ? 'coach.less' : 'coach.more')}
  </button>
{/if}

<style>
  .care {
    display: grid;
    gap: 4px;
    padding: 10px 12px;
    border-radius: var(--radius);
    background: var(--panel-raised);
  }

  h3 {
    color: var(--caution);
    font-size: 13px;
  }

  .principle {
    color: var(--text-muted);
    line-height: 1.5;
  }

  .principle strong {
    color: var(--accent);
  }

  .more {
    justify-self: start;
    padding: 4px 0;
    color: var(--accent);
    font-weight: 600;
  }

  .more:hover {
    color: var(--accent-hover);
    text-decoration: underline;
  }
</style>
