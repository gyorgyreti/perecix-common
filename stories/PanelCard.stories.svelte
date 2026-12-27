<script module lang="ts">
  import { defineMeta } from '@storybook/svelte-vite';
  import { fn } from 'storybook/test';
  import Logo from '../ui/Logo.svelte';
  import PanelCard from '../ui/PanelCard.svelte';
  import PanelRow from '../ui/PanelRow.svelte';
  import { apps } from './apps';
  import Icon from './Icon.svelte';

  const { view, path, dot } = apps.Notes;
  const { Story } = defineMeta({
    title: 'PanelCard',
    component: PanelCard,
    argTypes: { logo: { control: false }, openIcon: { control: false }, children: { control: false } },
    args: { label: 'Perecix Notes', openLabel: 'Open the main window', onopen: fn(), onclose: fn(), onheight: fn() },
  });
  let through = $state(true);
</script>

{#snippet logo()}<Logo app="Notes" {view} {path} {dot} size={15} />{/snippet}
{#snippet openIcon()}<Icon name="edit" size={16} />{/snippet}
{#snippet children()}
  <PanelRow text="New note" keys="Ctrl+Alt+N" onclick={() => {}}>{#snippet icon()}<Icon name="plus" />{/snippet}</PanelRow>
  <PanelRow text="Hide the notes" keys="Ctrl+Alt+H" onclick={() => {}}>{#snippet icon()}<Icon name="eye-off" />{/snippet}</PanelRow>
  <PanelRow text="Click through" on={through} onclick={() => (through = !through)}>{#snippet icon()}<Icon name="through" />{/snippet}</PanelRow>
{/snippet}

<Story name="Notes">
  {#snippet template(args)}
    <div style="width: 300px">
      <PanelCard {...args} {logo} {openIcon} {children} />
    </div>
  {/snippet}
</Story>
