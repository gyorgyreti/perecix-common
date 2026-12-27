<script lang="ts">
  // A message in the window: news (there is an update), success, a warning or an error, with what can be done about it.
  import type { Snippet } from 'svelte';

  interface Props {
    kind?: 'info' | 'ok' | 'warn' | 'bad';
    children: Snippet;
    /** Small buttons at its end. */
    buttons?: Snippet;
  }
  let { kind = 'info', children, buttons }: Props = $props();
</script>

<div class={kind} role={kind === 'bad' ? 'alert' : 'status'}>
  <span class="text">{@render children()}</span>{#if buttons}<span class="buttons">{@render buttons()}</span>{/if}
</div>

<style>
  div {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    padding: 10px 14px;
    border-radius: 12px;
    background: var(--accent-soft);
    color: var(--accent-ink);
    font-size: 13px;
    line-height: 1.45;
  }
  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-left: auto;
  }
  .text {
    flex: 1 1 200px;
    min-width: 0;
  }
  .ok {
    background: var(--ok-bg);
    color: var(--ok-ink);
  }
  .warn {
    background: var(--warn-bg);
    color: var(--warn-ink);
  }
  .bad {
    background: var(--danger-bg);
    color: var(--danger);
  }
</style>
