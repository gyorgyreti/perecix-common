# Perecix common

[Magyarul](README.hu.md)

What [Perecix Notes](https://github.com/gyorgyreti/perecix-notes), [Perecix Safe](https://github.com/gyorgyreti/perecix-safe)
and [Perecix Capture](https://github.com/gyorgyreti/perecix-capture) have in common, so that it has to be corrected in one
place only. It is source code that the apps build into themselves; there is nothing to install here.

- `crates/perecix-tabs`: the tab at the edge of the screen, which keeps beside the tabs of the other Perecix apps. The feature
  `window` adds the windows of the tab and its panel, and dragging it; `pointer` is only for tests.
- `crates/perecix-desktop`: updating from the GitHub releases, and starting with the system
- `ui`: the interface's parts (Svelte 5)
  - `base.css`: the colours, light and dark, and the basic elements
  - `Logo.svelte`: the logo by the shared rule; the app gives its own mark
  - `EdgeTab.svelte`: the tab
  - `PanelCard.svelte`, `PanelRow.svelte`: the panel that opens from the tab, and what can be chosen on it
  - `NavItem.svelte`: an item of the main window's menu
  - `MessageBar.svelte`: news, a warning or an error in the window
  - `SettingsCard.svelte`, `SettingsRow.svelte`, `SettingsBlock.svelte`: a card of settings, a setting on it, and a freer part of it for texts and forms
  - `AppWindow.svelte`: the whole main window: the logo, the menu (`NavTitle.svelte` is the title of a group in it, `NavStatus.svelte` a line that says how something stands) and the content; on a phone the menu slides in
  - `Toolbar.svelte`, `Cards.svelte`, `Card.svelte`, `EmptyState.svelte`: what the content is made of
  - `Confirm.svelte`, `Dialog.svelte`: a question in the place of the buttons, and one over the window
  - `SettingsPage.svelte`, `AboutCard.svelte`: the settings with their pages, and the card about the app

The Storybook (`stories`, `.storybook`) shows these parts in the browser, without an app. It is not in the package the apps get.

What only looks alike stays in the apps: what is in the windows and the settings, the icons.

## Using it

Every app names the version it uses, and gets that one until the number is changed there. Both come straight from GitHub,
without an account or a key.

`Cargo.toml`:

```toml
perecix-tabs = { git = "https://github.com/gyorgyreti/perecix-common", tag = "v3.1.0", features = ["window"] }
perecix-desktop = { git = "https://github.com/gyorgyreti/perecix-common", tag = "v3.1.0" }
```

`package.json`:

```json
"perecix-common": "https://github.com/gyorgyreti/perecix-common/releases/download/v3.1.0/perecix-common-3.1.0.tgz"
```

npm 12 downloads a package from an address only if the project allows it: `allow-remote=root` in the `.npmrc` beside the
`package.json`. The lock files keep the commit and the checksum, so a version can't change unnoticed.

```svelte
<script lang="ts">
  import 'perecix-common/base.css';
  import Logo from 'perecix-common/Logo.svelte';
</script>
```

## A new version

1. Write the new number into `Cargo.toml` and `package.json`, then run `cargo check` and `npm install`, which put it into the
   lock files.
2. When it is on `main`, tag it `vX.Y.Z`: the Release workflow tests it and makes the release.
3. Change the number in the apps. It gets to the users with the apps' next releases.

## Trying it

```
cargo test --workspace --all-features
npm ci && npm run check
```

The Storybook, at http://localhost:6006 (`npm ci` is needed only the first time, and when the packages have changed):

```
npm ci
npm run storybook
```

License: MIT
