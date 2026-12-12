# P72: The panel's detail polish

- **Status:** todo
- **Effort:** about 14 lane-days (estimate): T72.1 1.5 d, T72.2 2 d, T72.3 3 d, T72.4 3.5 d, T72.5 2.5 d, T72.6 1.5 d
- **Source:** the audit of the current panel in `roadmap/research/panel-redesign-2026-12-12.md`, section 2 (18 dated details, each with its screenshot and the file behind it), with sections 3 to 10 as measured reference for each detail's fix; D64, D45, D54, D57, D17, D36
- **Milestone:** M6, wave Y3c
- **Depends on:** P64 (the design system's layers), P68 (the polish of 2026-12-10, done), and wave Y2 merged, whose fixes touch `packages/react`. P66, P56 and P71 wait for this phase, so the official plugins, the assistant and the Vue and Svelte renderers are built on the polished components.
- **Upstream:** nothing in laravel-rust, Laravel for Go or UI SDK.
- **Priority:** must-v1 (the maintainer's decision of 2026-12-12, D64)
- **Goal:** the panel keeps D45's look, and every detail that the audit found dated is fixed inside it. The fixes hold at 390 to 1920 px, in both themes and both densities, in Chromium and WebKit, by keyboard and in Vietnamese. The contract, the schema, the features and the theme API don't change.

**Binding rules.**
- **The look stays (D64).** D45's colours, Inter and JetBrains Mono, the shell's structure, section cards, the type scale and the radius stay. A fix makes a detail quieter, more consistent or clearer. It never introduces another direction.
- **D45's layers stay.** The registry's primitives stay unedited (`components/ui/**`, `shadcn add --diff` reports no change). A fix goes in a token, a pattern in core's CSS or the component that composes the primitive. Halogen's components use no arbitrary values.
- **Tokens and patterns in core.** A changed value is a token or a pattern in `packages/core/css`, so the Vue and Svelte renderers (P71) inherit it.
- **Accessibility holds.** Text fields keep their 3:1 boundary (`contrast.json`). A selected tab or segment shows its state by more than a fill. A row's action is always visible. Every token pair passes in both themes and densities.
- **Every text a key** (D17). Nothing in the backends or the contract changes, except the palette derivation's surfaces if T72.1 changes dark mode's.
- **A test per fix.** Vitest for behaviour. For geometry, the top layer, focus and WebKit, an assertion in the browser suite's `visual.spec.ts`, `reflow.spec.ts` or `accessibility.spec.ts`.
- **Clean tree (D36).** A fix deletes what it replaces, with its CSS and tests.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T72.1 | **Tokens and dark mode.** See the notes below. | `packages/core/css/{tokens,preset,fonts}.css`, `packages/core/css/contrast.json`, `packages/core/src/tokens.test.ts`, `rust/halogen/src/branding/palette.rs`, `go/branding_palette{,_test}.go`, `docs/shared/{themes,accessibility}.md`, `docs/rust/panels/colors.md`, `docs/go/panels/colors.md` | todo |
| T72.2 | **The shell and navigation.** Audit 8 and the avatar of 1: one brand row, with the tenant switcher showing only the tenant; an icon on every item or on none, in groups too; quiet group labels; counts as plain tabular text rather than coloured badges; a sidebar surface that frames the content; initials on a muted circle for an avatar without a photo. | `packages/react/src/layouts/app-layout{,.test}.tsx`, `packages/react/src/components/{app-sidebar,app-sidebar-header,nav-main,nav-user,tenant-menu,top-navigation,brand-logo,database-notifications-trigger,impersonation-banner,network-status}*`, `packages/react/src/components/patterns/page-header.tsx`, `packages/core/css/patterns/page-header.css` | todo |
| T72.3 | **Lists.** Audit 1, 3, 5, 6, 7, 13 and 14 on the list page. The current page marked by a muted fill and weight instead of a solid primary square, and the filter count as text. One control height across the header and toolbar. A table whose body sits on the card surface under a quiet header, without a grey band. Record actions as neutral buttons, coloured only when the colour means something, always visible. Status badges and tab counts as small rounded rectangles, not pills. One tab style for list tabs. Icons only where they add meaning. | `packages/react/src/components/{data-table*,column-manager,saved-views-menu}*`, `packages/react/src/components/{columns,filters}/**`, `packages/react/src/components/patterns/{toolbar,filter-trigger,selection-bar,status-badge,empty-state,chip-remove}*`, `packages/react/src/pages/Resources/{Index,Related}.tsx`, `packages/core/css/patterns/{toolbar,filter-trigger,selection-bar,status-badge,empty-state,record-row}.css` | todo |
| T72.4 | **Forms and record pages.** Audit 2, 4, 9, 10, 11 and 12. See the notes below. | `packages/react/src/components/{fields,entries,relation-managers,layouts}/**`, `packages/react/src/components/{form-*,resource-form,record-view,infolist-renderer,sub-navigation,submit-button,activity-timeline,presence-avatars,record-changed-banner}*`, `packages/react/src/components/patterns/{section,description-list,sticky-action-bar,banner,calendar-months,action-button}*`, `packages/react/src/pages/Resources/{Create,Edit,View}.tsx`, `packages/core/css/patterns/{fields,section,description-list,sticky-action-bar,fused-group,banner}.css` | todo |
| T72.5 | **The dashboard, overlays, auth and The Forge's icons.** Audit 14 to 17. The dashboard's filter as a control in the page header instead of a card of its own, and stat tiles with one inner layout. Dialogs without a heavy footer band or a decorative icon disc, toasts with clear actions, and the command palette with an unfilled input and key hints. A login page with a calmer hierarchy: plain lead text, no decorative callout, and the required mark that the rest of the panel uses. Both Forges keep an icon on an action only where it adds meaning, and both Forges' HTTP cases still pass. | `packages/react/src/components/{widgets,actions,discussions}/**`, `packages/react/src/components/{command-palette,global-search-results,toaster,record-modal,export-dialog,import-dialog,conflict-dialog,shortcut-sheet,multi-factor-authentication,recovery-codes-dialog,notification-actions,database-notifications,action-progress,ai-access}*`, `packages/react/src/components/patterns/{responsive-dialog,sheet,progress-bar,mention-list}*`, `packages/react/src/layouts/auth-layout.tsx`, `packages/react/src/pages/{Dashboard,Error}*`, `packages/react/src/pages/{Auth,OAuth,Activity,Pages}/**`, `packages/core/css/patterns/{toast,responsive-dialog,tile-grid}.css`, the action icons in `rust/examples/demo/src/admin/**` and `go/examples/demo/admin/**` | todo |
| T72.6 | **Verification and baselines.** See the notes below. | `conformance/browser/**`, `roadmap/phases/p72-panel-polish.md` | todo |

**Order.** T72.1 runs first, alone, since the other tasks draw on its tokens. Then T72.2 to T72.5 run together on disjoint files. T72.6 runs last, on their merge.

**T72.1 notes**
- **Control heights.** Audit 3: the density token `--control-h` and the heights that components choose per call site disagree. Settle one default height and one small height per density, as tokens that the patterns and composing components use.
- **Dark mode.** Audit 18: sections that barely separate (1.08:1) and borders at 1.31:1. Raise the surface steps and borders to what the references measure (research, sections 3 and 4), and soften the primary's saturation in dark mode. Every pair still passes `contrast.json`. If the surfaces move, `palette.rs` and `go/branding_palette.go` move with them in this task, and both tests prove the same shades.
- **Docs, each page written whole:** the themes, accessibility and both editions' colours pages, where a value they state changes.

**T72.4 notes**
- **One navigation on the edit page.** Audit 9: the record's sub-navigation (View, Edit, Comments, Tags, SEO preview) becomes a row of record tabs above the form instead of a 224 px side column, so the form and its aside get the width back.
- **Header actions.** Audit 10: the description is plain text under the title, not a filled callout, and secondary actions gather in one overflow menu beside the main ones.
- **Controls.** Audit 11: toggle buttons sit in one horizontal segmented row while they fit. Tags add on Enter, with no separate square button. A select's clear button has one position, before the chevron. A disabled or read-only field reads as text, not a grey slab at half opacity. The rich editor's body has the field's surface.
- **Field widths by kind.** Audit 12: a number, date, time, money or short code field takes a width that fits its content (a token per kind), not the full column.
- **No cards in cards.** Audit 4: the View page's repeated items (comments) are rows inside their section, not cards inside the section's card.
- **Dark fields.** Audit 2: in dark mode a field has the card's surface and its 3:1 boundary, without the translucent grey fill. The composing component overrides the registry's class, and the registry file stays unedited.

**T72.6 notes**
- Re-record the visual baselines at 390, 768, 1024, 1280, 1440 and 1920 px in both themes, for every page kind, overlay and state that `visual.spec.ts` covers, in Chromium and WebKit.
- Layout assertions on every page: no overflow, no overlapping controls, no clipped text (Vietnamese included), 44 px targets on a coarse pointer and 24 px with a mouse, aligned form rows.
- axe on every page kind in both themes, with no violation, and contrast of every token pair in both themes and densities.
- Check each of the audit's 18 details closed against its screenshot, and list it in this spec's record with the test that proves it.
- Retake the README's and the website's screenshots after the phase lands, outside this phase's files.
