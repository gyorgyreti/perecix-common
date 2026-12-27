<script lang="ts">
  // A part of a settings card (SettingsCard.svelte) that is not a row: texts, a form, or buttons under each other.
  import type { Snippet } from 'svelte';

  let { children }: { children: Snippet } = $props();
</script>

<div>{@render children()}</div>

<style>
  div {
    display: grid;
    gap: 10px;
    padding: 14px 16px;
    line-height: 1.5;
  }
  div:not(:first-child) {
    border-top: 1px solid var(--border);
  }
  div > :global(*) {
    min-width: 0;
  }
  div > :global(p) {
    margin: 0;
  }
  /* A button alone is as wide as its text. */
  div > :global(.btn) {
    justify-self: start;
  }
</style>
