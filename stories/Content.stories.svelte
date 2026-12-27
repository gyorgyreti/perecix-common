<script module lang="ts">
  import { defineMeta } from '@storybook/svelte-vite';
  import Card from '../ui/Card.svelte';
  import Cards from '../ui/Cards.svelte';
  import Confirm from '../ui/Confirm.svelte';
  import EmptyState from '../ui/EmptyState.svelte';
  import Toolbar from '../ui/Toolbar.svelte';
  import Icon from './Icon.svelte';

  const { Story } = defineMeta({ title: 'Windows/Content', component: Toolbar, subcomponents: { Cards, Card, Confirm, EmptyState }, parameters: { controls: { disable: true } } });
</script>

{#snippet search()}
  <input class="input" type="search" placeholder="Search" aria-label="Search" />
  <select class="input" aria-label="When"><option>Any time</option><option>Today</option></select>
{/snippet}

<Story name="Toolbar" asChild>
  <Toolbar end={search}>
    <button class="btn primary"><Icon name="plus" size={16} />New note</button>
    <button class="btn"><Icon name="grid" size={16} />Arrange</button>
  </Toolbar>
</Story>

<Story name="Cards" asChild>
  <Cards>
    <Card>
      <div style="height: 110px; background: #fde68a"></div>
      {#snippet foot()}<b style="flex: 1">Its name</b><button class="icon-btn" title="Edit" aria-label="Edit"><Icon name="edit" size={16} /></button><button class="icon-btn" title="Delete" aria-label="Delete"><Icon name="trash" size={16} /></button>{/snippet}
    </Card>
    <Card>
      <div style="height: 110px; background: #bfdbfe"></div>
      {#snippet foot()}<Confirm text="Delete it?" yes="Delete" no="Cancel" onyes={() => {}} onno={() => {}} />{/snippet}
    </Card>
    <Card>
      <div style="height: 110px; background: #bbf7d0"></div>
      {#snippet foot()}<b style="flex: 1">Its settings are open</b>{/snippet}
      {#snippet more()}<label><input type="checkbox" checked /> Always on top</label>{/snippet}
    </Card>
  </Cards>
</Story>

<Story name="Empty" asChild>
  <EmptyState text="There are no pictures yet." hint="Take the first one with Ctrl+Shift+1, or with the button.">
    {#snippet buttons()}<button class="btn primary"><Icon name="camera" size={16} />New picture</button>{/snippet}
  </EmptyState>
</Story>
