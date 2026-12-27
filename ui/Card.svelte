<script lang="ts">
  // One thing among the others (Cards.svelte): what it looks like, and under it its name or its buttons.
  import type { Snippet } from 'svelte';

  interface Props {
    children: Snippet;
    foot: Snippet;
    /** What opens under the buttons, such as its settings. */
    more?: Snippet;
  }
  let { children, foot, more }: Props = $props();
</script>

<article>
  {@render children()}
  <div class="foot">{@render foot()}</div>
  {#if more}<div class="more">{@render more()}</div>{/if}
</article>

<style>
  article {
    /* The app can place something on it, such as a menu. */
    position: relative;
    overflow: hidden;
    border: 1px solid var(--border);
    border-radius: 12px;
    background: var(--surface);
  }
  article:hover {
    border-color: var(--border-strong);
  }
  .foot {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px;
    min-height: 46px;
    padding: 7px 8px 7px 12px;
  }
  .more {
    padding: 12px;
    border-top: 1px solid var(--border);
  }
</style>
