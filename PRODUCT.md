# Product

<!-- impeccable:product-schema 1 -->

## Platform

windows

A native Windows 10/11 desktop app in Rust, drawn with eframe/egui 0.37 (OpenGL, DirectX 12 as fallback). Not a web app: no HTML or CSS; the look lives in `crates/rx-core/src/palette.rs` and `src/theme.rs`.

## Users

People on Windows who want to leave File Explorer for something faster and handier, without learning a new way of working. They open folders all day: documents, downloads, projects, archives. They know Explorer's gestures and expect them to keep working.

## Product Purpose

A free file manager that replaces File Explorer for everyday work: it can be the default program for folders, drives and Win+E. Success is someone switching and not going back.

## Positioning

Two panes with tabs in one window; ZIP, 7z and RAR opened and edited like folders; name search over every local drive in milliseconds from its own index (no Windows Search, no Everything); a size map of what fills a disk; files changed in the last 3 hours shown in green. One portable EXE of ~19 MB that updates itself. Opens a folder about twice as fast as File Explorer (README, Performance).

## Operating Context

A desktop window used for hours, next to other apps, often maximized, at 100–175% display scale, light or dark Windows theme. Keyboard-heavy users (F2, F3, Ctrl+B, Ctrl+H, Ctrl+Z) and mouse users (drag between panes, right-click menu) alike.

## Capabilities and Constraints

- Everything the UI shows is text in `crates/rx-core/locales/*.yml`, English, Polish and Italian; layouts must hold all three lengths.
- Light and dark looks, both tested for WCAG 4.5:1 text contrast in `palette.rs` tests.
- One EXE; no web runtime, no external fonts beyond what egui embeds.
- Windows gestures stay: keyboard shortcuts, right-click menu, drag and drop, the window's snap and caption behaviour.

## Brand Commitments

- Name RustExplorer; icon `shots/ikona.png`: a blue tile with a yellow folder split into two panes.
- The redesign gives it its own identity, recognisable as a different program from File Explorer (owner's choice, 2026-12-17); today's look, a close copy of Windows 11 Explorer, is judged anonymous.
- Owner habits that survive any redesign (AGENTS.md): files created or changed in the last 3 hours show green text, not only a badge; the status bar always shows the hidden-file count, red while some are hidden, one click toggles them; "Create .bak copy" stays in the right-click menu and on Ctrl+B, not on the toolbar.

## Evidence on Hand

- README screenshots with made-up demo data: `docs/screenshots/en|pl/*.png`, light and dark.
- Measured performance: folder opening vs File Explorer (`scripts/bench-vs-explorer.ps1`), copy engine, search, memory (README, Performance).
- No testimonials, user counts or reviews exist; none may be invented.

## Product Principles

1. Explorer's gestures, a better tool: nothing a switcher already knows stops working.
2. Speed is part of the look: nothing in the interface may make it feel slower than it is.
3. Show what changed and what is hidden, never make the user hunt for it.
4. One window does the job: panes, archives, search and disk space without separate tools.

## Accessibility & Inclusion

Text contrast at least 4.5:1 on every background it is drawn on, enforced by tests (with the documented light-mode exceptions in `palette.rs`). The window exposes its controls to screen readers through AccessKit.
