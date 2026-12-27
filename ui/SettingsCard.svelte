<script lang="ts">
  // A card of settings that belong together; it has rows (SettingsRow.svelte) and freer parts (SettingsBlock.svelte).
  import type { Snippet } from 'svelte';

  interface Props {
    title?: string;
    /** What the whole card is about, above it. */
    hint?: string;
    /** Something has to be done here: its border shows it. */
    attention?: boolean;
    children: Snippet;
  }
  let { title = '', hint = '', attention = false, children }: Props = $props();
</script>

{#if title}<h2>{title}</h2>{/if}
{#if hint}<p>{hint}</p>{/if}
<section class={{ attention }}>{@render children()}</section>

<style>
  h2 {
    margin: 0 0 8px;
    font-size: 14px;
  }
  p {
    margin: 0 0 8px;
    color: var(--muted);
    font-size: 13px;
    line-height: 1.45;
  }
  h2 + p {
    margin-top: -3px;
  }
  section {
    margin-bottom: 22px;
    border: 1px solid var(--border);
    border-radius: 12px;
    background: var(--surface);
  }
  .attention {
    border-color: var(--accent-line);
  }
</style>
