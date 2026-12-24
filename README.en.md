<div align="center">
  <img src="assets/gamedraw-logo.svg" alt="GameDraw" width="150" />

# 🎲 GameDraw 1.1.0 — Crystal Evolution

**You've got games. Lots of games. GameDraw helps you decide what to play.**

*Windows · English / Français · Local-first · No GameDraw account required*

Created by **Faboulous Sensei**.

**Documentation languages:** 🇬🇧 English (this file) · 🇫🇷 [Français — README.md](README.md).
</div>

> Internal P21 candidate. Do not publish. Migration testing deferred to 1.1.1.

## 🔄 GitHub updates

In **Settings → Updates**, choose whether GameDraw checks on startup. The official repository is [FaboulousSan/GameDraw](https://github.com/FaboulousSan/GameDraw/releases). No GitHub token is required. Stable excludes prereleases; Beta includes them. An animated update notification shows a newer release; manual checking remains available. Downloads have a real progress bar and are saved in Downloads after SHA-256 verification.

To enable automatic downloading, open **Advanced options**, confirm your Windows edition (NSIS, MSI or Portable) and enable **Download new releases automatically (no installation)**. Startup checking must also be enabled. Consent is off by default, bound to the executable path and edition, and revoked on channel changes. A compatible unique asset with valid SHA-256 and size is required. A downloaded and verified file can be reused. Moving the executable may require renewed consent.

Installation is manual in the standard 1.1.0 build. The signed qualification tools are not a production updater. Back up your data, close GameDraw and run the matching installer, or keep the previous portable executable and run the new one. Do not mix editions. See [update audit](docs/UPDATE-AUDIT-1.1.0.md).

## 👀 A quick look

Illustrative screenshots: some visual details may differ from the current candidate.

### 📚 Your game library

<p align="center"><img src="docs/screenshots/gamedraw-bibliotheque.png" alt="GameDraw game library" width="880" /></p>

Organize your PC and Switch games, assign play statuses and ratings, track completion, add tags and personal notes, and make the backlog useful rather than intimidating.

### 🌱 Starting with an empty library

<p align="center"><img src="docs/screenshots/gamedraw-bibliotheque-vide.png" alt="Empty GameDraw library" width="760" /></p>

Start by importing a list, connecting to Steam, or adding games manually. You don't need to set up any online account just to use GameDraw.

---

> **Screenshot:** the import menu screenshot below shows an earlier layout. Use the single **Import games** button in the current release.

Library and Backlog offer six sorts before pagination: A–Z (default), Z–A, rating ascending/descending, favorites and want-to-play. Each view retains its own choice during the current app session, including navigation. Natural sorting handles case, accents and numbers without reordering stored data or artwork.

# 📥 Import your games

Go to **Library → Import games** after selecting your target library (**PC** or **Switch**).

<p align="center"><img src="docs/screenshots/gamedraw-import-menu.png" alt="Import menu showing Steam, TXT/CSV, and ZIP" width="880" /></p>

| Import method | What it does | Use it when… |
|---|---|---|
| **From Steam** | Imports eligible owned games from a configured Steam account | Your PC games are already on Steam |
| **TXT list** | Imports one game title per line | You have a simple Notepad list |
| **CSV list** | Imports titles and optional statuses, tags, descriptions, comments | You want to organize your collection immediately |
| **GameDraw ZIP archive** | Imports an exported GameDraw library and its cover images | You are restoring or transferring a library |

GameDraw skips duplicate names during list imports so you do not end up with the same title multiple times.

## 🎮 Importing from Steam

1. Open **Settings → Connections** and enter your **Steam Web API key** and **SteamID64**.
2. Go to **Library → Import → From Steam**.
3. Choose **Retrieve Steam library** and select the games you want.
4. Select **Import selection**.
5. Return to the relevant library to see the imported titles.

<p align="center"><img src="docs/screenshots/gamedraw-import-steam.png" alt="Steam library import in GameDraw" width="880" /></p>

If nothing is returned, check the Steam account identifiers and whether its games are visible to the API.

## 📝 Importing a `.txt` file — step by step

**No API key is needed.** The text file should contain **one game title per line**.

### 1. Make a list in Windows Notepad

Copy or type:

```text
Hades
Celeste
Baldur's Gate 3
Dave the Diver
Stardew Valley
```

Select **File → Save as** in Notepad. Name the file `my-pc-games.txt` or `my-switch-games.txt`, choose **UTF-8** encoding, and save it to a place you can find (Desktop or Downloads). If Windows adds `.txt` again, use *All files* under the file type selector.

Check that the final name is `.txt`, not `.txt.txt`.

Sample files: [`docs/examples/exemple-jeux.txt`](docs/examples/exemple-jeux.txt) and the [ready-to-import Switch and PC collections](docs/examples/listes-jeux/README.md).

### 2. Open the import dialog

Follow **Library → choose PC or Switch → Import → List / CSV**.

<p align="center"><img src="docs/screenshots/gamedraw-import-menu.png" alt="Where to open TXT/CSV import" width="820" /></p>

The chosen library matters: the games go into **that** PC or Switch library. For Switch 1 and Switch 2 titles, you can tag the games to distinguish generations.

### 3. Select or paste the list

In the **Import a list** dialog, click the file/drop area and select your `.txt`, or drag the file onto it. Alternatively, paste the titles directly into the text area and select **Import pasted text**.

<p align="center"><img src="docs/screenshots/gamedraw-import-liste-txt-csv.png" alt="TXT/CSV import dialog" width="820" /></p>

### 4. Check the imported games

Open the PC or Switch library that you selected. Imported games can then receive cover images, ratings, tags and statuses and can be included in random draws. If nothing appears, check the selected platform and active filters.

More details, including CSV, are available in the [TXT/CSV import guide (French)](docs/GUIDE-IMPORT-TXT-CSV.md).

## 📊 Importing a `.csv` file

Use **Library → PC or Switch → Import → List / CSV** and select the `.csv` file.

A `Nom` (name) column is required; the supported optional columns include `Statut` (status), `Tags`, `Description`, and `Commentaire` (comment). For maximum compatibility use the actual import column names:

```csv
Nom,Statut,Tags,Description,Commentaire
Hades,Terminé,"roguelike,action",Underworld escape,Replay later
Celeste,En cours,"platformer,indie",Mountain climb,Chapter 7
```

GameDraw accepts **commas and semicolons**, quoted fields, and UTF-8 files with a BOM, including many CSV exports from French-language Excel installations:

```csv
Nom;Statut;Tags
"Super Mario Odyssey";En cours;"Switch 1, Mario"
"Celeste";Non commencé;"platformer;indie"
```

See [`docs/examples/exemple-jeux.csv`](docs/examples/exemple-jeux.csv).

### 🎁 Included starter packs

| Platform | TXT | CSV | Titles |
|---|---|---|---:|
| Switch 1 | [TXT](docs/examples/listes-jeux/jeux-switch-1.txt) | [CSV](docs/examples/listes-jeux/jeux-switch-1.csv) | 60 |
| Switch 2 | [TXT](docs/examples/listes-jeux/jeux-switch-2.txt) | [CSV](docs/examples/listes-jeux/jeux-switch-2.csv) | 40 |
| Switch 1 + 2 | [TXT](docs/examples/listes-jeux/jeux-switch-1-et-2.txt) | [CSV](docs/examples/listes-jeux/jeux-switch-1-et-2.csv) | 100 |
| PC | [TXT](docs/examples/listes-jeux/jeux-pc.txt) | [CSV](docs/examples/listes-jeux/jeux-pc.csv) | 60 |

These are starter selections, not an exhaustive collection. TXT files contain titles, whereas CSV files also carry platform tags.

## 📦 Importing a GameDraw ZIP archive

Use **Library → Import → ZIP archive** to restore a previously exported library and its images. For an entire-application backup, including preferences and history, use **Settings → Data → Backup** instead.

---

# 🖼️ Game cover images

Open **Library → select a game → Edit (pencil icon)**. You can:

- Select **Choose a file** for a local PNG, JPEG, WEBP or GIF image.
- Search **Steam** (no key for game cover search), **RAWG** (API key), or **SteamGridDB** (API key).
- Paste a direct image URL, then select **Apply** to download and save the cover locally.

## 🔍 SteamGridDB artwork studio

Open **Library → select a game → Edit (pencil icon) → SteamGridDB studio · find artwork**. A **native top-layer dialog** opens in GameDraw. Its Close button and Escape key remain available at small window sizes and 125/150% Windows scaling, with independently scrollable content.

**With a SteamGridDB API key:**

1. Go to **Settings → Connections**, enable SteamGridDB, enter your **own SteamGridDB API key** (not a Steam Web API key) and click **Test SteamGridDB connection**. The input is hidden by default.
2. Open the game's details, select **Edit**, then **SteamGridDB studio**.
3. Search by title and choose the **correct game** from the matches. Game editions and similar titles are listed separately.
4. Browse **Portrait / Landscape / Square** artwork and use **Next** / **Previous** to move through pages.
5. Click **Use** beneath the image you want. GameDraw downloads and validates the **original image**, stores it locally and updates the game cover. Reopen the game after restarting to verify persistence.

**Without an API key:** choose **Browse SteamGridDB in GameDraw**. The public website opens in a **GameDraw-managed WebView2 window**; you can browse game artwork without an API key. On the chosen image, use **Copy image address** and paste the **direct HTTPS image URL** into the studio, or choose **Save image** and import the local file. **External browser** remains a fallback if the website does not load in WebView2. After applying, close the studio; your artwork is saved in the library. The public site is not the API: automatic access to its image catalogue requires a valid SteamGridDB API key. No web scraping or unofficial API bypass is used.

**Errors:** HTTP `401` = API key refused, `403` = permission denied, `429` = rate limit, timeout = connection issue. Manual image import remains available in all cases. The application does not include API credentials in its error logs.

**Note:** You can use landscape or square artwork as a cover, but GameDraw's library cards are mostly portrait-shaped. Choose Portrait for the most consistent appearance.

---

# 🚀 Installing or running GameDraw on Windows

| Build | Typical output | Suitable for |
|---|---|---|
| NSIS installer | `GameDraw_1.1.0_x64-setup.exe` | Standard guided installation |
| MSI installer | `GameDraw_1.1.0_x64_fr-FR.msi` | Windows Installer workflows |
| Portable executable | `Portable\GameDraw-PortableV1.1.0.exe` | Run without an installer |

Windows x64 and WebView2 are required, including for portable mode. These filenames describe expected deliverables; this development ZIP contains sources, not qualified installers. The exact filename may vary according to the packaging tools. To use portable mode, launch the executable from its supplied folder. User data still lives in the Windows user profile rather than beside the executable.

## 🌍 First run and language choice

GameDraw detects the Windows language and suggests **English** or **Français**. You can change the language later under **Settings → About** (in French: **Options → À propos**).

---

# 🎲 Features

**Random game draws:** filter games, draw one or several titles, avoid repetition, use roulette-style options, choose among 20 draw animations and 45 reveal effects, and configure timed sessions.

**Library management:** record statuses, personal ratings, tags, comments, played hours, challenges, favorites, plans to play, progress, endings, and 100%-completion flags.

**Backlog:** find games waiting to be played or completed.

**Statistics:** draw history, platform breakdowns, progress, heatmaps, rating coverage, and regularity. Global activity offers 28, 91 or 182 days with total draws, active days and daily peak. Achievements can be searched and filtered by unlocked/locked status; hidden achievements still count towards overall progress.

**Achievements:** 143 in-app achievements for interacting with your gaming library.

**Adding games individually:** add a title manually or look it up using the supported Steam / RAWG sources or predefined catalogues.

---

# 💾 Data and backups

GameDraw is **local-first**. By default, Windows application data is stored under:

```text
%APPDATA%\com.sensei.gamedraw\
```

Use **Settings → Data** for full backup and restore, distinct from a library ZIP export. Portable shares the Windows user profile: test 1.1.0 in an isolated account or VM without touching the production data. Never remove pending recovery markers manually. Make a backup before moving to another PC or manually changing files. Internet access is used when you deliberately perform online operations such as Steam imports and cover searches; a GameDraw login is not required.

## ⌨️ Shortcuts

| Key | Action |
|---|---|
| `Space` | Start a random draw |
| `1` through `6` | Switch application view |
| `Escape` | Close supported dialogs |
| Right click | Open available context menus |

## 🎨 Appearance and Windows icons

Each surface group displays its customized-zone count. Restore inheritance resets only that group, keeping the global material, other groups and finishes unchanged.

The Material Studio follows three steps: global material, per-zone customization (Games and progress, Interface and controls, Settings and services), then finishes. All eleven selectors remain available in a responsive compact layout.

You can change 24 themes, effects, sounds, transitions and interface spacing density. In Options → Appearance, choose one of eleven independent main-surface materials: Classic 1.0.8, Liquid Glass, Crystal 2.0, Satin 2.0, Titanium, Obsidian, Frosted, Soft Touch, Velvet, Pearl Glass or Ember. These are static finishes without dynamic blur, independent of the Canvas FX profile.

In **Settings → Draw → Draw and reveal studio**, select Reveal and filter seven families or search in French/English. Select an effect and choose **Test selection** to bring the stage into view and audition without changing the saved preference or drawing a real game. Stop, replay, revert to the active effect or **Apply effect** to save. The configured duration is shown. The FPS cap applies only to the reveal Canvas, not to DOM draw animations, which follow browser cadence. The Draw catalogue uses the same workflow: 20 styles, five families, bilingual search and test without changing your preference. Apply the style explicitly. Both catalogues retain independent filters and selections. Each of the 45 reveals and 20 draw styles has a static SVG glyph, reused in the test stage. Forced colours and reduced motion suppress decorative animations in both engines.

**Expand stage** enlarges the preview within Settings, without opening another window. Arrow buttons browse the filtered effects and show the current position. Changing the stage size stops the active test; replay manually. Compact restores the catalogue. The selection remains temporary until Apply.

Both studios distinguish active, saving, saved and failed settings, with a retry action on failure. The finite confirmation respects system accessibility settings. Rainbow, Concentric waves and Kaleidoscope have distinct Premium/Ultra finishes.

The Crystal Material Studio offers eleven previews and independent presets for draw surfaces, library cards and toolbars, backlog cards and filters, header/navigation, MotionDropdown selectors/menus, the game detail dialog, statistics/achievements and notifications/updates (toast, popup and update panel cards). Menus, game details, statistics/achievements and notifications/updates inherit the global material independently of other overrides.

Non-Classic medals use static SVG facets; on wide windows, activity and recent draws appear side by side when draw history exists. Non-Classic details use a static matte without a blurred image copy; the original cover remains intact. Each zone can inherit the global material or select Classic or another preset. Resetting materials leaves unrelated preferences unchanged. Two additional independent zones cover Settings cards, sidebar and heading, and common dialogs (confirmation, language, update consent, imports, tags, restore/delete and artwork studio).

Crystal finishes provides four global static controls for non-Classic surfaces: highlight, shadow intensity, decorative edges and halo (off by default). Preview locally, then Apply; cancel or reset to the original values (100/100/100/0). Classic and focus indicators are unaffected. These are not animation intensity settings.

An eleventh Controls scope customizes shared primary buttons and switches independently of other surfaces, inheriting the global material or explicitly selecting Classic. Accent colors, glyphs and functional states remain intact. Soft Touch disables the primary button sheen animation. Per-zone fine tuning is not available; global finishes do not control these controls. Secondary FX/sound preview buttons and SteamGridDB actions in Settings also use the Controls material. In static LED mode, Backlog does not create animated-status halo observers. The **white transparent icon** is the default Windows executable/desktop/taskbar icon; a **dark alternative** is available from appearance settings for the app window. For a desktop shortcut, use **Right click → Properties → Change Icon → Browse** and choose `GameDraw-Light.ico` or `GameDraw-Dark.ico` from the supplied Windows icon files.

If the taskbar still displays a previous icon, close GameDraw, unpin the old shortcut and pin the updated executable. Windows caches shortcut icons.

## 🪟 Integrated Windows window frame

GameDraw uses a custom top bar that matches the application theme, with minimize, maximize/restore and close buttons. Drag an empty area of its header to move the window. Timed sessions retain their close confirmation. Main content follows the available viewport width rather than a fixed density-specific cap. Draw and collection grids adapt when the window is resized. Isolated Chromium QA is complete; native Windows maximize/restore and DPI changes still require qualification.

---

# 🛟 Troubleshooting

- **Cannot import a list?** Confirm that you selected the intended PC/Switch library, the extension is `.txt` or `.csv`, and the file is UTF-8. Check active filters and duplicate titles.
- **No cover appears?** Try **Edit → Choose a file**, or a valid direct image URL. The replacement thumbnail indicates a missing or unsupported source.
- **SteamGridDB search does not work?** Confirm the source is enabled and the SteamGridDB API key is valid. API HTTP 401 is a credential error. Use the website through your usual browser as an alternative.
- **Steam library import is empty?** Check SteamID64, Steam Web API key and privacy settings.
- **App looks different after an update?** Windows can cache icons; restart and update pinned shortcuts.
- **Need logs?** Check the local GameDraw diagnostic log under your application data directory. Keep a backup before any manual cleanup.

For development or Windows packaging, refer to [the DEV-HUB V2 guide](docs/GameDraw-DEV-HUB-V2.md) and [Windows release test plan](docs/ROADMAP-DEVHUB-v1.1.0.md).

## 🔐 Privacy

The application primarily uses local storage. It contacts supported online services for actions you request, and GitHub at startup if you opted into update checks. You can turn this off in Settings → Updates. You do not need to register a GameDraw account to use the random game picker.

## 👤 About

**GameDraw 1.1.0**  
Created by **Faboulous Sensei**  
© 2026 Faboulous Sensei. All rights reserved.

---

<div align="center">**🎲 Have fun — GameDraw picks the game. Playing it is still up to you.**</div>

## Library actions and Windows integration

### Library right-click menu
Use the context menu to edit, rate, set statuses or manage selected games. Confirm destructive actions. Cover art is stored locally; use **Edit → artwork studio** to search Steam, SteamGridDB or IGDB, or import a local image/HTTPS image URL. SteamGridDB API searches need a personal API key; public browsing is available without one. IGDB uses a Twitch Client ID and access token held in session memory. See [IGDB setup](docs/IGDB.md).

### Windows startup and seasonal appearance
In **Settings → Appearance**, configure optional Windows startup and the notification area. Christmas mode offers independent snow, garland and Santa settings, including a separate seasonal tray icon. The seasonal settings do not require startup to be enabled.

### Performance and accessibility
Choose a rendering profile in **Settings → Draw** (Classic, Eco, Balanced, Premium or Ultra). Reduced motion and high contrast take priority. Manual draw mode allows stopping or cancelling a draw; the startup preference is separate from the temporary mode on the home screen.

## Development and support

Use [DEV-HUB V2](docs/GameDraw-DEV-HUB-V2.md) for source import, Sync, Doctor, Validate and Release. Run `npm.cmd run check` before building. The Windows preflight is `node tools/release-readiness.mjs`. Build status and qualification are tracked in the [1.1.0 roadmap](docs/ROADMAP-DEVHUB-v1.1.0.md). Report bugs with the DEV-HUB log via [GitHub Issues](https://github.com/FaboulousSan/GameDraw/issues).

[Release notes](CHANGELOG.en.md) · [Development journal](JOURNAL-DEV.md)
