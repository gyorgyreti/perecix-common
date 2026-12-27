<script lang="ts">
  // A whole window put together from the common parts, with made-up content. It works: the menu, the search, the settings.
  import { untrack } from 'svelte';
  import AboutCard from '../ui/AboutCard.svelte';
  import AppWindow from '../ui/AppWindow.svelte';
  import Card from '../ui/Card.svelte';
  import Cards from '../ui/Cards.svelte';
  import Confirm from '../ui/Confirm.svelte';
  import EmptyState from '../ui/EmptyState.svelte';
  import Logo from '../ui/Logo.svelte';
  import MessageBar from '../ui/MessageBar.svelte';
  import NavItem from '../ui/NavItem.svelte';
  import NavStatus from '../ui/NavStatus.svelte';
  import NavTitle from '../ui/NavTitle.svelte';
  import SettingsBlock from '../ui/SettingsBlock.svelte';
  import SettingsCard from '../ui/SettingsCard.svelte';
  import SettingsPage from '../ui/SettingsPage.svelte';
  import SettingsRow from '../ui/SettingsRow.svelte';
  import Toolbar from '../ui/Toolbar.svelte';
  import { apps, type App } from './apps';
  import Icon from './Icon.svelte';

  type Item = { name: string; about: string; color: string };
  interface Props {
    app: App;
    /** all | trash | settings */
    at?: string;
    /** There is an update. */
    update?: boolean;
    /** The things are in a list beside the content, as in Safe. */
    listed?: boolean;
    /** As narrow as a phone. */
    narrow?: boolean;
  }
  let { app, at = 'all', update = false, listed = false, narrow = false }: Props = $props();

  const { view, path, dot } = $derived(apps[app]);
  const NAMES = { Notes: ['Shopping', 'Ideas', 'Call the plumber', 'Books'], Safe: ['Example shop', 'Example bank', 'Example mail'], Capture: ['Window 1', 'Whole screen', 'Area 12', 'Example page'] };
  const COLORS = ['#fde68a', '#bfdbfe', '#fbcfe8', '#bbf7d0'];
  const PAGES = [{ id: 'general', text: 'General' }, { id: 'about', text: 'About' }];

  // svelte-ignore state_referenced_locally
  let open = $state(at), later = $state(!update), words = $state(''), page = $state('general'), chosen = $state(untrack(() => (narrow ? -1 : 0))), menu = $state(false), asked = $state(-1);
  // svelte-ignore state_referenced_locally
  let items = $state<Item[]>(NAMES[app].map((name, i) => ({ name, about: `10:${i + 2}5`, color: COLORS[i] })));
  const shown = $derived(open === 'trash' ? [] : items.filter((i) => i.name.toLowerCase().includes(words.toLowerCase())));
  const newText = $derived({ Notes: 'New note', Safe: 'New entry', Capture: 'New picture' }[app]);
  const go = (to: string) => ((open = to), (chosen = narrow ? -1 : 0), (menu = false));
  const add = () => items.unshift({ name: newText, about: 'now', color: COLORS[items.length % 4] });
</script>

{#snippet search()}<input class="input" type="search" placeholder="Search" aria-label="Search" bind:value={words} />{/snippet}
{#snippet empty()}
  <EmptyState text={open === 'trash' ? 'The trash is empty.' : 'Nothing was found.'} hint={open === 'trash' ? 'What you delete is kept here for 30 days.' : 'Try it with fewer letters.'} />
{/snippet}
{#snippet list()}
  <div class="search">{@render search()}<button class="btn primary" aria-label={newText} title={newText} onclick={add}><Icon name="plus" size={16} /></button></div>
  {#each shown as item, i}
    <button class={['item', { chosen: chosen === i }]} aria-pressed={chosen === i} onclick={() => (chosen = i)}><b>{item.name}</b><span class="muted">user@example.com</span></button>
  {:else}{@render empty()}{/each}
{/snippet}

<AppWindow navLabel="Views" list={listed && open !== 'settings' ? list : undefined} {narrow} chosen={chosen >= 0} bind:open={menu} closeLabel="Close the menu">
  {#snippet bar()}
    {#if listed && chosen >= 0 && open !== 'settings'}<button class="icon-btn" aria-label="Back" title="Back" onclick={() => (chosen = -1)}><Icon name="back" size={20} /></button>
    {:else}<button class="icon-btn" aria-label="Menu" title="Menu" onclick={() => (menu = true)}><Icon name="menu" size={20} /></button>{/if}
    <b>{open === 'settings' ? 'Settings' : open === 'trash' ? 'Trash' : (listed && shown[chosen]?.name) || 'All'}</b>
  {/snippet}
  {#snippet logo()}<Logo {app} {view} {path} {dot} />{/snippet}
  {#snippet nav()}
    <NavItem text="All" count={items.length} active={open === 'all'} onclick={() => go('all')}>{#snippet icon()}<Icon name="grid" size={16} />{/snippet}</NavItem>
    <NavTitle text="More" />
    <NavItem text="Trash" active={open === 'trash'} onclick={() => go('trash')}>{#snippet icon()}<Icon name="trash" size={16} />{/snippet}</NavItem>
  {/snippet}
  {#snippet foot()}
    <NavStatus text="Synced 2 minutes ago">{#snippet icon()}<Icon name="check" size={14} />{/snippet}</NavStatus>
    <NavItem text="Settings" active={open === 'settings'} onclick={() => go('settings')}>{#snippet icon()}<Icon name="settings" size={16} />{/snippet}</NavItem>
  {/snippet}
  {#snippet messages()}
    {#if !later}
      <MessageBar><b>Perecix {app} 9.9.9 is ready</b>
        {#snippet buttons()}<button class="btn small" onclick={() => (later = true)}>Later</button><button class="btn small primary">Update now</button>{/snippet}
      </MessageBar>
    {/if}
  {/snippet}

  {#if open === 'settings'}
    <SettingsPage title="Settings" compact={narrow} pages={PAGES} {page} onpage={(p) => (page = p)}>
      {#if page === 'general'}
        <SettingsCard>
          <SettingsRow text="Language"><select class="input"><option>English</option><option>Magyar</option></select></SettingsRow>
          <SettingsRow text="Theme"><select class="input"><option>As the system</option><option>Light</option><option>Dark</option></select></SettingsRow>
          <SettingsRow text="Start with the system" hint="It starts in the background when you sign in."><input type="checkbox" checked /></SettingsRow>
          <SettingsRow text="Tab at the edge of the screen" hint="Drag it to any edge."><input type="checkbox" checked /></SettingsRow>
        </SettingsCard>
        <SettingsCard title="Syncing"><SettingsBlock><p>Signed in as <b>user@example.com</b></p><button class="btn">Sync now</button></SettingsBlock></SettingsCard>
      {:else}
        <AboutCard app="Perecix {app}" version="version 9.9.9" license="License: MIT" checkLabel="Look for an update" quitLabel="Quit" oncheck={() => (later = false)} onquit={() => {}} />
      {/if}
    </SettingsPage>
  {:else if listed}
    {#if shown[chosen]}<h1>{shown[chosen].name}</h1><p class="muted">What is chosen in the list comes here.</p>{:else}<EmptyState text="Nothing is chosen." />{/if}
  {:else}
    <Toolbar end={search}>
      <button class="btn primary" onclick={add}><Icon name={app === 'Capture' ? 'camera' : 'plus'} size={16} />{newText}</button>
      {#if app === 'Notes'}<button class="btn"><Icon name="eye-off" size={16} />Hide all</button>{/if}
    </Toolbar>
    {#if shown.length}
      <Cards>
        {#each shown as item, i (item)}
          <Card>
            <div class="picture" style:background={item.color}></div>
            {#snippet foot()}
              {#if asked === i}
                <Confirm text="Delete it?" yes="Delete" no="Cancel" onno={() => (asked = -1)} onyes={() => { items.splice(items.indexOf(item), 1); asked = -1; }} />
              {:else}
                <span class="name"><b>{item.name}</b><span class="muted">{item.about}</span></span>
                <button class="icon-btn" title="Delete" aria-label="Delete" onclick={() => (asked = i)}><Icon name="trash" size={16} /></button>
              {/if}
            {/snippet}
          </Card>
        {/each}
      </Cards>
    {:else}{@render empty()}{/if}
  {/if}
</AppWindow>

<style>
  .picture {
    height: 120px;
  }
  .name {
    flex: 1;
    min-width: 0;
  }
  .name > *,
  .item > * {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .name .muted,
  .item .muted {
    font-size: 12.5px;
  }
  .search {
    display: flex;
    gap: 8px;
    padding: 14px;
    border-bottom: 1px solid var(--border);
  }
  .search .input {
    flex: 1;
    height: 36px;
  }
  .item {
    display: block;
    width: 100%;
    padding: 10px 16px;
    border: 0;
    border-left: 3px solid transparent;
    background: none;
    text-align: left;
  }
  .item:hover {
    background: var(--surface-2);
  }
  .chosen {
    border-left-color: var(--accent-line);
    background: var(--accent-softer);
  }
  h1 {
    margin: 0;
    font-size: 20px;
  }
</style>
