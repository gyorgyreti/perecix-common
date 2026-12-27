<script lang="ts">
  // An app's sign on the tab.
  import { apps, type App } from './apps';

  let { app }: { app: App } = $props();
  const sign = $derived(apps[app].sign);
</script>

<svg viewBox={sign.view} width="13" height="13" fill="none" stroke="currentColor" stroke-width={sign.line} stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d={sign.path} /></svg>
