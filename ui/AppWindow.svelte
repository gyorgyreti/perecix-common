<script lang="ts">
  // The whole main window: on the left the logo and the menu (NavItem.svelte, NavTitle.svelte, NavStatus.svelte), beside it
  // what is open. A narrow one, such as on a phone, has a bar at its top, the menu slides in over it, and the list and the
  // content take turns.
  import type { Snippet } from 'svelte';

  interface Props {
    logo: Snippet;
    /** What the menu is, for screen readers. */
    navLabel: string;
    nav: Snippet;
    /** At the bottom of the menu, such as the settings. */
    foot?: Snippet;
    /** A column of its own between the menu and the content, to choose from. It scrolls by itself. */
    list?: Snippet;
    /** Above the content (MessageBar.svelte). They stay there while it scrolls. */
    messages?: Snippet;
    children: Snippet;
    narrow?: boolean;
    /** The bar of the narrow window: icon buttons, and the title in a `<b>`. */
    bar?: Snippet;
    /** The menu of the narrow window is out. */
    open?: boolean;
    /** Closing that menu, for screen readers. */
    closeLabel?: string;
    /** The narrow window shows the content, not the list. */
    chosen?: boolean;
  }
  let { logo, navLabel, nav, foot, list, messages, children, narrow = false, bar, open = $bindable(false), closeLabel = '', chosen = false }: Props = $props();
</script>

<div class={['window', { narrow }]}>
  {#if narrow && bar}<header>{@render bar()}</header>{/if}
  {#if narrow && open}<button type="button" class="scrim" aria-label={closeLabel} onclick={() => (open = false)}></button>{/if}
  <nav aria-label={navLabel} class={{ open }}>
    <div class="logo">{@render logo()}</div>
    {@render nav()}
    <span class="gap"></span>
    {@render foot?.()}
  </nav>
  {#if list}<div class={['list', { away: narrow && chosen }]}>{@render list()}</div>{/if}
  {#if messages}<div class="messages">{@render messages()}</div>{/if}
  <main class={{ away: narrow && list && !chosen }}>{@render children()}</main>
</div>

<style>
  .window {
    display: grid;
    grid-template: 'nav list messages' auto 'nav list main' minmax(0, 1fr) / auto auto minmax(0, 1fr);
    /* Something smaller than the window can hold it too. */
    height: var(--app-height, 100vh);
    overflow: hidden;
    background: var(--bg);
  }
  nav {
    grid-area: nav;
    width: 220px;
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 14px 10px;
    overflow-y: auto;
    border-right: 1px solid var(--nav-border);
    background: var(--nav-bg);
    color: var(--nav-text);
  }
  .logo {
    padding: 4px 8px 16px;
  }
  .gap {
    flex: 1;
    min-height: 16px;
  }
  .list {
    grid-area: list;
    width: 320px;
    overflow-y: auto;
    border-right: 1px solid var(--border);
    background: var(--surface);
  }
  main {
    grid-area: main;
    min-width: 0;
    overflow-y: auto;
    /* What stays at the bottom of the window while the content scrolls has to go this much lower. */
    --main-bottom: 40px;
    padding: 18px 22px var(--main-bottom);
  }
  .messages {
    grid-area: messages;
    display: grid;
    gap: 8px;
  }
  .messages:has(> :global(*)) {
    padding: 18px 22px 0;
  }

  .narrow {
    grid-template: 'bar' auto 'messages' auto 'main' minmax(0, 1fr) / minmax(0, 1fr);
  }
  header {
    grid-area: bar;
    display: flex;
    align-items: center;
    gap: 6px;
    height: calc(52px + env(safe-area-inset-top));
    padding: env(safe-area-inset-top) 6px 0;
    border-bottom: 1px solid var(--nav-border);
    background: var(--nav-bg);
    color: var(--nav-text);
  }
  header :global(b) {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    font-size: 16px;
    font-weight: 600;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* Large enough for a finger. */
  header :global(.icon-btn) {
    width: 44px;
    height: 44px;
    color: inherit;
  }
  .narrow nav :global(button) {
    min-height: 44px;
  }
  .scrim {
    position: fixed;
    inset: 0;
    z-index: 30;
    border: 0;
    background: rgb(0 0 0 / 0.45);
  }
  .narrow nav {
    position: fixed;
    inset: 0 auto 0 0;
    z-index: 31;
    width: min(290px, 84vw);
    padding-top: calc(14px + env(safe-area-inset-top));
    padding-bottom: calc(14px + env(safe-area-inset-bottom));
    box-shadow: var(--shadow);
    transform: translateX(-105%);
    visibility: hidden;
    transition: transform 0.18s ease, visibility 0.18s;
  }
  .narrow nav.open {
    transform: none;
    visibility: visible;
  }
  .narrow .list {
    grid-area: main;
    width: auto;
    border-right: 0;
  }
  .narrow .messages:has(> :global(*)) {
    padding: 12px 12px 0;
  }
  .narrow main {
    --main-bottom: 32px;
    padding: 18px 16px var(--main-bottom);
  }
  .narrow .away {
    display: none;
  }
</style>
