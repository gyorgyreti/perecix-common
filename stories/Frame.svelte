<script lang="ts">
  // Holds a whole window on a Docs page.
  import type { Snippet } from 'svelte';

  let { docs, children }: { docs: boolean; children: Snippet } = $props();
</script>

<div style:--app-height={docs ? '460px' : undefined}>{@render children()}</div>
