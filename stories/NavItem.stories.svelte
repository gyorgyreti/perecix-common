<script module lang="ts">
  import { defineMeta } from '@storybook/svelte-vite';
  import { fn } from 'storybook/test';
  import NavItem from '../ui/NavItem.svelte';
  import NavStatus from '../ui/NavStatus.svelte';
  import Icon from './Icon.svelte';

  const { Story } = defineMeta({
    title: 'NavItem',
    component: NavItem,
    subcomponents: { NavStatus },
    argTypes: { icon: { control: false } },
    args: { text: 'Notes', count: 12, onclick: fn() },
  });
  const items = [['note', 'Notes', 12], ['check', 'Done', 3], ['trash', 'Trash', ''], ['settings', 'Settings', '']] as const;
  let at = $state(0);
</script>

{#snippet icon()}<Icon name="note" size={16} />{/snippet}

<!-- As in a main window: a click chooses. -->
<Story name="Menu" asChild>
  <nav>
    {#each items as [name, text, count], i}
      <NavItem {text} {count} active={at === i} onclick={() => (at = i)}>{#snippet icon()}<Icon {name} size={16} />{/snippet}</NavItem>
    {/each}
  </nav>
</Story>

<Story name="Plain">{#snippet template(args)}<div><NavItem {...args} {icon} /></div>{/snippet}</Story>
<Story name="Active" args={{ active: true }}>{#snippet template(args)}<div><NavItem {...args} {icon} /></div>{/snippet}</Story>
<Story name="Asks for attention" args={{ text: 'Audit', count: 2, warn: true }}>{#snippet template(args)}<div><NavItem {...args} {icon} /></div>{/snippet}</Story>
<!-- NavStatus.svelte: with `onclick` it is a button. -->
<Story name="Status" asChild>
  <nav>
    <NavStatus text="Synced 2 minutes ago">{#snippet icon()}<Icon name="check" size={14} />{/snippet}</NavStatus>
    <NavStatus text="It can't sync" bad title="No connection" onclick={() => {}}>{#snippet icon()}<Icon name="note" size={14} />{/snippet}</NavStatus>
  </nav>
</Story>

<style>
  nav,
  div {
    width: 220px;
    padding: 14px 10px;
    background: var(--nav-bg);
  }
  nav {
    display: grid;
    gap: 2px;
    border: 1px solid var(--nav-border);
  }
</style>
