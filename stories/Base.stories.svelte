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
  </div>
</Story>

<!-- `.btn` with an icon before its text. -->
<Story name="Buttons with an icon" asChild>
  <div class="row">
    <button class="btn"><Icon name="copy" size={16} />Copy</button>
    <button class="btn primary"><Icon name="plus" size={16} />New note</button>
    <button class="btn danger"><Icon name="trash" size={16} />Delete</button>
    <button class="btn small"><Icon name="edit" size={14} />Edit</button>
    <button class="btn" disabled><Icon name="copy" size={16} />Disabled</button>
  </div>
</Story>

<!-- `.icon-btn`: only an icon, so it needs a `title` and an `aria-label`. Its background shows under the pointer. -->
<Story name="Icon buttons" asChild>
  <div class="row">
    <button class="icon-btn" title="Edit" aria-label="Edit"><Icon name="edit" size={16} /></button>
    <button class="icon-btn" title="Copy" aria-label="Copy"><Icon name="copy" size={16} /></button>
    <button class="icon-btn" title="Delete" aria-label="Delete"><Icon name="trash" size={16} /></button>
    <button class="icon-btn" title="Settings" aria-label="Settings"><Icon name="settings" size={16} /></button>
    <button class="icon-btn" title="Disabled" aria-label="Disabled" disabled><Icon name="edit" size={16} /></button>
  </div>
</Story>

<!-- With `.on` and `aria-pressed`. -->
<Story name="Buttons that stay on" asChild>
  <div class="row">
    <button class="btn on" aria-pressed="true"><Icon name="through" size={16} />Click through</button>
    <button class="btn" aria-pressed="false"><Icon name="eye-off" size={16} />Hide all</button>
    <button class="icon-btn on" title="Pin" aria-label="Pin" aria-pressed="true"><Icon name="pin" size={16} /></button>
    <button class="icon-btn" title="Pin" aria-label="Pin" aria-pressed="false"><Icon name="pin" size={16} /></button>
  </div>
</Story>

<Story name="Fields" asChild>
  <div class="row">
    <input class="input" placeholder="Text" aria-label="Text" />
    <select class="input" aria-label="Choice"><option>First</option><option>Second</option></select>
    <input class="input" type="search" placeholder="Search" aria-label="Search" />
    <input class="input" type="password" value="password" aria-label="Password" />
    <input class="input" type="number" value="5" aria-label="Number" />
    <input class="input" type="date" value="2026-12-27" aria-label="Date" />
    <input class="input" value="Disabled" disabled aria-label="Disabled" />
  </div>
</Story>

<Story name="Check boxes, radio buttons, slider" asChild>
  <div class="row">
    <label><input type="checkbox" checked /> On</label>
    <label><input type="checkbox" /> Off</label>
    <label><input type="checkbox" checked disabled /> Disabled</label>
    <label><input type="radio" name="r" checked /> First</label>
    <label><input type="radio" name="r" /> Second</label>
    <input type="range" value="60" aria-label="Slider" />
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
