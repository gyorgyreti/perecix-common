<script lang="ts">
  // Does with the tab what an app does: a click opens it, and dragged it jumps to the edge nearest to the pointer.
  import EdgeTab from '../ui/EdgeTab.svelte';
  import Sign from './Sign.svelte';

  let edge = $state('right'), dragging = $state(false), open = $state(false);

  let screen = $state<HTMLElement>();

  function follow(e: PointerEvent) {
    if (!dragging) return;
    const r = screen!.getBoundingClientRect();
    const far: [string, number][] = [['left', e.clientX - r.left], ['right', r.right - e.clientX], ['top', e.clientY - r.top], ['bottom', r.bottom - e.clientY]];
    edge = far.sort((a, b) => a[1] - b[1])[0][0];
  }
</script>

<svelte:window onpointermove={follow} />

<p bind:this={screen} class="muted">Click the tab, or drag it to another edge. It is {open ? 'open' : 'closed'}.</p>
<EdgeTab
  {edge} {dragging} {open} label="Tab" tip="Drag it to any edge" menu={() => [{ text: 'Settings' }]}
  ondragstart={() => (dragging = true)} ondragend={() => (dragging = false)} ontoggle={() => (open = !open)}
>
  <Sign app="Notes" />
</EdgeTab>

<style>
  p {
    position: absolute;
    inset: 0;
    display: grid;
    place-content: center;
    margin: 0;
    padding: 0 40px;
    text-align: center;
  }
</style>
