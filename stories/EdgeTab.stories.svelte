<script module lang="ts">
  import { defineMeta } from '@storybook/svelte-vite';
  import { fn } from 'storybook/test';
  import EdgeTab from '../ui/EdgeTab.svelte';
  import type { App } from './apps';
  import Screen from './Screen.svelte';
  import Sign from './Sign.svelte';
  import TabDemo from './TabDemo.svelte';

  const { Story } = defineMeta({
    title: 'EdgeTab',
    component: EdgeTab,
    parameters: { layout: 'fullscreen' },
    decorators: [(_, { viewMode }) => ({ Component: Screen, props: { height: viewMode === 'docs' ? '180px' : '100vh' } })],
    argTypes: {
      edge: { control: 'inline-radio', options: ['right', 'left', 'top', 'bottom'] },
      color: { control: 'color' },
      opacity: { control: { type: 'range', min: 0.1, max: 1, step: 0.05 } },
      children: { control: false },
      menu: { control: false },
    },
    args: {
      edge: 'right', dragging: false, open: false, flash: false, color: '#141414', opacity: 0.85,
      label: 'Tab at the edge of the screen', tip: 'Drag it to any edge of the screen',
      menu: () => [{ text: 'Open the main window' }, { text: 'Settings' }, { text: 'Hide the tab' }],
      ondragstart: fn(), ondragend: fn(), ontoggle: fn(),
    },
  });
</script>

{#snippet sign(app: App)}<Sign {app} />{/snippet}

<!-- It can be clicked and dragged, as in an app. -->
<Story name="Try it" asChild><TabDemo /></Story>

<Story name="Right">{@render sign('Notes')}</Story>
<Story name="Left" args={{ edge: 'left' }}>{@render sign('Safe')}</Story>
<Story name="Top" args={{ edge: 'top' }}>{@render sign('Capture')}</Story>
<Story name="Bottom" args={{ edge: 'bottom' }}>{@render sign('Notes')}</Story>
<Story name="Open" args={{ open: true }}>{@render sign('Notes')}</Story>
<Story name="Dragging" args={{ dragging: true }}>{@render sign('Notes')}</Story>
<Story name="Flash" args={{ flash: true }}>{@render sign('Notes')}</Story>
