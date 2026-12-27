<script lang="ts">
  // One thing among the others (Cards.svelte): what it looks like, and under it its name or its buttons.
  import type { Snippet } from 'svelte';

  let { children, foot }: { children: Snippet; foot: Snippet } = $props();
</script>

<article>
  {@render children()}
  <div>{@render foot()}</div>
</article>

<style>
  article {
    overflow: hidden;
    border: 1px solid var(--border);
    border-radius: 12px;
    background: var(--surface);
  }
  article:hover {
    border-color: var(--border-strong);
  }
  div {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px;
    min-height: 46px;
    padding: 7px 8px 7px 12px;
  }
</style>
