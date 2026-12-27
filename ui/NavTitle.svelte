<script lang="ts">
  // The title of a group in the main window's menu (AppWindow.svelte).
  let { text }: { text: string } = $props();
</script>

<h2>{text}</h2>

<style>
  h2 {
    margin: 14px 10px 4px;
    color: var(--nav-muted);
    font-size: 12.5px;
    font-weight: 600;
  }
</style>
