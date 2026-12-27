<script lang="ts">
  // The line above the content: the buttons, and at its end what narrows the content, such as the search.
  import type { Snippet } from 'svelte';

  let { children, end }: { children: Snippet; end?: Snippet } = $props();
</script>

<div class="bar">
  {@render children()}
  {#if end}<div class="end">{@render end()}</div>{/if}
</div>

<style>
  div {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .bar {
    margin-bottom: 18px;
  }
  .end {
    flex: 1 1 200px;
    justify-content: flex-end;
  }
  /* As tall as the buttons. */
  .bar :global(.input) {
    height: 36px;
  }
  .end :global(input[type='search']) {
    flex: 1 1 130px;
    max-width: 280px;
  }
</style>
