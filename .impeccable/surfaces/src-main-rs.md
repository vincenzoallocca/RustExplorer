---
version: 1
slug: "src-main-rs"
primary_target: "src/main.rs"
related_targets: ["src/bars.rs","src/tree.rs","src/theme.rs","crates/rx-core/src/palette.rs"]
---

Scope: RustExplorer's main window (title bar, route/address bar, folder tree, panes and tabs, preview, status bar), light and dark looks. Mode: Operate.

Audience and job: Windows users leaving File Explorer; they open, compare and move folders all day and must keep every Explorer gesture (keys, right-click menu, drag and drop, snap).

Constraints: egui 0.37 native window, one EXE, en/pl texts, WCAG 4.5:1 text contrast enforced by palette tests, owner habits (green fresh files, red hidden count in the status bar, .bak on Ctrl+B and in the context menu).

## Direction contract

THESIS: Every folder path is a transit line with its stations. The window refuses Explorer's grey chevron breadcrumb, flat grey tree and accent-stripe selection.

OWN-WORLD: Midnight-navy enamel shell in both looks (title bar, route bar, tree rail, status bar); porcelain content ground in the light look, navy-tinted ink in the dark. Line inks: each drive owns one fixed line colour (C: amber, D: green, then violet, teal, pink, orange), the same in the route bar and the tree, so one path is one line; the panes own cobalt (left or only) and scarlet (right), drawn 4px under their tab strips, the live pane at full strength and the other at half. White station dots, an interchange ring on the current folder. Bahnschrift, the railway's DIN lettering, at 400 and 600; one text size in the file list, rank by weight.

STORY: A switcher sees where they are as a line of stations, clicks any station to go back or its dot to see the folders beyond it, and tells the live pane by its brighter line. Nothing they knew from Explorer stops working.

FIRST VIEWPORT: Navy title bar: app menus, file commands, window buttons. Navy route bar: back, forward, up; a line in the drive colour with one station per ancestor folder, each station after its name, the current folder as an interchange ring in semibold; search field at the right. Navy tree rail: bookmarks and This PC, the way to the current folder as stations on the drive line, stepping 45 degrees per level. Two porcelain panes, each tab strip underlined in its line colour. White preview. Navy status bar: counts, the red hidden count, the disk bar.

FORM: Metropolitan transit diagram, candidate 3 of 7 on the grounded list (seed:b027bcc9c8b875a7). Signature move: the route bar drawn as a transit line; the tree rail and pane tabs carry the same lines.

FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance

Unresolved: none of the dialogs (copy, archive password, settings) are restyled beyond what the palette and font change carry.
