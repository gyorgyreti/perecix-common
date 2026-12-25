<script lang="ts">
  // A row of the panel (PanelCard.svelte): something to do, with its hotkey. With `on` it is a switch.
  import type { Snippet } from 'svelte';

  interface Props {
    icon: Snippet;
    text: string;
    /** The hotkey as it is written on this system. */
    keys?: string;
    tip?: string;
    on?: boolean;
    onclick: () => void;
  }
  let { icon, text, keys = '', tip, on, onclick }: Props = $props();
</script>

<button type="button" role={on === undefined ? undefined : 'switch'} aria-checked={on} title={tip} {onclick}>
  {@render icon()}<span>{text}</span>{#if keys}<kbd>{keys}</kbd>{/if}{#if on !== undefined}<i></i>{/if}
</button>

<style>
  button {
    display: flex;
    align-items: center;
    gap: 11px;
    width: 100%;
    height: 40px;
    padding: 0 10px;
    border: 0;
    border-radius: 9px;
    background: transparent;
    text-align: left;
  }
  button:hover {
    background: var(--accent-soft);
    color: var(--accent-ink);
  }
  span {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  kbd {
    color: var(--muted);
    font: inherit;
    font-size: 12.5px;
  }
  /* The switch. */
  i {
    position: relative;
    width: 32px;
    height: 18px;
    border-radius: 9px;
    background: var(--faint);
    flex: none;
    transition: background 0.15s;
  }
  i::after {
    content: '';
    position: absolute;
    inset: 2px auto 2px 2px;
    width: 14px;
    border-radius: 50%;
    background: #ffffff;
    transition: translate 0.15s;
  }
  [aria-checked='true'] i {
    background: var(--ok-ink);
  }
  [aria-checked='true'] i::after {
    translate: 14px;
    background: var(--surface);
  }
</style>
