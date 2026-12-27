<script lang="ts">
  // A question or an offer over the window, which waits for an answer. It is open as long as it is there.
  import { onMount, type Snippet } from 'svelte';

  interface Props {
    title: string;
    children: Snippet;
    /** What can be answered, the main one last. */
    buttons: Snippet;
    /** Escape. Without it the dialog can be left only with its buttons. */
    onclose?: () => void;
  }
  let { title, children, buttons, onclose }: Props = $props();

  const id = $props.id();
  let dialog: HTMLDialogElement;
  onMount(() => dialog.showModal());
</script>

<dialog
  bind:this={dialog} aria-labelledby={id}
  oncancel={(e) => {
    e.preventDefault();
    onclose?.();
  }}
>
  <h2 {id}>{title}</h2>
  <div class="text">{@render children()}</div>
  <div class="buttons">{@render buttons()}</div>
</dialog>

<style>
  dialog {
    width: min(420px, calc(100vw - 32px));
    margin: auto;
    padding: 24px;
    border: 1px solid var(--border);
    border-radius: 16px;
    background: var(--surface);
    color: var(--text);
    box-shadow: var(--shadow);
  }
  dialog::backdrop {
    background: rgb(0 0 0 / 0.45);
  }
  h2 {
    margin: 0 0 10px;
    font-size: 18px;
  }
  .text {
    color: var(--muted);
    line-height: 1.5;
  }
  .buttons {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 20px;
  }
</style>
