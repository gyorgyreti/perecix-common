<script lang="ts">
  // Stands in for the screen: what is fixed inside it keeps to its edges, not to those of the browser's window.
  import type { Snippet } from 'svelte';

  let { height, children }: { height: string; children: Snippet } = $props();
</script>

<div style:height>{@render children()}</div>

<style>
  div {
    position: relative;
    overflow: hidden;
    transform: translate(0);
  }
</style>
