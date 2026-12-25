<script lang="ts">
  // The tab at the edge of the screen, with the app's own sign on it. It only tells what is done with it: the app moves
  // the window, and follows the dragging itself.
  import { Menu, type MenuItemOptions } from '@tauri-apps/api/menu';
  import type { Snippet } from 'svelte';

  interface Props {
    /** left | right | top | bottom */
    edge: string;
    /** It is being dragged. */
    dragging: boolean;
    /** Its panel is open. */
    open: boolean;
    /** Shows where it is, for a few seconds. */
    flash?: boolean;
    color?: string;
    /** While nothing is going on with it. */
    opacity?: number;
    label: string;
    tip: string;
    /** What its right-click menu has. */
    menu: () => MenuItemOptions[];
    ondragstart: () => void;
    ondragend: () => void;
    /** A click. */
    ontoggle: () => void;
    children: Snippet;
  }
  let { edge, dragging, open, flash = false, color = '#141414', opacity = 0.85, label, tip, menu, ondragstart, ondragend, ontoggle, children }: Props = $props();

  let from: { x: number; y: number } | null = null, moved = false;

  function down(e: PointerEvent) {
    if (e.button !== 0) return;
    from = { x: e.screenX, y: e.screenY };
    moved = false;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }
  function move(e: PointerEvent) {
    if (!from || moved || Math.abs(e.screenX - from.x) + Math.abs(e.screenY - from.y) <= 4) return;
    moved = true;
    ondragstart();
  }
  function up() {
    if (moved) ondragend();
    else if (from) ontoggle();
    from = null;
    moved = false;
  }
  async function context(e: MouseEvent) {
    e.preventDefault();
    await (await Menu.new({ items: menu() })).popup();
  }
</script>

<div
  class={['tab', edge, { open, flash, drag: dragging }]} style:--color={color} style:--rest={opacity} role="button" tabindex="-1" aria-label={label} title={tip}
  onpointerdown={down} onpointermove={move} onpointerup={up} onpointercancel={up} oncontextmenu={context}
>
  <span>{@render children()}</span>
</div>

<style>
  .tab {
    position: fixed;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--color);
    color: #f8fafc;
    cursor: grab;
    opacity: var(--rest);
    transition: opacity 0.15s;
  }
  .tab:hover,
  .open,
  .flash,
  .drag {
    opacity: 1;
  }
  .right { border-radius: 8px 0 0 8px; }
  .left { border-radius: 0 8px 8px 0; }
  .top { border-radius: 0 0 8px 8px; }
  .bottom { border-radius: 8px 8px 0 0; }
  span {
    display: flex;
    pointer-events: none;
  }
  .flash {
    animation: flash 0.5s ease-in-out 6;
  }
  @keyframes flash {
    0%,
    100% {
      filter: none;
      box-shadow: inset 0 0 0 2px #a9cdbe;
    }
    50% {
      filter: brightness(2.2) saturate(1.6);
      box-shadow: inset 0 0 0 3px #fbbf24;
    }
  }
  .drag {
    background: #4e7364;
    box-shadow: inset 0 0 0 2px #a9cdbe;
    cursor: grabbing;
  }
</style>
