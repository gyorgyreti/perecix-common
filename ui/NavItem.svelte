<script lang="ts">
  // An item of the main window's menu on the left: what it opens, and how many things there are in it.
  import type { Snippet } from 'svelte';

  interface Props {
    icon: Snippet;
    text: string;
    count?: number | string;
    /** The count asks for attention. */
    warn?: boolean;
    /** It is what the window shows. */
    active?: boolean;
    onclick: () => void;
  }
  let { icon, text, count = '', warn = false, active = false, onclick }: Props = $props();
</script>

<button type="button" class={{ active }} aria-current={active ? 'page' : undefined} {onclick}>
  {@render icon()}<span>{text}</span><small class={{ warn }}>{count}</small>
</button>

<style>
  button {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    min-height: 36px;
    flex: none;
    padding: 8px 10px;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: var(--nav-text);
    text-align: left;
  }
  button:hover {
    background: var(--nav-hover);
  }
  span {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  small {
    color: var(--nav-muted);
    font-size: 12.5px;
  }
  .warn {
    color: var(--warn-ink);
  }
  .active,
  .active:hover {
    background: var(--nav-active);
    color: var(--accent-ink);
    font-weight: 600;
  }
  .active small:not(.warn) {
    color: inherit;
  }
</style>
