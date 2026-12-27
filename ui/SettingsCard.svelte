<script lang="ts">
  // A card of settings that belong together; its rows are SettingsRow.svelte.
  import type { Snippet } from 'svelte';

  let { title = '', children }: { title?: string; children: Snippet } = $props();
</script>

{#if title}<h2>{title}</h2>{/if}
<section>{@render children()}</section>

<style>
  h2 {
    margin: 0 0 8px;
    font-size: 14px;
  }
  section {
    margin-bottom: 22px;
    border: 1px solid var(--border);
    border-radius: 12px;
    background: var(--surface);
  }
</style>
