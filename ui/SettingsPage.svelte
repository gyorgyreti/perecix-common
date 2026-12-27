<script lang="ts" generics="Id extends string">
  // The settings in the main window: their title, their pages if there are more, and the cards (SettingsCard.svelte) of
  // the one that is open.
  import type { Snippet } from 'svelte';

  interface Props {
    title: string;
    pages?: { id: Id; text: string }[];
    page?: Id;
    onpage?: (id: Id) => void;
    /** On a phone, where the bar at the top already has the title: the pages are in one line, which can be pulled sideways. */
    compact?: boolean;
    children: Snippet;
  }
  let { title, pages = [], page, onpage, compact = false, children }: Props = $props();

  let line = $state<HTMLElement>();
  // The page that is open can be further along the line than what fits on a phone.
  $effect(() => {
    const open = line?.querySelector<HTMLElement>(`[data-page="${page}"]`);
    if (compact && line && open) line.scrollLeft = open.offsetLeft - (line.clientWidth - open.offsetWidth) / 2;
  });
</script>

<div class={['settings', { compact }]}>
  <h1>{title}</h1>
  {#if pages.length}
    <div bind:this={line} class="pages" role="group" aria-label={title}>
      {#each pages as p (p.id)}
        <button type="button" data-page={p.id} class={{ active: p.id === page }} aria-current={p.id === page ? 'page' : undefined} onclick={() => onpage?.(p.id)}>{p.text}</button>
      {/each}
    </div>
  {/if}
  {@render children()}
</div>

<style>
  .settings {
    max-width: 720px;
  }
  h1 {
    margin: 4px 0 14px;
    font-size: 20px;
  }
  .pages {
    position: relative;
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-bottom: 18px;
  }
  .compact h1 {
    display: none;
  }
  .compact .pages {
    flex-wrap: nowrap;
    overflow-x: auto;
  }
  .compact button {
    flex: none;
    min-height: 40px;
  }
  button {
    padding: 7px 12px;
    border: 0;
    border-radius: 8px;
    background: none;
    color: var(--muted);
  }
  button:hover {
    background: var(--nav-hover);
  }
  .active,
  .active:hover {
    background: var(--accent-soft);
    color: var(--accent-ink);
    font-weight: 600;
  }
</style>
