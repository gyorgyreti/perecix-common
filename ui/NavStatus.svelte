<script lang="ts">
  // How something stands, in small letters in the main window's menu (AppWindow.svelte), such as the syncing.
  import type { Snippet } from 'svelte';

  interface Props {
    icon: Snippet;
    text: string;
    /** There is something wrong with it. */
    bad?: boolean;
    /** More about it, under the pointer. */
    title?: string;
    /** Where more can be done about it. Without it, this is only a text. */
    onclick?: () => void;
  }
  let { icon, text, bad = false, title, onclick }: Props = $props();
</script>

<svelte:element this={onclick ? 'button' : 'div'} type={onclick ? 'button' : undefined} class={['status', { bad }]} {title} role={onclick ? undefined : 'status'} {onclick}>
  {@render icon()}<span>{text}</span>
</svelte:element>

<style>
  .status {
    display: flex;
    align-items: center;
    gap: 7px;
    flex: none;
    padding: 8px 10px;
    border: 0;
    border-radius: 8px;
    background: none;
    color: var(--nav-muted);
    font-size: 12.5px;
    line-height: 1.3;
    text-align: left;
  }
  button.status:hover {
    background: var(--nav-hover);
  }
  span {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .bad {
    color: var(--danger);
  }
</style>
