<script lang="ts">
  // The whole main window: on the left the logo and the menu (NavItem.svelte, NavTitle.svelte), beside it what is open.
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
    /** Above the content (MessageBar.svelte). */
    messages?: Snippet;
    children: Snippet;
  }
  let { logo, navLabel, nav, foot, list, messages, children }: Props = $props();
</script>

<div class="window">
  <nav aria-label={navLabel}>
    <div class="logo">{@render logo()}</div>
    {@render nav()}
    <span class="gap"></span>
    {@render foot?.()}
  </nav>
  {#if list}<div class="list">{@render list()}</div>{/if}
  <main>
    {#if messages}<div class="messages">{@render messages()}</div>{/if}
    {@render children()}
  </main>
</div>

<style>
  .window {
    display: flex;
    /* Something smaller than the window can hold it too. */
    height: var(--app-height, 100vh);
    background: var(--bg);
  }
  nav {
    width: 220px;
    flex: none;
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
    width: 320px;
    flex: none;
    overflow-y: auto;
    border-right: 1px solid var(--border);
    background: var(--surface);
  }
  main {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    padding: 18px 22px 40px;
  }
  .messages {
    display: grid;
    gap: 8px;
  }
  .messages:not(:empty) {
    margin-bottom: 16px;
  }
</style>
