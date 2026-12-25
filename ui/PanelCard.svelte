<script lang="ts">
  // The card of the panel that opens from the tab: the logo, a button that opens the app's main window, and the rows
  // (PanelRow.svelte) in it.
  import { onMount, type Snippet } from 'svelte';

  interface Props {
    /** The app's whole name. */
    label: string;
    logo: Snippet;
    openLabel: string;
    openIcon: Snippet;
    onopen: () => void;
    onclose: () => void;
    /** How tall the card is; the app makes the window that tall. */
    onheight: (h: number) => void;
    children: Snippet;
  }
  let { label, logo, openLabel, openIcon, onopen, onclose, onheight, children }: Props = $props();

  let card = $state<HTMLElement>();
  // The system puts the focus on the first button when the panel opens: a frame there would only be in the way.
  let keys = false;

  onMount(() => {
    const o = new ResizeObserver(() => onheight(card!.offsetHeight));
    o.observe(card!);
    return () => o.disconnect();
  });
</script>

<svelte:window
  onkeydown={(e) => {
    keys = true;
    if (e.key === 'Escape') onclose();
  }}
  onblur={() => (keys = false)}
/>

<section bind:this={card} onfocusin={(e) => keys || (e.target as HTMLElement).blur()} aria-label={label}>
  <header>
    {@render logo()}
    <button type="button" class="icon-btn" title={openLabel} aria-label={openLabel} onclick={onopen}>{@render openIcon()}</button>
  </header>
  <div class="list">{@render children()}</div>
</section>

<style>
  section {
    margin: 10px;
    border: 1px solid var(--border-strong);
    border-radius: 14px;
    background: var(--surface);
    box-shadow: 0 4px 14px rgba(20, 20, 20, 0.22);
    overflow: hidden;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 12px 8px 16px;
  }
  .list {
    padding: 0 6px 6px;
  }
</style>
