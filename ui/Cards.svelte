<script lang="ts">
  // The cards (Card.svelte) of the content, as many beside each other as there is room for.
  import type { Snippet } from 'svelte';

  let { children }: { children: Snippet } = $props();
</script>

<div>{@render children()}</div>

<style>
  div {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(240px, 100%), 1fr));
    align-items: start;
    gap: 16px;
  }
</style>
