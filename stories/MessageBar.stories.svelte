<script module lang="ts">
  import { defineMeta } from '@storybook/svelte-vite';
  import MessageBar from '../ui/MessageBar.svelte';

  const { Story } = defineMeta({
    title: 'MessageBar',
    component: MessageBar,
    argTypes: { kind: { control: 'inline-radio', options: ['info', 'ok', 'warn', 'bad'] }, children: { control: false }, buttons: { control: false } },
  });
</script>

{#snippet children()}<b>Version 1.3.0 is ready</b><br />It takes a few seconds, then the app starts again.{/snippet}
{#snippet buttons()}<button class="btn small">Later</button><button class="btn small primary">Update now</button>{/snippet}

<Story name="Update">{#snippet template(args)}<MessageBar {...args} {children} {buttons} />{/snippet}</Story>
<Story name="Success" args={{ kind: 'ok' }}>Saved.</Story>
<Story name="Warning" args={{ kind: 'warn' }}>The other computer has newer changes.</Story>
<Story name="Error" args={{ kind: 'bad' }}>It could not be saved: the disk is full.</Story>
