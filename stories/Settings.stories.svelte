<script module lang="ts">
  import { defineMeta } from '@storybook/svelte-vite';
  import SettingsBlock from '../ui/SettingsBlock.svelte';
  import SettingsCard from '../ui/SettingsCard.svelte';
  import SettingsRow from '../ui/SettingsRow.svelte';

  const { Story } = defineMeta({
    title: 'SettingsCard',
    component: SettingsCard,
    subcomponents: { SettingsRow, SettingsBlock },
    argTypes: { children: { control: false } },
    args: { title: 'General' },
  });
</script>

{#snippet children()}
  <SettingsRow text="Theme"><select class="input"><option>As the system</option><option>Light</option><option>Dark</option></select></SettingsRow>
  <SettingsRow text="Start with the system" hint="It starts in the background when you sign in."><input type="checkbox" checked /></SettingsRow>
  <SettingsRow text="New note" error="Another app uses this hotkey."><select class="input"><option>Ctrl+Alt+N</option></select></SettingsRow>
  <SettingsRow text="Folder" hint="C:\Users\Public\Pictures" buttons><button class="btn">Change</button><button class="btn">Open</button></SettingsRow>
  <SettingsRow text="File name" hint="For example: 2026-12-27 10.25" buttons wide><input class="input" style="width: 100%" value="{'{date} {time}'}" aria-label="File name" /></SettingsRow>
  <SettingsRow text="Leave out the notes" off><input type="checkbox" disabled />{#snippet hint()}Perecix Notes is not installed. <a href="https://perecix.hu">What is it?</a>{/snippet}</SettingsRow>
  <SettingsBlock><p>A freer part, for texts and forms.</p><button class="btn">Create a recovery key</button></SettingsBlock>
{/snippet}

{#snippet permission()}
  <SettingsRow text="Screen recording is not allowed yet" buttons><button class="btn primary">Open the settings</button></SettingsRow>
{/snippet}

<Story name="Settings" args={{ hint: 'These are only for this computer.' }}>
  {#snippet template(args)}<div style="max-width: 640px"><SettingsCard {...args} {children} /></div>{/snippet}
</Story>
<Story name="Asks for attention" args={{ title: 'Permission', attention: true }}>
  {#snippet template(args)}<div style="max-width: 640px"><SettingsCard {...args} children={permission} /></div>{/snippet}
</Story>
