# Perecix common

[In English](README.md)

A [Perecix Notes](https://github.com/gyorgyreti/perecix-notes), a [Perecix Safe](https://github.com/gyorgyreti/perecix-safe) és a
[Perecix Capture](https://github.com/gyorgyreti/perecix-capture) közös részei, hogy egy hibát csak egy helyen kelljen javítani.
Forráskód, amelyet az appok magukba építenek; itt nincs mit telepíteni.

- `crates/perecix-tabs`: a fül a képernyő szélén, amely a többi Perecix app füle mellé áll. A `window` funkció
  a fül és a panel ablakait és a fül húzását adja hozzá, a `pointer` csak a tesztekhez kell.
- `crates/perecix-desktop`: frissítés a GitHub-kiadásokból, és indítás a rendszerrel
- `ui`: a felület részei (Svelte 5)
  - `base.css`: a világos és a sötét színek, és az alapelemek
  - `Logo.svelte`: a logó a közös szabály szerint; a jelét az app adja meg
  - `EdgeTab.svelte`: a fül
  - `PanelCard.svelte`, `PanelRow.svelte`: a fülből nyíló panel, és amit rajta választani lehet
  - `NavItem.svelte`: a főablak menüjének egy eleme
  - `MessageBar.svelte`: újdonság, figyelmeztetés vagy hiba az ablakban
  - `SettingsCard.svelte`, `SettingsRow.svelte`, `SettingsBlock.svelte`: a beállítások egy kártyája, rajta egy beállítás, és egy kötetlenebb rész szövegeknek és űrlapoknak
  - `AppWindow.svelte`: a teljes főablak: a logó, a menü (a `NavTitle.svelte` egy csoport címe benne, a `NavStatus.svelte` egy sor arról, hogyan áll valami) és a tartalom; telefonon a menü beúszik
  - `Toolbar.svelte`, `Cards.svelte`, `Card.svelte`, `EmptyState.svelte`: a tartalom részei
  - `Confirm.svelte`, `Dialog.svelte`: kérdés a gombok helyén, illetve az ablak fölött
  - `SettingsPage.svelte`, `AboutCard.svelte`: a beállítások a lapjaikkal, és az app névjegye

A Storybook (`stories`, `.storybook`) ezeket a részeket mutatja meg a böngészőben, app nélkül. Az appokba kerülő csomagban nincs benne.

Ami csak hasonlít, az az appokban marad: az ablakok és a beállítások tartalma, az ikonok.

## Használat

Minden app megnevezi, melyik verziót használja, és azt kapja, amíg ott át nem írják a számot. Mindkettő közvetlenül a
GitHubról jön, fiók és kulcs nélkül. A beírandó sorok az [angol leírásban](README.md#using-it) vannak.

Az npm 12 csak akkor tölt le csomagot egy címről, ha a projekt engedi: ehhez `allow-remote=root` kell a `package.json` melletti
`.npmrc` fájlba. A zárolófájlok őrzik a commitot és az ellenőrző összeget, ezért egy verzió nem változhat meg észrevétlenül.

## Új verzió

1. Írd be az új számot a `Cargo.toml` és a `package.json` fájlba, majd futtasd a `cargo check` és az `npm install` parancsot,
   ezek írják be a zárolófájlokba.
2. Amikor a `main` ágon van, kapjon `vX.Y.Z` címkét: a Release munkafolyamat leteszteli, és elkészíti a kiadást.
3. Írd át a számot az appokban. A felhasználókhoz az appok következő kiadásával jut el.

## Storybook

A http://localhost:6006 címen nyílik meg. Az `npm ci` csak első alkalommal kell, és amikor a csomagok változtak.

```
npm ci
npm run storybook
```

Licenc: MIT
