<script module lang="ts">
  import { defineMeta } from '@storybook/svelte-vite';
  import SettingsCard from '../ui/SettingsCard.svelte';
  import SettingsRow from '../ui/SettingsRow.svelte';

  const { Story } = defineMeta({
    title: 'SettingsCard',
    component: SettingsCard,
    subcomponents: { SettingsRow },
    argTypes: { children: { control: false } },
    args: { title: 'General' },
  });
</script>

{#snippet children()}
  <SettingsRow text="Theme"><select class="input"><option>As the system</option><option>Light</option><option>Dark</option></select></SettingsRow>
  <SettingsRow text="Start with the system" hint="It starts in the background when you sign in."><input type="checkbox" checked /></SettingsRow>
  <SettingsRow text="New note" error="Another app uses this hotkey."><select class="input"><option>Ctrl+Alt+N</option></select></SettingsRow>
  <SettingsRow text="Folder" hint="C:\Users\Public\Pictures" buttons><button class="btn">Change</button><button class="btn">Open</button></SettingsRow>
{/snippet}

<Story name="Settings">
  {#snippet template(args)}<div style="max-width: 640px"><SettingsCard {...args} {children} /></div>{/snippet}
</Story>
