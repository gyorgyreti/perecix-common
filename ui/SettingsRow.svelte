<script lang="ts">
  // One setting on a card (SettingsCard.svelte): its name, what it does, and at its end the control itself.
  import type { Snippet } from 'svelte';

  interface Props {
    text: string;
    /** Snippet: when there is a link in it. */
    hint?: string | Snippet;
    /** What is wrong with it. */
    error?: string;
    /** It has buttons, and not one control that a click on the text could work. */
    buttons?: boolean;
    /** It can't be set now. */
    off?: boolean;
    /** The control needs more room than a button, such as a long field. */
    wide?: boolean;
    children: Snippet;
  }
  let { text, hint = '', error = '', buttons = false, off = false, wide = false, children }: Props = $props();
</script>

<svelte:element this={buttons ? 'div' : 'label'} class="row">
  <span class={['what', { off }]}>{text}{#if hint}<small>{#if typeof hint === 'string'}{hint}{:else}{@render hint()}{/if}</small>{/if}{#if error}<small class="bad" role="alert">{error}</small>{/if}</span>
  <span class={['control', { wide }]}>{@render children()}</span>
</svelte:element>

<style>
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 16px;
    min-height: 58px;
    padding: 10px 16px;
  }
  .row:not(:first-child) {
    border-top: 1px solid var(--border);
  }
  .what {
    flex: 1 1 220px;
    min-width: 0;
  }
  small {
    display: block;
    margin-top: 2px;
    color: var(--muted);
    font-size: 12.5px;
    line-height: 1.4;
    overflow-wrap: anywhere;
  }
  .off {
    color: var(--muted);
  }
  .bad {
    color: var(--danger);
  }
  .control {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }
  .wide {
    flex: 1 1 330px;
  }
  .control :global(select) {
    min-width: 200px;
  }
  .control :global(input[type='checkbox']) {
    width: 18px;
    height: 18px;
    margin: 0;
  }
  /* On a phone a short control stays beside its name. */
  @media (max-width: 480px) {
    label .what {
      flex-basis: 130px;
    }
    .control :global(select) {
      min-width: 0;
    }
  }
</style>
