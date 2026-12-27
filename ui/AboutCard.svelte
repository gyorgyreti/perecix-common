<script lang="ts">
  // The app's name, version and license, looking for an update, and quitting. It is a card of the settings.
  import type { Snippet } from 'svelte';
  import SettingsCard from './SettingsCard.svelte';
  import SettingsRow from './SettingsRow.svelte';

  interface Props {
    title?: string;
    /** The app's whole name. */
    app: string;
    /** With its word: "version 1.2.3". */
    version: string;
    license: string;
    /** What came out of looking for an update. */
    result?: string;
    checkLabel: string;
    /** It is looking. */
    busy?: boolean;
    quitLabel: string;
    oncheck: () => void;
    onquit: () => void;
    /** More rows, such as what else is to be known about the app. */
    children?: Snippet;
  }
  let { title, app, version, license, result = '', checkLabel, busy = false, quitLabel, oncheck, onquit, children }: Props = $props();
</script>

<SettingsCard {title}>
  <SettingsRow text="{app}, {version}" hint={license} buttons>
    {#if result}<span role="status">{result}</span>{/if}
    <button type="button" class="btn" disabled={busy} onclick={oncheck}>{checkLabel}</button>
    <button type="button" class="btn" onclick={onquit}>{quitLabel}</button>
  </SettingsRow>
  {@render children?.()}
</SettingsCard>

<style>
  span {
    margin-right: 6px;
    color: var(--muted);
  }
</style>
