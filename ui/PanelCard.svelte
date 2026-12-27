<script lang="ts">
  // The card of the panel that opens from the tab: the logo, a button that opens the app's main window, and what can be
  // done here: rows (PanelRow.svelte), or the app's own list.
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
    /** More at the top, after the button. */
    more?: Snippet;
    /** The bottom of the card, from edge to edge. */
    footer?: Snippet;
    children: Snippet;
  }
  let { label, logo, openLabel, openIcon, onopen, onclose, onheight, more, footer, children }: Props = $props();

  let card = $state<HTMLElement>();
  // The system puts the focus on the first button when the panel opens: a frame there would only be in the way. (In a field
  // it is wanted.)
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

<section bind:this={card} onfocusin={(e) => keys || (e.target as HTMLElement).matches('input') || (e.target as HTMLElement).blur()} aria-label={label}>
  <header>
    {@render logo()}
    <div>
      <button type="button" class="icon-btn" title={openLabel} aria-label={openLabel} onclick={onopen}>{@render openIcon()}</button>
      {@render more?.()}
    </div>
  </header>
  <div class="list">{@render children()}</div>
  {@render footer?.()}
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
  header div {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .list {
    padding: 0 6px 6px;
  }
</style>
