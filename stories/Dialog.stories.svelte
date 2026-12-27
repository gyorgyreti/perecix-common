<script module lang="ts">
  import { defineMeta } from '@storybook/svelte-vite';
  import Dialog from '../ui/Dialog.svelte';
  import DialogDemo from './DialogDemo.svelte';

  const { Story } = defineMeta({ title: 'Windows/Dialog', component: Dialog, parameters: { controls: { disable: true } } });
</script>

<Story name="Try it" asChild><DialogDemo /></Story>
<!-- Not on the Docs page: it would cover that. -->
<Story name="Open" tags={['!autodocs']} asChild><DialogDemo start /></Story>
