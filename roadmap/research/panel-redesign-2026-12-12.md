# Halogen panel redesign: research and direction briefs

Research stage of the panel redesign, 2026-12-12. Every external fact was read or measured on 2026-12-12 from the public page named beside it, with Playwright (Chromium, 1440x900, DPR 1) or by reading the source. Nothing was logged in to, no form was submitted, no account was used. The screenshots (`shots/`), the per-reference notes (`../notes/`) and the measuring scripts (`../tools/`) that this file cites stayed in the research workspace and are not kept; the token values below were contrast-checked against `packages/core/css/contrast.json`. After seeing the three directions, the maintainer kept the current design and asked for its details to be polished (D64); section 2's audit is the list P72 works from, and sections 8 to 10 are kept as reference for the details they measure.

Values marked "derived" come from scaled marketing images (sizes divided by the image scale), not from a DOM. Values marked "unverified" could not be confirmed from a public source.

## Contents

1. Summary
2. Audit of the current panel
3. The references, measured
4. Side by side
5. Principles
6. Constraints and open decisions
7. Shared brief for the three mockups
8. Direction A: Graphite
9. Direction B: Ledger
10. Direction C: Workbench
11. Which direction, on the evidence
12. Screenshot index

## 1. Summary

What dates the panel today (section 2):

- The brand blue is used as paint: the current page number is a solid blue square, the filter count, checkboxes, switches and record actions are blue or green, and the avatar repeats it.
- Input borders (`#868991`, 3.5:1) are the darkest lines on the page, while every reference draws them at 1.2 to 1.4:1.
- Seven control heights (26 to 32 px) sit in one header and toolbar band, and the density token says 36.
- Every section and widget is a bordered white card with a shadow on a near-white page (1.05:1), with cards inside cards on the View page.
- The table sits on the page colour under a grey header band; status badges are pills; the edit page has three navigations and gives the form 37 % of the window.

What the references agree on (section 3):

- One neutral ramp with almost no hue, and colour reserved for the primary action, selection, focus and status. Linear and Vercel make the primary button near-black (Linear's indigo appears in under ten places); Stripe uses one accent for the primary button, the active tab and links; Filament's amber appears about four times on a list page.
- Structure from surface steps and spacing, with hairlines at 1.1 to 1.3:1, and cards for floating layers and a few groups, not for every section.
- Table headers without a fill, small and muted, in sentence case; rows on the same surface as the header.
- Status as a dot and a label (Linear, Vercel) or a small tinted rectangle (Stripe r4, Catalyst and Filament r6), never a pill in the product's own tables.
- One or two control heights per page (Primer 32, Catalyst 36, Geist 32/36/40 with 36 default, Stripe 28, Nova 32).

Three directions (sections 8 to 10), each a complete brief for an HTML mockup:

- **A. Graphite**: Linear and Vercel. Geist on a two-tone shell, the content as an inset panel, a near-black primary, dots for status, rows without lines, 28/32 px controls.
- **B. Ledger**: Stripe. All-white surfaces split by hairlines, Inter with strong weights, one indigo accent, underline tabs, bordered r4 badges, two-column overview and detail pages, task sheets and a dark toast.
- **C. Workbench**: Filament and Catalyst, done quieter. White cards on a zinc page, 36 px controls and roomy rows, main-and-aside forms, rectangular tinted badges, labelled header actions, toasts at the top right.

Recommendation (section 11): build all three mockups; on the evidence I would pick **A. Graphite** (the closest to two of the four named references, the most neutral default for a host's brand, no registry size change, the best-grounded dark mode), with Ledger as the second choice if Graphite reads too sparse, and settle the input-boundary question (section 6.2) before any direction reaches the renderer.

## 2. Audit of the current panel

Sources: the React baselines in `conformance/browser/__screenshots__/react/visual.spec.ts/` (304 PNGs, 22 scenes, 6 widths, light and dark, 1440 compact), copied for side-by-side use as `shots/halogen-current-*.png`; `packages/core/css/tokens.css`, `preset.css`, `contrast.json`, `patterns/*.css`; `packages/react/src/components/**`. Pixel values were read from the 1440 px light and dark baselines with a script (PIL), so they are what the browser drew, not what the tokens intend. The Forge sets `Colors::new().primary("#1447e6")` (`rust/examples/demo/src/admin/mod.rs:62`), so the baselines show that blue, not the default `#3654d5`.

### 2.1 Measured values

| Property | Value | Behind it |
|---|---|---|
| UI font | Inter Variable with the `opsz` axis, self-hosted (`@fontsource-variable/inter` 5.3.0) | `preset.css` `--font-sans`, `fonts.css` |
| Mono font | JetBrains Mono Variable (slug column, code) | `preset.css` `--font-mono` |
| Body | 14/20 regular | registry `text-sm` (D45) |
| Small | 12/16 | `--text-small` |
| Label | 14/20 medium | `--text-label` |
| Section title | 16/24 semibold | `--text-section-title` |
| Page title | 24/32 semibold, -0.01em (20/28 on a phone) | `--text-page-title`, `page-header.css` |
| Stat value | 30/36 semibold | `--text-stat` |
| Infolist label | 12/16 muted, value 14/20 | `description-list.css` is not what the View page draws: labels sit above values at every width |
| Sidebar | 256 px, same colour as the page (`#f8f9fb`), 1 px `#e2e4e7` edge at x=255 | `SIDEBAR_WIDTH` in `components/ui/sidebar.tsx`, `--sidebar: var(--background)` |
| Nav item | 32 px, active fill `#e7e9ee`, medium weight | `--nav-item-h` 2rem, `--sidebar-accent` |
| Top bar | 56 px, hairline at y=55, search 32 px | `--topbar-height` 3.5rem |
| Page padding / content width | 32 px from 1280 px, content max 1280 px | `--page-padding`, `--content-width` |
| Edit page columns at 1440 | record sub-nav 224 px, form card 528 px, aside 320 px | `--aside-width` 20rem, sub-navigation |
| Table header | 40 px band on `--inset` `#f2f4f6`, 14 px medium in full foreground | `data-table-grid.tsx` `TableHeader className="bg-muted"`, `TableHead h-10 font-medium text-foreground` |
| Column-group header | a second 40 px band ("Publishing") | `data-table-grid.tsx` |
| Body row | 53 px for a two-line title cell (token says `--row-h` 48 px), on the page colour `#f8f9fb`, not on a card | rows inherit the page background |
| Control heights on one list page | top-bar search 32, header outline buttons 28, header primary 30, list tabs 30, search input 32, toolbar buttons 32, rows-per-page select 28, page-number buttons 26 | registry primitives hardcode `h-8`/`h-7`/`h-6`; the renderer uses `size="sm"` 63 times, `icon-sm` 31, `icon-xs` 25; `--control-h` (36 px) is read once (`h-control`) |
| Edit page heights | inputs 32, stacked toggle buttons 31 each, Save 30 | same |
| Radius | `--radius` 6 px (buttons, inputs); cards `rounded-xl` = 8.4 px; badges `rounded-4xl` (pill) | `tokens.css`, `section.css`, `components/ui/badge.tsx` |
| Hairline | `#e2e4e7`, 1.27:1 on white, 1.21:1 on the page; dark `#26282c`, 1.31:1 | `--border` |
| Control boundary | `#868991`, 3.5:1 on white; dark `#7a7d84` 4.35:1 on the card, with a `bg-input/30` grey fill | `--input`, and `contrast.json` requires 3:1 for it on every surface |
| Surfaces light | page/chrome `#f8f9fb`, inset `#f2f4f6`, card `#ffffff` (1.05:1 to the page) | `--background`, `--inset`, `--card` |
| Surfaces dark | page `#0d0e11`, card `#16171a` (1.08:1), popover `#1c1e21` | `.dark` |
| Card | 1 px `#e2e4e7` + `--elevation-xs` + 8.4 px radius on every section and widget | `section.css` `section-card` |
| Primary | `#1447e6` (Forge), default `#3654d5`, 6.2-6.8:1 on white | `--primary`, `Panel::colors` |
| Focus | 3 px ring at `--ring`/50 (`#141a94` at half opacity in light) | registry `focus-visible:ring-3 ring-ring/50` |
| Motion | 100 / 160 / 220 ms, ease-out `cubic-bezier(0.2, 0, 0, 1)` | `--duration-*`, `--ease-out` |
| Icons | lucide, 16 px everywhere (sidebar, buttons, group labels) | `iconLibrary: lucide`, `[&_svg]:size-4` |

### 2.2 What makes it look dated, defect by defect

Each item names the screenshot and the token or file behind it.

1. **Saturated blue used as paint, not as signal.** The primary blue fills the main button, the current page number (a solid 26 px blue square, `shots/halogen-current-posts.png`), the filter count, checked boxes and radios, the "Publish now" link and the switch track; the seeded avatar (a white silhouette on a blue square) repeats it at the top right of every page. The Bootstrap-era pagination does most of the damage. Behind it: `--primary` through `variant={link.active ? 'default' : 'ghost'}` in `data-table-pagination.tsx`, `filter-count` in `filter-trigger.css`, `data-checked:bg-primary` in the registry switch and checkbox.
2. **Control boundaries are the darkest lines on the page.** Every input, select, textarea and outline toggle has a `#868991` border while containers have `#e2e4e7`, so forms read as a grid of dark boxes (`shots/halogen-current-post-edit.png`). In dark mode the same controls also get a translucent grey fill (`dark:bg-input/30` in `components/ui/input.tsx`), which reads as muddy (`shots/halogen-current-post-edit-dark.png`). Behind it: `--input` and the `contrast.json` rule that a control's boundary holds 3:1 on every surface. W3C's Understanding 1.4.11 asks for 3:1 only for the visual information "required to identify" a control ("Having a visual boundary indicating the hit area is only required when there is no other visual way to identify the presence of the control", w3c/wcag `understanding/21/non-text-contrast.html`, read 2026-12-12); its failing example is an input with a low-contrast border and no label. Halogen's fields always have a visible label, so the rule is stricter than WCAG requires. This is a decision for the maintainer (section 6.2), not a defect to fix silently.
3. **Seven control heights on one screen.** The list page draws 26, 28, 30 and 32 px controls in one header-plus-toolbar band: header buttons are `size="sm"` (28), toolbar buttons default (32), list tabs 30, page buttons 26, the rows-per-page select 28. The density token `--control-h` (36 px) says something else again and is read in one place. Behind it: registry primitives hardcode `h-8`, `h-7`, `h-6`, and the renderer picks sizes per call site.
4. **Cards everywhere, and cards in cards.** Every section, widget, filter form and stat is a white bordered card with a shadow on a near-white page (1.05:1), so the page is a stack of outlined boxes with little contrast between them (`shots/halogen-current-dashboard.png`). The View page puts each repeated comment in its own bordered card inside the section card (`shots/halogen-current-post-view.png`), and the dashboard's date filter is a full-width card of its own. Behind it: `section-card` in `section.css` is the only section look the pages use; `tile-grid.css` gives every stat its own card.
5. **The table sits on the page, its header is a heavy band.** Body rows are drawn on the page colour `#f8f9fb` while the header is a grey `#f2f4f6` band with 14 px medium text in full foreground and sort arrows on every sortable column (`shots/halogen-current-posts.png`). A column group adds a second grey band. Cards elsewhere are white, so the table looks like a different product. Behind it: `data-table-grid.tsx` (`bg-muted` header, no surface for the body), `components/ui/table.tsx`.
6. **Link-coloured row actions on every row.** "Publish" is a green link with an icon in every row of the posts table, next to a "..." button, in a pinned column with a hard shadow; the comments table puts a green-bordered check and an orange-bordered shield button and a status select in every row (`shots/halogen-current-comments-selected.png`). Behind it: `action-trigger.tsx` draws a record action as `variant: 'link'` in its colour by default; The Forge colours them.
7. **Pill badges.** Status badges ("Draft", "In review", "Ready") and tab counts are full pills (`rounded-4xl`, 20 px high) with tinted fills, which the maintainer has rejected. Behind it: `components/ui/badge.tsx` (registry), `status-badge.css`.
8. **A sidebar without hierarchy.** The brand row and the tenant switcher both say "The Forge" with the same logo, one under the other. Top items have icons, items inside groups have none, group labels are 12 px with icons and chevrons, a child item is indented with a guide line, and badges come in amber and blue (`shots/halogen-current-posts.png`). The sidebar has the page's own colour, so it neither recedes nor frames. Behind it: `app-sidebar.tsx`, `nav-main.tsx`, `tenant-menu.tsx`, `--sidebar: var(--background)`.
9. **Three navigations and four columns on the edit page.** Sidebar, a vertical record sub-navigation (View, Edit, Comments, Tags, SEO preview) 224 px wide, text tabs for the form's sections, then the form (528 px) and the aside (320 px): at 1440 px the form gets 37 % of the window (`shots/halogen-current-post-edit.png`). Behind it: `sub-navigation.tsx` drawn as a side column, `--aside-width`.
10. **Scattered header actions.** The edit page header has the description in a grey filled box, a "Discussion" button beside it, and three outline buttons at the far right; the list header has three buttons each with an icon (`shots/halogen-current-post-edit.png`, `shots/halogen-current-posts.png`). Behind it: `page-header-actions.tsx`, the description drawn as a callout.
11. **Form controls that look like lists of buttons.** The Stage toggle buttons stack vertically (four outline buttons, the chosen one solid green); Tags has a separate square "+" button; Category puts its clear button before the chevron and Subcategory after it; the disabled Author select is a grey slab at 50 % opacity; the rich editor's body is grey (`shots/halogen-current-post-edit.png`). Behind it: `toggle-buttons.tsx` (`orientation={stacks ? 'vertical' : ...}`), `select-parts.tsx`, `disabled:bg-input/50 disabled:opacity-50` in the registry input.
12. **Full-width everything.** Every field spans its column whatever it holds: a reading time of "4" gets a 455 px input, the fee a full-width input with a boxed prefix (`shots/halogen-current-post-edit.png`), the dashboard's "Section" select spans 1000 px (`shots/halogen-current-dashboard.png`). Behind it: fields default to `w-full`; no width token per field kind.
13. **Two tab styles and a segmented look.** List tabs are a grey segmented container with counts in tinted pills; form tabs are plain text; relation-manager tabs are segmented again (`shots/halogen-current-posts.png`, `shots/halogen-current-post-edit.png`). Behind it: `data-table-tabs.tsx` uses the registry `TabsList` default variant.
14. **Every button carries an icon.** Sync partner feed, Import, New post, Export, Filters, View, Change author, Preview, View: icons on all of them add noise without adding meaning. Behind it: the demo gives every action an icon and the renderer always draws it.
15. **Dated auth page.** A bordered 384 px card on the near-white page, centred title and two-line muted lead, a cyan info callout, red asterisks, a full-width saturated blue button and an underlined blue link (`shots/halogen-current-login.png`). Behind it: `pages/Auth/Login.tsx` with the default card.
16. **Dashboard as a stack of equal boxes.** Filter card, three stat cards of different inner layouts (one sparkline with no number, two numbers), two masked fee cards, two chart cards with "Show the data" disclosures, a table widget and a meetup card with underlined links (`shots/halogen-current-dashboard.png`). Behind it: `tile-grid.css`, `section-card`, the chart wrapper in `widgets/`.
17. **Dialogs and toasts are fine but generic.** The publish modal (`shots/halogen-current-publish-modal.png`) and delete confirmation have a grey footer band and a red icon in a pink disc; the toast is a white card with an icon and a close button (`shots/halogen-current-toast.png`); the command palette puts its input in a grey filled box and shows no key hints (`shots/halogen-current-command-palette.png`). Behind it: registry `dialog.tsx`, `alert-dialog.tsx`, `command.tsx` defaults.
18. **Dark mode is the light theme inverted.** Same saturated blue, translucent grey control fills, cards 1.08:1 above the page so sections barely separate, and borders 1.31:1 (`shots/halogen-current-posts-dark.png`, `shots/halogen-current-post-edit-dark.png`).

### 2.3 What is right and stays

- Container-first layout, the priority-plus toolbar, filters behind a trigger with chips, the selection bar that replaces the toolbar, cards on a phone (D45). These are structure, not style, and every direction keeps them.
- Inter with `opsz` and tabular figures, 14 px body, a type scale held in tokens.
- The contrast test harness (`contrast.json`, `tokens.test.ts`, `assert_theme_conforms`): every direction below lists the pairs it must pass.
- Density as one set of overrides, 44 px on coarse pointers.

## 3. The references, measured

One section per reference: sources with URL, then the measured system, what reads as premium, and what to avoid. Full notes: `../notes/linear.md`, `../notes/geist.md`, `../notes/filament.md`, `../notes/breadth.md`; Stripe's raw data is in `../notes/raw/stripe-*.json` and `../notes/agent-dl/stripe-md/`.

### 3.1 Linear

Sources, all read 2026-12-12:

- [L1] "A design reset (part I)", 2024-03-27, https://linear.app/now/a-design-reset; [L2] "How we redesigned the Linear UI (part II)", 2024-03-28, https://linear.app/now/how-we-redesigned-the-linear-ui; changelog https://linear.app/changelog/2024-03-20-new-linear-ui.
- [L3] "A calmer interface for a product in motion", 2026-03-12, https://linear.app/now/behind-the-latest-design-refresh; changelog https://linear.app/changelog/2026-03-12-ui-refresh.
- [L4] The web app's own CSS as served on the public login page https://linear.app/login, custom properties resolved in light and dark (`../notes/raw/linear-login-appvars-*.json`). Many theme tokens there have hashed names; roles marked "inferred" are read from value patterns.
- [L5] Help-centre pages with real-app screenshots: https://linear.app/docs/display-options, /filters, /custom-views, /account-preferences, /creating-issues, /search, /conceptual-model, /assigning-issues, /automations, /members-roles. Sizes from these are derived.
- [L6] Product mockups on https://linear.app, /agents, /asks, /insights (marketing HTML; flagged where a value is marketing-only).

Stated aims: "reduce visual noise, maintain visual alignment, and increase the hierarchy and density of navigation elements" [L2]; themes generated from three inputs, "base color, accent color, and contrast", instead of 98 variables [L2]; in 2026, "Don't compete for attention you haven't earned", a sidebar "a few notches dimmer", "Structure should be felt not seen", fewer separators, smaller and fewer icons, and a warmer gray that is "less saturated" [L3].

- **Type.** Inter Variable 4.1 (OFL 1.1, https://github.com/rsms/inter), headings at display optical size (`"opsz" 28/32` in the app CSS) [L4, L2]. Size tokens 11, 12, 13, 15, 18, 20, 24, 36 px; base UI size 13 px; weights 450 / 500 / 600 / 700 [L4]. Small text tracking -0.01em. Mono is Berkeley Mono (commercial).
- **Colour.** Shell tokens: sidebar `#efeff0` light / `#09090a` dark, content `#f9f9fa` / `#121213`, border `#e2e2e2` / `#212224` (1.23:1 and 1.18:1 on content) [L4]. Neutral chroma 0.001 to 0.004 (hue 286). Dark text steps `#e2e3e5` (14.6:1), `#bfc0c2`, `#949597` (6.3:1). Accent indigo `#5e6ad2` (oklch 0.567 0.159 275) only on the primary button, toggles, checked boxes, the selected-row tint (`#e7e8f3` / `#1b1e37`), the 1 px focus ring and the Done icon; not on active navigation, tabs or headers [L4, L5].
- **Separation.** Background steps instead of lines: the content is a rounded panel (r12, 1 px border) set 8 px into a darker canvas [L6, L3 layer diagram]. Lists have no row dividers; the 2026 image "The new borders (left) reduce visual noise with fewer separators" shows the boxed segmented control and divided rows removed (`shots/linear-blog-2026-borders.png`). Shadows are multi-layer and very low alpha (light `0 3px 6px -2px #00000005, 0 1px 1px #0000000a`).
- **Controls and density.** Sidebar items 28 px, r6; header icon buttons 28; view tabs 28 px pills [L6]. List rows about 43 to 44 px (derived), group header band about 37 px; settings rows at least 60 px [L4]. Hover and selection fills are inset 8 px from the panel edges (`--row-background-inset-*`) [L4].
- **Shell.** Sidebar 244 px [L4]; inactive items in tertiary text, active item a 5 % white fill (dark) with full text colour, 14 px icons, 12 px sentence-case group labels [L6, L3]. No global top bar: each panel has a 48 px location bar (breadcrumb, favourite, "...") and a view bar (pill tabs left, view actions right) [L6].
- **Page header.** Never a row of labelled primary buttons: icon buttons, one split button and "..." [L6, L3].
- **List and table.** Issue lists have no header row; tables that have one use small muted labels with no fill (`shots/linear-docs-2026-rail-table-menu.png`). Status and priority are glyphs, labels are bordered chips with an 8 px dot [L5]. Hover appears instantly and fades out in 150 ms (`--speed-highlightFadeIn: 0s`, `--speed-highlightFadeOut: .15s`) [L4]. Selection tints the row and shows bulk actions; no visible per-row buttons in issue lists [L5].
- **Forms and detail.** Settings are bordered groups of rows, label and description left, control right [L5]. The issue page has a main column and a properties pane of icon-plus-value rows, no field boxes (`shots/linear-docs-issue-detail-light.png`). Dialog forms: labels above, footer buttons right, no rules [L5].
- **Overlays.** Context menus r8, 4 px padding, shortcut hints right-aligned [L6, L5]. Toast look unverified (the bundle ships Sonner's stylesheet).
- **Charts.** Neutral grey stacks with one semantic family, dotted gridlines, y labels on the right, no axis lines (`shots/linear-insights-dashboard-mockup.png`, marketing).
- **Focus, motion, icons.** Focus 1 px accent ring [L4]. Durations 0 s, 0.1, 0.15, 0.25, 0.35 s. Icons 14 px, few, monochrome.

Reads as premium: a two-tone shell with no line between nav and content; near-zero-chroma greys with one accent used in under ten places; 13 px chrome; hairlines at about 1.2:1; inset hover fills.

Avoid copying: 13 px Inter everywhere is denser than an admin with long forms needs; keyboard-only affordances (no visible row actions) need a visible fallback in a CRUD panel; the location bar without a page title assumes users know where they are.

### 3.2 Vercel and Geist

Sources, all read 2026-12-12: Geist pages https://vercel.com/geist/introduction, /typography, /colors, /materials and each component page `https://vercel.com/geist/<slug>` (button, input, select, table, badge, status-dot, note, fieldset, empty-state, modal, sheet, menu, toast, command-menu, tooltip, filter-params, switch, toggle, kbd and more), measured in light and dark; https://vercel.com/font and https://github.com/vercel/geist-font; npm `geist@1.10.0` (published 2026-12-10). Dashboard facts from changelog images: "New dashboard navigation available" (2026-01-22, https://vercel.com/changelog/new-dashboard-navigation-available), "Dashboard navigation redesign rollout" (2026-02-26), "Vercel's CDN gets a new dashboard experience" (2026-03-05, https://vercel.com/changelog/vercels-cdn-gets-a-new-dashboard-experience), "Redesigned deployments list" (2026-05-27, https://vercel.com/changelog/redesigned-deployments-list). The dashboard itself needs a login and was not opened.

- **Type.** Geist Sans and Geist Mono, OFL 1.1, variable `wght` 100 to 900, no optical size axis. Every Vietnamese letter is present; the dong sign ₫ (U+20AB) is missing from both (fontTools check of the npm and Google Fonts files), so it falls back (`shots/fonts-vietnamese-inter-vs-geist.png`). Base UI size 14 px; 13 px for labels and secondary lines; 12 px tertiary. Weights 400 / 500 / 600. Headings tighten: 20/26 at -0.4 px, 24/32 at -0.96 px, 32/40 at -1.28 px (https://vercel.com/geist/typography).
- **Colour.** Two backgrounds: background-100 `#fff` / `#0a0a0a` for surfaces and background-200 `#fafafa` / `#000` for the shell. Pure-grey ramp (gray-900 `#4d4d4d` / `#a1a1a1` secondary text, gray-1000 `#171717` / `#ededed` primary). "Gray for text, icons, fills, borders, and dividers by default. Gray-alpha only when the background should show through" (https://vercel.com/geist/colors). Primary buttons are black (inverted in dark); blue appears for focus, links, success and the Production badge.
- **Separation.** 1 px rings drawn with `box-shadow` at 8 % black (`#00000014`); materials r6 base, r12 for menus, modals, toasts; every shadow layer at most 12 % black (https://vercel.com/geist/materials).
- **Controls.** 32 / 36 / 40 px ("The default size is medium", 36) with r6 (r8 at 40); inputs ringed by gray-alpha-400 (1.19:1 on white), hover gray-alpha-500; error ring red plus a 4 px red-300 halo; labels 13 px above (https://vercel.com/geist/button, /input, /label).
- **Shell (dashboard 2026).** Resizable sidebar about 288 px on background-200 with a 1 px edge; items 36 px, 14 px label, 16 px line icons, active item gray-200 fill with no accent and no bold; top bar 52 px; mobile floating bottom bar (changelog 2026-01-22). Page title 32 px semibold with a 14 px description and a "Learn more" link (`shots/vercel-cdn-light.png`, derived).
- **Table and list.** Table: no header fill, header 36 px 14 px w500 gray-900, rows 40 px, hover gray-100 with rounded row ends, no numbered pagination (https://vercel.com/geist/table, /pagination). Deployments list: one bordered container, full-width rows split by lines, status as a dot plus label plus duration, branch in Geist Mono (`shots/vercel-deployments-list.png`). Filters: "Add Filter" pill and "Key Value" pills (https://vercel.com/geist/filter-params).
- **Status.** Status dot 10 px with a 14 px label (https://vercel.com/geist/status-dot). Badges are full pills in three sizes (https://vercel.com/geist/badge).
- **Forms.** Fieldset: a bordered card per settings group, title 20 px, a grey footer with help text left and a 32 px Save right (https://vercel.com/geist/fieldset). No global save bar.
- **Overlays.** Modal 540 px, r12, sticky grey footer with Cancel left and Submit right, pale backdrop `hsl(0 0% 95%)` at 0.8 (https://vercel.com/geist/modal). Sheet inset 12 px with r12, at most 512 px wide (https://vercel.com/geist/sheet). Menu rows 36 px in an r12 panel. Toast bottom-right, 420 px, r12 (https://vercel.com/geist/toast). Command menu 640 px at 15 % from the top, input row 53 px, items 36 px, group headers 13 px (https://vercel.com/geist/command-menu).
- **Empty state.** Bordered box, icon in a 54 px square, one primary action at most: "Cap at one primary CTA, plus one secondary"; "Three CTAs is a smell."; descriptions add information rather than restate the title (https://vercel.com/geist/empty-state).
- **Focus and motion.** Buttons: 2 px background gap then 2 px blue ring; inputs: a neutral ring plus 4 px halo. Controls 150 ms; popovers 200 ms and overlays 300 ms on `cubic-bezier(.175,.885,.32,1.1)`; tooltip 100 ms after 400 ms.

Reads as premium: only two backgrounds; one untinted grey ramp with two text greys; black primary; r6 controls and r12 floating layers; 1 px alpha rings and soft layered shadows; a pale modal backdrop.

Avoid copying: pills everywhere (badges, filter chips, "Show More"), which the maintainer rejects; the missing ₫; some legacy colours off the ramp (status dot `#50e3c2`, toggle `#0070f3`).

### 3.3 Stripe Dashboard

The Dashboard needs a login, so Stripe is measured through the public Stripe Apps UI kit, which renders the same components and layout system ("Stripe Apps use the same layout system Stripe uses internally", https://docs.stripe.com/stripe-apps/style), and through the Dashboard images in Stripe's pattern docs. Sources, all read 2026-12-12:

- [S1] Component pages `https://docs.stripe.com/stripe-apps/components/<name>`: button, badge, chip, textfield, select, switch, checkbox, tabs, datatable, table, detailpage, detailpagetable, detailpagepropertylist, overviewpage, banner, toast, focusview. Rendered examples measured element by element (`../notes/raw/stripe-ex-<name>.json`).
- [S2] Style tokens, https://docs.stripe.com/stripe-apps/style (colour, type and spacing tokens; swatches measured, `../notes/raw/stripe-apps-style-tokens.json`).
- [S3] Pattern pages with Dashboard images: https://docs.stripe.com/stripe-apps/patterns/full-page-apps, /patterns/filter-controls, /patterns/chart-layout, /patterns/action-buttons, /patterns/empty-state, /patterns/communicating-state. The images (on docs.stripecdn.com) are captures at about 1.5x; sizes from them are derived, colours sampled.
- Not measured: the live Dashboard and its dark mode. The docs render light under `prefers-color-scheme: dark` (`../notes/raw/stripe-docs-dark.json`).

- **Type.** The system stack `-apple-system, "system-ui", "Segoe UI", Roboto, "Helvetica Neue", Ubuntu, sans-serif` on every component [S1]. 14/20 for body, buttons, inputs, labels and tabs; 12/16 for badges, chips and small buttons; 16/24 for headings. Weight carries the hierarchy: 400 body, 600 buttons, labels, tabs and links, 700 section headings and table headers [S1]. Type tokens `heading`, `subheading` (uppercase), `body`, `caption` [S2]. Page titles about 28 px bold in the Dashboard images (derived).
- **Colour.** Cool slate text: primary `#1a2c44` (oklch 0.29 0.05 256, 14.1:1), secondary `#50617a` (6.3:1), button text `#273951` [S1]. Control rings and the tab bar line `#d4dee9` (1.36:1), row lines `#ecf1f6` (1.14:1), muted surface `#f6f8fa` [S1, S3]. Accent "blurple" `#533afd` (oklch 0.521 0.268 277, 6.19:1 on white) for the primary button and the active tab bar; links `#5469d4` w600; switches and checkboxes `#675dff`; destructive `#e61947` [S1, S3]. Style-token swatches: info `#0570de`, success `#228403`, attention `#c84801`, critical `#df1b41`, secondary text `#6a7383` [S2].
- **Badges.** Rectangles with r4, 20 px tall, 12/16 w400, padding 1 px 6 px, a 1 px tinted border: neutral `#f4f7fa` / border `#d4dee9` / text `#50617a`; info `#e2fbfe` / `#a7e7fc` / `#045ad0`; positive `#eafcdd` / `#a8f170` / `#217005`; negative `#fef4f6` / `#fbd3dc` / `#c0123c`; warning `#fdf8c9` / `#fbd992` / `#b13600`; urgent solid `#e61947` with white text [S1 badge]. Documented kinds: neutral, info, positive, negative, warning, urgent.
- **Separation.** Sidebar and content are both white, split by a 1 px `#ebeef1` line (`shots/stripe-fullpage-list.png`, sampled). Controls use a 1 px box-shadow ring rather than a border; selects add `0 1px 1px rgba(16,17,26,.16)`, checkboxes `0 1px 1px rgba(0,0,0,.12)` [S1].
- **Controls.** Buttons 28 px (small 24, large 40), r6, padding 4 px 8 px, 14/20 w600; primary blurple with a same-colour ring, secondary white with the `#d4dee9` ring [S1 button]. Text field and select 28 px, r6; labels 14/20 w600 above; switch 34x18; checkbox 14x14 r4 [S1]. Spacing tokens 2, 4, 8, 16, 24, 32, 48 px [S2].
- **Shell.** White sidebar about 240 px (derived) with 16 px outline icons, 14 px labels, items about 32 px; the active item is blurple text with no fill; group labels ("Shortcuts", "Products") muted, sentence case; product groups expand with a right chevron (`shots/stripe-fullpage-list.png`).
- **Page header.** Title, actions right; on a detail page a blurple breadcrumb link above the title and actions "with the primary action first" (https://docs.stripe.com/stripe-apps/patterns/action-buttons; `shots/stripe-fullpage-detail.png`: primary, secondary, "...").
- **Tabs.** Underline tabs, 14/20 w600; active blurple with a 2 px bar, inactive `#50617a`; a `#d4dee9` line under the bar [S1 tabs, S3].
- **Table.** No header fill; header 12/20 w700 in `#50617a`; body rows 44 px, 14/20; an inset `#ecf1f6` line under each row; the first column w600; amounts tabular with the currency code muted ("€123.00 EUR"); links w600 [S1 datatable, `shots/stripe-datatable.png`]. Pagination: two chevrons and "1–3 of 9 results" (`shots/stripe-datatable-pagination.png`). Batch selection, column reordering and an `emptyMessage` with an action are built in [S1].
- **Filters.** One chip per attribute: dashed with a "+" when empty, solid with "⊗ Status | Available" and the value in blurple when set, and a "Clear filters" link shown only when one is active (https://docs.stripe.com/stripe-apps/patterns/filter-controls, `shots/stripe-filter-chips.png`). Chips are pills, 24 px, 12/16 w600.
- **Overview pages.** Two columns, a primary column and an optional secondary one [S1 overviewpage]. Modules have a 16 px w700 heading, a 14 px muted description and actions at the right; stats sit inline without cards (label 14, value about 24 px w600, a green delta); bar charts in one colour (`#9966ff`), y labels on the right, horizontal gridlines only; the secondary column holds lists ("Recent activity", quick links) (`shots/stripe-fullpage-charts.png`, `shots/stripe-overviewpage-component.png`).
- **Detail pages.** Header with title, description, breadcrumb and actions, then a primary and a secondary column; a property list with muted labels and dark values side by side [S1 detailpage, detailpagepropertylist].
- **Overlays and feedback.** FocusView opens a task in a right-hand drawer with a header and a footer holding the primary action, over a page dimmed with a slate wash (https://docs.stripe.com/stripe-apps/components/focusview, `shots/stripe-focusview-sheet.png`). Toasts are dark (`#30313d`) with a green check, at the bottom of the view, at most 30 characters, dismissed automatically unless pending (https://docs.stripe.com/stripe-apps/components/toast, `shots/stripe-toast.png`). Banners r6 with a 1 px tinted border.
- **Empty states.** "Title: State what's missing. Use a short phrase with a period"; descriptions under 14 words; the action matches the title ("No customers yet" with "Add customer") (https://docs.stripe.com/stripe-apps/patterns/empty-state).

Reads as premium: everything on white with hairline structure; a strict type hierarchy carried by weight (600 and 700) rather than size; one accent in a handful of places; bordered rectangular badges; property lists for records; two-column overviews without card grids.

Avoid copying: the cool slate and blurple are Stripe's brand signature; pill chips; 28 px controls are tight for long forms; the system font stack renders differently per OS and has no fixed Vietnamese rendering.

### 3.4 Filament 4 and 5 (and the 6.x branch)

Sources: the local clones `.claude/references/filament-5.x` (branch 5.x at d05bafaa, 2026-12-11) and `filament-6.x` (2e0a2aec, 2026-12-08), whose panel CSS is byte-identical except `modal.css`, so 6.x looks like 5.x; the docs screenshots at https://filamentphp.com/docs/images/5.x/{light,dark}/... (for example https://filamentphp.com/docs/images/5.x/light/panels/resources/listing.jpg on https://filamentphp.com/docs/5.x/resources/listing-records), pixel-sampled; https://demo.filamentphp.com/login (themed: Albert Sans and blue); "What's new in Filament v4?" (2025-08-12, https://filamentphp.com/content/leandrocfe-whats-new-in-filament-v4); "Filament through the years" (2026-02-26, https://filamentphp.com/insights/alexandersix-filament-through-the-years); https://filamentphp.com/docs/5.x/styling/colors. All read 2026-12-12.

- **Changes v3 to v5.** Tailwind 4 and OKLCH palettes; text on coloured fills computed for AA; Inter self-hosted; buttons semibold to medium. The design language set in v3 "still carries through to Filament today ... outside of a few tweaks" (Alex Six, 2026-02-26). v5 changed nothing visible in the panel.
- **Type.** Inter Variable; every control, label, cell and nav item at 14/20. Page title 30/36 w700 -0.025em; section and modal headings 16/24 w600; table header 14 w600; stat 30/36 w600 tabular; badges 12/16 w500.
- **Colour.** Zinc greys; primary amber (amber-400 `#ffb900` with amber-900 text), success green, danger red, info blue. Primary appears on the main button, active nav label, active tab, active page number, checkboxes, toggles, focus rings and selected-row bar: about four places on a list page.
- **Separation.** Alpha rings, not borders: cards `ring-1 gray-950/5` (white/10 in dark), controls gray-950/10 (white/20); internal dividers gray-200. Shadows by role: xs bars, sm cards and inputs, lg dropdowns and toasts, xl modals. Cards are used for the table, sections, stats, charts, empty states, the login card, modals and toasts; the Create and Edit forms are unboxed on the grey page.
- **Radius and controls.** 8 px controls, 12 px cards, 6 px badges (tinted rectangles with a 10 % ring, never pills). Buttons 28 / 32 / 36 / 40 / 44 px, 36 default; inputs 36 with a 2 px primary focus ring.
- **Shell.** Sidebar 320 px on the page grey, no border, items 40 px with 24 px Heroicons in gray-400, active item gray-100 with primary-700 text; group labels 14 px gray-500, collapsible. White top bar 64 px with global search (a dropdown under the input, no command palette) and the avatar. Content max 1280 px.
- **Page header.** Breadcrumbs above a 30 px bold title; actions right: solid primary, grey secondary, solid danger; list tabs as a floating pill group centred above the table.
- **Table.** A card: toolbar 60 px (search 36, filter icon with a count badge even at 0, column manager), header 52 px on gray-50 with 14 px semibold labels, rows 56 px with gray-200 lines, row actions always visible as coloured links ("Edit" in primary, "Delete" in red), a gray-50 selection strip, a joined page-number group in the footer. Filters in a dropdown with an Apply button.
- **Forms.** Labels 14 medium above, red asterisk, 2 columns with 24 px gaps; sections as cards with a 16 px heading and description; `aside()` puts the heading and description in a left third and the card in the right two thirds; save buttons at the end of the form, start-aligned, with an opt-in floating sticky bar.
- **Overlays.** Modals r12 in the upper third, 896 px for forms and 448 px for confirmations, confirmation icon in a 48 px tinted circle, start-aligned footer; toasts top-right, 384 px, r12, 6 s; dropdowns r8 with 36 px items.
- **Dashboard.** Stats as identical cards with a 30 px value, a coloured trend line and a full-bleed sparkline; charts as section cards (`shots/filament-dashboard.png`).
- **Focus and motion.** 2 px primary ring on inputs; 75 ms hover transitions, 300 ms modals and toasts; reduced motion honoured.

Reads as friendly and finished: grey page, white surfaces, only one hairline framing the shell; alpha rings that read evenly in both modes; 24 px inside cards and 32 px between blocks; computed contrast for coloured fills; tinted rectangular badges.

Avoid copying (these read as template or dated, and some match the maintainer's rejected list): every block the same card, so the dashboard becomes a uniform card grid; icons in tinted circles; sparkline stat cards with trend sentences; a heavy 30 px bold title and a 320 px sidebar with 24 px icons; a filter badge showing 0; loud amber.

### 3.5 Breadth: Primer, Catalyst, Supabase, shadcn styles

Sources, all read 2026-12-12: `@primer/primitives` 11.10.1 and `@primer/react` 38.49.0 from npm, Primer Storybook https://primer.style/react/storybook, https://github.com/primer/react/issues; Catalyst's live demo https://catalyst-demo.tailwindui.com and docs https://catalyst.tailwindui.com/docs; the Supabase design system https://supabase.com/design-system/docs; shadcn registry JSON `https://ui.shadcn.com/r/styles/ui-sdk-<style>/<component>.json` for all eight styles, https://ui.shadcn.com/create, blocks https://ui.shadcn.com/view/new-york-v4/dashboard-01 and /sidebar-07.

| | Primer (GitHub) | Catalyst (Tailwind) | Supabase | shadcn `ui-sdk-nova` (Halogen's style) |
|---|---|---|---|---|
| Base text | 14/21; DataTable 12/20 | 14/24 desktop, 16/24 mobile | 13 px, weight 450 | 14/20 |
| Default control | 32 (24, 28, 40, 48) | 36, one size | 34 forms, 26 toolbars | 32 (24, 28, 36) |
| Control radius | 6 | 8 | 6 | `--radius` (6 in Halogen) |
| Table header | 12 w600 muted on a grey fill | 14 w500 zinc-500, no fill | 12 w500 uppercase mono | 14 w500 foreground, no fill |
| Rows | 37 | 57 | 52 | 41 to 49 |
| Badge | outline pill | r6 tinted rectangle, no border | 9 px uppercase pill | pill (`rounded-4xl`) |
| Input vs structure border | same `#d1d9e0` (1.43:1) | 10 % vs 5 % alpha | 14.6 % vs 8.1 % alpha | same `--border` |
| Shell | white sidebar, 1 px border | sidebar on zinc-100, white inset panel (8 px gutter, r8, 5 % ring) | sidebar on the page, 1 px border | inset variant: r14 panel, 8 px margin |
| Focus | 2 px blue outline | 2 px blue outline, offset 2 | 2 px gap + 2 px brand ring | 3 px ring at 50 % |

- **Primer.** Bulk actions turn the table's header row into "N selected" with small buttons, no floating bar (`shots/primer-datatable-bulk.png`). Dialog 640 px r12 over a light grey backdrop. Primary button green, blue only for links, focus, current page and checkboxes.
- **Catalyst.** The inset white panel on a zinc-100 page separates nav from content without a visible border; current nav item marked by a 2 px bar at the sidebar edge; stats as four columns each topped by a 1 px rule, no cards; tables unboxed; settings as two-column rows (label and description left, control right); dialog 512 px r16, a bottom sheet on mobile (`shots/catalyst-home.png`, `shots/catalyst-settings.png`).
- **Supabase.** OKLCH alpha borders where inputs are about 1.8x the structural border; body weight 450 at 13 px; mono uppercase only for table headers, IDs and metric labels; page forms as cards with label left and control right; Save disabled until the form is dirty, Cancel shown only when dirty (https://supabase.com/design-system/docs/ui-patterns/forms).
- **shadcn styles.** Eight styles exist as `ui-sdk-*` registry styles: Nova (compact, 32 px), Vega (classic, 36 px, `shadow-xs` on outlines), Mira (dense, 28 px, 12 px text), Lyra (square, mono), Maia (soft, pill inputs), Luma (macOS-like), Rhea (compact Luma), Sera (editorial, square). The sidebar's `inset` variant draws the content as a rounded panel. dashboard-01's row of four gradient stat cards with outline pill trend badges is the "AI-made" look the maintainer rejects; it comes from the block, not from Nova's primitives.

## 4. Side by side

Measured values from sections 2 and 3. Primer, Supabase and Nova are in the table of section 3.5.

| | Halogen today | Linear | Vercel / Geist | Stripe | Filament 5 | Catalyst |
|---|---|---|---|---|---|---|
| UI font | Inter (opsz) | Inter 4.1 (opsz display) | Geist | system UI stack | Inter | Inter (`cv11`) |
| Base UI size | 14/20 | 13 | 14/20 (13 labels) | 14/20 | 14/20 | 14/24 |
| Weights used | 400 / 500 / 600 | 450 / 500 / 600 | 400 / 500 / 600 | 400 / 600 / 700 | 400 / 500 / 600 / 700 | 400 / 500 / 600 |
| Page title | 24/32 w600 | 24 w590 (detail); no title on lists | 32/40 w600 -1.28 px | about 28 w700 (derived) | 30/36 w700 | 20/32 w600 |
| Default control | 32 drawn (26 to 32 mixed), token 36 | 28 | 36 (32, 40) | 28 (24, 40) | 36 (28 to 44) | 36 only |
| Control radius | 6 | 6 | 6 | 6 | 8 | 8 |
| Floating radius | 8.4 | 8 to 12 | 12 | 8 | 12 | 12 to 16 |
| Neutral chroma | 0.006 to 0.012, cool | 0.001 to 0.004 | 0 | about 0.02 to 0.05, slate | 0.004 to 0.016, zinc | zinc |
| Hairline contrast | 1.27:1 | 1.18 to 1.23:1 | 1.19:1 | 1.14 (rows) to 1.36:1 | ring 5 % / 10 % alpha | 5 % / 10 % alpha |
| Input boundary | 3.5:1 | about 1.3:1 | 1.19:1 (hover 1.66) | 1.36:1 | 1.25:1 | 1.25:1 |
| Surfaces | page = sidebar `#f8f9fb`, white cards | canvas + inset content panel | shell `#fafafa`, white cards | all white, 1 px splits | grey page, white cards | zinc page, white inset panel |
| Sidebar | 256, same colour as page, 1 px edge | 244, darker canvas | 288, on shell grey, 1 px edge | about 240, white, 1 px edge | 320, on page, no edge | 256, on page, no edge |
| Nav item | 32, active grey fill | 28, active 5 % fill, inactive muted | 36, active gray-200 | about 32, active accent text | 40, active grey + primary text | 36, active 2 px edge bar |
| Top bar | 56 | none (48 location bar per panel) | 52 | yes, search left | 64 white | none on desktop |
| Table header | 40 grey band, 14 w500 full colour | none on lists; small muted when present | 36, 14 w500, no fill | 42, 12 w700 muted, no fill | 52, 14 w600, grey fill | 14 w500 muted, no fill |
| Body row | 48 to 53, on page colour | about 44, no lines | 40, no lines | 44, `#ecf1f6` line | 56, gray-200 line | 57, 5 % line |
| Row actions | coloured link + "..." on every row | none visible | not shown | menu | coloured links on every row | whole row is a link |
| Status | tinted pill | glyph | dot + label (badges are pills) | r4 tinted rectangle with border | r6 tinted rectangle with ring | r6 tinted rectangle |
| Primary | `#1447e6` (Forge), fills many things | indigo in under 10 places | black | blurple, button + tab + links | amber, about 4 places | black |
| Focus | 3 px ring at 50 % | 1 px accent | 2 px gap + 2 px blue | ring (not measured) | 2 px primary | 2 px blue, offset 2 |
| Modal | grey footer band, icon disc | no footer rule, right buttons | 540, r12, grey sticky footer, pale backdrop | task drawer, slate wash | 896 / 448, r12, icon disc | 512, r16, no rules |
| Toast | white card | Sonner (look unverified) | bottom-right, 420, r12 | dark, bottom, 30 chars | top-right, 384, r12 | not shown |
| Motion | 100 / 160 / 220 ms | 0 in / 150 out; 100 to 350 | 150 controls, 200 to 300 overlays | not measured | 75 hover, 300 overlays | 100 dialogs |
| Icons | lucide 16 everywhere | custom, 14 | Geist 16 | 16 outline | Heroicons 24 nav, 20 buttons | Heroicons 20 nav, 16 buttons |
| Dark mode | light inverted, cards 1.08:1 | generated in LCH, elevation +3 / +5 L | tokens redefined, surfaces one step lighter | not measured | page 950, cards 900, white rings | panel lighter, white/10 ring |

## 5. Principles

Each principle names the evidence and the defect of section 2.2 it answers. Every direction follows all of them; they differ in how.

1. **One neutral ramp, colour only for meaning.** Linear holds its accent to under ten places [3.1], Vercel and Catalyst use a black primary [3.2, 3.5], Filament shows primary about four times per list page [3.4], Stripe on the primary button, the active tab and links [3.3]. Defect 1.
2. **Structure from surface steps and spacing, not boxes.** Hairlines at 1.1 to 1.3:1 (every reference); at most one card level and never a card in a card; floating layers are the only things with a real shadow (Geist "at most 12 % black", Linear's low-alpha stacks). Defect 4.
3. **One control height per band, at most two per page.** Primer ties its 32 px control to the 32 px title line height; Catalyst has one size; Geist's default is one of three. Defect 3.
4. **A quiet table.** No header fill, small muted sentence-case labels, rows on the same surface as the header, sort affordances only where useful (Geist, Catalyst, Stripe, Linear). Defect 5.
5. **Status as a quiet mark.** A dot and a label (Linear, Vercel) or a small rectangle with r4 to r6 (Stripe, Catalyst, Filament); no pills. Defect 7.
6. **Row actions recede.** Neutral and in a menu or on hover, colour only for destructive items (Linear, Stripe, Primer's kebab). Defect 6.
7. **One primary action per header, the rest in an overflow, icons only where they carry meaning** (Linear's icon buttons and "...", Geist's split button and dots menu, Stripe's primary-first actions). Defects 10 and 14.
8. **One tab style app-wide.** Linear 2026 replaced its boxed segmented control; Stripe uses underline tabs everywhere. Defect 13.
9. **Field width follows what it holds.** Numbers, dates and money get fixed widths; text spans the column (Geist's sized fields, Catalyst's 432 px control column). Defect 12.
10. **Read-only values are text, not disabled boxes.** Linear's properties pane and Stripe's property list. Defect 11.
11. **Floating layers share one radius and one shadow family,** with a pale or lightly tinted backdrop (Geist, Primer). Defect 17.
12. **Dark mode is designed, not inverted.** Surfaces get lighter as they rise in steps of about 0.03 to 0.04 L (Linear Elevated +3, Menu +5; Supabase 0.0125 steps), rings are 8 to 10 % white, accents shift lighter, controls have no translucent grey fill. Defect 18.
13. **Fast, small motion.** Hover in at once and out in about 150 ms (Linear); 100 to 150 ms for state, 200 to 300 ms for overlays (Geist, Filament); nothing under `prefers-reduced-motion`.
14. **Fewer, smaller icons.** 14 to 16 px in navigation (Linear, Vercel, Stripe) rather than 20 to 24 (Catalyst, Filament); none on secondary text buttons. Defect 14.
15. **The default looks finished without a brand.** Every direction ships a neutral default that a host's `Panel::colors` brand lands on without clashing; the mockups show both.

## 6. Constraints and open decisions

### 6.1 UI SDK and the registry (D45, D54)

- `components/ui/**` stays the pinned `ui-sdk-nova` output, unedited (`shadcn add --diff` reports no change), and Halogen's components use no arbitrary values (`roadmap/decisions.md`, D45). A direction changes the look through tokens in `packages/core/css`, core's pattern CSS, and token-backed utilities passed at call sites (`h-control`, `h-row`), never by editing a primitive.
- Nova hardcodes its sizes: buttons `h-8` 32 px (`sm` 28, `xs` 24, `lg` 36), inputs and select triggers `h-8`, table head `h-10`, sidebar menu buttons `h-8`, badges `h-5` with `rounded-4xl` (a pill) (registry JSON, section 3.5).
- What each direction needs beyond Nova, its "registry delta":

| | Graphite | Ledger | Workbench |
|---|---|---|---|
| Control heights | Nova as is (28 bars, 32 forms) | Nova as is (28 bars, 32 forms) | 36 default: Nova `lg` for buttons, a token utility on inputs and triggers, or switch the style to `ui-sdk-vega` (36 px, `rounded-md`, `shadow-xs` outlines), which is a D45 amendment |
| Badges | no registry Badge for status: core's `status-badge` pattern draws a dot and a label | core's `status-badge` draws an r4 rectangle with a border | core's `status-badge` draws an r6 rectangle |
| Table head | `h-8` via a token utility | 36 px via a token utility | 44 px via a token utility |
| Tabs | registry Tabs with the list's track made transparent at the call site | registry Tabs `variant="line"` | registry Tabs with a raised active item |
| Sidebar | registry `variant="inset"` (content as a rounded panel) | registry default variant with its border | registry default variant on the page colour, border off |
| Font | Geist, a D45 amendment (D45 names Inter) | Inter, as D45 | Inter, as D45 |

### 6.2 The input boundary: a decision for the maintainer

`contrast.json` requires `--input` (the boundary of every text field, select and textarea) to reach 3:1 on every surface, so Halogen draws `#868991` (3.5:1), the darkest line on every form (defect 2). Every reference draws it far lighter:

| Reference | Input boundary | Contrast on its surface |
|---|---|---|
| Halogen today | `#868991` | 3.5:1 |
| Primer | `#d1d9e0` | 1.43:1 |
| Supabase | foreground at 14.6 % | 1.40:1 |
| Stripe | `#d4dee9` ring | 1.36:1 |
| Linear | `#e2e2e2` | 1.30:1 |
| shadcn Nova | `oklch(0.922 0 0)` | 1.26:1 |
| Filament, Catalyst | gray-950 / zinc-950 at 10 % | 1.25:1 |
| Geist | black at 8 % (hover 21 %) | 1.19:1 (hover 1.66:1) |
| Geist checkbox | `#8f8f8f` | 3.23:1 |

WCAG's Understanding 1.4.11 (w3c/wcag `understanding/21/non-text-contrast.html`, read 2026-12-12; w3.org itself answered 403, so the GitHub source was read) asks for 3:1 for the visual information "required to identify" a component, and says "Having a visual boundary indicating the hit area is only required when there is no other visual way to identify the presence of the control"; its failing example is a text input with a light border and no label. Halogen's fields always carry a visible label. Checkboxes, radios and switch tracks have no such cue: their boundary is the control.

Two options, both contrast-checked for every direction by `../tools/tokens.py`:

- **Strict (today's rule).** Text fields keep a 3:1 boundary. The directions use a neutral of about L 0.60 (3.65 to 3.94:1 in light) and keep every other line far lighter, so the forms read calmer than today but still boxed.
- **Labelled hairline.** Split the token: `--input` becomes the field's hairline (1.37 to 1.77:1, in line with the references) with no minimum, valid only because every field has a visible label and a 3:1 focus state; a new `--control-border` keeps 3:1 for checkboxes, radios, the unchecked switch track and segmented controls. `contrast.json` moves the `input` pairs to `control-border`, and the accessibility page says why.

The mockups carry a toggle between the two (section 7). My reading of the evidence favours the labelled hairline; the strict option is the safer answer to an auditor who reads 1.4.11 literally. Either way the decision lands before the renderer work.

### 6.3 The theme API keeps working

- Token names stay shadcn's plus Halogen's (`--background`, `--card`, `--popover`, `--inset`, `--muted`, `--row-hover`, `--border`, `--border-strong`, `--input`, `--ring`, the `--primary-*` and semantic families, `--sidebar-*`, `--chart-1` to `--chart-5`, `--elevation-*`, `--radius`, `--font-*`, the density tokens). Additions proposed by all three directions: `--tertiary-foreground` (placeholders, IDs, meta at 4.5:1 or more), and with the hairline option `--control-border`.
- `Panel::colors(Colors::new().primary(..))` derives `--primary`, `--primary-foreground`, `--primary-hover`, `--primary-subtle`, `--primary-text`, `--ring` and `--chart-1` (`rust/halogen/src/branding/palette.rs`). Its `LIGHT` and `DARK` constants hardcode today's default surfaces (`#f8f9fb`, `#f2f4f6`, white; `#0d0e11` to `#1c1e21`) and starting lightnesses, so a redesign that changes the surfaces updates them, and Go's port, in the same change. A port of that derivation (`../tools/brand.py`, which reproduces today's `--ring #141a94` and `--chart-1 #3e5ed8` from `#3654d5`) gives The Forge's `#1447e6` the same shades on all three directions' surfaces:

| Mode | `--primary` | `--primary-foreground` | `--primary-hover` | `--primary-subtle` | `--primary-text` | `--ring` | `--chart-1` |
|---|---|---|---|---|---|---|---|
| Light | `#1447e6` | `#ffffff` | `#0834d4` | `#ebf2ff` | `#2655d3` | `#032096` | `#3261d8` |
| Dark | `#245cfb` | `#ffffff` | `#174bea` | `#1a263f` | `#94b6ff` | `#96b8ff` | `#5d8cf9` |

- The docs say primary marks "the main action, links, selection, focus rings, active navigation and the first chart series" (`docs/rust/panels/colors.md`). Graphite draws the active navigation item without the primary (Ledger and Workbench colour its text with `--primary-text`); if Graphite wins, that page is reworded, and the API does not move.
- `Panel::font`, `mono_font`, `serif_font`, `--radius` and `Panel::density` keep their meaning in every direction; each direction lists its compact overrides.

### 6.4 Type, Vietnamese and the dong sign

- Inter (Fontsource 5.3.0 in the repo, `latin`, `latin-ext` and `vietnamese` subsets) covers every Vietnamese letter and ₫. Geist 5.3.1 covers every letter but not ₫ (U+20AB), so a Geist direction lists Inter right after it (`"Geist Variable", "Inter Variable", system-ui, sans-serif`): the browser takes ₫ from Inter, and only fetches the Inter subset whose `unicode-range` holds it when the glyph appears.
- At the same size Geist runs about 5 % narrower than Inter (a Vietnamese sample: 686 px for Inter 13 px, 651 for Geist 13; 738 and 701 at 14), so Geist 14 sets about as tight as Inter 13.3 (`../tools/textwidth.mjs`).
- Stacked marks over capitals rise above tight line boxes. From the fonts' `hhea` metrics with half leading: Inter's "Ấ" ink rises 0.4 px above a 14/20 line box, 0.6 px above 13/18 and 0.9 px above 12/16; Geist's "Ẵ" fits 14/20 and 13/20 but not 13/18 or 12/16. A truncated single-line cell with `overflow: hidden` cuts that ink. Truncate with `overflow-x: clip` (which leaves the y axis visible) or give such cells at least 13/20 and 14/20.

### 6.5 Layout, density and pointers

- Container-first (D45): every region responds to its own width; window breakpoints only move the shell. Every direction keeps the priority-plus toolbar, filters behind triggers with chips, the selection bar replacing the toolbar, cards for rows on a phone, and 44 px hit areas on a coarse pointer whatever the density.
- Each direction gives a `Density::Compact` override set; the mockups show the default (comfortable).

## 7. Shared brief for the three mockups

Each direction is built as its own interactive HTML mockup by a different builder. This section is common to all three; sections 8 to 10 say only what differs. A builder reads section 7 and their direction, and nothing else.

### 7.1 What to build

- One HTML mockup per direction, static data, no backend. Plain HTML, CSS and a little JavaScript; any build step is the builder's choice. Tokens as CSS custom properties with the exact names of the direction's token table, OKLCH values as given (the hex beside each is for reference).
- Screens, all reachable from the mockup's own sidebar and links:
  1. **Posts list**, with three states: default; the Filters popover open with Stage = In review applied (one active chip); three rows selected (the selection bar).
  2. **Post edit** ("Edit Rust 1.92 in practice"), clean, and dirty after any field changes (the save bar's dirty state).
  3. **Post view** (Rust 1.92 in practice).
  4. **Dashboard**.
  5. **Publish modal** opened from the Publish row action of row 1, and the **delete confirmation** opened from the row's "..." menu, Delete.
  6. **Toast** "Post published" after Publish, with Undo and View; and "Copied to the clipboard" after copying the slug on the View page.
  7. **Command palette** on ⌘K / Ctrl K, with the query "rust" typed in a second state.
  8. **Login**.
- Viewports: 1440x900 is the reference. The shell and the posts list also work at 1024 and at 390 (sidebar as a sheet behind a menu button; table rows as cards; header actions folded into the primary action and "..."). Other pages need only not break at 1024.
- A small mockup control fixed at the bottom-left, outside the design and plainly not part of it (system font, 11 px, grey), with three toggles:
  - **Theme:** Light / Dark (also follows `prefers-color-scheme` on load).
  - **Brand:** Default / The Forge, which swaps the seven primary tokens for the table in section 6.3.
  - **Control borders:** Strict 3:1 / Labelled hairline (section 6.2). It sets `--input`, the boundary of text fields, selects, textareas and the rich editor, to the value of the token table's `--input` row (strict) or its `--input-hairline` row. A second token, `--control-border`, always holds the `--input` row's value and never changes: checkboxes, radios, the unchecked switch track and the chosen item of a segmented control use it. `--input-hairline` itself stays defined in both modes, since secondary buttons draw their ring with it.
- Keyboard: Tab order and a visible focus style on every control; Esc closes overlays; ↑ ↓ ↵ work in the palette.
- Reduced motion: every transition and animation goes to 0 under `prefers-reduced-motion: reduce`.

### 7.2 Shared tokens

Semantic colours are the same in all three directions (their neutrals, primary and surfaces differ). All pairs pass `contrast.json` on each direction's surfaces (`../tools/tokens.py`).

| Token | Light | Dark |
|---|---|---|
| `--success` | `0.52 0.13 152` #137d41 | `0.68 0.15 152` #3eb268 |
| `--success-foreground` | `0.99 0 0` #fcfcfc | `0.17 0.03 152` #051309 |
| `--success-hover` | `0.47 0.12 152` #0a6d37 | `0.73 0.15 152` #50c277 |
| `--success-subtle` | `0.965 0.03 152` #e5faea | `0.27 0.045 152` #142d1b |
| `--success-text` | `0.47 0.12 152` #0a6d37 | `0.78 0.14 152` #6ad18a |
| `--warning` | `0.8 0.15 78` #f2b036 | `0.8 0.15 78` #f2b036 |
| `--warning-foreground` | `0.29 0.06 60` #412307 | `0.22 0.05 60` #2b1401 |
| `--warning-hover` | `0.75 0.15 72` #e79c27 | `0.85 0.14 82` #fbc456 |
| `--warning-subtle` | `0.97 0.04 85` #fff4d7 | `0.28 0.05 70` #382409 |
| `--warning-text` | `0.5 0.12 58` #944e00 | `0.83 0.13 80` #f3bd5c |
| `--info` | `0.53 0.13 240` #0073af | `0.68 0.13 240` #3ca2e0 |
| `--info-foreground` | `0.99 0 0` #fcfcfc | `0.17 0.03 240` #03111b |
| `--info-hover` | `0.48 0.13 240` #00649e | `0.73 0.12 240` #58b1eb |
| `--info-subtle` | `0.965 0.02 240` #e8f6ff | `0.27 0.045 240` #0f293a |
| `--info-text` | `0.48 0.13 240` #00649e | `0.78 0.11 240` #71c1f7 |
| `--danger` | `0.55 0.2 27` #cc2827 | `0.66 0.19 25` #f05653 |
| `--danger-foreground` | `0.99 0 0` #fcfcfc | `0.17 0.03 25` #1b0a09 |
| `--danger-hover` | `0.5 0.19 27` #b7191c | `0.71 0.17 25` #fa706a |
| `--danger-subtle` | `0.965 0.02 20` #ffeeee | `0.28 0.06 25` #421c19 |
| `--danger-text` | `0.5 0.19 27` #b7191c | `0.76 0.14 25` #fe8b83 |
| `--destructive` | `0.5 0.19 27` #b7191c | `0.76 0.14 25` #fe8b83 |

Stage and status colours: Pitch and Draft gray, In review warning, Ready success, Published info. Comment statuses: Pending warning, Approved success, Spam danger. A status is never shown by colour alone: its label is always there.

Field widths (principle 9), the same in every direction, as a share of the font's em so they scale with the type: integers with a suffix (Reading time, "min") 8rem; money (Fee) 13rem; a date 11rem; a time 7.5rem; a short select (Category, Subcategory, Section) 16rem or the column, whichever is smaller; everything else spans its grid column. A label never wraps above a fixed-width field it doesn't fit; the field's column still holds 14rem (D45).

### 7.3 Fonts and icons

- Inter: `@fontsource-variable/inter` 5.x, file `opsz.css` (family `'Inter Variable'`, axes `wght` and `opsz`), SIL OFL 1.1, https://github.com/rsms/inter. From a CDN in a mockup: `https://cdn.jsdelivr.net/npm/@fontsource-variable/inter@5/opsz.css`.
- Geist and Geist Mono: `@fontsource-variable/geist` and `@fontsource-variable/geist-mono` 5.x (families `'Geist Variable'`, `'Geist Mono Variable'`), SIL OFL 1.1, https://github.com/vercel/geist-font. CDN: `https://cdn.jsdelivr.net/npm/@fontsource-variable/geist@5/index.css`, `.../geist-mono@5/index.css`.
- JetBrains Mono: `@fontsource-variable/jetbrains-mono` 5.x (family `'JetBrains Mono Variable'`), SIL OFL 1.1. CDN: `https://cdn.jsdelivr.net/npm/@fontsource-variable/jetbrains-mono@5/index.css`.
- Icons: lucide (the registry's `iconLibrary`), ISC licence, `https://unpkg.com/lucide-static` SVGs or the `lucide` package. Stroke width and size per direction. No other icon set and no emoji.
- Numbers: `font-variant-numeric: tabular-nums` on every table number, date, ID, stat and pagination count.

### 7.4 Content (The Forge)

Every direction draws the same data, so the comparison is about style. Taken from the baselines and `rust/examples/demo/src/admin/mod.rs`.

**Shell.** Brand: The Forge (an anvil mark; draw it as a simple monochrome glyph in the default brand and in `#1447e6` in The Forge brand). Tenant (publication) switcher: "The Forge", with "The Anvil" in its menu. The brand and the tenant share one row (defect 8). Navigation, in order:
- Dashboard, Activity (top level).
- Newsroom (collapsible, open): Posts (child: Categories), New post, Comments (count 40), Media.
- Events (collapsible, open): Meetups, Venues, Calendar (count 1).
- Audience (collapsible, open): Overview, Subscribers, Issues.
- Administration (collapsed): Staff, Tags, Redirects, Analytics (external link).
User: Minh Nguyen, editor, initials "MN". User menu: Profile, Style guide, Contributor portal, Theme (Light / Dark / System), Log out. Notifications: a bell with an unread dot. Search: "Search" with the ⌘K / Ctrl K hint.

**Posts list.** Title "Posts". Header actions: New post (primary); Import and Sync partner feed (secondary, or in "..."). Header widget: "Published per week", 12 weeks: 3, 5, 4, 6, 2, 7, 5, 4, 6, 8, 5, 6. Tabs: All (60), Needs review (0), Scheduled (0). Search placeholder "Search text, author, slug or ID". Toolbar: Filters, column visibility, Export. Columns: select, Title (excerpt under it), ID, Slug (mono), Stage, Author, Category, then the "Publishing" column group: Published (yes/no), Published at, Expires on, Fee, Comments, Cover (thumbnail), Created. Visible row action Publish, plus "..." with View, Edit, Duplicate, Delete. Pagination: 60 results, 10 per page, 6 pages. Selection: "3 selected" with Publish, Move to category, Delete. Rows (title / excerpt / ID / slug / stage / author / category):

1. The case for zero-downtime deploys / Why The Forge thinks zero-downtime deploys deserve your attention / 58 / the-case-for-zero-downtime-deploys / Draft / Bao Le / Opinion
2. The case for Laravel for Rust / Why The Forge thinks Laravel for Rust deserves your attention / 50 / the-case-for-laravel-for-rust / Draft / Bao Le / News
3. WebAssembly components: what changed / The differences that matter in WebAssembly components / 42 / webassembly-components-what-changed / Draft / Bao Le / Tutorials
4. Lessons from a year of zero-downtime deploys / Twelve months of zero-downtime deploys in production / 34 / lessons-from-a-year-of-zero-downtime-deploys / Draft / Bao Le / Opinion
5. Lessons from a year of Laravel for Rust / Twelve months of Laravel for Rust in production / 26 / lessons-from-a-year-of-laravel-for-rust / Draft / Bao Le / News
6. A field guide to WebAssembly components / Everything a working team needs to know about WebAssembly components / 18 / a-field-guide-to-webassembly-components / Draft / Bao Le / Tutorials
7. Zero-downtime deploys in practice / What changes when zero-downtime deploys meets a real codebase / 10 / zero-downtime-deploys-in-practice / Draft / Bao Le / Opinion
8. Laravel for Rust in practice / What changes when Laravel for Rust meets a real codebase / 2 / laravel-for-rust-in-practice / Draft / Bao Le / News
9. The case for supply-chain security / Why The Forge thinks supply-chain security deserves your attention / 55 / the-case-for-supply-chain-security / In review / Minh Nguyen / News
10. Query planning: what changed / The differences that matter in query planning / 47 / query-planning-what-changed / In review / Minh Nguyen / Tutorials

Publishing columns for every row: Published No; Published at empty, Expires on the muted word "Never" (no dash placeholders); Fee "No fee" or, for rows 2 and 9, 1.500.000 ₫; Comments 0 to 5; Cover a 16:9 thumbnail; Created Dec 1 to Dec 11, 2026.

**Post edit.** Breadcrumbs Posts / Rust 1.92 in practice / Edit. Title "Edit Rust 1.92 in practice". Record navigation: View, Edit, Comments (5), Tags, SEO preview. Header actions: Preview, View, Discussion (3), and "..." with Change author, Duplicate, Delete. Note: "Renamed posts keep their old /posts/ links."
- Section Content: Author (read only: An Pham), Title* ("Rust 1.92 in practice"), Stage (toggle buttons: Pitch, Draft, In review, Ready; Ready chosen), Tags (Rust; can create), Category (News) and Subcategory (Releases), Reviewer (Minh Nguyen, editor@example.com), Excerpt* (textarea, 68 / 500, help "The teaser under the headline, which a post needs before it's ready."), Content (rich editor, toolbar: bold, italic, link, bullet list, numbered list, code, undo, redo; body "What changes when Rust 1.92 meets a real codebase, and what doesn't." then a heading "Where to start" and a paragraph), Cover (rust-release.jpg, Replace, help "Up to 2048 KB. An aspect ratio of 16:9. At least 640 px wide."), Licensed cover (checkbox, "The magazine holds the rights to this cover."), Reading time (4, suffix "min"), Fee (prefix ₫, help "What the magazine pays a freelance writer."), Created (read only, Dec 4, 2026, 09:12), Words (27, read only).
- Section Publishing, an aside ("When and to whom readers see the post.", action "Publish now"): Published (switch, on), Published at (date Dec 12, 2026 and time 08:00, "GMT+7"), Expires on (empty date, help "The last day the post is shown."), Visibility (Public "Anyone on the website.", Members "Readers who are signed in.", Private "Only the staff."; Public chosen), Comments (Yes / No; Yes), Featured (checkbox, "Pin the post to the top of the home page.").
- Section Search engines, an aside, collapsed: SEO title, Slug, Canonical URL.
- Actions: Save changes, Cancel; the dirty state.

**Post view.** Same header and record navigation. Entries: Author An Pham, Stage Ready, Tags rust, Published Yes, Visibility Public, Excerpt, Article (the body above), Cover image, SEO title "Rust 1.92 in practice | The Forge", Slug `rust-192-in-practice` with a copy button, Canonical URL "Written here", Fee "No fee"; Publishing: Published at Dec 12, 2026, 08:00, Expires on Never, Reading time 4 min; Record: Created Dec 4, 2026, Updated Dec 11, 2026, Words 27; Comments: five entries such as "Great write-up. We hit the same issue last month and ended up with almost the same fix." by named readers with dates; Activity: "Minh Nguyen moved the post to Ready", "An Pham edited the excerpt", "Bao Le created the post", with times, and "View in the activity log".

**Dashboard.** Filters: Days from / to (Nov 12 to Dec 12, 2026), Section (Every section), applied with Apply, cleared with Reset. Stats: New subscribers 38 (+12 % vs the previous 30 days, the same 30-day series as the chart), Pending comments 40, Upcoming meetups 3, Fees this month 18.500.000 ₫, Highest fee 4.000.000 ₫ (the baseline masks the subscriber count, the fees and the dates; these values are mockup data). Charts: New subscribers per day for 30 days (values 0 to 2 on a 0 to 4 axis, summing to 38), Published posts by section (News 6, Opinion 2, Tutorials 12, the baseline donut's proportions; every direction draws it as bars, not a donut). Table widget: Pending comments, tabs Pending (40) / Approved / Spam, columns Author (name and email), Comment, Status, Received, row actions Approve and Mark as spam; five rows from the baseline: Arjun Mehta, Hoa Ngo, Grace Lim, Duc Ho (emails `arjun.mehta@example.net` and so on), comments "Bookmarked. Sending it to the whole team." and "How does this compare with what the previous release did?", received 2 to 6 hours ago. Widget: Next meetup, "WebAssembly beyond the browser", In person, When Thursday, Dec 18, 2026, 18:30, Where The Forge Loft, links "Open the map at 21.0245, 105.8532" and "See the month on the Calendar".

**Modals.** Publish "The case for zero-downtime deploys": description "Readers see "The case for zero-downtime deploys" on the website.", field Publish at (date, time, GMT+7, help "Leave it empty to publish now."), buttons Cancel, Schedule instead, Publish. Delete: "Delete The case for zero-downtime deploys?", "This post will be permanently deleted.", Cancel and Delete post.

**Toasts.** "Post published", "The case for zero-downtime deploys is live.", with Undo and View. "Copied to the clipboard".

**Command palette.** Placeholder "Type a page, an action or a record". Groups: Actions (Create post), Pages (Dashboard, Activity, Posts, New post, Comments, Media, each with its group, such as "Newsroom", at the right), Records (posts matching the query, with their ID). Key hints: ↑↓ to move, ↵ to open, esc to close.

**Login.** The Forge mark; "Log in to your account"; a note "For The Forge's staff: New colleagues set their password from the link in their invitation."; Email address, Password (with a reveal button), Remember me, Log in, Forgot password?, Sign in with GitHub.

**Vietnamese sample.** One hidden-by-default panel of the mockup control shows these strings in the direction's type styles so diacritics can be checked: "Bài viết", "Tạo bài viết", "Lưu thay đổi", "Đã xuất bản", "Người đánh giá", "Đăng nhập vào tài khoản", "Thứ Hai, 12 tháng 12", "1.500.000 ₫", "ẤẪẬỢỸ ấẫậợỹ".

## 8. Direction A: Graphite

**In one line.** Linear's calm and Vercel's restraint: a neutral two-tone shell with the content as an inset panel, Geist at 14 px, a near-black primary, status as dots, rows without lines.

**Why.** It fixes defects 1 to 7 mostly by taking things away. Colour leaves everything but meaning (Linear's accent in under ten places, Vercel's black primary, 3.1 and 3.2). The content panel becomes the one container instead of a card per section (Linear's layer model, Catalyst's inset panel, the registry's own `inset` sidebar). The table loses its header band and its row lines (Geist's table, Linear's lists). It is the most neutral default of the three, so a host's brand lands on the primary button, the selection and the focus ring and nowhere else. Geist at 14 px sets about as tight as Inter at 13.3 (6.4), between Linear's density and Vercel's.

**Drawn from.** Linear: the darker canvas with an inset content panel, muted inactive navigation, inset hover fills that appear at once and fade out, the properties column on record pages, pill tabs without a track, header actions as icon buttons with an overflow. Vercel and Geist: the type and its tracking, the black primary, two background levels, r6 controls and larger radii for floating layers, 36 px menu and palette rows, the modal with a grey footer over a pale backdrop, the bottom-right toast, the empty-state rules, the status dot. Not taken: Linear's lists without a header row, its status glyphs and Berkeley Mono; Geist's pills.

### 8.1 Tokens

**Fonts.** `--font-sans: "Geist Variable", "Inter Variable", system-ui, sans-serif` (Inter supplies ₫, section 6.4). `--font-mono: "Geist Mono Variable", "JetBrains Mono Variable", ui-monospace, monospace`. Both Geist families are SIL OFL 1.1 (https://github.com/vercel/geist-font), loaded from Fontsource (section 7.3).

**Type scale.** Weights 400, 450, 500, 600 (Geist's `wght` axis is continuous).

| Role | Size / line | Weight | Tracking | Where |
|---|---|---|---|---|
| xs | 12/16 | 500 | 0 | table header labels, group labels, counts, chips, kbd (mono) |
| small | 13/20 | 450 | 0 | nav items, buttons, tabs, menus, breadcrumbs, help, secondary lines |
| body | 14/20 | 400 | 0 | table cells, inputs, values, dialog text, palette items |
| label | 13/20 | 500 | 0 | form labels |
| prose | 15/24 | 400 | 0 | excerpt and article on the View page |
| section title | 16/24 | 600 | -0.32 px | section headings, dialog titles, meetup title |
| header h1 | 14/20 | 600 | 0 | the current page in the header bar (lists, dashboard) |
| page title | 24/32 | 600 | -0.96 px | record pages ("Edit Rust 1.92 in practice") |
| stat | 28/36 | 600 | -1.12 px | dashboard values, tabular |
| mono | 13/20 | 400 | 0 | slugs, IDs (Geist Mono) |

13 px text always sits on a 20 px line, never 18, so stacked Vietnamese marks clear the line box (6.4).

**Colour.** Neutrals at hue 270 with chroma 0.003, primary near-black; the ring is a deep blue, since the registry draws it at 50 % and `contrast.json` still asks 3:1 of it at that opacity. All `contrast.json` pairs pass in both modes, with either input option.

| Token | Light | Dark |
|---|---|---|
| `--sidebar` | `0.962 0.003 270` #f1f2f4 | `0.155 0.003 270` #0c0c0d |
| `--background` | `0.995 0.001 270` #fdfdfe | `0.19 0.003 270` #131415 |
| `--card` | `0.995 0.001 270` #fdfdfe | `0.19 0.003 270` #131415 |
| `--popover` | `1 0 0` #ffffff | `0.235 0.003 270` #1d1e20 |
| `--inset` | `0.98 0.003 270` #f7f8fa | `0.21 0.003 270` #18181a |
| `--muted` | `0.968 0.003 270` #f3f4f6 | `0.245 0.003 270` #202022 |
| `--row-hover` | `0.956 0.003 270` #eff0f2 | `0.235 0.003 270` #1d1e20 |
| `--border` | `0.915 0.003 270` #e2e3e5 | `0.275 0.004 270` #27282a |
| `--border-strong` | `0.6 0.003 270` #7f8082 | `0.58 0.003 270` #797a7c |
| `--input` | `0.6 0.003 270` #7f8082 | `0.6 0.003 270` #7f8082 |
| `--input-hairline` | `0.875 0.003 270` #d5d6d8 | `0.33 0.004 270` #343537 |
| `--foreground` | `0.21 0.004 270` #17181a | `0.95 0.002 270` #eeeef0 |
| `--muted-foreground` | `0.5 0.006 270` #626367 | `0.72 0.004 270` #a3a4a7 |
| `--tertiary-foreground` | `0.53 0.005 270` #6a6c6f | `0.64 0.004 270` #8b8c8f |
| `--primary` | `0.24 0.005 270` #1e1f22 | `0.94 0.002 270` #eaebec |
| `--primary-foreground` | `0.985 0.001 270` #fafafb | `0.19 0.003 270` #131415 |
| `--primary-hover` | `0.33 0.005 270` #343538 | `0.86 0.003 270` #d0d1d3 |
| `--primary-subtle` | `0.945 0.006 270` #ebedf1 | `0.27 0.008 270` #25262a |
| `--primary-text` | `0.24 0.005 270` #1e1f22 | `0.94 0.002 270` #eaebec |
| `--ring` | `0.3 0.17 262` #001c81 | `0.86 0.09 262` #b1d2ff |
| `--secondary` | `0.955 0.003 270` #eff0f2 | `0.245 0.003 270` #202022 |
| `--secondary-foreground` | `0.21 0.004 270` #17181a | `0.95 0.002 270` #eeeef0 |
| `--accent` | `0.955 0.003 270` #eff0f2 | `0.26 0.003 270` #232425 |
| `--accent-foreground` | `0.21 0.004 270` #17181a | `0.95 0.002 270` #eeeef0 |
| `--inverse` | `0.21 0.004 270` #17181a | `0.95 0.002 270` #eeeef0 |
| `--inverse-foreground` | `0.985 0.001 270` #fafafb | `0.19 0.003 270` #131415 |
| `--sidebar-foreground` | `0.4 0.005 270` #46484a | `0.76 0.004 270` #b0b1b4 |
| `--sidebar-muted` | `0.5 0.005 270` #626366 | `0.64 0.004 270` #8b8c8f |
| `--sidebar-accent` | `0.925 0.003 270` #e5e6e8 | `0.235 0.003 270` #1d1e20 |
| `--sidebar-accent-foreground` | `0.21 0.004 270` #17181a | `0.97 0.002 270` #f4f5f6 |
| `--sidebar-primary` | `0.24 0.005 270` #1e1f22 | `0.94 0.002 270` #eaebec |
| `--sidebar-primary-foreground` | `0.985 0.001 270` #fafafb | `0.19 0.003 270` #131415 |
| `--gray` | `0.5 0.006 270` #626367 | `0.7 0.006 270` #9d9ea2 |
| `--gray-foreground` | `0.99 0 270` #fcfcfc | `0.17 0.003 270` #0f0f11 |
| `--gray-hover` | `0.45 0.006 270` #545559 | `0.76 0.006 270` #afb1b5 |
| `--gray-subtle` | `0.955 0.003 270` #eff0f2 | `0.26 0.003 270` #232425 |
| `--gray-text` | `0.45 0.006 270` #545559 | `0.76 0.006 270` #afb1b5 |
| `--chart-1` | `0.55 0.2 262` #2867e4 | `0.7 0.15 262` #6a9cfb |
| `--chart-2` | `0.6 0.11 190` #00958f | `0.72 0.11 190` #39bab4 |
| `--chart-3` | `0.66 0.15 60` #d37812 | `0.76 0.14 65` #ed9d44 |
| `--chart-4` | `0.58 0.19 330` #b545ae | `0.7 0.16 330` #d476cd |
| `--chart-5` | `0.6 0.006 270` #7f8084 | `0.62 0.006 270` #85868a |

Contrast ratios (x:1), checked with `../tools/tokens.py`:

- Light: no `contrast.json` failure; fg/bg 17.47, muted/bg 5.92, tertiary/bg 5.21, tertiary/sidebar 4.73, sidebar-fg/sidebar 8.25, border/bg 1.27, input/bg 3.89, hairline/bg 1.44, hairline/card 1.44, bg/sidebar 1.1, card/bg 1.0, primary-fg/primary 15.76, primary/bg 16.22.
- Dark: no `contrast.json` failure; fg/bg 15.96, muted/bg 7.44, tertiary/bg 5.49, tertiary/sidebar 5.81, sidebar-fg/sidebar 9.1, border/bg 1.25, input/bg 4.68, hairline/bg 1.51, hairline/card 1.51, bg/sidebar 1.06, card/bg 1.0, primary-fg/primary 15.49, primary/bg 15.49.

**Radius.** `--radius: 0.375rem` (6 px) for buttons, inputs, nav items, menu rows and tabs. Chips and checkboxes `rounded-sm` (3.6 px). The content panel is the registry inset variant's `rounded-xl` (8.4 px). Menus, popovers, dialogs, the palette and toasts `rounded-2xl` (10.8 px).

**Borders.** 1 px `--border` for every hairline: the content panel's ring, the header bar's bottom edge, the table header's bottom edge, section separators, the save bar's top edge. Table rows have no lines.

**Shadows.**

| Token | Light | Dark | Used on |
|---|---|---|---|
| `--elevation-xs` | `0 1px 2px oklch(0 0 0 / .04)` | `none` | content panel, raised segment |
| `--elevation-md` | `0 0 0 1px var(--border), 0 1px 1px oklch(0 0 0 / .02), 0 4px 8px -4px oklch(0 0 0 / .04), 0 16px 24px -8px oklch(0 0 0 / .06)` | `0 0 0 1px oklch(1 0 0 / .08), 0 8px 24px oklch(0 0 0 / .5)` | menus, popovers, select lists |
| `--elevation-lg` | `0 0 0 1px var(--border), 0 1px 1px oklch(0 0 0 / .02), 0 8px 16px -4px oklch(0 0 0 / .04), 0 24px 32px -8px oklch(0 0 0 / .06)` | `0 0 0 1px oklch(1 0 0 / .1), 0 16px 48px oklch(0 0 0 / .6)` | dialogs, palette, toasts, sheets |
| backdrop | `oklch(0.962 0.003 270 / .7)` | `oklch(0 0 0 / .6)` | under dialogs and the palette |

The light values follow Geist's materials (3.2); none passes 6 % black.

**Controls.** `--control-h: 2rem` (32 px: forms, dialogs, login); `--control-h-sm: 1.75rem` (28 px: header bar, view bar, pagination, row actions); 24 px for chips and in-chip buttons; `--control-h-lg: 2.25rem` (36 px: menu and palette rows). `--row-h: 2.5rem` (40 px, 48 px with a description line). `--nav-item-h: 1.75rem` (28 px). Header bar 52 px, view bar 44 px.

- Buttons: 13/20 w500, padding 0 10 px (28) or 0 12 px (32), icon gap 6 px, icons 14 px (28) or 16 px (32).
  - Primary: `--primary` fill, `--primary-foreground` text, hover `--primary-hover`.
  - Secondary: `--background` fill, a 1 px `--input-hairline` ring plus `0 1px 1px oklch(0 0 0 / .04)`, hover `--muted`.
  - Ghost: no fill, `--muted-foreground` text, hover `--muted` fill and `--foreground` text.
  - Danger: `--danger` fill, `--danger-foreground` text, only in a destructive confirmation; in menus a destructive item is `--destructive` text on the normal row.
- Text field: 32 px, padding 0 10 px, 14/20, `--background` fill, 1 px `--input` boundary, placeholder `--tertiary-foreground`. Hover: the boundary mixes 20 % toward `--foreground`, in either input mode. Focus: boundary `--ring` with the registry's 3 px `--ring` at 50 %. Invalid: boundary `--danger`, message below. Disabled: `--inset` fill and `--muted-foreground` text at full opacity. A read-only value is drawn as text, not as a field.
- Prefix and suffix ("₫", "min"): 13 px `--tertiary-foreground` text inside the field, no boxed add-on.
- Checkbox 16 px, r 3.6 px, 1 px `--control-border`; checked `--primary` fill with a `--primary-foreground` tick. Radio 16 px. Switch 32x18, off track `--control-border` at 80 %, on `--primary`, 16 px knob `--background`.
- Segmented control (toggle buttons): a `--muted` track, r6, 2 px padding, 32 px tall; items 28 px, 13/20 w500, `--muted-foreground`; the chosen item `--background` with `--elevation-xs` and a 1 px `--control-border` ring (the 3:1 state cue, section 6.2), text `--foreground`. Always horizontal; wraps onto a second row in a narrow container.

**Spacing.** 4 px grid. Content padding 16 px inside the panel at every width. Section gap 32. Field gaps 20 vertical, 16 horizontal. Label to control 6. Control to help 6.

**Motion.** `--duration-fast: 100ms` (colour, opacity), `--duration-base: 150ms` (hover fade-out, popovers), `--duration-slow: 200ms` (dialogs, palette, toasts); `--ease-out: cubic-bezier(0.2, 0, 0, 1)`. Hover fills appear at once and fade out over 150 ms (`transition-duration: 0s` on `:hover`, Linear's `highlightFadeIn: 0s`). Everything 0 under reduced motion.

**Icons.** lucide, stroke 1.75: 16 px in navigation, menus, the palette and 32 px buttons; 14 px in 28 px controls and inline meta. Icons are `--muted-foreground` (`--sidebar-muted` in the sidebar), `--foreground` when active.

**Compact density.** Controls 28 / 24, rows 36 (44 with a description), nav items 26, header bar 44, view bar 40, content padding 12, field gap 16.

### 8.2 Shell

At 1440x900:

- **Canvas.** `--sidebar` fills the viewport.
- **Sidebar.** 240 px (`--sidebar-width-open: 15rem`), no border, items inset 8 px from its edges.
  - Top row, 44 px: the tenant switcher, a 32 px ghost button holding a 20 px mark tile (r 4.8 px, `--foreground` fill with the mark in `--background`; The Forge brand draws the mark in its blue), "The Forge" 14/20 w600 and a 14 px chevrons-up-down in `--tertiary-foreground`. At its right, a 28 px ghost bell; unread shows a 6 px `--primary` dot on the bell.
  - Search trigger below it, 28 px, full width: `--background` fill, `--border` ring, r6, a 14 px search icon and "Search" in 13 px `--tertiary-foreground`, a "⌘K" kbd at the right (18 px tall, Geist Mono 11/16, r 3.6 px, `--muted` fill, `--muted-foreground` text).
  - 16 px below, the navigation. Items 28 px, r6, padding 0 8 px, gap 8: a 16 px icon in `--sidebar-muted`, the label 13/20 w450 in `--sidebar-foreground`, a count at the right in 12 px tabular `--tertiary-foreground` (Comments 40, Calendar 1), plain text with no badge. Hover: `--sidebar-accent` at 60 %. Active: `--sidebar-accent` fill, label `--sidebar-accent-foreground` w500, icon `--foreground`.
  - Groups: 16 px above each, a 28 px label row, 12/16 w500 `--sidebar-muted`, sentence case, a 12 px chevron at the right shown on hover and turned down when open. Every item has an icon, inside groups too (Posts newspaper, New post file-plus, Comments message-square, Media image, Meetups users, Venues map-pin, Calendar calendar, Overview chart-line, Subscribers mail, Issues book-open, Staff id-card, Tags tag, Redirects corner-up-right, Analytics chart-column with a 12 px arrow-up-right after the label). Categories, a child of Posts, has no icon and its label lines up with its parent's label.
  - Bottom row, 40 px: a 24 px avatar (initials "MN" 11 px w500 on `--muted`), "Minh Nguyen" 13 w500, a chevrons-up-down; the user menu opens upward.
- **Content panel.** From x 240 to 1432, y 8 to 892, the registry inset variant: `rounded-xl`, `--background` fill, `0 0 0 1px var(--border), var(--elevation-xs)`. It scrolls on its own; its header bar is sticky.
- **Header bar.** 52 px, padding 0 16 px, 1 px `--border` below. Left: the breadcrumb, ancestors 13/20 `--muted-foreground` separated by "/" in `--tertiary-foreground`. On list pages and the dashboard the last crumb is the page's h1 (14/20 w600 `--foreground`); on record pages the record's title block below is the h1. Right: page actions, 28 px, gap 8.
- **At 390.** The canvas and inset go: the panel fills the screen with no radius; the sidebar opens as a 300 px sheet from a menu button at the header bar's left; page actions fold into the primary action (icon only) and "...".

### 8.3 Posts list

- **Header bar.** "Posts" as h1 after "Newsroom /". Right: a 28 px ghost "..." (tooltip "More actions") holding Import and Sync partner feed; "New post" primary 28 with a 14 px plus.
- **Widget band.** Under the header bar, padding 16, 1 px `--border` below. Left: "Published per week" 13/20 w500 `--muted-foreground`, then "6" 24/32 w600 tabular and "this week" 13 `--tertiary-foreground`. Right: 12 bars in 320x64, each 16 px wide with 8 px gaps and a 2 px top radius, `--chart-5` with this week's bar in `--chart-1`; "12 weeks ago" and "This week" 12 px `--tertiary-foreground` under the ends; hovering a bar shows an `--inverse` tooltip (12/16, r6) "Week of Dec 8: 6 posts".
- **View bar.** 44 px, padding 0 16 px, no line.
  - Left, the tabs: All 60, Needs review 0, Scheduled 0. Each 28 px, padding 0 10 px, r6, 13/20 w500; active `--muted` fill and `--foreground`; inactive `--muted-foreground`, hover `--muted` at 60 %; the count 12 px tabular `--tertiary-foreground`, 6 px after the label.
  - Right: a search field 28x240 (320 when focused) with a 14 px search icon and the placeholder; "Filter" ghost 28 with a 14 px funnel (with a filter applied it reads "Filter · 1", the count as tabular text); "Display" ghost 28 with sliders-horizontal, opening column visibility and density; "..." with Export.
- **Filters open.** A popover under "Filter": 320 px, `rounded-2xl`, `--elevation-md`, padding 12; each filter a 13 px w500 label over a 32 px control (Stage multi-select, Author, Category, Published); footer "Reset" ghost and "Apply" primary, 28 px.
- **Active filter row.** With Stage = In review applied, a 36 px row under the view bar, padding 0 16 px: one joined chip, 24 px, r6, 1 px `--border`, segments "Stage" (12 w500 `--foreground`) | "is" (`--tertiary-foreground`) | a 6 px `--warning` dot and "In review" | a 24 px "x" button. Then "Clear" ghost 24, 12 px.
- **Table.** Full width of the panel, no card. The first and last cells pad 16 px, the checkbox column is 40 px.
  - Group row, 24 px: "Publishing" 12 w500 `--tertiary-foreground` over its seven columns, with a 1 px `--border` under the label spanning only that group.
  - Header row, 32 px: labels 12/16 w500 `--muted-foreground`, sentence case, no fill, 1 px `--border` below. A sortable column shows a 12 px chevrons-up-down in `--tertiary-foreground` on hover; the sorted column's label turns `--foreground` with a 12 px arrow.
  - Body rows 48 px (title plus excerpt), no lines. Hover: a `--row-hover` fill drawn 8 px in from the panel edges with r6 at its ends. Selected: the same shape in `--primary-subtle`. Keyboard focus: a 1 px inset `--ring`.
  - Cells: checkbox (always shown). Title: 14/20 w500 `--foreground` over the excerpt 13/20 `--muted-foreground`, truncated at 420 px with `overflow-x: clip`. ID: Geist Mono 13 `--tertiary-foreground`, right-aligned, 56 px. Slug: Geist Mono 13 `--muted-foreground`, truncated at 240. Stage: an 8 px dot in the status colour (Draft `--gray`, In review `--warning`, Ready `--success`, Published `--info`), 6 px gap, the label 13/20 `--foreground`. Author: 20 px avatar with initials (10 px w500 on `--muted`) and the name in 14. Category 14. Published "Yes" 14 or "No" 13 `--muted-foreground`. Dates 13 tabular `--muted-foreground` ("Dec 4, 2026"); Expires on "Never" in `--tertiary-foreground`. Fee right-aligned 14 tabular ("1.500.000 ₫") or "No fee" 13 `--tertiary-foreground`. Comments right-aligned 13 tabular, 0 in `--tertiary-foreground`. Cover a 32x18 thumbnail, r3, 1 px `--border` ring.
  - Row actions: a pinned last column, 112 px, with the row's background and a 1 px `--border` on its left only while the table is scrolled sideways. "Publish" ghost 28 (13 w500 `--muted-foreground`) appears on row hover or focus-within; "..." ghost 28 is always there, its icon `--tertiary-foreground`, `--foreground` on hover. On a coarse pointer both are always shown.
- **Selection state.** The view bar is replaced in place (44 px): an indeterminate checkbox, "3 selected" 13 w500, "Select all 60" and "Clear" as ghost 28 text buttons; at the right "Publish", "Move to category" and "Delete" as secondary 28 buttons, Delete in `--destructive` text.
- **Pagination.** A 44 px footer, padding 0 16 px, 1 px `--border` above. Left "1–10 of 60" 13 tabular `--muted-foreground`. Right: "10 per page" ghost select 28; ghost 28 page buttons "‹ 1 2 3 … 6 ›", the current page `--muted` fill with `--foreground` w600, the ellipsis and a disabled arrow in `--tertiary-foreground`.
- **Empty tab (Needs review).** Centred in the table area, max 360 px wide, 64 px above and below: a 20 px inbox icon in `--tertiary-foreground` with no disc behind it; "No posts need review." 14/20 w600; "Posts appear here when a writer sends them to review." 13 `--muted-foreground`; one secondary 28 "View all posts".

### 8.4 Post edit

- **Header bar.** Breadcrumb "Posts / Rust 1.92 in practice / Edit" (all crumbs plain; the title block is the h1). Right, 28 px ghost icon buttons with tooltips: Preview (eye), View (arrow-up-right), Discussion (message-square and "3" in 12 px tabular), then "..." with Change author, Duplicate, a separator and Delete in `--destructive`.
- **Record bar.** 44 px, padding 0 16 px: View, Edit (active), Comments 5, Tags, SEO preview, in the list's tab style.
- **Title block.** Padding 8 16 16: h1 "Edit Rust 1.92 in practice" 24/32 w600 -0.96 px; below it "Renamed posts keep their old /posts/ links." 13/20 `--muted-foreground`, plain text.
- **Columns.** In a container of 1000 px or more: the main column (fluid, content at most 720 px, padding 0 24 0 16) and a 320 px properties column (padding 0 16), split by a full-height 1 px `--border`. Narrower, the properties column moves under the main one after a 1 px line.
- **Main column, section Content.** Heading "Content" 16/24 w600. A two-column field grid from a 560 px container (gaps 20 / 16):
  - Author, read only: the label, then a 20 px avatar and "An Pham" in 14 `--foreground` as text.
  - Title, required: full width, 32 px. The required mark is an asterisk in `--tertiary-foreground` after the label, not red.
  - Stage: the segmented control, four items each led by its 8 px status dot; Ready chosen.
  - Tags, full width: a 32 px field holding a "Rust" chip (22 px, r 3.6 px, `--inset` fill, `--border` ring, 12/16 w500, a 12 px x) and an inline "Add a tag" input; its list shows matches and a "Create "rust-1-92"" row.
  - Category and Subcategory, 16rem each: select triggers with the value in 14 and a 14 px chevron in `--tertiary-foreground`; a 14 px clear "x" appears on hover just before the chevron, in the same place on both.
  - Reviewer: the trigger shows a 20 px avatar, "Minh Nguyen" 14 and "editor@example.com" 13 `--tertiary-foreground`.
  - Excerpt, required, full width: textarea of 4 rows (96 px), 14/20; under it the help 13 `--muted-foreground` at the left and "68 / 500" 12 tabular `--tertiary-foreground` at the right.
  - Content, full width: the editor is one box, 1 px `--input`, r6. A 36 px toolbar inside its top with 28 px ghost icon buttons (bold, italic, link, then bullet and numbered list, then code, then undo and redo; groups split by 1x16 px `--border` lines) and a 1 px `--border` under it. The body pads 12 16, 14/22, the heading "Where to start" 16/24 w600, at least 200 px tall, `--background` fill. Focus-within moves the box's boundary to `--ring`.
  - Cover, full width: a 160x90 thumbnail (r6), then "rust-release.jpg" 13 w500, "1.2 MB · 1600 × 900" 12 `--tertiary-foreground`, "Replace" secondary 28 and "Remove" ghost 28 in `--destructive`; the help below.
  - Licensed cover: a 16 px checkbox, the label 13 w500, its description 13 `--muted-foreground` under the label.
  - Reading time 8rem with "min" inside at the right; Fee 13rem with "₫" inside at the left, help below.
  - Created and Words, read only, as text: "Dec 4, 2026, 09:12" and "27", 14 tabular.
- **Properties column, sections Publishing and Search engines.** Each section opens with "Publishing" 13/20 w600 and "When and to whom readers see the post." 12/16 `--muted-foreground`, with "Publish now" as a ghost 24 button (13 w500 `--foreground`) at the right. Fields stack with labels above and 16 px gaps; sections are split by 24 px and a 1 px `--border`.
  - Published: a row with the label at the left and the switch at the right.
  - Published at: date and time on one row when they fit, otherwise stacked; "GMT+7" 12 `--tertiary-foreground` after the time.
  - Expires on: an empty date with its help.
  - Visibility: three radios, each a 13 w500 label over a 12 `--muted-foreground` description, 10 px apart; Public chosen.
  - Comments: a two-item segmented control, Yes chosen. Featured: a checkbox with its description.
  - Search engines: collapsed; its header row is the toggle, with a 14 px chevron. Open, it shows SEO title, Slug (Geist Mono in the field) and Canonical URL.
- **Save bar.** Sticky at the bottom of the panel across both columns: 52 px, padding 0 16 px, 1 px `--border` above, `--background` at 92 % with an 8 px backdrop blur (core's `sticky-action-bar`). Clean: "All changes saved" 13 `--tertiary-foreground` at the left, "Save changes" primary 32 disabled (`--muted` fill, `--tertiary-foreground` text) at the right. Dirty: a 6 px `--warning` dot and "Unsaved changes" 13 `--muted-foreground`; "Cancel" ghost 32 appears and "Save changes" enables (tooltip "⌘S").
- **Invalid state.** Clearing Title shows a `--danger` boundary and "Enter a title." 13 `--danger-text` under it with a 14 px circle-alert.

### 8.5 Post view

- **Header bar and record bar** as on the edit page, View active.
- **Title block.** h1 "Rust 1.92 in practice" 24/32 w600. A meta line 13 `--muted-foreground`: a 16 px avatar and "An Pham", the Ready dot and label, "News", "4 min read", split by 12 px gaps.
- **Main column (at most 720 px).**
  - Excerpt in prose 15/24 `--muted-foreground`.
  - The cover, 16:9, r8, 1 px `--border` ring.
  - The article in prose 15/24 `--foreground`, its heading 16/24 w600.
  - Comments: "Comments" 13 w600 and "5" in `--tertiary-foreground`; each comment a 24 px avatar, the name 13 w500 and the date 12 `--tertiary-foreground` on one line, the body 14/22 below, indented 32 px to the name; 20 px between comments; no borders, no cards.
  - Activity: rows of 28 px with an 8 px `--tertiary-foreground` dot, a 1 px `--border` line linking the dots, the event 13 `--foreground` and its time 12 `--tertiary-foreground` at the right; "View in the activity log" 13 w500 with a 14 px arrow-right.
- **Properties column (320 px).** Groups Details (Author, Stage, Tags, Published, Visibility), Publishing (Published at, Expires on, Reading time), Search engines (SEO title, Slug, Canonical URL), Record (Fee, Created, Updated, Words), each headed 12/16 w500 `--muted-foreground` and 20 px apart. Rows 32 px: the label 13 `--muted-foreground` in a 112 px column, the value 13 `--foreground`. Stage as dot and label; Tags as chips; the Slug in Geist Mono, truncated, with a 24 px copy button shown on row hover (always on a coarse pointer), which fires the "Copied to the clipboard" toast.

### 8.6 Dashboard

- **Header bar.** "Dashboard" as h1. Right: a ghost 28 button with a 14 px calendar icon reading "Nov 12 – Dec 12 · Every section"; it opens a 320 px popover with Days from, to and Section, and "Reset" ghost and "Apply" primary at 28 px.
- **Stats strip.** No cards. Five stats in a row, split by 1 px vertical `--border` lines, each padded 0 24 px (the first starts flush), with 24 px above and below and a 1 px `--border` line under the strip. Each: the label 13/20 w500 `--muted-foreground`, the value 28/36 w600 tabular, a line 12/16 under it.
  - New subscribers 38, "+12 % vs the previous 30 days" with "+12 %" in `--success-text` w500 and the rest `--tertiary-foreground`; a 96x28 sparkline at the value's right, 1.5 px `--chart-1`, no fill, a 4 px dot on the last point.
  - Pending comments 40, "Across all posts". Upcoming meetups 3, "Next on Dec 18". Fees this month 18.500.000 ₫. Highest fee 4.000.000 ₫, "Bao Le".
  - The strip wraps by its container: five in a row, then three and two below 1000 px, two per row below 640, one per row below 400.
- **Charts.** Two columns 32 px apart from a 960 px container. Each: the title 13/20 w600, a subtitle 12/16 `--muted-foreground` ("Daily, last 30 days"), and at the title row's right "Show the data", a ghost 24 text button in 12 px `--muted-foreground` that opens the data as a table. Charts are 200 px tall.
  - New subscribers: a 1.5 px `--chart-1` line, no fill, points hidden until hover, which shows a 1 px dashed `--border-strong` crosshair and an `--inverse` tooltip (12/16, r6) "Dec 4 · 2 subscribers". Four dotted 1 px `--border` gridlines, y labels at the right in 12 tabular `--tertiary-foreground`, x labels every 7 days, no axis lines.
  - Published posts by section: three horizontal bars (Tutorials 12, News 6, Opinion 2, longest first), the label 13 at the left in a 96 px column, the bar 8 px tall with r4 in `--chart-1`, the value 13 tabular `--muted-foreground` after it.
- **Bottom row.** Pending comments (two thirds) and Next meetup (one third) from a 1100 px container, stacked below that.
  - Pending comments: the title 13 w600 with the tabs Pending 40, Approved, Spam (24 px, list tab style) at the right of the same row. A table like the list's: header 32 px (Author, Comment, Status, Received), rows 48 px (the name 14 w500 over the email 13 `--muted-foreground`; the comment in 14 on one line, truncated; the status as dot and label; "2 hours ago" 13 tabular `--muted-foreground`), "Approve" and "Mark as spam" ghost 28 on row hover. Under it "View all comments" 13 w500 with an arrow-right.
  - Next meetup: the title 13 w600; "WebAssembly beyond the browser" 16/24 w600 -0.32 px; then 13 `--muted-foreground` lines with 14 px icons, "Thursday, Dec 18, 2026, 18:30" and "The Forge Loft"; "In person" as an `--info` dot and label; the two links, "Open the map at 21.0245, 105.8532" and "See the month on the Calendar", 13 w500 `--foreground` with a 14 px arrow-up-right in `--tertiary-foreground`, underlined on hover.

### 8.7 Modal and confirmation

- **Publish.** 480 px wide, placed 18vh from the top, `rounded-2xl`, `--popover`, `--elevation-lg`, over the backdrop of 8.1. It opens in 200 ms (opacity, scale 0.97 to 1, `--ease-out`) and closes in 120 ms.
  - Header, padding 20 20 0: "Publish "The case for zero-downtime deploys"" 16/24 w600 -0.32 px; the description 13/20 `--muted-foreground` 4 px under it; a 28 px ghost close at 12 px from the top right.
  - Body, padding 16 20 20: "Publish at" with an 11rem date, a 7.5rem time and "GMT+7" 12 `--tertiary-foreground`; "Leave it empty to publish now." 13 `--muted-foreground` under it.
  - Footer, 56 px, `--inset` fill, 1 px `--border` above, padding 12 20: "Cancel" ghost 32 at the left; "Schedule instead" secondary 32 and "Publish" primary 32 at the right.
- **Delete confirmation.** 400 px, the same chrome, no icon. "Delete The case for zero-downtime deploys?" and "This post will be permanently deleted." 13 `--muted-foreground`. Footer: "Cancel" ghost at the left, "Delete post" danger 32 at the right. Focus starts on Cancel.
- **At 390.** Both become bottom sheets: full width, top corners `rounded-2xl`, at most 90 % of the height.

### 8.8 Toasts

- Bottom right, 24 px from the viewport's right and bottom edges, 360 px wide, `rounded-2xl`, `--popover`, `--elevation-lg`, padding 12 14.
- "Post published": a 16 px circle-check in `--success`, top-aligned; "Post published" 13/20 w500; "The case for zero-downtime deploys is live." 13/20 `--muted-foreground`; at the right "Undo" and "View" as ghost 24 buttons, 13 w500. No close button; hover pauses it; it leaves after 5 s.
- "Copied to the clipboard": one line, a 16 px check in `--muted-foreground`, no actions, 2.5 s.
- Up to three stack with 8 px between them, newest at the bottom. Enter 200 ms (rise 8 px and fade in), leave 150 ms (fade).

### 8.9 Command palette

- ⌘K or Ctrl K. The dialog backdrop; a 640 px panel 15vh from the top, `rounded-2xl`, `--popover`, `--elevation-lg`, at most 480 px tall. Opens in 150 ms (opacity, scale 0.98 to 1).
- Input row, 52 px: a 16 px search icon in `--tertiary-foreground` at 16 px from the left, the input 15/24, the placeholder in `--tertiary-foreground`, an "esc" kbd at the right; 1 px `--border` below.
- List, padding 6: group headers 28 px, 12/16 w500 `--tertiary-foreground`, padding 0 10 px. Items 36 px, r6, padding 0 10 px, gap 10: a 16 px icon in `--muted-foreground`, the label 14 `--foreground`, the group ("Newsroom") 12 `--tertiary-foreground` at the right. The highlighted item has an `--accent` fill. Records show "#58" in Geist Mono 12 `--tertiary-foreground` before the title.
- "rust" typed: Records first, the matched letters w600 `--foreground` and the rest w400; Pages filtered below.
- Footer, 36 px, 1 px `--border` above, 12/16 `--tertiary-foreground`: kbd "↑" "↓" to move, "↵" to open, "esc" to close.

### 8.10 Login

- No canvas and no panel: the page is `--background`. One column 340 px wide, centred, its top at 22vh.
- The mark as a 28 px tile; 24 px below it "Log in to your account" 20/28 w600 -0.4 px; 8 px below, the staff note in 13/20 `--muted-foreground` as plain text.
- 24 px below, the fields 16 px apart: Email address; Password, whose label row carries "Forgot password?" at the right in 13 `--muted-foreground` (underlined on hover), with a 28 px ghost reveal button inside the field. Then "Remember me" (checkbox, 13).
- "Log in" primary 32, full width. A divider: 1 px `--border` lines either side of "or" 12 `--tertiary-foreground`, 20 px above and below. "Sign in with GitHub" secondary 32, full width, with a 16 px GitHub mark.

### 8.11 Dark mode

The canvas (L 0.155) sits under the panel (0.19, a 1.06:1 step plus the 1 px `--border` ring); popovers rise to 0.235 with an 8 % white ring. Text steps 0.95 / 0.72 / 0.64. The primary turns near-white with dark text. Selection is `--primary-subtle` (0.27). Fields have the panel's fill and an `--input` boundary, never a translucent grey fill. Chart and status colours shift lighter as the token table gives.

### 8.12 What to judge in the mockup

- Whether a list page without a large title still says where you are (the h1 sits in the header bar).
- Whether rows without lines scan across fourteen columns at 1440.
- Whether the near-black primary reads as the main action, and how The Forge's blue lands with the brand toggle.
- The ₫ in the Fee column, which comes from Inter.
- The active pill tab and the hover fills carry their state by fill alone (about 1.1:1), as Linear's and Vercel's do; if an accessibility review asks for 3:1 on the selected tab, it takes the segmented control's `--control-border` ring.

## 9. Direction B: Ledger

**In one line.** Stripe's Dashboard discipline: all-white surfaces split by hairlines, Inter with its hierarchy carried by weight, one indigo accent, underline tabs, bordered rectangular badges, two-column record and overview pages, task sheets and a dark toast.

**Why.** It is the most data-literate of the three: Stripe shows money, statuses and long property lists on white with almost no chrome, and its type hierarchy (600 for labels and buttons, 700 for headings and table headers) makes a dense page readable without boxes (3.3). It answers defect 4 by dropping cards entirely, defect 5 with a quiet bold-label header over 44 px rows with very light lines, defect 7 with Stripe's r4 bordered badge, and defect 9 with Stripe's detail page: one main column and a property column instead of three navigations. Its accent is used where Stripe uses it: the primary button, the active tab, links and the selected navigation item.

**Drawn from.** Stripe: white shell and content with a 1 px split, the navigation's accent text for the current item, the page header with the primary action first, underline tabs, filter chips with a dashed empty state, the table and its pagination, badges, the overview page's two columns and modules, the detail page's property list, FocusView as a right-hand sheet for tasks, the dark toast at the bottom, the empty-state copy rules. Filament: the global search as a dropdown under the field. Not taken: Stripe's system font stack (it renders differently per OS), the pill shape of its chips, the uppercase subheading style, 28 px form controls.

### 9.1 Tokens

**Fonts.** `--font-sans: "Inter Variable", system-ui, sans-serif` with `font-optical-sizing: auto` (`opsz.css`). `--font-mono: "JetBrains Mono Variable", ui-monospace, monospace`. Both SIL OFL 1.1.

**Type scale.** Weights 400, 500, 600, 700.

| Role | Size / line | Weight | Tracking | Where |
|---|---|---|---|---|
| xs | 12/16 | 500 | 0 | badges, chips, counts |
| table header | 12/16 | 600 | 0 | column labels |
| caption | 13/20 | 400 | 0 | help, meta, captions, pagination |
| body | 14/20 | 400 | 0 | cells, inputs, values, menus, toasts |
| strong | 14/20 | 600 | 0 | labels, buttons, tabs, links, the first column of a table |
| nav | 14/20 | 500 | 0 | sidebar items (600 when current) |
| heading | 16/24 | 700 | -0.01em | module and section headings |
| sheet title | 20/28 | 700 | -0.015em | sheet and dialog titles |
| page title | 28/36 | 700 | -0.02em | every page's h1 |
| stat | 24/32 | 600 | -0.015em | overview values, tabular |
| mono | 13/20 | 400 | 0 | slugs |

**Colour.** A cool slate neutral (hue 255, chroma 0.005 to 0.045) with an indigo accent at hue 280, between Halogen's current cobalt (268) and Stripe's blurple (277), lighter in chroma than Stripe's so it reads as its own. Every `contrast.json` pair passes in both modes, with either input option.

| Token | Light | Dark |
|---|---|---|
| `--sidebar` | `1 0 0` #ffffff | `0.2 0.02 255` #10171f |
| `--background` | `1 0 0` #ffffff | `0.2 0.02 255` #10171f |
| `--card` | `1 0 0` #ffffff | `0.225 0.02 255` #151c25 |
| `--popover` | `1 0 0` #ffffff | `0.25 0.02 255` #1b222b |
| `--inset` | `0.982 0.005 255` #f7f9fc | `0.225 0.02 255` #151c25 |
| `--muted` | `0.98 0.005 255` #f6f9fc | `0.26 0.02 255` #1e252e |
| `--row-hover` | `0.962 0.008 255` #eff3f8 | `0.245 0.02 255` #1a212a |
| `--border` | `0.925 0.012 255` #e1e7ee | `0.3 0.02 255` #272e38 |
| `--border-strong` | `0.6 0.03 255` #748192 | `0.58 0.03 255` #6f7c8c |
| `--input` | `0.6 0.03 255` #748192 | `0.59 0.03 255` #727e8f |
| `--input-hairline` | `0.88 0.018 255` #d0d8e4 | `0.36 0.022 255` #353e49 |
| `--foreground` | `0.21 0.03 255` #0f1926 | `0.95 0.01 255` #eaeff5 |
| `--muted-foreground` | `0.49 0.04 255` #516277 | `0.74 0.025 255` #a1acbb |
| `--tertiary-foreground` | `0.55 0.035 255` #647386 | `0.66 0.025 255` #8893a2 |
| `--primary` | `0.51 0.23 280` #5743e3 | `0.57 0.2 282` #6a5ee7 |
| `--primary-foreground` | `0.99 0 0` #fcfcfc | `0.99 0 0` #fcfcfc |
| `--primary-hover` | `0.46 0.22 280` #4b34cd | `0.53 0.2 282` #6051d9 |
| `--primary-subtle` | `0.965 0.02 280` #f0f2ff | `0.27 0.055 282` #222240 |
| `--primary-text` | `0.5 0.22 280` #5443db | `0.78 0.12 282` #abaeff |
| `--ring` | `0.3 0.17 280` #270a7f | `0.84 0.09 282` #c1c4ff |
| `--secondary` | `1 0 0` #ffffff | `0.25 0.02 255` #1b222b |
| `--secondary-foreground` | `0.21 0.03 255` #0f1926 | `0.95 0.01 255` #eaeff5 |
| `--accent` | `0.965 0.008 255` #f0f4f9 | `0.27 0.02 255` #202730 |
| `--accent-foreground` | `0.21 0.03 255` #0f1926 | `0.95 0.01 255` #eaeff5 |
| `--inverse` | `0.32 0.02 281` #31323d | `0.95 0.01 255` #eaeff5 |
| `--inverse-foreground` | `0.99 0 0` #fcfcfc | `0.2 0.02 255` #10171f |
| `--sidebar-foreground` | `0.33 0.04 255` #27364a | `0.85 0.015 255` #c7ced8 |
| `--sidebar-muted` | `0.49 0.04 255` #516277 | `0.7 0.025 255` #94a0ae |
| `--sidebar-accent` | `0.965 0.008 255` #f0f4f9 | `0.26 0.025 255` #1c2530 |
| `--sidebar-accent-foreground` | `0.5 0.22 280` #5443db | `0.8 0.11 282` #b2b5ff |
| `--sidebar-primary` | `0.51 0.23 280` #5743e3 | `0.57 0.2 282` #6a5ee7 |
| `--sidebar-primary-foreground` | `0.99 0 0` #fcfcfc | `0.99 0 0` #fcfcfc |
| `--gray` | `0.5 0.03 255` #586474 | `0.7 0.025 255` #94a0ae |
| `--gray-foreground` | `0.99 0 0` #fcfcfc | `0.18 0.02 255` #0c121a |
| `--gray-hover` | `0.45 0.03 255` #4a5666 | `0.76 0.025 255` #a7b2c1 |
| `--gray-subtle` | `0.965 0.008 255` #f0f4f9 | `0.27 0.02 255` #202730 |
| `--gray-text` | `0.47 0.04 255` #4c5c71 | `0.78 0.02 255` #afb8c4 |
| `--chart-1` | `0.56 0.2 280` #635ce5 | `0.7 0.15 282` #9190f8 |
| `--chart-2` | `0.62 0.11 200` #0099a0 | `0.72 0.11 200` #35b9c0 |
| `--chart-3` | `0.68 0.15 55` #dd7b2b | `0.76 0.14 60` #f19a4b |
| `--chart-4` | `0.6 0.18 340` #c24ba1 | `0.72 0.15 340` #e17cc2 |
| `--chart-5` | `0.62 0.03 255` #7a8798 | `0.62 0.03 255` #7a8798 |

Contrast ratios (x:1), checked with `../tools/tokens.py`:

- Light: no `contrast.json` failure; fg/bg 17.71, muted/bg 6.25, tertiary/bg 4.84, tertiary/sidebar 4.84, sidebar-fg/sidebar 12.21, border/bg 1.25, input/bg 3.94, hairline/bg 1.43, hairline/card 1.43, bg/sidebar 1.0, card/bg 1.0, primary-fg/primary 6.16, primary/bg 6.34.
- Dark: no `contrast.json` failure; fg/bg 15.65, muted/bg 7.86, tertiary/bg 5.83, tertiary/sidebar 5.83, sidebar-fg/sidebar 11.46, border/bg 1.33, input/bg 4.41, hairline/bg 1.67, hairline/card 1.58, bg/sidebar 1.0, card/bg 1.06, primary-fg/primary 4.66, primary/bg 3.77.

**Radius.** `--radius: 0.375rem` (6 px): buttons, fields, chips, menu rows. Badges and checkboxes `rounded-sm` (3.6 px; Stripe draws 4). Menus, popovers, the search panel, dialogs and the toast `rounded-xl` (8.4 px). Sheets sit flush to the viewport with no radius.

**Borders.** 1 px `--border` for the sidebar edge, the tab bar's baseline, the table header's bottom edge, module splits and the sheet edges. Table rows use `--border` at 60 % (`color-mix(in oklab, var(--border) 60%, transparent)`), lighter than the header line as Stripe's `#ecf1f6` against `#d4dee9`.

**Shadows.**

| Token | Light | Dark | Used on |
|---|---|---|---|
| `--elevation-xs` | `0 1px 1px oklch(0.27 0.045 255 / .06)` | `0 1px 1px oklch(0 0 0 / .3)` | secondary buttons, fields, select triggers (with their ring) |
| `--elevation-md` | `0 0 0 1px var(--border), 0 8px 24px -4px oklch(0.27 0.045 255 / .14)` | `0 0 0 1px oklch(1 0 0 / .08), 0 12px 32px oklch(0 0 0 / .5)` | menus, popovers, the search panel |
| `--elevation-lg` | `0 0 0 1px var(--border), 0 16px 48px -8px oklch(0.27 0.045 255 / .2)` | `0 0 0 1px oklch(1 0 0 / .1), 0 16px 48px oklch(0 0 0 / .6)` | dialogs, sheets |
| backdrop | `oklch(0.29 0.045 255 / .3)` | `oklch(0 0 0 / .55)` | under sheets and dialogs (Stripe's slate wash) |

**Controls.** `--control-h: 2rem` (32 px: fields, form buttons, page header buttons); `--control-h-sm: 1.75rem` (28 px: filter chips, table toolbar, pagination, row actions); `--control-h-lg: 2.25rem` (36 px: login fields and button, menu rows). `--row-h: 2.75rem` (44 px, 56 px with a description line). `--nav-item-h: 2rem` (32 px). Top bar 56 px; tab bar 40 px.

- Buttons: 14/20 w600, padding 0 12 px (32) or 0 10 px (28), icon gap 6, icons 16 (14 in 28 px).
  - Primary: `--primary` fill, white text, a 1 px same-colour ring, hover `--primary-hover`.
  - Secondary: `--background` fill, a 1 px `--input-hairline` ring plus `--elevation-xs`, text `--foreground`; hover `--inset`.
  - Ghost: no fill, `--muted-foreground` text, hover `--inset` fill and `--foreground` text.
  - Danger: `--danger` fill in a destructive confirmation; elsewhere a secondary button with `--destructive` text.
  - Links: 14 w600 `--primary-text`, no underline, underline on hover.
- Text field and select trigger: 32 px, padding 0 10 px (select 0 28 0 10), 14/20, `--background` fill, ring 1 px `--input` plus `--elevation-xs`. Label 14/20 w600 above, 6 px gap; help 13/20 `--muted-foreground` 6 px below. Focus: ring `--ring` plus the registry's 3 px `--ring` at 50 %. Disabled: `--inset` fill, `--muted-foreground` text. Read-only values are text.
- Prefix and suffix: 14 px `--muted-foreground` text inside the field.
- Checkbox 16 px, r4, `--control-border`; checked `--primary` with a white tick. Radio 16 px. Switch 32x18 (Stripe 34x18), off `--control-border` at 80 %, on `--primary`.
- Segmented control: a `--inset` track with a 1 px `--border` ring, r6, 32 px tall, 2 px padding; items 14/20 w600 `--muted-foreground`; the chosen item `--background` with a 1 px `--control-border` ring and `--elevation-xs`, text `--foreground` (the ring carries the 3:1 state cue, section 6.2).

**Spacing.** Stripe's tokens: 2, 4, 8, 16, 24, 32, 48. Page padding 32 from a 1280 px window, 24 from 768, 16 below. Section and module gap 32. Field gaps 20 vertical, 16 horizontal. Label to field 6.

**Motion.** `--duration-fast: 100ms` (hover, colour), `--duration-base: 150ms` (popovers, tabs' bar), `--duration-slow: 240ms` (sheets slide, dialogs); `--ease-out: cubic-bezier(0.2, 0, 0, 1)`. The tab underline slides to the new tab in 150 ms.

**Icons.** lucide, stroke 1.75: 16 px in navigation, buttons, menus and fields; 14 px in 28 px controls. `--muted-foreground` by default; `--primary-text` on the current navigation item.

**Compact density.** Controls 28 / 24, rows 36 (48 with a description), nav items 28, top bar 48, tab bar 36, page padding 16, field gap 16.

### 9.2 Shell

At 1440x900:

- **Sidebar.** 240 px (`--sidebar-width-open: 15rem`), `--sidebar` (white), a 1 px `--border` on its right, padding 12 px.
  - Top row, 56 px: the tenant switcher as a ghost button: a 28 px mark tile (r6, `--primary` fill with a white mark; in the default brand the indigo), "The Forge" 14 w600, a 14 px chevrons-up-down in `--muted-foreground`.
  - Items 32 px, r6, padding 0 8 px, gap 10: a 16 px icon in `--sidebar-muted`, the label 14/20 w500 `--sidebar-foreground`, a count at the right in 12 w500 tabular `--muted-foreground`. Hover `--sidebar-accent` fill. Current: no fill, icon and label `--sidebar-accent-foreground` (indigo), label w600.
  - Groups as Stripe's expandable product items: a 32 px item with the group's icon (Newsroom newspaper, Events calendar, Audience users, Administration settings), its label and a 14 px chevron at the right; children 32 px with no icon, their labels lined up with the parent's label (indent 34 px). 8 px above each group; the top-level items (Dashboard, Activity) come first with no heading.
  - No user row in the sidebar; the user lives in the top bar.
- **Top bar.** 56 px across the content area (x 240 to 1440), `--background`, no line under it, padding 0 32 px, aligned with the page's content edge.
  - Left: the search field, 360x32, `--inset` fill, no ring, r6, a 16 px search icon and "Search" 14 `--muted-foreground`, a "/" kbd at the right (18 px, 11/16 w500, r4, `--background` fill, `--border` ring).
  - Right: a 32 px ghost bell (unread: a 6 px `--danger` dot), then a 28 px avatar circle with "MN" 11 w600 on `--primary-subtle` in `--primary-text`, opening the user menu.
- **Content.** `--background`, at most 1280 px wide (`--content-width: 80rem`), left-aligned to the sidebar with 32 px padding (Stripe pages hug the navigation rather than centre).
- **Page header.** 8 px under the top bar. On a record page, a breadcrumb link first: "Posts" 14 w600 `--primary-text` with a 14 px chevron-right, 4 px above the title. The title 28/36 w700. Actions at the right, top-aligned with the title, 8 px apart, primary first (Stripe's rule): primary 32, then secondary 32, then a 32 px square secondary "...".
- **At 390.** The sidebar becomes a sheet from a menu button at the top bar's left; the search field becomes an icon button; actions fold into the primary and "...".

### 9.3 Posts list

- **Header.** "Posts" 28/36 w700. Actions: "New post" primary, "Import" secondary, "..." with Sync partner feed.
- **Tab bar.** 24 px under the header: All 60, Needs review 0, Scheduled 0, as underline tabs 40 px tall, 24 px apart, 14/20 w600; inactive `--muted-foreground`, active `--primary-text` with a 2 px `--primary` bar on the 1 px `--border` baseline that spans the content width. Counts 13 w500 tabular, 6 px after the label, in the tab's colour.
- **Widget.** Under the tabs, 24 px down, a module without a card: "Published per week" 16/24 w700 with "Last 12 weeks" 13 `--muted-foreground` under it; at the module's right "6 this week" (24/32 w600 tabular, then 13 `--muted-foreground`). A 160 px bar chart: 12 bars in `--chart-1` with 2 px top radii, horizontal gridlines 1 px `--border` at 60 %, y labels at the right 12 tabular `--muted-foreground`, week labels under every third bar. A 1 px `--border` closes the module 24 px below.
- **Filter row.** 28 px controls, 8 px apart.
  - Left: one chip per filter, Stage, Author, Category, Published. Empty: a 1 px dashed `--border-strong` ring, r6, a 14 px plus-circle and the name in 13 w600 `--muted-foreground`. Set: a solid 1 px `--input` ring, a 14 px x-circle (it clears), the name 13 w600 `--foreground`, a 1x12 px `--border` divider, the value 13 w600 `--primary-text` ("In review"). Chips past the container's width go under a "More filters" chip. "Clear filters" (13 w600 `--primary-text` link) follows when any is set. Clicking a chip opens a 280 px popover with that filter's form and "Apply" primary 28.
  - Right: a 240x28 search field ("Search text, author, slug or ID", `--background`, `--input` ring), "Edit columns" secondary 28 with a 14 px columns icon, "Export" secondary 28.
- **Table.** On the page's white, no card, 16 px under the filter row.
  - Group row, 24 px: "Publishing" 12/16 w600 `--muted-foreground` over its columns, a 1 px `--border` under it across them.
  - Header row 36 px: 12/16 w600 `--muted-foreground`, sentence case, no fill, a 1 px `--border` below; a sorted column shows a 12 px arrow in `--foreground`; sortable ones show it on hover. Numbers and amounts right-aligned.
  - Rows 56 px (title plus excerpt), a line at the bottom of each in `--border` at 60 %. Hover `--inset`. Selected `--primary-subtle`. The whole row opens the post; the title is the link.
  - Cells: checkbox (always). Title 14/20 w600 `--foreground` over the excerpt 13/20 `--muted-foreground`, truncated at 400. ID 13 tabular `--muted-foreground`. Slug JetBrains Mono 13 `--muted-foreground`, truncated at 220. Stage as a badge: 20 px, r 3.6 px, padding 0 6 px, 12/16 w500, the `--{color}-subtle` fill, a 1 px ring of the `--{color}-text` mixed 25 % into the subtle, the text `--{color}-text` (Draft gray, In review warning, Ready success, Published info). Author 14. Category 14. Published "Yes" or "No" 14 (No in `--muted-foreground`). Dates 14 tabular. Fee right-aligned 14 tabular "1.500.000" followed by "₫" in `--muted-foreground` (Stripe's amount and currency); "No fee" in `--muted-foreground`. Comments right-aligned 14 tabular. Cover a 36x20 thumbnail, r4.
  - Row actions: a pinned last column, 120 px: "Publish" ghost 28 (14 w600 `--muted-foreground`, `--foreground` on hover) and a "..." ghost 28, both always visible.
- **Selection state.** The filter row is replaced in place: an indeterminate checkbox, "3 selected" 14 w600, "Select all 60" link (14 w600 `--primary-text`); at the right "Publish", "Move to category" and "Delete" secondary 28, Delete with `--destructive` text.
- **Pagination.** 16 px under the last row: left, two 28 px ghost icon buttons (chevron-left in `--muted-foreground` and disabled at 40 % on page 1, chevron-right in `--foreground`) and "1–10 of 60 results" 13 tabular `--muted-foreground` (Stripe's layout); right, "10 per page" select 28.
- **Empty tab (Needs review).** In the table's place, left-aligned, 48 px down: "No posts need review." 16/24 w700, "Posts appear here when a writer sends them to review." 14 `--muted-foreground`, "View all posts" secondary 32. No icon.

### 9.4 Post edit

- **Header.** Breadcrumb "Posts"; title "Edit Rust 1.92 in practice" 28/36 w700; under the title, "Renamed posts keep their old /posts/ links." 14 `--muted-foreground`. Actions: "Save changes" primary 32 (disabled until dirty), "Preview" and "View" secondary, "Discussion" secondary with "3" in 13 tabular `--muted-foreground`, "..." with Change author, Duplicate and Delete.
- **Tab bar.** View, Edit (active), Comments 5, Tags, SEO preview, as underline tabs.
- **Columns.** From a 1040 px container: the main column (fluid, at most 720 px) and a 320 px secondary column, 48 px apart, no line between them (Stripe's detail page). Narrower, the secondary column follows the main one.
- **Main column, section Content.** "Content" 16/24 w700, then the fields, two per row from a 560 px container, 20 / 16 gaps.
  - Author as text: "An Pham" 14 with a 20 px avatar; its label 14 w600 above.
  - Title, required: the label is followed by nothing; optional fields carry "Optional" 13 `--muted-foreground` after their label instead (Stripe marks the exception, not the rule).
  - Stage: the segmented control, Ready chosen.
  - Tags: a 32 px field with chips (22 px, r 3.6 px, `--inset` fill, `--border` ring, 12 w500, an x) and an inline input.
  - Category and Subcategory 16rem each; the clear button sits before the chevron on both.
  - Reviewer: avatar, name 14 and email 13 `--muted-foreground` in the trigger.
  - Excerpt: 4 rows; the help 13 `--muted-foreground` and "68 / 500" 13 tabular `--muted-foreground` at the right.
  - Content: the editor box with a 40 px toolbar on `--inset` (28 px ghost icon buttons, 1 px `--border` under it), a white body 14/22 at least 220 px tall.
  - Cover: 160x90 thumbnail r6, the file name 14 w600, its size 13 `--muted-foreground`, "Replace" secondary 28, "Remove" ghost 28 with `--destructive` text.
  - Licensed cover checkbox with its description; Reading time 8rem with "min"; Fee 13rem with "₫"; Created and Words as text.
- **Secondary column.** Sections "Publishing" and "Search engines", each a 16/24 w700 heading, its description 13 `--muted-foreground` and, for Publishing, "Publish now" as a 14 w600 `--primary-text` link at the heading's right. Fields stack with labels above:
  - Published as a row, label left and switch right.
  - Published at: date, then time and "GMT+7" 13 `--muted-foreground` on the next row.
  - Expires on with its help.
  - Visibility as three choice cards: each 1 px `--border`, r6, padding 10 12, a 16 px radio, the label 14 w600 and the description 13 `--muted-foreground`; the chosen card has a `--primary` ring and a `--primary-subtle` fill.
  - Comments as a two-item segmented control. Featured as a checkbox with its description.
  - Search engines collapsed under its heading, with a 16 px chevron.
- **Save.** "Save changes" in the header is the main save. When the form is dirty and the header has scrolled away, a sticky bar slides up at the bottom of the content area: 64 px, `--background`, 1 px `--border` above, padding 0 32 px; "Unsaved changes" 14 `--muted-foreground` at the left; "Discard" secondary 32 and "Save changes" primary 32 at the right.
- **Invalid state.** An empty Title gets a `--danger` ring and "Enter a title." 13 `--danger-text` with a 14 px circle-alert under it.

### 9.5 Post view

- **Header.** Breadcrumb "Posts"; title "Rust 1.92 in practice" 28/36 w700 with the Ready badge 8 px after it on the same baseline; under it a 14 `--muted-foreground` line "An Pham · News · Published Dec 12, 2026". Actions: "Edit" primary, "Preview" secondary, "..." (Change author, Duplicate, Delete).
- **Tab bar.** View active.
- **Main column.** Modules split by 32 px, each with a 16/24 w700 heading:
  - "Article": the excerpt 16/26 `--muted-foreground`, the cover (16:9, r6), the body 15/24 with its heading 18/28 w700.
  - "Comments" with "5" in `--muted-foreground`: a list, each row 1 px `--border` at 60 % below, padding 12 0: the name 14 w600, the date 13 `--muted-foreground` at the right, the body 14/20 under them.
  - "Activity": Stripe's event list: rows 40 px, a 16 px icon in `--muted-foreground`, the event 14, the time 13 tabular `--muted-foreground` at the right; "View in the activity log" 14 w600 `--primary-text` link.
- **Secondary column (320 px).** "Details", "Publishing", "Search engines", "Record", each a 16/24 w700 heading and a property list: labels 13/20 w500 `--muted-foreground` above values 14/20 `--foreground`, 16 px between items. Stage as its badge, Tags as chips, the Slug in JetBrains Mono with a 24 px copy button beside it, Fee "No fee" in `--muted-foreground`.

### 9.6 Dashboard (Stripe's overview page)

- **Header.** "Dashboard" 28/36 w700. Under it, two chips 28 px: "Date range | Nov 12 – Dec 12" and "Section | Every section", the value in `--primary-text` w600 (Stripe's date-range chip). Each opens a popover with its fields and "Apply"; "Reset" is a link after the chips when either differs from its default.
- **Two columns.** From a 1100 px container: the primary column (fluid) and a 320 px secondary column, 48 px apart. Narrower, the secondary follows.
- **Primary column.**
  - "Overview" 16/24 w700, then the stats inline, no cards, 32 px apart, wrapping by container: each label 14 `--muted-foreground`, value 24/32 w600 tabular, and the change 13 w600 in `--success-text` beside the value ("+12 %"). New subscribers 38 +12 %, Pending comments 40, Upcoming meetups 3, Fees this month 18.500.000 ₫.
  - A module "New subscribers": heading, "Daily, last 30 days" 13 `--muted-foreground`, at the right "Show the data" link 14 w600 `--primary-text`. The chart 240 px: a 2 px `--chart-1` line, a fill from `--chart-1` at 10 % to 0, gridlines 1 px `--border` at 60 %, y labels at the right 12 tabular `--muted-foreground`, x labels every 7 days; hover shows an `--inverse` tooltip (r6, 13/20).
  - A module "Published posts by section": three vertical bars (Tutorials 12, News 6, Opinion 2) in `--chart-1`, 2 px top radius, values above the bars 13 tabular.
  - A module "Pending comments": heading with underline tabs Pending 40, Approved, Spam (36 px) under it; a table like the list's (rows 56 with name and email, comment, status badge, received), "Approve" and "Mark as spam" ghost 28; "View all comments" link under it.
- **Secondary column.**
  - "Next meetup" (16/24 w700): "WebAssembly beyond the browser" 14 w600, the "In person" info badge, then a property list (When "Thursday, Dec 18, 2026, 18:30", Where "The Forge Loft"), then "Open the map at 21.0245, 105.8532" and "See the month on the Calendar" as 14 w600 `--primary-text` links.
  - "Writer fees": a property list, Fees this month 18.500.000 ₫, Highest fee 4.000.000 ₫ (Bao Le).

### 9.7 Sheet and confirmation

- **Publish as a sheet (Stripe FocusView).** From the right, full height, 480 px, `--background`, `--elevation-lg`, a 1 px `--border` on its left, over the slate backdrop. Slides in over 240 ms, out over 200 ms.
  - Header 64 px, padding 0 24 px, 1 px `--border` under it: "Publish "The case for zero-downtime deploys"" 20/28 w700, truncated; a 32 px ghost close.
  - Body, padding 24: the description 14 `--muted-foreground`; "Publish at" (label 14 w600; date 11rem, time 7.5rem, "GMT+7" 13 `--muted-foreground`), the help 13 `--muted-foreground`.
  - Footer 64 px, padding 0 24 px, 1 px `--border` above, buttons at the right: "Cancel" secondary, "Schedule instead" secondary, "Publish" primary, all 32.
- **Delete confirmation.** A centred dialog, 440 px, r 8.4 px, `--background`, `--elevation-lg`, padding 24: "Delete The case for zero-downtime deploys?" 20/28 w700; "This post will be permanently deleted." 14 `--muted-foreground`; 24 px down, at the right, "Cancel" secondary 32 and "Delete post" danger 32. No footer band, no icon.
- **At 390.** The sheet covers the screen; the dialog becomes a bottom sheet.

### 9.8 Toasts

- Bottom centre, 24 px from the bottom, `--inverse` fill (`oklch(0.32 0.02 281)`, Stripe's `#30313d`), r 8.4 px, padding 10 16, `--elevation-md` without its ring.
- "Post published": a 16 px circle-check, "Post published" 14/20 w600 `--inverse-foreground`, then "The case for zero-downtime deploys is live." 13/20 in `--inverse-foreground` at 75 % on the same line when it fits, else under it; "Undo" and "View" as 14 w600 links at the right. No close button. 5 s.
- The toast takes the other mode's colours for its accents: in light mode the check is `oklch(0.68 0.15 152)` (4.71:1 on the dark toast) and the links `oklch(0.8 0.1 280)` (6.7:1); in dark mode, where the toast is light, the check is `oklch(0.52 0.13 152)` (4.47:1, above the 3:1 an icon needs) and the links `oklch(0.5 0.22 280)` (5.68:1).
- "Copied to the clipboard": the same toast with a neutral check, no actions, 2.5 s.
- Enter: rise 12 px and fade in, 200 ms; leave: fade 150 ms. A second toast replaces the first.

### 9.9 Search and command palette

- ⌘K, Ctrl K or "/" focuses the top bar's search field, which widens to 560 px, and a panel opens under it, left-aligned with the field: 560 px, r 8.4 px, `--background`, `--elevation-md`, at most 440 px tall. The page is not dimmed (Stripe's and Filament's search stay in place).
- The field keeps the query, 14/20, with an "esc" kbd at the right; the placeholder reads "Type a page, an action or a record".
- Groups: headers 32 px, 12/16 w600 `--muted-foreground`, padding 0 12 px. Items 40 px, r6, padding 0 12 px, gap 12: a 16 px icon in `--muted-foreground`, the label 14 `--foreground`, the group 13 `--muted-foreground` at the right. The highlighted item: `--inset` fill, its label and icon `--primary-text`. Records show "58" in 13 tabular `--muted-foreground` before the title.
- Footer 36 px, 1 px `--border` above, 12/16 `--muted-foreground` key hints.

### 9.10 Login

- The page is `--inset`. The mark (28 px tile) and "The Forge" 16 w700 sit at the top left of a centred 420 px column, 40 px above a card.
- The card: `--background`, r 8.4 px, `--elevation-lg` without the ring plus a 1 px `--border` ring, padding 40.
- "Log in to your account" 24/32 w700; the staff note 14 `--muted-foreground` 8 px under it, plain text.
- Fields 36 px, 20 px apart: Email address (label 14 w600); Password with "Forgot password?" as a 14 w600 `--primary-text` link at the right of its label row and a ghost reveal button inside. "Remember me" checkbox, 14.
- "Log in" primary 36, full width. A divider with "or" 13 `--muted-foreground`. "Sign in with GitHub" secondary 36, full width, with the GitHub mark.

### 9.11 Dark mode

A deep slate (L 0.2, chroma 0.02, hue 255) for both the sidebar and the page, cards at 0.225 and popovers at 0.25, borders 0.3. Text 0.95 / 0.74 / 0.66 with a slight cool tint. The indigo rises to L 0.57 for fills (white text 4.66:1) and to 0.78 for text and the current navigation item. The toast's inverse turns light (0.95) with dark text. Stripe's dark Dashboard was not measured (3.3); these values follow the same rules as the light ones and pass `contrast.json`.

### 9.12 What to judge in the mockup

- Whether all-white with hairlines holds the page together without cards, on the dashboard above all.
- Whether 600 and 700 weights at 14 to 28 px read as confident or as heavy.
- Whether the slate tint and the indigo read as Halogen's own or as Stripe's.
- The sheet for a one-field action (Publish): roomy, or too much for one field.

## 10. Direction C: Workbench

**In one line.** Filament's structure, cleaned up with Catalyst's restraint: a zinc page with the sidebar on it, white cards with one ring and one soft shadow, Inter at 14 px, 36 px controls, raised pill tabs, rectangular tinted badges, and Halogen's current cobalt as the primary.

**Why.** It is the direction Halogen's users already know: most of them come from Filament, and Filament is Halogen's coverage and naming reference (AGENTS.md). It keeps cards, so it is the smallest change in shape, but it fixes what makes today's cards read as dated (defects 1, 4, 5, 7, 16): one card level with no card in a card, a white card on a page 1.08:1 darker instead of a white card on a near-white page, rings at about 1.2:1 instead of borders plus shadows, a quiet table header without a band, rectangles instead of pills, primary in about five places per page. It is the roomiest of the three (36 px controls, 52 px rows), so it suits forms more than dense lists, and it needs no new font and no new default primary: a host on today's default sees its brand where it is now, minus the paint.

**Drawn from.** Filament 5: the transparent sidebar on the page colour, the top bar with search and the user, breadcrumbs above the title, labelled header buttons, the table as a card with its toolbar, the selection strip and the 2 px selected-row bar, the joined pagination group, the section card with a header and an aside column, the floating save bar, the upper-third modal, the top-right toast, the alpha rings and the shadow scale by role, contrast-picked text on colour. Catalyst: the tinted rectangular badge without a border, the quiet header row, the description list, two-tier rules (header line darker than row lines), one control height. Not taken: Filament's 320 px sidebar and 24 px icons, its 30 px bold title, the grey table header band, the count badge shown at 0, icons in tinted discs, link-coloured row actions, full-bleed sparklines under stats, amber.

### 10.1 Tokens

**Fonts.** `--font-sans: "Inter Variable", system-ui, sans-serif`, `font-optical-sizing: auto`. `--font-mono: "JetBrains Mono Variable", ui-monospace, monospace`. Both SIL OFL 1.1.

**Type scale.** Weights 400, 500, 600. One body size, 14/20, for everything a user reads or types.

| Role | Size / line | Weight | Tracking | Where |
|---|---|---|---|---|
| xs | 12/16 | 500 | 0 | badges, counts, group labels, kbd |
| body | 14/20 | 400 | 0 | cells, inputs, values, help, descriptions, menus, toasts |
| medium | 14/20 | 500 | 0 | labels, buttons, nav items, tabs, table header labels, breadcrumbs |
| prose | 15/24 | 400 | 0 | excerpt and article on the View page |
| section title | 16/24 | 600 | 0 | card headings, dialog titles |
| page title | 24/32 | 600 | -0.02em | every page's h1 |
| stat | 28/36 | 600 | -0.02em | dashboard values, tabular |
| mono | 13/20 | 400 | 0 | slugs |

**Colour.** Zinc neutrals (hue 286, chroma 0.002 to 0.014) and Halogen's current default primary `#3654d5` (`oklch(0.505 0.2 268)`), so `Panel::colors` keeps its default. The sidebar and the page share one colour; cards and popovers are white. Every `contrast.json` pair passes in both modes, with either input option.

| Token | Light | Dark |
|---|---|---|
| `--sidebar` | `0.972 0.002 286` #f5f5f7 | `0.165 0.004 286` #0e0e10 |
| `--background` | `0.972 0.002 286` #f5f5f7 | `0.165 0.004 286` #0e0e10 |
| `--card` | `1 0 0` #ffffff | `0.215 0.006 286` #19191c |
| `--popover` | `1 0 0` #ffffff | `0.245 0.006 286` #202023 |
| `--inset` | `0.982 0.002 286` #f9f9fa | `0.19 0.005 286` #131316 |
| `--muted` | `0.962 0.003 286` #f2f2f4 | `0.26 0.006 286` #242427 |
| `--row-hover` | `0.958 0.003 286` #f1f1f3 | `0.24 0.006 286` #1f1f22 |
| `--border` | `0.92 0.004 286` #e4e4e7 | `0.3 0.006 286` #2d2d31 |
| `--border-strong` | `0.6 0.012 286` #7f7f87 | `0.6 0.01 286` #7f7f86 |
| `--input` | `0.6 0.012 286` #7f7f87 | `0.61 0.01 286` #828289 |
| `--input-hairline` | `0.87 0.005 286` #d4d4d7 | `0.36 0.006 286` #3d3d40 |
| `--foreground` | `0.205 0.006 286` #17171a | `0.97 0.002 286` #f5f5f6 |
| `--muted-foreground` | `0.49 0.014 286` #5f5f68 | `0.73 0.01 286` #a7a7ae |
| `--tertiary-foreground` | `0.54 0.014 286` #6e6e77 | `0.66 0.01 286` #919198 |
| `--primary` | `0.505 0.2 268` #3654d5 | `0.56 0.19 268` #4668e2 |
| `--primary-foreground` | `0.99 0 0` #fcfcfc | `0.99 0 0` #fcfcfc |
| `--primary-hover` | `0.46 0.19 268` #2d48c0 | `0.52 0.19 268` #3b5bd4 |
| `--primary-subtle` | `0.96 0.025 268` #eaf2ff | `0.27 0.055 268` #1b2541 |
| `--primary-text` | `0.49 0.19 268` #3451ca | `0.78 0.11 268` #99b5fe |
| `--ring` | `0.3 0.17 268` #101781 | `0.84 0.08 268` #b4c9ff |
| `--secondary` | `1 0 0` #ffffff | `0.245 0.006 286` #202023 |
| `--secondary-foreground` | `0.205 0.006 286` #17171a | `0.97 0.002 286` #f5f5f6 |
| `--accent` | `0.965 0.003 286` #f3f3f5 | `0.27 0.006 286` #262629 |
| `--accent-foreground` | `0.205 0.006 286` #17171a | `0.97 0.002 286` #f5f5f6 |
| `--inverse` | `0.205 0.006 286` #17171a | `0.97 0.002 286` #f5f5f6 |
| `--inverse-foreground` | `0.99 0 0` #fcfcfc | `0.165 0.004 286` #0e0e10 |
| `--sidebar-foreground` | `0.37 0.012 286` #3f3f46 | `0.85 0.006 286` #cdcdd2 |
| `--sidebar-muted` | `0.49 0.014 286` #5f5f68 | `0.7 0.01 286` #9e9ea5 |
| `--sidebar-accent` | `0.935 0.004 286` #e9e9ec | `0.235 0.006 286` #1e1e21 |
| `--sidebar-accent-foreground` | `0.46 0.19 268` #2d48c0 | `0.8 0.1 268` #a2bcff |
| `--sidebar-primary` | `0.505 0.2 268` #3654d5 | `0.56 0.19 268` #4668e2 |
| `--sidebar-primary-foreground` | `0.99 0 0` #fcfcfc | `0.99 0 0` #fcfcfc |
| `--gray` | `0.5 0.014 286` #62626b | `0.7 0.01 286` #9e9ea5 |
| `--gray-foreground` | `0.99 0 0` #fcfcfc | `0.165 0.004 286` #0e0e10 |
| `--gray-hover` | `0.45 0.014 286` #54545d | `0.76 0.01 286` #b0b0b7 |
| `--gray-subtle` | `0.962 0.003 286` #f2f2f4 | `0.27 0.006 286` #262629 |
| `--gray-text` | `0.45 0.014 286` #54545d | `0.78 0.008 286` #b7b7bc |
| `--chart-1` | `0.55 0.19 268` #4364df | `0.7 0.14 268` #7999f5 |
| `--chart-2` | `0.62 0.11 190` #009b95 | `0.72 0.11 190` #39bab4 |
| `--chart-3` | `0.68 0.15 60` #da7e1e | `0.76 0.14 60` #f19a4b |
| `--chart-4` | `0.6 0.18 340` #c24ba1 | `0.72 0.15 340` #e17cc2 |
| `--chart-5` | `0.6 0.012 286` #7f7f87 | `0.62 0.01 286` #85858c |

Contrast ratios (x:1), checked with `../tools/tokens.py`:

- Light: no `contrast.json` failure; fg/bg 16.53, muted/bg 5.79, tertiary/bg 4.68, tertiary/sidebar 4.68, sidebar-fg/sidebar 9.64, border/bg 1.17, input/bg 3.65, hairline/bg 1.37, hairline/card 1.48, bg/sidebar 1.0, card/bg 1.08, primary-fg/primary 6.03, primary/bg 5.72.
- Dark: no `contrast.json` failure; fg/bg 17.67, muted/bg 8.04, tertiary/bg 6.18, tertiary/sidebar 6.18, sidebar-fg/sidebar 12.18, border/bg 1.41, input/bg 5.07, hairline/bg 1.77, hairline/card 1.61, bg/sidebar 1.0, card/bg 1.1, primary-fg/primary 4.72, primary/bg 3.96.

**Radius.** `--radius: 0.5rem` (8 px): buttons, inputs, selects, nav items, tabs, menu rows, the pagination group. `rounded-sm` (4.8 px) for checkboxes; `rounded-md` (6.4 px) for badges and chips; `rounded-xl` (11.2 px) for cards, menus, popovers, the save bar, dialogs and toasts; `rounded-2xl` (14.4 px) for the palette.

**Borders.** Cards and floating layers draw a 1 px `--border` ring as a box-shadow (Filament's alpha-ring rule), never a border that adds to their size. Inside a card: the card header's bottom line and the table header's bottom line are `--border`; table rows and description-list rows are `--border` at 60 % (Catalyst's two tiers).

**Shadows.**

| Token | Light | Dark | Used on |
|---|---|---|---|
| `--elevation-xs` | `0 1px 2px oklch(0 0 0 / .05)` | `none` | inputs, secondary buttons, the raised tab |
| `--elevation-sm` | `0 1px 3px oklch(0 0 0 / .06), 0 1px 2px -1px oklch(0 0 0 / .06)` | `none` | cards (with their ring) |
| `--elevation-md` | `0 0 0 1px var(--border), 0 10px 15px -3px oklch(0 0 0 / .08), 0 4px 6px -4px oklch(0 0 0 / .08)` | `0 0 0 1px oklch(1 0 0 / .1), 0 10px 24px oklch(0 0 0 / .45)` | menus, popovers, select lists, the save bar |
| `--elevation-lg` | `0 0 0 1px var(--border), 0 20px 25px -5px oklch(0 0 0 / .1), 0 8px 10px -6px oklch(0 0 0 / .08)` | `0 0 0 1px oklch(1 0 0 / .1), 0 20px 48px oklch(0 0 0 / .55)` | dialogs, toasts, the palette |
| backdrop | `oklch(0.205 0.006 286 / .4)` | `oklch(0 0 0 / .6)` | under dialogs and the palette |

These are Filament's role-based scale with the alphas lowered by about a third (Filament's `shadow-sm` became heavier with Tailwind 4, 3.4).

**Controls.** `--control-h: 2.25rem` (36 px: everything by default, header buttons and the table toolbar included); `--control-h-sm: 2rem` (32 px: row actions, pagination, chips, the record's tabs); `--control-h-lg: 2.5rem` (40 px: login). `--row-h: 3.25rem` (52 px, 64 px with a description line). `--nav-item-h: 2.25rem` (36 px). Top bar 64 px. Table toolbar 60 px.

The registry's Nova style is 32 px by default, so this direction needs one of two changes (6.1): pass Nova's `lg` size and a token utility on inputs and select triggers, or switch the registry style to `ui-sdk-vega` (36 px default), which is a D45 amendment. The mockup just draws 36.

- Buttons: 14/20 w500, padding 0 14 px (36) or 0 12 px (32), icon gap 6, icons 16. Secondary buttons carry no icon except Filters, Columns and "...".
  - Primary: `--primary` fill, `--primary-foreground` text, no ring, hover `--primary-hover`.
  - Secondary: `--card` fill, a 1 px `--input-hairline` ring, `--elevation-xs`, `--foreground` text; hover `--inset`.
  - Ghost: no fill, `--muted-foreground` text, hover `--muted` fill and `--foreground` text.
  - Danger: `--danger` fill, `--danger-foreground` text, only in a destructive confirmation.
  - Link: 14 w500 `--primary-text`, underline on hover.
- Text field and select trigger: 36 px, padding 0 12 px, 14/20, `--card` fill in both modes, a 1 px `--input` ring, `--elevation-xs`. Hover: the ring mixes 20 % toward `--foreground`. Focus: the registry's `--ring` border and its 3 px `--ring` at 50 %. Invalid: `--danger` ring. Disabled: `--inset` fill, `--muted-foreground` text. Read-only values are text.
- Prefix and suffix: a segment inside the field's ring, `--inset` fill, 14 `--muted-foreground` text, a 1 px `--border` line between it and the input (Filament's affix).
- Label 14/20 w500 `--foreground` above the control, 8 px gap. Required: a `*` in `--danger-text` after the label. Help 14/20 `--muted-foreground`, 8 px below.
- Checkbox 16 px, `rounded-sm`, 1 px `--control-border`, `--elevation-xs`; checked `--primary` with a white tick. Radio 16 px. Switch 32x18 (the registry's), off `--control-border` at 80 %, on `--primary`.
- Toggle buttons: a joined group, `--card` fill, a 1 px `--input-hairline` ring, `rounded-lg`, items 36 px split by 1 px `--border` lines, 14 w500 `--muted-foreground`; the chosen item `--primary-subtle` fill, `--primary-text` text and a 1 px inset `--primary` ring (3:1 on the subtle fill, a `contrast.json` pair).

**Spacing.** 4 px grid. Page padding 32 from 1024, 24 from 768, 16 below. Gap between page blocks 24. Card header padding 16 24; card body padding 24. Field gaps 20 vertical, 24 horizontal. Content at most 1280 px (`--content-width: 80rem`), centred in the column right of the sidebar.

**Motion.** `--duration-fast: 100ms` (hover, colour), `--duration-base: 200ms` (popovers, dialogs, the save bar), `--duration-slow: 240ms` (toasts, the mobile sidebar); ease `cubic-bezier(0.4, 0, 0.2, 1)` (Tailwind's, as Filament). Dialogs scale from 0.96 and fade; toasts slide 24 px from the right and fade.

**Icons.** lucide, stroke 1.75: 16 px in navigation, buttons, menus and fields; 20 px in toasts and the palette's input. `--muted-foreground` by default (`--sidebar-muted` in the sidebar); `--sidebar-accent-foreground` on the current item.

**Compact density.** Controls 32 / 28, rows 44 (56 with a description), nav items 32, top bar 56, toolbar 52, card padding 16, field gaps 16 / 16.

### 10.2 Shell

At 1440x900:

- **Page and sidebar.** `--background` (zinc 0.972) fills the viewport; the sidebar sits on it with no colour of its own and no border (`--sidebar` equals `--background`).
- **Sidebar.** 272 px (`--sidebar-width-open: 17rem`), padding 16, scrolling on its own.
  - Top row, 48 px: the tenant switcher, a full-width ghost button: a 32 px mark tile (`rounded-lg`, `--primary` fill, white mark), "The Forge" 14 w600, "Publication" 12/16 `--muted-foreground` under it, and a 16 px chevrons-up-down in `--tertiary-foreground`. 24 px below it, the navigation.
  - Items 36 px, `rounded-lg`, padding 0 10 px, gap 12: a 16 px icon in `--sidebar-muted`, the label 14/20 w500 `--sidebar-foreground`. Hover: `--sidebar-accent`. Current: `--sidebar-accent` fill, icon and label `--sidebar-accent-foreground` (the primary's text shade).
  - Counts at the right: a 20 px badge, `rounded-md`, `--card` fill, a 1 px `--border` ring, 12/16 w500 tabular `--muted-foreground` (Comments 40, Calendar 1). No coloured count badges.
  - Groups 24 px apart. A group's label row is 32 px: 12/16 w500 `--sidebar-muted`, sentence case, a 16 px chevron-down at the right that turns when collapsed. Every item inside a group has its icon (the same icons as Graphite, 8.2). Categories, a child of Posts, has no icon and lines up with its parent's label.
  - No user row: the user is in the top bar.
- **Top bar.** 64 px over the content column (x 272 to 1440), sticky, transparent on the page colour; once the page scrolls it takes `--background` at 85 % with an 8 px backdrop blur and a 1 px `--border` line under it. Padding 0 32 px.
  - Left: the search trigger, 280x36, `--card` fill, a 1 px `--input-hairline` ring, `--elevation-xs`, a 16 px search icon, "Search" 14 `--tertiary-foreground` and a "⌘K" kbd at the right (20 px, 12/16 w500, `rounded-sm`, `--inset` fill). It opens the palette (10.9).
  - Right: a 36 px ghost bell (unread: an 8 px `--danger` dot with a 2 px `--background` ring at its top right), then a 32 px avatar circle, "MN" 12 w600 in `--primary-text` on `--primary-subtle`, opening the user menu.
- **Page header.** Under the top bar. Breadcrumbs 14/20 w500 `--muted-foreground`, separated by 16 px chevron-right icons in `--tertiary-foreground`, 8 px above the title. The title 24/32 w600 -0.02em. A description, when the page has one, 14/20 `--muted-foreground` 4 px under the title, plain text in at most 640 px. Actions at the right, bottom-aligned with the title block, 12 px apart, 36 px: overflow "..." first, then secondary buttons, then the primary at the far right (Catalyst's order). 24 px below the header, the page's blocks.
- **At 390.** The top bar holds a menu button at the left, a search icon button and the avatar; the sidebar opens as a 300 px `--card` sheet with `--elevation-lg` over the backdrop; header actions fold into the primary and "...".

### 10.3 Posts list

- **Header.** Breadcrumbs "Newsroom / Posts"; title "Posts". Actions: "..." (Sync partner feed), "Import" secondary, "New post" primary.
- **Widget.** A card (the card rules of 10.1) above the table, padding 20 24: at the left "Published per week" 16/24 w600 and "Last 12 weeks" 14 `--muted-foreground`; at the right "6" 28/36 w600 tabular with "this week" 14 `--muted-foreground` after it. Under them a 96 px bar chart: 12 bars in `--chart-1`, `rounded-sm` tops, 8 px gaps, one 1 px `--border` baseline, week labels 12 `--muted-foreground` under the first and last bar; hover shows an `--inverse` tooltip (r 6.4 px, 12/16).
- **Tabs.** 24 px under the widget, left-aligned, 4 px apart: All 60, Needs review 0, Scheduled 0. Each 36 px, `rounded-lg`, padding 0 12 px, 14 w500 `--muted-foreground`; hover `--muted` fill. The active tab is raised: `--card` fill, a 1 px `--border` ring, `--elevation-xs`, label `--primary-text`. Counts as the sidebar's count badge, 6 px after the label; a 0 count is shown as text, not a badge.
- **Table card.** 12 px under the tabs. One card holds the toolbar, the table and the pagination.
  - Toolbar, 60 px, padding 12 24, a 1 px `--border` line under it. Left: the search field 280x36 ("Search text, author, slug or ID"). Right, 12 px apart: "Filters" secondary 36 with a 16 px funnel icon (with a filter applied the label reads "Filters" followed by a 20 px `--primary-subtle` badge with "1" in `--primary-text`; no badge at 0); a 36 px secondary icon button for columns (columns-3 icon, tooltip "Columns"); "Export" secondary 36.
  - Filters open: a popover under "Filters", 360 px, `rounded-xl`, `--elevation-md`, padding 20: "Filters" 16/24 w600 with "Reset" as a 14 w500 `--danger-text` link at the right; the four filters, 16 px apart; "Apply filters" primary 36, full width.
  - Active filters: with Stage = In review applied, a 44 px strip under the toolbar, `--inset` fill, padding 0 24 px, a 1 px `--border` line under it: "Active filters" 14 w500 `--muted-foreground`, then a 24 px chip (`rounded-md`, `--card` fill, 1 px `--border` ring, 12/16 w500 "Stage: In review", a 14 px x), and "Clear all" 14 w500 `--muted-foreground` link at the right.
  - Group row, 32 px: "Publishing" 12/16 w500 `--muted-foreground` over its seven columns, a 1 px `--border` under it across them.
  - Header row, 44 px: 14/20 w500 `--muted-foreground`, sentence case, no fill, a 1 px `--border` line below. Cells pad 0 12 px; the first (the checkbox) pads 24 px at its left, the last 24 px at its right. A sortable column shows a 14 px chevrons-up-down on hover in `--tertiary-foreground`; the sorted one shows a 14 px arrow and turns its label `--foreground`.
  - Body rows 64 px (title plus excerpt), a 1 px line at the bottom of each in `--border` at 60 %, none under the last. Hover `--row-hover`. Selected: `--primary-subtle` fill and a 2 px `--primary` bar inset at the row's left edge.
  - Cells: checkbox. Title 14/20 w500 `--foreground` over the excerpt 14/20 `--muted-foreground`, truncated at 400. ID 14 tabular `--muted-foreground`, right-aligned. Slug JetBrains Mono 13 `--muted-foreground`, truncated at 220. Stage a badge: 22 px, `rounded-md`, padding 0 8 px, 12/16 w500, `--{color}-subtle` fill, `--{color}-text` text, no border (Draft gray, In review warning, Ready success, Published info). Author: a 24 px avatar circle with initials (11 w600 on `--muted`) and the name 14. Category 14. Published: a 20 px circle-check in `--success-text` for Yes, a 20 px circle-x in `--tertiary-foreground` for No, each with a visually hidden "Yes" or "No". Dates 14 tabular. Fee right-aligned 14 tabular "1.500.000 ₫", "No fee" in `--muted-foreground`. Comments right-aligned 14 tabular. Cover a 40x22 thumbnail, `rounded-sm`.
  - Row actions: always visible, in a pinned last column 136 px wide that gets a 1 px `--border` on its left only while the table is scrolled sideways: "Publish" ghost 32 (14 w500 `--muted-foreground`, `--foreground` on hover) and a 32 px ghost "...".
  - Selection: a 48 px strip in place of the active-filters strip (under the toolbar), `--primary-subtle` fill, padding 0 24 px: "3 records selected" 14 w500 `--primary-text`, "Select all 60" 14 w500 `--primary-text` link, "Deselect all" 14 w500 `--muted-foreground` link; at the right "Publish", "Move to category" and "Delete" secondary 32, Delete with `--destructive` text.
  - Pagination footer, 56 px, padding 0 24 px, a 1 px `--border` line above: left "Showing 1 to 10 of 60 results" 14 `--muted-foreground` (numbers tabular); centre a 32 px select reading "10" with a "Per page" prefix segment; right a joined group, `rounded-lg`, a 1 px `--input-hairline` ring, items 32x32 split by 1 px `--border` lines: chevron-left, 1, 2, 3, "…", 6, chevron-right, 14 w500 `--muted-foreground`; the current page `--muted` fill with `--primary-text` w600. Below a 640 px container it collapses to "Previous" and "Next".
- **Empty tab (Needs review).** Inside the card, centred, padding 48 24: a 24 px inbox icon in `--tertiary-foreground` (no disc), "No posts need review." 16/24 w600, "Posts appear here when a writer sends them to review." 14 `--muted-foreground`, "View all posts" secondary 36, 16 px apart.

### 10.4 Post edit

- **Header.** Breadcrumbs "Newsroom / Posts / Rust 1.92 in practice / Edit"; title "Edit Rust 1.92 in practice"; the description "Renamed posts keep their old /posts/ links." as plain 14 `--muted-foreground` text. Actions: "..." (Change author, Duplicate, a separator, Delete in `--destructive` text with a `--danger-subtle` hover), "Preview" secondary, "View" secondary, "Discussion" secondary with a count badge "3".
- **Record tabs.** View, Edit (active), Comments 5, Tags, SEO preview, in the list's tab style at 32 px, 24 px under the header.
- **Columns.** From a 1100 px container: the main column (fluid) and a 360 px aside column, 24 px apart. Narrower, the aside follows the main column.
- **Main column, card Content.** Card header: "Content" 16/24 w600 and "The post as readers see it." 14 `--muted-foreground`, padding 16 24, a 1 px `--border` line under it. Body padding 24, a two-column grid from a 560 px container, gaps 20 / 24:
  - Author as text: a 24 px avatar and "An Pham" 14, under the label.
  - Title, required, full width.
  - Stage: the toggle-button group, horizontal, Pitch, Draft, In review, Ready; Ready chosen.
  - Tags, full width: a 36 px field with a "Rust" chip (24 px, `rounded-md`, `--gray-subtle` fill, `--gray-text` 12 w500, a 14 px x) and an inline input; "Create "rust-1-92"" as the last row of its list.
  - Category and Subcategory, 16rem each, the clear button before the chevron on both.
  - Reviewer: a 24 px avatar, "Minh Nguyen" and "editor@example.com" 14 `--muted-foreground` in the trigger.
  - Excerpt, required, full width: 4 rows; the help at the left and "68 / 500" 14 tabular `--muted-foreground` at the right.
  - Content, full width: the editor's ring is the field's; a 44 px toolbar on `--inset` with 32 px ghost icon buttons and a 1 px `--border` under it; the body on `--card`, 15/24, padding 16, at least 240 px tall.
  - Cover, full width: a 192x108 thumbnail `rounded-lg`, "rust-release.jpg" 14 w500, "1.2 MB · 1600 × 900" 14 `--muted-foreground`, "Replace" secondary 32 and "Remove" ghost 32 with `--destructive` text.
  - Licensed cover: checkbox, label 14 w500 and its description 14 `--muted-foreground` beside it (Catalyst's 16 px column plus text).
  - Reading time 8rem with a "min" suffix segment; Fee 13rem with a "₫" prefix segment and its help.
  - Created and Words as text, 14 tabular.
- **Aside column.** Two cards.
  - "Publishing": the header with "When and to whom readers see the post." and "Publish now" as a 14 w500 `--primary-text` link at the right. Body padding 20, fields stacked 20 px apart: Published (the switch with its label beside it); Published at (date, then time and "GMT+7" 14 `--muted-foreground`); Expires on with its help; Visibility as radios, each with its label 14 w500 and description 14 `--muted-foreground` under it, 12 px apart; Comments as a two-item toggle group; Featured as a checkbox with its description.
  - "Search engines", collapsed: its header is the toggle, with a 16 px chevron at the right. Open, it shows SEO title, Slug (JetBrains Mono in the field) and Canonical URL.
- **Form actions.** Under the main column, 24 px down, left-aligned: "Save changes" primary 36 and "Cancel" secondary 36, 12 px apart. "Save changes" stays enabled (Filament's form submits whatever its state).
- **Dirty state.** A floating save bar appears at the bottom: fixed 16 px above the viewport's bottom, as wide as the content (at most 1280 px), `rounded-xl`, `--card`, `--elevation-md`, padding 12 16 12 20. It rises 16 px and fades in over 200 ms. Left: an 8 px `--warning` dot and "You have unsaved changes." 14 w500. Right: "Cancel" secondary 36 and "Save changes" primary 36.
- **Invalid state.** An empty Title gets a `--danger` ring and "The title field is required." in 14 `--danger-text` under it.

### 10.5 Post view

- **Header.** Breadcrumbs "Newsroom / Posts / Rust 1.92 in practice"; the title "Rust 1.92 in practice" with the Ready badge 12 px after it, centred on the title's line; a meta row 14 `--muted-foreground` 8 px under it, items 24 px apart, each led by a 16 px icon: user "An Pham", folder "News", clock "4 min read", calendar "Published Dec 12, 2026". Actions: "...", "Preview" secondary, "Edit" primary.
- **Record tabs.** View active.
- **Main column.**
  - Card "Article": no header; body padding 32: the excerpt 15/24 `--muted-foreground`; the cover 16:9 `rounded-lg`; the article 15/24 `--foreground` with its heading 18/28 w600.
  - Card "Details": a description list, rows 48 px split by `--border` at 60 %, the term 14 `--muted-foreground` in a 200 px column, the value 14 `--foreground`: Author, Stage (badge), Tags (chips), Published, Visibility, SEO title, Slug (JetBrains Mono with a 32 px ghost copy button at the row's right), Canonical URL, Fee.
  - Card "Comments" with a "5" count badge in its header: rows split by `--border` at 60 %, padding 16 24: a 32 px avatar, the name 14 w500 and the date 14 `--muted-foreground` on one line, the body 14/20 under it. No card per comment.
- **Aside column (360 px).**
  - Card "Publishing": the description list stacked (term above value, 16 px apart): Published at "Dec 12, 2026, 08:00", Expires on "Never", Reading time "4 min".
  - Card "Record": Created, Updated, Words.
  - Card "Activity": a list, each entry 14/20 with its time 14 `--muted-foreground` under it, a 24 px icon circle (`--muted` fill, 14 px icon) at its left joined by a 1 px `--border` line; "View in the activity log" link at the end.

### 10.6 Dashboard

- **Header.** Title "Dashboard"; the description gives the filter in force: "Nov 12 – Dec 12, 2026 · Every section". Actions: "Filters" secondary 36 with a funnel icon, opening a 360 px popover with Days from, to, Section, "Reset" link and "Apply" primary.
- **Stats.** One card, not five: five columns split by 1 px `--border` vertical lines, each padded 20 24. Each: the label 14 w500 `--muted-foreground`, the value 28/36 w600 tabular 8 px under it, a line 14 under that. New subscribers 38, "+12 %" in `--success-text` w500 then "vs the previous 30 days" in `--muted-foreground` (no arrow icon, no sparkline). Pending comments 40, "Across all posts". Upcoming meetups 3, "Next on Dec 18". Fees this month 18.500.000 ₫. Highest fee 4.000.000 ₫, "Bao Le". By container: five columns, then three and two (with a horizontal line between the rows) below 1000 px, two below 640, one below 400.
- **Charts row.** 24 px below, from a 1000 px container: "New subscribers" (two thirds) and "Published posts by section" (one third), each a card with a header (title 16/24 w600, subtitle 14 `--muted-foreground`, "Show the data" ghost 32 at the right) and a body padded 24.
  - New subscribers: 240 px; a 2 px `--chart-1` line; a fill from `--chart-1` at 12 % to 0; horizontal gridlines 1 px `--border`; y labels at the left 12 tabular `--muted-foreground`; x labels every 7 days; a 4 px point and an `--inverse` tooltip on hover.
  - Published posts by section: horizontal bars, 12 px tall, `rounded-sm`, `--chart-1`, the label 14 above each bar and the value 14 tabular at the bar's right, 20 px between bars.
- **Bottom row.** "Pending comments" (two thirds) and "Next meetup" (one third), from 1000 px.
  - Pending comments: a table card; its header holds the title and, at the right, the tabs Pending 40, Approved, Spam in the app's tab style at 32 px. Header row 44, rows 64 (name 14 w500 over the email 14 `--muted-foreground`; comment truncated; status badge; received 14 tabular `--muted-foreground`); "Approve" and "Mark as spam" ghost 32, always visible. A 52 px footer with "View all comments" as a link.
  - Next meetup: a card with header "Next meetup"; body padding 24: "WebAssembly beyond the browser" 16/24 w600, the "In person" info badge, then two rows with 16 px icons, "Thursday, Dec 18, 2026, 18:30" and "The Forge Loft", 14 `--muted-foreground`; "Open the map at 21.0245, 105.8532" and "See the month on the Calendar" as 14 w500 `--primary-text` links at the bottom, 8 px apart.

### 10.7 Modal and confirmation

- **Publish.** 560 px, in the upper third (Filament's `1fr auto 3fr` rows), `rounded-xl`, `--card`, `--elevation-lg`, over the backdrop. Opens in 200 ms (scale 0.96 to 1 and fade), closes in 150 ms.
  - Header, padding 24 24 0: "Publish "The case for zero-downtime deploys"" 16/24 w600; the description 14 `--muted-foreground` 8 px under it; a 36 px ghost close at 12 px from the top right.
  - Body, padding 20 24: "Publish at" (date 11rem, time 7.5rem, "GMT+7" 14 `--muted-foreground`), the help.
  - Actions, padding 0 24 24, right-aligned, 12 px apart, no band and no line: "Cancel" secondary 36, "Schedule instead" secondary 36, "Publish" primary 36.
- **Delete confirmation.** 440 px, same chrome, left-aligned, no icon disc: "Delete The case for zero-downtime deploys?" 16/24 w600; "This post will be permanently deleted." 14 `--muted-foreground`; actions right: "Cancel" secondary 36, "Delete post" danger 36. Focus starts on Cancel.
- **At 390.** Bottom sheets, top corners `rounded-xl`, actions full width and stacked, the main one first.

### 10.8 Toasts

- Top right, 16 px from the top and right edges (over the top bar), 380 px, `rounded-xl`, `--card`, `--elevation-lg`, padding 16, a 12 px gap to the next toast; newest on top.
- "Post published": a 20 px circle-check in `--success`; "Post published" 14 w500 `--foreground`; "The case for zero-downtime deploys is live." 14 `--muted-foreground` 4 px under it; "Undo" and "View" as 14 w500 `--primary-text` links 12 px under that, 16 px apart; a 28 px ghost x at the top right. 6 s; hover pauses it.
- "Copied to the clipboard": a 20 px check in `--muted-foreground`, the title only, the x, 3 s.
- Enter: slide 24 px from the right and fade, 240 ms. Leave: fade and shrink the stack's gap, 200 ms.

### 10.9 Command palette

- ⌘K, Ctrl K or a click on the top bar's search opens it. The backdrop; a 600 px panel 12vh from the top, `rounded-2xl`, `--card`, `--elevation-lg`, at most 480 px tall. Opens in 200 ms (scale 0.96 to 1 and fade).
- Input row, 56 px: a 20 px search icon in `--tertiary-foreground` at 20 px from the left, the input 16/24, the placeholder `--tertiary-foreground`; a 1 px `--border` line below.
- List, padding 8: group headers 32 px, 12/16 w600 `--muted-foreground`, padding 0 12 px. Items 40 px, `rounded-lg`, padding 0 12 px, gap 12: a 16 px icon in `--muted-foreground`, the label 14 `--foreground`, the group 14 `--tertiary-foreground` at the right. The highlighted item: `--muted` fill, icon `--foreground`. Records show their ID as a gray badge before the title.
- Footer, 44 px, `--inset` fill, a 1 px `--border` line above, 12/16 `--muted-foreground` key hints with kbd.

### 10.10 Login

- The page is `--background`. A 400 px column centred, its top at 18vh.
- The mark (36 px tile, `rounded-lg`) 24 px above a card: `--card`, `rounded-xl`, a 1 px `--border` ring, `--elevation-sm`, padding 32.
- In the card, left-aligned: "Log in to your account" 20/28 w600; the staff note 14 `--muted-foreground` 8 px under it, plain text.
- Fields 40 px, 20 px apart: Email address; Password with "Forgot password?" as a 14 w500 `--primary-text` link at the right of its label row and a ghost reveal button inside. "Remember me" checkbox, 14.
- "Log in" primary 40, full width. A divider with "or" 14 `--muted-foreground`. "Sign in with GitHub" secondary 40, full width, with the GitHub mark.

### 10.11 Dark mode

The page and sidebar sit at L 0.165; cards rise to 0.215 and popovers to 0.245 (Filament's "lighter as they rise", 3.4), each with a 1 px `--border` (0.3) ring and no shadow below the floating layers. Fields keep the card's fill with an `--input` ring, not a translucent grey. Text 0.97 / 0.73 / 0.66. The primary rises to L 0.56 for fills (white text) and 0.78 for text, the current navigation item included. Selection is `--primary-subtle` (0.27, chroma 0.055).

### 10.12 What to judge in the mockup

- Whether cards with unequal widths and one stats card avoid the "uniform card grid" look on the dashboard.
- Whether 36 px controls and 64 px rows feel comfortable or slow next to the other two at 1440.
- Whether the raised active tab reads clearly: its state is carried by fill, ring and colour together, at about 1.1:1 for the fill alone; if an accessibility review asks for 3:1, it takes the toggle group's `--primary` ring.
- How close it sits to today's panel: if it looks like a tidy version of the current one, it is doing its job, or it is not enough of a change; the maintainer decides which.

## 11. Which direction, on the evidence

All three fix the audit's defects; they differ in what they cost and in what they risk. The table compares them on what the brief and the repository's rules ask for.

| | A. Graphite | B. Ledger | C. Workbench |
|---|---|---|---|
| Defects fixed (2.2) | all 18; defect 4 by removing cards altogether | all 18; defect 4 by removing cards altogether | all 18; defect 4 by one card level with clear roles, which leaves the most of today's shape |
| Maintainer's references covered | Linear, Vercel | Stripe | Filament 4/5 (and Catalyst) |
| Registry delta (6.1) | Nova sizes as is; the registry's `inset` sidebar; Geist is a D45 amendment | Nova sizes as is; Inter as D45; the smallest delta | 36 px default needs Nova `lg` plus token utilities or a switch to `ui-sdk-vega`, a D45 amendment |
| Density at 1440 | rows 40/48, bars 28, forms 32: the densest | rows 44/56, controls 28/32 | rows 52/64, controls 36: the roomiest |
| Where a host's brand lands | main action, selection, checked controls, focus ring, first chart series | the same, plus active navigation, active tab, links, chip values | the same as Ledger, plus the current page number |
| Neutral default | near-black primary: no brand colour at all until a host sets one | an indigo of its own | today's cobalt `#3654d5`, so `Panel::colors`'s default stays |
| Dark mode evidence | strong: Linear and Vercel are dark-first and both were measured in dark | weakest: Stripe's dark Dashboard was not measurable; Ledger's dark is derived by rule | good: Filament's dark mode was measured |
| Risk of a borrowed look | reads as Linear or Vercel if the near-black primary and Geist are taken together | reads as Stripe: white, indigo, underline tabs and the dark toast are all Stripe signatures | reads as Filament, which is close to what the maintainer calls old-fashioned |
| Accessibility risks | hover-revealed "Publish" (mitigated: "..." always shown, both shown on a coarse pointer); fill-only active tab | none beyond 6.2 | fill-only active tab, partly carried by the primary text colour |
| Vietnamese | ₫ from Inter beside Geist; 13 px text kept on 20 px lines | Inter throughout | Inter throughout |
| Effort beyond tokens | sidebar to `inset`, header bar, view bar, properties column | top bar search panel, sheets for task actions, two-column overview | card headers, floating save bar, registry size change |

**My pick: A. Graphite**, for four reasons from the evidence:

1. It covers two of the four references the maintainer named, and the two that 2024 to 2026 redesigns converge on: Linear's 2024 and 2026 refreshes [L1, L3] and Vercel's 2026 dashboard navigation both moved toward fewer lines, quieter navigation and colour reserved for meaning, which is the gap the audit measures.
2. It is the best default for a framework. A panel ships to hosts with their own brands; Graphite's shell carries no colour, so a brand lands only on the main action, selection, checked controls, focus and the first chart series, and cannot clash (the Brand toggle shows The Forge's `#1447e6` on the same page). Ledger and Workbench put the brand on navigation, tabs and links as well, so a loud brand repaints the shell.
3. It fits the registry without a size change (as Ledger does, and Workbench does not): Nova's 28 and 32 px heights and its `inset` sidebar variant are already Graphite's, so D45's rule that registry primitives stay unedited holds with token utilities alone.
4. Its dark mode is the best grounded, and dark mode is defect 18.

**What would change the pick.**

- If the Graphite mockup reads as too sparse (no large title on list pages, no row lines), Ledger keeps every one of Graphite's fixes with more structure, and is the safer second choice.
- If the D45 font amendment is unwelcome, Graphite also works on Inter at the same sizes (13/20 and 14/20): Geist is a refinement, not the direction. That also removes the ₫ fallback.
- If familiarity for users who come from Filament weighs most, Workbench is the conservative path; it is the one most likely to look like a tidy version of today's panel rather than a new one.
- If hover-revealed row actions test poorly, Graphite draws "Publish" always, as Ledger and Workbench do, at no other cost.

Whatever wins, decide the input boundary first (6.2): it changes the look of every form more than any other single token.

## 12. Screenshot index

All in `shots/`, captured or downloaded on 2026-12-12. "Docs image" means a capture that the vendor publishes in its docs or changelog, at the vendor's scale.

**Halogen today** (the React visual baselines in `conformance/browser/__screenshots__/react/visual.spec.ts/`, The Forge with `#1447e6`, 1440 px unless noted):

- `halogen-current-posts.png`, `halogen-current-posts-dark.png`, `halogen-current-posts-390.png`: posts list, light, dark, phone.
- `halogen-current-filters.png`: the filters panel open.
- `halogen-current-comments-selected.png`: the comments table with rows selected.
- `halogen-current-post-edit.png`, `halogen-current-post-edit-dark.png`: post edit.
- `halogen-current-post-view.png`: post view.
- `halogen-current-dashboard.png`, `halogen-current-dashboard-dark.png`: dashboard.
- `halogen-current-publish-modal.png`, `halogen-current-toast.png`, `halogen-current-command-palette.png`, `halogen-current-login.png`.

**Linear** ([L1] to [L6] in 3.1):

- Help-centre images of the real app [L5]: `linear-docs-list-dark.png`, `linear-docs-list-selection.png`, `linear-docs-filter-bar.png`, `linear-docs-display-options.png`, `linear-docs-issue-detail-light.png`, `linear-docs-settings-form.png`, `linear-docs-dialog-form.png`, `linear-docs-2026-rail-table-menu.png`, `linear-docs-members-table.png`, `linear-docs-issue-composer.png`, `linear-docs-search.png`, `linear-docs-view-sidebar.png`.
- Blog images, 2024 redesign [L1, L2]: `linear-blog-2024-after-light.png`, `linear-blog-2024-after-dark.png`, `linear-blog-2024-sidebar-alignment.png`, `linear-blog-2024-themes.png`, `linear-blog-2024-contrast-30-100.png`.
- Blog images, 2026 refresh [L3]: `linear-blog-2026-sidebar-before-after.png`, `linear-blog-2026-layers.png`, `linear-blog-2026-tabs.png`, `linear-blog-2026-borders.png`, `linear-blog-2026-theme-editor.png`.
- Marketing pages [L6], values flagged as marketing-only: `linear-home.png`, `linear-home-hero-mockup.png`, `linear-insights-dashboard-mockup.png`, `linear-asks-context-menu-mockup.png`.

**Vercel and Geist** (3.2):

- Geist pages, `https://vercel.com/geist/<name>`, live captures: foundations `geist-docs-shell.png`, `geist-colors.png`, `geist-colors-dark.png`, `geist-typography.png`, `geist-materials.png`; controls `geist-button.png`, `geist-input.png`, `geist-select.png`, `geist-textarea.png`, `geist-checkbox.png`, `geist-choicebox.png`, `geist-toggle.png`, `geist-switch.png`, `geist-tabs.png`, `geist-label.png`, `geist-description.png`, `geist-search-input.png`, `geist-split-button.png`; data `geist-table.png`, `geist-badge.png`, `geist-status-dot.png`, `geist-note.png`, `geist-entity.png`, `geist-filter-params.png`, `geist-pagination.png`, `geist-breadcrumbs.png`, `geist-avatar.png`, `geist-progress.png`, `geist-skeleton.png`, `geist-kbd.png`; page patterns `geist-fieldset.png`, `geist-empty-state.png`, `geist-project-banner.png`; overlays `geist-modal.png`, `geist-modal-dark.png`, `geist-sheet.png`, `geist-menu.png`, `geist-command-menu.png`, `geist-toast.png`, `geist-toast-undo.png`, `geist-toast-error.png`.
- Dashboard docs images from the changelog posts cited in 3.2: `vercel-nav-2026-light.png`, `vercel-nav-2026-dark.png`, `vercel-cdn-light.png`, `vercel-cdn-dark.png`, `vercel-deployments-list.png`, `vercel-deployments-list-dark.png`, `vercel-team-overview.png`.

**Stripe** (3.3):

- Component examples rendered on `https://docs.stripe.com/stripe-apps/components/<name>` [S1]: `stripe-datatable.png`, `stripe-datatable-pagination.png`, `stripe-overviewpage-component.png`.
- Dashboard docs images from the pattern and component pages [S1, S3]: `stripe-fullpage-list.png`, `stripe-fullpage-detail.png`, `stripe-fullpage-charts.png`, `stripe-filter-chips.png`, `stripe-focusview-sheet.png` (FocusView), `stripe-toast.png` (Toast).

**Filament** (3.4): docs images `https://filamentphp.com/docs/images/5.x/{light,dark}/...`: `filament-listing.png`, `filament-listing-dark.png`, `filament-editing.png`, `filament-dashboard.png`, `filament-dashboard-dark.png`, `filament-section-aside.png`, `filament-table-bulk.png`, `filament-table-filters.png`; live `https://demo.filamentphp.com/login` (themed): `filament-demo-login.png`, `filament-demo-login-dark.png`.

**Breadth** (3.5):

- Catalyst, `https://catalyst-demo.tailwindui.com`: `catalyst-home.png`, `catalyst-home-dark.png`, `catalyst-orders.png`, `catalyst-order-detail.png`, `catalyst-settings.png`, `catalyst-dialog.png`, `catalyst-usermenu.png`.
- Primer, Storybook and github.com public pages: `primer-datatable.png`, `primer-datatable-dark.png`, `primer-datatable-bulk.png`, `primer-navlist.png`, `primer-dialog.png`, `primer-pageheader-issues.png`, `primer-github-issues.png`.
- Supabase design system, `https://supabase.com/design-system/docs`: `supabase-table-dark.png`, `supabase-pageheader-dark.png`, `supabase-metric-dark.png`, `supabase-docs-light.png`; `supabase-studio-table-editor-crop.png` is a marketing image from `https://supabase.com/database`.
- shadcn: `https://ui.shadcn.com/create` in each style, `shadcn-create-nova.png`, `shadcn-create-vega.png`, `shadcn-create-mira.png`, `shadcn-create-lyra.png`, `shadcn-create-maia.png`, `shadcn-create-luma.png`, `shadcn-create-sera.png`, `shadcn-create-rhea.png`; blocks `shadcn-dashboard01.png`, `shadcn-dashboard01-dark.png`, `shadcn-sidebar07.png`.

**Fonts**: `fonts-vietnamese-inter-vs-geist.png`, the Vietnamese sample in Inter and Geist at 12 to 14 px, rendered locally from the Fontsource packages (6.4).
