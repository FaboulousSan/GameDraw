<div align="center">
  <img src="assets/gamedraw-logo.svg" alt="GameDraw" width="150" />

# 🎲 GameDraw 1.0.9 — Crystal Evolution

**You've got games. Lots of games. GameDraw helps you decide what to play.**

*Windows · English / Français · Local-first · No GameDraw account required*

Created by **Faboulous San**.

**Documentation languages:** 🇬🇧 English (this file) · 🇫🇷 [Français — README.md](README.md).
</div>

> **Status:** 1.0.9 development candidate (Q87), not for release. Features described here reflect the available source code; Windows qualification remains pending.

**Q87:** read-only SHA-256 references for manual QA evidence. [Q87 guide (FR)](docs/DEVHUB-FINALISATION-Q87.md).

**Q86:** installed npm tool versions checked against the lockfile. [Q86 guide (FR)](docs/DEVHUB-FINALISATION-Q86.md).

**Q85:** actual npm version probe and project-local MSVC Rust selection. Q84 verified Cargo.lock backup preserved. [Q85 guide (FR)](docs/DEVHUB-FINALISATION-Q85.md).

**Q83:** one search or gallery request at a time per studio; stale responses discarded, Windows startup state refreshed on window focus.

**Q82:** responsive game details, accessible rating and challenge controls, clearer editing and guarded URL keyboard handling.

**Q81:** release Canvas and observers after initialization failures, bounded regression workers.

**Q80:** Optional Windows startup in Settings → Appearance, independent seasonal tray icon preserved. [1.1.0 roadmap (FR)](docs/ROADMAP-DEVHUB-v1.1.0.md).

**Q79:** exact SteamGridDB artwork link saved and accessible from game details; cleared when replaced without a known source. Backward-readable data, Windows qualification pending.

**Q78:** adaptive artwork gallery, format-aware columns, readable titles and single scroll in short windows.

**Q77:** streamlined artwork studio, collapsible manual tools, clipboard and URL safeguards, IGDB reconnect after token rejection.

**Q76:** maximized launch, discreet theme shortcut, separate temporary draw choice and launch preference, shared studio IGDB search. [IGDB setup (FR)](docs/IGDB-Q87.md).

**Q75:** two stable inventories of data and covers before/after update; strict qualification rejects temporary writes.

**Q74:** cover removal tied to the exact cover, guarded concurrent operations and preservation of newly typed URLs; Windows qualification remains pending.

**Q73:** game details invalidate stale cover searches even after returning to the original title; Windows qualification remains pending.

**Q71:** automatic Steam covers are checked for portrait header dimensions before writing (JPEG, PNG, WebP); manual imports are unchanged. Windows qualification remains pending.

**Covers:** Steam portrait previews with sequential fallback, stale searches cleared on edits, and guarded public SteamGridDB opening. IGDB is integrated in the studio using a personal Client ID and session-only app token; manual import is also available. Live providers still require Windows testing.

[1.0.9 roadmap](docs/ROADMAP-DEVHUB-v1.0.9.md) · [DEV-HUB guide](docs/GameDraw-DEV-HUB-V2.md) · [Windows QA](docs/RECETTE-WINDOWS-Q87.md) · [Performance protocol](docs/PERFORMANCE-BASELINE-1.0.9.md).

**Interface:** festive logo hat, aligned navigation, stable icon tiles and responsive Updates/Connections. API keys are masked on screen with individual reveal controls.

**Q68:** Steam portrait covers, explicit cover removal and rename, simpler import, first-run theme, highest collection tier, NSIS Program Files and feedback link. [Detailed feedback (FR)](docs/RETOURS-COLLEGUE-Q87.md).

**Updates:** current version, check and startup preference first; advanced options, diagnostics and release notes are collapsed. Downloading remains separate from installation.

**Manual draw:** select Manual on the home screen, start the draw, then press Stop draw whenever you want. The home-screen choice is temporary; the launch default is set in Settings → Draw (automatic by default). The random result is selected at launch; stopping reveals and saves it. Automatic retains the 20 existing styles.

**Cancellation:** while waiting in manual mode, click Cancel draw or press Escape to discard the result without saving. The main button still reveals it.

Before packaging, DEV-HUB isolates previous same-version binaries. SHA-256 collection refuses different existing files; archive Livrables before another release.

DEV-HUB checks npm lock and Node fingerprints before reusing dependencies. A first reinstall after importing Q63 is expected. [Final qualification guide (FR)](docs/DEVHUB-FINALISATION-Q87.md).

Qualification rechecks build receipts after individual and paired checks; no automatic publication approval.

Regression uses relative paths to limit Windows command length. Manual evidence is rehashed after build-pair verification; this is not an attestation.

Seasonal snow also covers the title bar and navigation without intercepting clicks. The two snow switches are independent of the ribbon; Static mode takes precedence.

The local runtime QA check reports status counts per edition/mode and missing host fields, then re-verifies build evidence. It does not certify publication.

Statistics show remaining games to rate or draw in the cycle and remaining achievements (including hidden ones). Percentages reach 100% only on completion; gauges use the actual ratio. The timeline indexes only games matching visible draws.

Game details show completed and remaining challenges and their percentage (100% only when all are complete). An explicitly entered zero play time stays visible in overview mode. IME composition does not prematurely submit a new challenge.

Library, Backlog and global title search ignore case and Latin accents while preserving meaningful marks in other scripts (for example カ and ガ). Both local searches offer a clear button that returns focus to the input without changing other filters.

On the home screen, when draw filters are active and the panel is closed, the button shows eligible games out of the platform total. The count is hidden during platform loading. The eight decorative animation names are sampled without shuffling the entire library; winner selection remains independent.

In Crystal dropdowns, type a quick prefix to focus an option (accent-insensitive). Repeat an initial to cycle matches; after 700 ms without a key press, the prefix resets. Enter or Space selects, Escape closes. Moving focus does not change settings.

The Christmas decoration includes a layered SVG tree, grouped ornament highlights and adaptive snow crystal gradients. Particle budgets and motion safeguards remain bounded.

In Options, Theme Studio supports accent- and case-insensitive theme name or ID search. The result count and active theme remain visible even when filtered out; clearing returns focus to the search field. Filtering does not change settings.


[Change log (separate file)](CHANGELOG.en.md)

---

**FX studio:** bilingual term search, separate draw and reveal drafts, ready preview feedback when switching modes or restoring the active preference.

**Global search:** per-library progress, cancellation and IME search on text commit.

**Local covers:** shared fallback reads, bounded concurrency, cancellation and replacement of obsolete requests, with no permanent Base64 cache.

**Settings confirmation:** shared header, four persistence states and a short animation after an acknowledged write; no continuous motion, static FX studio status and retry on error.

**Crystal finishes:** active values, percentage-point differences, individual field restore, modified settings count and readout of the four displayed preview values. Three quick profiles, comparison with active settings, independent material preview and 1% sliders. Only Apply changes active finishes.

**Global search:** actual library-scan progress, current platform and a cancel action. Stale results are ignored.

**Theme switching:** a brief sweep respects visibility and accessibility preferences.


**Navigation and diagnostics:** Back to top avoids unnecessary geometry queries, header sheen stops on disposal and the diagnostic checks visibility before the first sample.


**Menus and dialogs:** robust keyboard navigation, focus restoration and listener cleanup; a cancelled gesture does not dismiss an import dialog.


**Covers:** native fallback guards against repeated errors and stale responses; card lazy loading and original aspect ratios are preserved.


**Transfer tracking:** progress represents received bytes; SHA-256 verification and file readiness are separate. A failed stage remains visible. No automatic execution.


**Reveal engine:** safe cancellation and replacement during drawing; Wind reads the theme color once at initialization. Autumn and Spiral have refined silhouettes in Premium/Ultra; other profiles retain their rendering.


**Library and Backlog:** select a page or all results without clearing previously selected games outside the filters; the selection counter identifies games outside the filters that are included in bulk actions. Confirmed deletion is restricted to the approved games and platform. Backlog supports title search combined with rating and status, a reset button on empty results and an additional-tag count. Six sort modes and 60-game pagination remain available.

Empty states distinguish an empty collection, no matching results and hidden games. Reset, import or show-all actions are offered when relevant. Selected success and warning text uses contrast-adjusted theme colors.


GameDraw helps you pick a game, organize PC and Switch collections, track progress and personalize the experience. Version 1.0.9 combines the Crystal interface with configurable effect profiles and requires no GameDraw account.


Liquid Glass and Frosted use refined static gradients. Menus coalesce positioning during resize, and long draw-result titles are laid out for readability.

## 🔄 GitHub updates

**On first launch**, after selecting the application language, GameDraw asks whether it should **check GitHub for updates at startup**. Choose **Yes** or **No**: no checks happen before you make this decision, and downloads/installations always require confirmation. Your selection is saved and can be changed in **Settings → Updates**. Existing users retain their previously saved preference.

GameDraw can check public **GitHub Releases** from **Settings → Updates**. The official repository **[FaboulousSan/GameDraw](https://github.com/FaboulousSan/GameDraw/)** is preconfigured. Choose **Stable** or **Beta**, and select **Check for updates**. Review the release notes, select a published GameDraw `.exe`/`.msi` installer and explicitly approve its download into **Windows Downloads**. Run the downloaded installer **manually** after checking the publisher.

For **new installations**, **Automatically check on startup** is explicitly offered on first launch (Yes / No); it may be changed later. **Existing preferences are preserved** when upgrading. If enabled, GameDraw checks once on launch, then shows an **animated update notification** with `current version → new version`, a preview of release notes, **View update / Later** actions, and optional Windows notification if permission was previously granted. Motion reduction follows Windows accessibility preferences. Use **Preview animated update notification** in Settings → Updates to test the interface right away, even if GitHub has no newer release; this is explicitly labelled as a preview. The installer download has a **real progress bar** showing the transferred bytes.

Disable the startup check to stop automatic GitHub requests; manual checks remain available. Neither downloads nor installations happen silently. No older release is offered as an update.

Fully automatic in-app installation requires a cryptographically signed **Tauri updater** with an official publisher public key and signed release assets. The signed qualification overlay uses a test key and is not for distribution. See the [beta integration contract](docs/IMPORT-BETA-UPDATER-1.0.5.md) and [English update guide](docs/MAJ-GITHUB-1.0.5-EN.md).

## 👀 A quick look

Illustrative screenshots: some visual details may differ from the current candidate.

### 📚 Your game library

<p align="center"><img src="docs/screenshots/gamedraw-bibliotheque.png" alt="GameDraw game library" width="880" /></p>

Organize your PC and Switch games, assign play statuses and ratings, track completion, add tags and personal notes, and make the backlog useful rather than intimidating.

### 🌱 Starting with an empty library

<p align="center"><img src="docs/screenshots/gamedraw-bibliotheque-vide.png" alt="Empty GameDraw library" width="760" /></p>

Start by importing a list, connecting to Steam, or adding games manually. You don't need to set up any online account just to use GameDraw.

---

> **Historical screenshot:** the import menu screenshot below shows an earlier layout. Use the single **Import games** button in the current release.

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
| NSIS installer | `GameDraw_1.0.9_x64-setup.exe` | Standard guided installation |
| MSI installer | `GameDraw_1.0.9_x64_en-US.msi` | Windows Installer workflows |
| Portable executable | `Portable\GameDraw-PortableV1.0.9.exe` | Run without an installer |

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

Use **Settings → Data** for full backup and restore, distinct from a library ZIP export. Portable shares the Windows user profile: test 1.0.9 in an isolated account or VM without touching the 1.0.8 production data. Never remove pending recovery markers manually. Make a backup before moving to another PC or manually changing files. Internet access is used when you deliberately perform online operations such as Steam imports and cover searches; a GameDraw login is not required.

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

For development or Windows packaging, refer to [the DEV-HUB V2 guide](docs/GameDraw-DEV-HUB-V2.md) and [Windows release test plan](docs/RECETTE-WINDOWS-Q70.md).

## 🔐 Privacy

The application primarily uses local storage. It contacts supported online services for actions you request, and GitHub at startup if you opted into update checks. You can turn this off in Settings → Updates. You do not need to register a GameDraw account to use the random game picker.

## 👤 About

**GameDraw 1.0.9**  
Created by **Faboulous San**  
© 2026 Faboulous San. All rights reserved.

---

<div align="center">**🎲 Have fun — GameDraw picks the game. Playing it is still up to you.**</div>

### DEV-HUB troubleshooting — early self-test exit code 76

If the self-test stops immediately with an invalid manifest error, run the manifest checker. It accepts CRLF, LF and UTF-8 BOM without modifying the project:

```powershell
node .\tools\devhub-manifest-check.mjs
.\DEV-AUTO.bat --devhub-selftest
```

Any `[MANIFEST][ERREUR]` output identifies the failing field. Do not delete
your game libraries or cover art to fix this error.

## Library actions and Windows integration

### High-quality Windows icons
The default light/white GameDraw icon is embedded in the executable and new shortcuts. A dark alternative is also included. Each ICO embeds **11 transparent PNG frames from 16 to 256 px**. Small Windows icons (16/20/24/32 px) now use a purpose-drawn, simplified controller glyph for maximum legibility. Larger sizes retain the high-resolution artwork.

Windows decides the physical size of taskbar icons; an app cannot force a larger size. To refresh an existing pinned icon, close GameDraw, unpin the old shortcut, then pin the new executable. You can also use **Shortcut → Properties → Change Icon** and select `GameDraw-Light.ico` or `GameDraw-Dark.ico` from the release deliverables.

### Library right-click menu
Right-click a game to **Open/Edit**, **Duplicate**, **Set status**, **toggle favorite / want to play / 100% / draw cycle**, **add tags**, or **Delete** with confirmation. Long menus scroll within the window and support keyboard navigation with arrow keys and Escape.

For bulk actions, enable **Select**, select several games, then right-click **one of the selected games**. Status and flag changes apply to the selected games only. Adding tags preserves existing tags and skips duplicates. The selection bar also offers quick bulk actions.

### Full data deletion — safe and visible
Under **Options → Data → Delete all data**, GameDraw shows a playful confirmation dialog. You must type `SUPPRIMER` to confirm. After successful deletion, a success message and **Close GameDraw now** button appear. **Fully close and restart GameDraw** before making further changes. Backing up your data first is strongly recommended.

### Better-looking Settings
The Updates screen shares GameDraw's button, input, toggle and card design instead of using browser-default widgets. Animations respect the reduced-motion preference.

## Bundled game lists

The Windows app includes the game's starter CSV lists **inside the executable build**. Go to **Library → Import → Included game lists (full)**. Choose **PC (60)**, **Switch 1 (60)**, **Switch 2 (40)**, **Switch 1+2 (100)**, or **PC + Switch (160)** to import both platforms in one go. Review the preview and confirm. Duplicates are skipped, existing covers and game properties remain unchanged, and Switch 1/Switch 2 tags are preserved. The lists are starter selections, **not an exhaustive catalog of every published game**. You can still import your own TXT/CSV files.

### Taskbar icon sharpness

GameDraw keeps an 11-size RGBA Windows ICO for its EXE and shortcuts, and applies a **256 px** window icon at startup. This improves high-DPI rendering and optical coverage. Windows controls the **actual height and icon/button size** of the system taskbar; GameDraw does not change Windows taskbar settings. If only the GameDraw icon seems small or unchanged after an update, remove the old pinned shortcut and pin the new executable.

### Public SteamGridDB: cover art without an API key

Open a game's details → **SteamGridDB studio → Browse SteamGridDB in GameDraw**. Find an artwork on the public website, then **right-click the image → Copy image address** in the browser. Return to the studio and click **Import copied image**. If WebView2 blocks clipboard access, paste the direct URL into the field with **Ctrl+V** and click **Apply**, or save the image file and import it. The built-in API gallery with multiple thumbnails still requires an API key. GameDraw does not inject privileged commands into third-party websites.

**Game details window:** a native responsive dialog keeps its controls reachable by scrolling, including short windows. Escape closes it.

**Update permission:** on a fresh install, the Yes/No prompt appears after language selection. Existing configs with no recorded answer receive the prompt once at startup. The choice is persisted.

## Responsive settings and dialogs

Connections, Statuses and Data use adaptive panels, with a separate status creation area and side-by-side backup/restore when space allows. The notification center arranges quick modes and the alert matrix in two panes when space allows.

All eight Settings categories adapt navigation and form layout to the available width. They are grouped into Experience (Draw, Appearance, Statuses), Services (Notifications, Connections), and Maintenance (Data, Updates, About). Draw separates performance and animation studio, moves shortcuts to the end and uses two columns for secondary cards on wide screens. Reveal preview displays a fictional result and stops when leaving the category. The studio shows a side-by-side preview on wide and tall windows (at least 1450 × 720 logical pixels), with a sticky stage and current selection summary; compact windows use a vertical layout. Eight optical finishes reuse the same finite sheen. The real result follows the draw-zone material; non-Classic optical finishes use the existing finite sheen, Soft Touch and Velvet disable it and Classic retains its original styling. Connections, Appearance and About use two columns on wide screens while studios retain full width; status lists and forms reflow. Dialogs are bounded to the viewport with scrollable controls. Game details and the artwork studio use more room on wide screens. Native maximize, DPI and Windows operations remain to be qualified.

### Christmas atmosphere

In **Settings → Appearance**, choose automatic (December), always on or off. Snow, tree/gifts, lights and Santa are independent. Snow, festive lights and Santa each have an independent continuous-motion switch, enabled by default; the tree follows the general motion setting. Static mode, Eco, hidden windows and reduced motion stop the lights. Six remembered patterns: soft alternating (default), breathing, paired chase, back-and-forth wave, gentle twinkle and combination. The off-screen ribbon also stops animating. SVG groups remain stable across visibility changes; glass bulbs have a tapered silhouette and static highlights. Festive lights offer five palettes (multicolor, warm white, ice white, red and gold, enchanted forest), three speeds (slow, normal, lively) and three brightness levels (dimmed, balanced, bright). Multicolor/normal/bright are the defaults. The ribbon fills the available width with 4 to 72 bulbs (8 at 320 usable pixels, 46 at 1,800), without stretching their shapes. Choices are independent and saved; the eight-bulb SVG preview in Settings is static and reflects the palette and brightness. Resetting the light recipe restores the pattern, palette, speed and brightness without changing seasonal switches. The configured cycle is displayed in seconds. Eco, static, reduced motion and visibility protections still take precedence. For persistent snowfall across the window, enable Snow across the interface and Continuous snowfall, even without lights. Turning continuous snowfall off stops it after two cycles. Under Draw, choose Santa Claus, Christmas gifts or the combined Christmas reveal. Automatic seasonal reveal is optional and does not replace the stored effect.

The ribbon waits for confirmed viewport visibility before animating; its observer is stopped in static mode, Eco, hidden windows, reduced motion or forced colors. Interface snow is also removed in reduced motion and forced colors. In Premium/Ultra, the Snow and Christmas reveals use the theme's snow crystal color; Snow draws some flakes as six-arm crystals. Classic, Eco and Balanced retain their shapes and colors. The Snow reveal uses time-based trajectories in all five profiles: 55 flakes, progressive accumulation and a final fade. Its target duration (600 to 9,600 ms, default 1,200 ms) is shown in the studio. Sakura (40 petals) and Autumn (34 leaves) also use time-based trajectories, staggered exits and a final fade with the same target duration range. The other 42 reveals retain their natural durations and legacy slow-down. Decorative interface snowfall is independent.

In the ribbon, choose Santa only, Santa with a sleigh and two reindeer, or off. Recurring passages have a 34-second cycle including an off-screen pause; brief mode arrives over 6 seconds and remains static. Draw reveal effects remain unchanged. The tree ornaments and lights follow the animation mode; festive bulbs preserve their proportions during resizing. Snowflakes are spread across the viewport without increasing their count; halos narrow when bulbs are very close together. Two responsive panels group decoration/reveal and Windows icons. Three independent opt-ins (off by default) control window/taskbar, tray and dedicated desktop shortcut icons. The dedicated shortcut follows the season at startup or when returning to the app; other shortcuts, pins and the EXE are unchanged. Native Windows qualification remains pending.

### Surfaces, timers and readability

Native selectors follow the light/dark palette; customized material zones are outlined and the inherited global material is named explicitly. Library and backlog cards use material-specific static rims without cropping artwork. Game details, menus, dialogs, tabs, statistics and achievements follow their independent materials. Read-only fields use cards. Session timers follow the draw-zone material without changing time or phase colours. Soft Touch suppresses decorative stripe motion; Classic retains its original styling.

Crystal finishes provides two-tone sliders, a local preview and explicit Apply. The header sheen is finite and releases its temporary subscriptions after the effect.

## FX performance profiles

In **Settings → Draw**, the FX performance profile controls maximum particle drawing cadence and Canvas backing-store resolution. Classic preserves the original rendering; Eco (30 FPS, 250,000 pixels), Balanced (45 FPS, 500,000 pixels), Premium (60 FPS, 750,000 pixels), and Ultra (60 FPS, 1 million pixels) are reversible choices. Non-Classic profiles cancel offscreen effects when IntersectionObserver is available. FX respect reduced motion, forced colors and page visibility. Eco and Balanced separate simulation steps from drawing cadence, keeping duration close to Classic under normal scheduling. Catch-up work is bounded after a stall. The session countdown is unaffected. Budgets are not measured CPU/GPU use. Profiles currently apply only to Canvas FX.

The seven FX families have distinct motifs in the studio. Premium and Ultra provide optical finishes for Shock wave, Glass shards, Prism burst, Bubbles, Laser, Supernova, Meteor shower, Fallen leaves, Rain, Black hole, Chain lightning, Sakura, Confetti, Shooting stars, Soap bubbles, Stardust, Embers and Gravity wave. Lighter profiles retain their recipes; these finishes do not change the draw result.

## Building and distribution

Import the sources into DEV-HUB and use Sync, strict Doctor, Validate, Test and Build. The project uses Tauri, Rust, Svelte and TypeScript. Portable, MSI and NSIS deliverables require Windows qualification before publication. WebView2 is required, including in portable mode. Never publish private signing keys, personal configuration files or local logs.

### Draw result on wide screens

At a logical viewport of at least 1,250 × 540 pixels with cover display enabled, the draw result places the cover alongside the title, alternatives and countdown. Compact windows and results without a cover remain stacked. Original cover artwork stays fully visible. The **Show the drawn game cover** preference lives only in Settings → Appearance; the result keeps the Open game details action. If no cover is saved, open the game details to add one. The floating **Back to top** button appears after scrolling and respects reduced motion.

Multi-draw results show surviving alternatives as numbered cards. Names follow current library data; deleted games disappear without changing original draw order. The count shows available alternatives. Opening one does not change the primary session. Alternatives belong to the in-memory batch and are not restored on restart.

## Performance diagnostics

In **Settings → Draw → Crystal Performance Monitor**, expand the panel and select **Measure 5 s**. You can play an FX preview during the sample. The panel displays Rust host process CPU and working set when Windows counters are available, RAF callback cadence, maximum callback interval and the active FX budget. RAF is not actual presented FPS; the Rust host excludes WebView2. For GPU and the full observed process tree, use the [Windows qualification script](tools/Measure-GameDrawPerformance.ps1) or Task Manager. The diagnostic never starts automatically, stops on collapse/close/document hiding, including while waiting for the final native sample and neither persists nor transmits readings. Windows build and native counter qualification are pending. Unavailable metrics remain “—”.
