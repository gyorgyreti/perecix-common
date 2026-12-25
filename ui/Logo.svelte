<script lang="ts">
  // The logo of a Perecix app by the shared rule (perecix repository, README, "Logo and app name"): the mark without a
  // background, in the wordmark's colour, at the middle of the capitals' height. All its sizes follow the font size.
  interface Props {
    /** The app's name after "Perecix". */
    app: string;
    /** The mark: its viewBox, its line, and the middle of the green dot. */
    view: string;
    path: string;
    dot: [number, number];
    size?: number;
  }
  let { app, view, path, dot, size = 16 }: Props = $props();

  const HEIGHT = 1.094;
  const width = $derived.by(() => {
    const [, , w, h] = view.split(' ').map(Number);
    return ((HEIGHT * w) / h).toFixed(3);
  });
</script>

<span class="logo" style="font-size: {size}px">
  <svg viewBox={view} style="width: {width}em" aria-hidden="true">
    <path d={path} />
    <circle cx={dot[0]} cy={dot[1]} r="13" />
  </svg><span>Perecix <span class="app">{app}</span></span>
</span>

<style>
  .logo {
    display: inline-flex;
    align-items: baseline;
    gap: 0.4em;
    font-weight: 700;
    line-height: 1.3;
    white-space: nowrap;
  }
  svg {
    height: 1.094em;
    /* From the letters' baseline to the middle: (1.094em - 0.727em) / 2 */
    transform: translateY(0.18em);
    flex: none;
  }
  path {
    fill: none;
    stroke: currentColor;
    stroke-width: 16;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  circle {
    fill: var(--logo-dot);
  }
  .app {
    font-weight: 400;
  }
</style>
