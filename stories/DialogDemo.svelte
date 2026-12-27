<script lang="ts">
  import Dialog from '../ui/Dialog.svelte';

  // `start`: it is open from the first.
  let { start = false }: { start?: boolean } = $props();
  // svelte-ignore state_referenced_locally
  let open = $state(start);
  const close = () => (open = false);
</script>

<button class="btn" onclick={() => (open = true)}>Open the dialog</button>
{#if open}
  <Dialog title="Turn on quick unlocking?" onclose={close}>
    You won't have to type the master password on this device every time. You can turn it off in the settings.
    {#snippet buttons()}<button class="btn" onclick={close}>Not now</button><button class="btn primary" onclick={close}>Turn on</button>{/snippet}
  </Dialog>
{/if}
