---
name: RustExplorer
description: A tabbed, dual-pane Windows file manager drawn as a transit map
colors:
  shell-navy: "#13203B"
  shell-hairline: "#2E3B5C"
  shell-ink: "#F2F4F8"
  shell-ink-dim: "#C9D2E6"
  shell-field: "#22304F"
  shell-selected: "#24417A"
  shell-nav-sel: "#22304F"
  shell-hover: "#1C2A47"
  shell-red: "#FF8A8F"
  shell-green: "#7ED492"
  porcelain: "#F6F5F1"
  porcelain-pane: "#EDEBE5"
  porcelain-hairline: "#DAD6CC"
  navy-ink: "#1B2233"
  slate-ink: "#555B69"
  cobalt: "#1E5BC6"
  cobalt-hover: "#1A4FAD"
  cobalt-press: "#164496"
  cobalt-wash: "#DCE6F8"
  porcelain-nav-sel: "#E4E1D8"
  porcelain-hover: "#EAE7DF"
  signal-red: "#B3261E"
  recent-green: "#186B37"
  vt-orange: "#B25400"
  hidden-grey: "#8A8A8A"
  white-field: "#FFFFFF"
  porcelain-widget: "#EFEDE7"
  night-content: "#0F1626"
  night-pane: "#212E4C"
  night-hairline: "#2A3756"
  night-ink: "#EEF1F7"
  night-ink-dim: "#B8C2D6"
  night-accent: "#8DB2F7"
  night-accent-hover: "#7DA4EE"
  night-accent-press: "#6D96E4"
  on-night-accent: "#0B1222"
  night-selected: "#1F3766"
  night-nav-sel: "#24314D"
  night-hover: "#1B263F"
  night-red: "#FF9AA0"
  night-warn: "#FFB45C"
  night-hidden: "#B4BCCC"
  night-green: "#74D388"
  night-field: "#1C2840"
  night-widget: "#26324D"
  night-track: "#2E3B5C"
  pane-line-cobalt: "#1E5BC6"
  pane-line-scarlet: "#D7262E"
  pane-line-cobalt-night: "#4C86E8"
  pane-line-scarlet-night: "#E8474E"
  drive-line-amber: "#F2A900"
  drive-line-green: "#2FA85E"
  drive-line-violet: "#A074E6"
  drive-line-teal: "#1FAEAE"
  drive-line-pink: "#E864A4"
  drive-line-orange: "#F07D2E"
  station-white: "#FFFFFF"
  caption-close: "#C42B1C"
typography:
  heading:
    fontFamily: "Bahnschrift, Segoe UI Variable, Segoe UI"
    fontSize: "20px"
    fontWeight: 600
  title:
    fontFamily: "Bahnschrift, Segoe UI Variable, Segoe UI"
    fontSize: "14px"
    fontWeight: 600
  body:
    fontFamily: "Bahnschrift, Segoe UI Variable, Segoe UI"
    fontSize: "14px"
    fontWeight: 400
  label:
    fontFamily: "Bahnschrift, Segoe UI Variable, Segoe UI"
    fontSize: "12px"
    fontWeight: 400
  mono:
    fontFamily: "monospace"
    fontSize: "12.5px"
rounded:
  sm: "4px"
  md: "6px"
  lg: "8px"
  pill: "10px"
spacing:
  xxs: "2px"
  xs: "4px"
  sm: "8px"
  md: "12px"
  lg: "24px"
  row: "28px"
  tab: "32px"
  title-bar: "36px"
components:
  route-bar:
    backgroundColor: "{colors.shell-navy}"
    textColor: "{colors.shell-ink-dim}"
    typography: "{typography.body}"
    height: "32px"
  route-bar-current:
    textColor: "{colors.shell-ink}"
    typography: "{typography.title}"
  route-bar-editing:
    backgroundColor: "{colors.shell-field}"
    rounded: "{rounded.sm}"
  station-target:
    width: "40px"
    height: "24px"
    rounded: "{rounded.sm}"
  tree-row:
    backgroundColor: "{colors.shell-navy}"
    textColor: "{colors.shell-ink}"
    height: "28px"
    rounded: "{rounded.sm}"
  tree-row-current:
    backgroundColor: "{colors.shell-nav-sel}"
    textColor: "{colors.shell-ink}"
  tree-row-hover:
    backgroundColor: "{colors.shell-hover}"
  tab-active:
    backgroundColor: "{colors.porcelain}"
    textColor: "{colors.navy-ink}"
    typography: "{typography.title}"
    height: "32px"
    rounded: "{rounded.lg}"
  tab-inactive:
    textColor: "{colors.slate-ink}"
    typography: "{typography.body}"
  file-row:
    backgroundColor: "{colors.porcelain}"
    textColor: "{colors.navy-ink}"
    typography: "{typography.body}"
    height: "28px"
  file-row-selected:
    backgroundColor: "{colors.cobalt-wash}"
  file-row-recent:
    textColor: "{colors.recent-green}"
  status-bar:
    backgroundColor: "{colors.shell-navy}"
    textColor: "{colors.shell-ink}"
    typography: "{typography.label}"
  status-hidden-count:
    textColor: "{colors.shell-red}"
    typography: "{typography.label}"
  button-primary:
    backgroundColor: "{colors.cobalt}"
    textColor: "{colors.white-field}"
    rounded: "{rounded.sm}"
    height: "32px"
    width: "120px"
  button-primary-hover:
    backgroundColor: "{colors.cobalt-hover}"
  button-primary-active:
    backgroundColor: "{colors.cobalt-press}"
  button-dialog:
    backgroundColor: "{colors.white-field}"
    textColor: "{colors.navy-ink}"
    rounded: "{rounded.sm}"
    height: "32px"
    width: "120px"
  text-field:
    backgroundColor: "{colors.white-field}"
    textColor: "{colors.navy-ink}"
    rounded: "{rounded.sm}"
    padding: "5px 10px"
    height: "32px"
  menu:
    backgroundColor: "{colors.white-field}"
    textColor: "{colors.navy-ink}"
    rounded: "{rounded.lg}"
    padding: "6px 12px"
    width: "220px"
  dialog:
    backgroundColor: "{colors.white-field}"
    rounded: "{rounded.lg}"
    padding: "24px 24px 20px"
  dialog-foot:
    backgroundColor: "{colors.porcelain-pane}"
    padding: "18px 24px"
  switch-on:
    backgroundColor: "{colors.cobalt}"
    rounded: "{rounded.pill}"
    width: "40px"
    height: "20px"
---

# Design System: RustExplorer

## Overview

**Creative North Star: "The Transit Map"**

Every folder path is a transit line with its stations. The window is a metro diagram on enamel: a midnight-navy frame (title bar, route bar, folder tree, status bar) that is the same in both looks, and inside it the panes in the look's own ground, porcelain in Jasny (light) and navy-black in Ciemny (dark). A path is drawn once, as a line in its drive's colour with a white station per folder, in the route bar and again in the tree; the panes carry their own lines under their tab strips. Explorer users keep every gesture; what changes is that "where am I" reads as a route.

The system is dense and flat, sized like Windows 11 (28px rows, 32px controls, 36px title bar). Depth comes from three tones, not shadows: navy frame, pane strip, content ground. Colour is reserved for lines and meaning (drive, pane, recent, hidden, error); chrome itself stays ink on ground.

All colour lives in `crates/rx-core/src/palette.rs` as three `Palette` sets (LIGHT, DARK, SHELL) and in `src/theme.rs` (`drive_line`, `station`). UI code reads `pal()`, never a hex of its own, except the painted file-kind icons, which carry their own fixed colours in `paint_icon`.

**Key Characteristics:**
- Navy enamel frame in both looks; the look only changes the panes, preview and dialogs.
- One path, one line: a drive's colour in the route bar and the tree alike.
- Panes told apart by a 4px line (cobalt left or only, scarlet right), the live pane at full strength.
- White station dots; the current folder is the interchange roundel.
- Bahnschrift (DIN) at 400 and 600; rank by weight, not size.
- Every text colour pair is held to 4.5:1 by a unit test.

## Colors

Midnight-navy enamel around a porcelain (or night) ground, with saturated transit inks used only as strokes.

### Primary
- **Midnight Enamel** (shell-navy): the fill of the title bar, route bar, folder tree and status bar in both looks (`SHELL.bar`, `shell_fill()`). Also the ring inside the interchange roundel and the dark look's dialog footer.
- **Cobalt** (cobalt / night-accent): the light look's accent and the left pane's line; focus underline of text fields, primary dialog button, switches, the "hidden shown" count. On the navy and in the dark look the accent is the lighter night-accent.

### Secondary
- **Pane lines** (pane-line-cobalt, pane-line-scarlet, and their night variants): the 4px line under each pane's tab strip. Cobalt for the left (or only) pane, scarlet for the right. These are `line_a` / `line_b` in the palette and are strokes only.

### Tertiary
- **Drive lines** (drive-line-amber, -green, -violet, -teal, -pink, -orange): one per drive letter, from C: (amber), D: (green) onward, cycling by letter (`drive_line()`). A path that is not on a lettered drive (a network share) takes the shell's dim ink.
- **Station White** (station-white): every station dot and the roundel.

### Neutral
- **Porcelain** (porcelain): the light look's file list (`content`) and the active tab card.
- **Porcelain Pane** (porcelain-pane): the light look's tab strip behind the tabs, and dialog footers.
- **White Field** (white-field): the preview panel, text fields, menus, dialogs and cards in the light look (`field`). The preview sits on `field`, not on `pane`.
- **Night Ground / Night Pane / Night Field** (night-content, night-pane, night-field): the dark look's list, strip and floating surfaces. Night Pane is one step lighter than the enamel so the panes' edge shows against the navy.
- **Navy Ink / Slate Ink** (navy-ink, slate-ink; night-ink, night-ink-dim; shell-ink, shell-ink-dim): text and secondary text per set. In the route bar the stops before the current folder are dim, the current one full ink.
- **Hairlines** (porcelain-hairline, night-hairline, shell-hairline): 1px borders of fields, inactive tabs, dialogs and menus.
- **Meaning inks**: recent-green (files changed in the last 3 hours), signal-red (errors, hidden-file count), vt-orange (VirusTotal suspicious), hidden-grey (hidden files once shown); each has its night and shell variant.

### Named Rules
**The Enamel Frame Rule.** The title, route and status bars and the folder tree are drawn on the navy in both looks: their panels fill with `shell_fill()` and their contents run inside `on_shell()`. Panes, preview, dialogs and menus take the look. A menu opened from a navy bar returns to the look only because its body starts with `let _g = menu_style(ui);`; drop the guard and the menu paints in shell colours.

**The One Path, One Line Rule.** A drive's line colour is the same wherever its path is drawn (route bar and tree), and drive colours never stand in for a pane; cobalt and scarlet belong to the panes alone.

**The Live Line Rule.** The pane commands go to shows its line at full strength; the other pane's line is multiplied to 45%. There is no accent wash, bar or underline beyond that line.

**The 4.5 Rule.** Every text colour against every ground it is drawn on is listed in `text_contrast_at_least_4_5` for all three sets and must reach 4.5:1. A new text/ground pair goes into that table in the same change. Line and station colours are strokes, not text, and are not tested; never set text in them.

## Typography

**Display Font:** none
**Body Font:** Bahnschrift (with Segoe UI Variable, then Segoe UI, for missing letters)
**Label/Mono Font:** Bahnschrift at 12px; egui's monospace at 12.5px for code

**Character:** Bahnschrift is the DIN of railway signage, shipped with Windows since 10 1709, loaded as one variable font at two instances (`wght` 400 as the proportional family, 600 as the `semibold` family). If the file is missing, the stack falls back to Segoe UI Variable / Segoe UI and the window still works.

### Hierarchy
- **Heading** (600, 20px): dialog titles.
- **Title** (600, 14px): the current folder in the route bar, the active tab, the drag card's name, choice-card titles.
- **Body** (400, 14px): file rows, tree rows, menus, buttons, inactive tabs.
- **Label** (400, 12px; 12.5px for secondary lines under a title): status bar, column headers, hints, card sub-lines.
- **Icons**: Segoe Fluent Icons (SegoeIcons.ttf, MDL2 on Windows 10) at 16px on toolbars, 14px in menus, 10px for chevrons and caption buttons.

### Named Rules
**The Rank by Weight Rule.** The file list has one text size (14px); what leads is set in 600, never larger. "Where am I" is semibold in the route bar and on the active tab.

## Layout

A frameless window: 36px title bar with three 46px caption buttons at the right; under it the route bar (32px tall route box, margins 8/8/4/10); a resizable folder tree on the left (default 270px, 160 to 500px); one list or two split panes in the middle; an optional preview on the right (default 300px); a status bar at the foot (margins 12x4). Below a narrow width the tree and preview drop out and come back when the window widens.

Rhythm is egui's spacing tuned to Windows 11: item spacing 4x2, button padding 8x4, controls 24px high (32px for toolbar icon buttons and fields), menu items padded 12x6 with a 220px minimum and a 16px leading icon column. Rows are 28px (40px with thumbnails); the tree indents 12px per level. Dialogs pad 24px (20 at the bottom) with an 18x24 footer band. Every pane's tab strip is 36px: 4px top, 8px sides, 32px tabs.

## Elevation & Depth

Flat. The window has no shadows; it separates by tone: enamel frame, pane strip, content ground, with 1px hairlines only where two tones of the same set meet. Shadows exist only on layers that float over the window.

### Shadow Vocabulary
- **Popup** (`0 8px 16px rgba(0,0,0,0.14)`): menus and tooltips.
- **Dialog** (`0 8px 32px rgba(0,0,0,0.20)`, `0.43` in the dark look): every modal.
- **Drag card** (`0 4px 14px rgba(0,0,0,0.20)`): the card under the pointer while dragging files.

### Named Rules
**The Flat Enamel Rule.** Nothing on the navy frame or in the panes casts a shadow. Only menus, dialogs and the drag card float.

## Shapes

Small, even radii: 4px on widgets, rows, fields and hover fills; 6px on segmented tracks and choice cards; 8px on windows, menus, dialogs, the drag card and the top corners of tabs (tabs are square at the bottom, standing on the pane line); 10px makes the 40x20 switch a pill. Lines are drawn as solid strokes with round dots; there are no dashed or gradient lines.

### Named Rules
**The Station Rule.** A stop is a white dot of radius 5 ringed by a 2.5px stroke of its line at radius 4 (`station()`). The current folder is the interchange roundel: a white disc of radius 8 with a 3px navy ring at radius 4.5. Lines are 5px in the route bar, 4px in the tree and under the tab strips. In the tree the line runs down the parent's column and turns into the child's column in one 45° step.

## Components

### Route Bar (signature)
The path as a transit line on the navy, from the computer icon (the depot) through each ancestor folder. Each folder's name is a button (dim ink; the current one semibold full ink) followed by its station, a 40x24 frameless button with no gap to its neighbours, so a near miss opens the subfolder menu instead of starting text entry. Clicking a name goes there; clicking a station lists the subfolders. The line in the drive's colour runs from the end of each name into the centre of the next station. The box is invisible at rest; on hover it fills with the shell field, and while typing it also takes a hairline border and the 2px accent underline.

### Folder Tree
28px rows on the navy, 12px indent per level. The current row fills with `nav_sel` (4px radius), a hovered row with `row_hover`. The folders on the way to the current one replace their expand arrow with a station on the drive line, the current folder with the roundel. Other rows keep the 10px Fluent chevron.

### Tabs and Pane Lines
32px tabs with 8px top corners. The active tab is a card in the content ground with a hairline, its label semibold full ink; inactive tabs are dim text with a 4% hover fill. The pane's line (4px) runs across the whole strip under the tabs; in split view the left pane is cobalt and the right scarlet, the inactive one at 45%. The inactive pane's rows stay at full contrast so it never looks disabled.

### File List
14px rows of 28px on the content ground. Selection fills with `sel`; the drag-and-drop target and keyboard focus use the accent outline. Names of files created or changed in the last 3 hours are drawn in `new_text` green. Hidden files, once shown, are in `faded`.

### Status Bar
12px text on the navy: counts and total, then the hidden-file count (red while files are hidden, accent while shown, dim at zero), one click toggles them. At the right: an 80x6 disk bar on `track`, then the preview and split toggles (32x28 icon buttons, accent while on) and the two view-mode toggles.

### Buttons
- **Shape:** 4px radius, 120x32 in dialogs.
- **Primary:** accent fill with `on_accent` text; hover and press step to `accent_hover` / `accent_press`.
- **Plain:** `field` fill with a hairline.
- **Icon buttons:** 32x32, transparent at rest, hover fill a 12/255 black shade on light grounds and an 18/255 white shade on dark and navy ones (`shade()`).

### Inputs / Fields
- **Style:** `field` fill, 1px hairline, 4px radius, 32px tall, padding 5x10.
- **Focus:** a 2px accent underline inset 2px from each end. Keyboard focus on custom widgets is Fluent's double ring: 2px in text colour with 1px of the ground inside.

### Menus and Dialogs
Menus and dialogs sit on `field` with an 8px radius and a hairline, in the look's colours even when opened from the navy. A dialog's footer band is `bar` with the buttons laid from the right, the accent one naming what the dialog does.

## Do's and Don'ts

### Do:
- **Do** put new colours into `Palette` in `palette.rs`, in all three sets (LIGHT, DARK, SHELL), and read them through `pal()`.
- **Do** wrap anything drawn on the navy in `on_shell()` and fill its panel with `shell_fill()`.
- **Do** start every menu body with `let _g = menu_style(ui);` and keep the guard for the whole body.
- **Do** add each new text/ground pair to `text_contrast_at_least_4_5`.
- **Do** draw any path with `drive_line()` and any stop with `station()`, so the route bar and the tree stay one line.
- **Do** keep station targets 40x24 and adjacent, with no gaps between a name and its station.
- **Do** keep names of files created or changed in the last 3 hours (`RECENT_SECS`) in green text; a badge or a coloured date alone is not enough.
- **Do** keep the hidden-file count always in the status bar, red while files are hidden, toggled by one click.
- **Do** keep "Create .bak copy" in the right-click menu and on Ctrl+B, not on the toolbar.

### Don't:
- **Don't** paint the bars or the tree in the look's colours, or the file list in navy in the light look.
- **Don't** give a drive the cobalt or scarlet pane lines, or a pane a drive colour.
- **Don't** set text in a line or station colour; they are stroke colours and are not contrast-tested.
- **Don't** bring back chevron separators in the route bar, the accent stripe on the tree's current row, or the accent wash and bar on the active pane's strip.
- **Don't** add a second text size to the file list; rank with the 600 weight.
- **Don't** add shadows to the frame, panes or tabs.
