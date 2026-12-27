<script module lang="ts">
  import { defineMeta } from '@storybook/svelte-vite';
  import css from '../ui/base.css?raw';
  import Icon from './Icon.svelte';

  // Read from the file, so that a new colour gets here by itself.
  const colors = [...new Set([...css.matchAll(/^ {2}(--[\w-]+): (?:#|var)/gm)].map((m) => m[1]))];
  const { Story } = defineMeta({ title: 'base.css' });
</script>

<Story name="Colours" asChild>
  <div class="colors">
    {#each colors as c}<div><i style:background="var({c})"></i><code>{c}</code></div>{/each}
  </div>
</Story>

<Story name="Buttons" asChild>
  <div class="row">
    <button class="btn">Button</button>
    <button class="btn primary">Primary</button>
    <button class="btn danger">Danger</button>
    <button class="btn small">Small</button>
    <button class="btn" disabled>Disabled</button>
    <button class="icon-btn" aria-label="Edit"><Icon name="edit" /></button>
  </div>
</Story>

<Story name="Fields" asChild>
  <div class="row">
    <input class="input" placeholder="Text" aria-label="Text" />
    <select class="input" aria-label="Choice"><option>First</option><option>Second</option></select>
  </div>
</Story>

<Story name="Texts" asChild>
  <p>Text</p>
  <p class="muted">Muted text</p>
  <p class="error">Error</p>
</Story>

<style>
  .colors {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(170px, 1fr));
    gap: 12px;
  }
  .colors div {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  i {
    width: 36px;
    height: 36px;
    border: 1px solid var(--border-strong);
    border-radius: 9px;
    flex: none;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
  }
</style>
