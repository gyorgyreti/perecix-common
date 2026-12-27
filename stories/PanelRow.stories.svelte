<script module lang="ts">
  import { defineMeta } from '@storybook/svelte-vite';
  import { fn } from 'storybook/test';
  import type { ComponentProps } from 'svelte';
  import PanelRow from '../ui/PanelRow.svelte';
  import Icon from './Icon.svelte';

  const { Story } = defineMeta({
    title: 'PanelRow',
    component: PanelRow,
    render: template,
    argTypes: { icon: { control: false }, on: { control: 'boolean' } },
    args: { text: 'New note', onclick: fn() },
  });
</script>

{#snippet template(args: Partial<ComponentProps<typeof PanelRow>>)}
  <div style="width: 280px">
    <PanelRow {...args} text={args.text ?? ''} onclick={args.onclick ?? (() => {})}>{#snippet icon()}<Icon name="plus" />{/snippet}</PanelRow>
  </div>
{/snippet}

<Story name="Plain" />
<Story name="With a hotkey" args={{ keys: 'Ctrl+Alt+N' }} />
<Story name="Switch on" args={{ text: 'Click through', on: true }} />
<Story name="Switch off" args={{ text: 'Click through', on: false }} />
<Story name="Long text" args={{ text: 'A text that is too long to have room in the row', keys: 'Ctrl+Alt+N' }} />
