<script module lang="ts">
  import { defineMeta } from '@storybook/svelte-vite';
  import AppWindow from '../ui/AppWindow.svelte';
  import Frame from './Frame.svelte';
  import WindowDemo from './WindowDemo.svelte';

  const { Story } = defineMeta({
    title: 'Windows/AppWindow',
    component: AppWindow,
    parameters: { layout: 'fullscreen', controls: { disable: true } },
    // On the Docs page a window is only as tall as this.
    decorators: [(_, { viewMode }) => ({ Component: Frame, props: { docs: viewMode === 'docs' } })],
  });
</script>

<Story name="Cards, as in Notes" asChild><WindowDemo app="Notes" /></Story>
<Story name="Cards, as in Capture" asChild><WindowDemo app="Capture" /></Story>
<Story name="List, as in Safe" asChild><WindowDemo app="Safe" listed /></Story>
<Story name="On a phone" asChild><div style="width: 390px"><WindowDemo app="Safe" listed narrow /></div></Story>
<Story name="With a message" asChild><WindowDemo app="Notes" update /></Story>
<Story name="Empty" asChild><WindowDemo app="Capture" at="trash" /></Story>
<Story name="Settings" asChild><WindowDemo app="Notes" at="settings" /></Story>
