<script module lang="ts">
  import { defineMeta } from '@storybook/svelte-vite';
  import { fn } from 'storybook/test';
  import AboutCard from '../ui/AboutCard.svelte';

  const { Story } = defineMeta({
    title: 'Windows/AboutCard',
    component: AboutCard,
    argTypes: { children: { control: false } },
    args: { title: 'About', app: 'Perecix Notes', version: 'version 9.9.9', license: 'License: MIT', checkLabel: 'Look for an update', quitLabel: 'Quit', oncheck: fn(), onquit: fn() },
  });
</script>

<Story name="About" />
<Story name="Looking for an update" args={{ busy: true, checkLabel: 'Looking…' }} />
<Story name="Up to date" args={{ result: 'It is up to date.' }} />
