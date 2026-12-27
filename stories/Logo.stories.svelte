<script module lang="ts">
  import { defineMeta } from '@storybook/svelte-vite';
  import Logo from '../ui/Logo.svelte';
  import { apps, names } from './apps';

  const mark = ({ view, path, dot }: (typeof apps)['Notes']) => ({ view, path, dot });
  const { Story } = defineMeta({
    title: 'Logo',
    component: Logo,
    args: { size: 32 },
    argTypes: { size: { control: { type: 'range', min: 10, max: 96 } } },
  });
</script>

<Story name="Notes" args={{ app: 'Notes', ...mark(apps.Notes) }} />
<Story name="Safe" args={{ app: 'Safe', ...mark(apps.Safe) }} />
<Story name="Capture" args={{ app: 'Capture', ...mark(apps.Capture) }} />

<Story name="Sizes" asChild>
  {#each [15, 16, 21, 26, 48] as size}
    <p>{#each names as app}<span style="margin-right: 2em"><Logo {app} {...mark(apps[app])} {size} /></span>{/each}</p>
  {/each}
</Story>
