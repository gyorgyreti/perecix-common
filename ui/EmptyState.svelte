<script lang="ts">
  // In the place of the content when there is nothing to show: why, and what can be done about it.
  import type { Snippet } from 'svelte';

  let { text, hint = '', buttons }: { text: string; hint?: string; buttons?: Snippet } = $props();
</script>

<div class="empty">
  <b>{text}</b>
  {#if hint}<span>{hint}</span>{/if}
  {#if buttons}<div>{@render buttons()}</div>{/if}
</div>

<style>
  .empty {
    display: grid;
    justify-items: center;
    gap: 6px;
    padding: 80px 16px;
    text-align: center;
    line-height: 1.45;
  }
  b {
    font-weight: 600;
  }
  span {
    max-width: 420px;
    color: var(--muted);
  }
  .empty div {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 8px;
    margin-top: 8px;
  }
</style>
