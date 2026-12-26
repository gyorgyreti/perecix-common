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
  /* The tab is always in the middle of its window, at the edge, as large as it is. The window is larger while the tab is being
     dragged (`Wish::loose` in perecix-tabs), so nothing moves on the screen when that changes. */
  @property --perecix-lift {
    syntax: '<length>';
    inherits: false;
    initial-value: 0px;
  }
  .tab {
    position: fixed;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--color);
    color: #f8fafc;
    cursor: grab;
    opacity: var(--rest);
    animation: var(--arrive) 0.24s cubic-bezier(0.2, 0.8, 0.2, 1);
    transition: opacity 0.15s, --perecix-lift 0.2s cubic-bezier(0.2, 0.8, 0.2, 1), box-shadow 0.2s;
  }
  .tab:hover,
  .open,
  .flash,
  .drag {
    opacity: 1;
  }
  .right,
  .left {
    top: calc(50% - 42px);
    width: calc(18px + var(--perecix-lift));
    height: 84px;
  }
  .top,
  .bottom {
    left: calc(50% - 42px);
    width: 84px;
    height: calc(18px + var(--perecix-lift));
  }
  .right { right: 0; border-radius: 8px 0 0 8px; --arrive: perecix-right; }
  .left { left: 0; border-radius: 0 8px 8px 0; --arrive: perecix-left; }
  .top { top: 0; border-radius: 0 0 8px 8px; --arrive: perecix-top; }
  .bottom { bottom: 0; border-radius: 8px 8px 0 0; --arrive: perecix-bottom; }
  span {
    display: flex;
    pointer-events: none;
    transition: scale 0.2s cubic-bezier(0.2, 0.8, 0.2, 1);
  }
  /* In the hand it is thicker and casts a shadow; along the edge it stays as long as it will be there. */
  .drag {
    --perecix-lift: 8px;
    box-shadow: 0 3px 14px rgba(0, 0, 0, 0.45), inset 0 0 0 1.5px #a9cdbe;
    cursor: grabbing;
  }
  .drag span {
    scale: 1.2;
  }
  .flash {
    animation: var(--arrive) 0.24s, flash 0.5s ease-in-out 6;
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
  /* At a new edge it slides in. It can't be seen until its window has got there (`HOP` in perecix-tabs). */
  @keyframes -global-perecix-right {
    0%, 18% { opacity: 0; translate: 100% 0; }
  }
  @keyframes -global-perecix-left {
    0%, 18% { opacity: 0; translate: -100% 0; }
  }
  @keyframes -global-perecix-top {
    0%, 18% { opacity: 0; translate: 0 -100%; }
  }
  @keyframes -global-perecix-bottom {
    0%, 18% { opacity: 0; translate: 0 100%; }
  }
  @media (prefers-reduced-motion: reduce) {
    .tab,
    span {
      transition: none;
    }
  }
</style>
