# Direction: Editorial

The specimen is [`../specimens/editorial.html`](../specimens/editorial.html). It shows the Posts list, the Post edit form and the Dashboard of The Forge, each in light and dark at 1440 px and 390 px. Use the tabs at the top to switch pages and the button on the right to switch themes. The theme follows `prefers-color-scheme` unless `?theme=light` or `?theme=dark` is set. `#posts+publish` opens the Publish dialog.

## Principle

Halogen's panels are where people do their editing and writing, so this direction treats the panel as a well-set publication rather than a control room. It is warm, calm and legible, and its hierarchy comes from type and space instead of lines and boxes:

- **Surfaces:** warm paper, with warm charcoal (not blue-black) in dark mode.
- **Type:** a serif display face for what a person reads as a headline (page titles, section titles, stat values, the article body in the rich editor), and a neutral sans for everything they operate.
- **Layering:** surfaces are separated by soft layered shadows. Borders are kept for controls, where WCAG needs a 3:1 boundary.
- **Color:** one deep, muted accent, with semantic colors that sit in the same warm temperature.

The density is comfortable but not loose: 14 px UI text, 38 px controls and 56 px table rows. On a coarse pointer, every hit area grows to 44 px.

The references are Stripe's Dashboard, Notion, Craft and Mercury. Of these, only Stripe and Notion publish their principles; for Craft and Mercury I found only third-party write-ups (see [Sources](#sources)). From their published principles:

- **Stripe:** color scales built in a perceptual space, so that contrast is a property of the token, not of each use. Badges sit one step up the scale so that their text contrast holds across hues.
- **Notion:** standardized spacing with rhythm instead of baseline alignment. Lists stay compact while paragraphs get room.

## Accent: deep teal

`--primary` is `oklch(0.455 0.075 205)` (#0A626A) in light mode and `oklch(0.74 0.08 200)` (#69BABF) in dark mode.

- **Why teal, not ink blue:** blue is the color every admin panel and every info state already uses. Teal stays recognizable beside blue `info` and green `success`: hue 205 against 255 and 145. It keeps a white label at 6.9:1 without going near-black.
- **Why teal, not oxblood:** oxblood would collide with `danger`, and destructive actions must never look like the brand.
- **Why it fits the magazine:** deep teal on warm paper is an established editorial pairing (salmon-paper newspapers use exactly this contrast). It reads as "publication", not "SaaS".
- **Chroma:** it is held at 0.075, just inside the sRGB gamut at this lightness (computed, see below), so it stays muted rather than electric.

The Forge's own blue (P23, DS-02) stays a host choice. `Panel::colors` with one brand color derives `primary`, `primary-soft`, `primary-ink` and `ring` at the same L values used here, so any hue gets the same contrast guarantees. The specimen uses Halogen's default so that the three directions compare like with like.

## Palette

Every value is OKLCH, with its sRGB hex. The hex was converted with the standard OKLab → linear sRGB matrices, and every token was checked to be inside the sRGB gamut.

- **Text tokens:** `-ink` is a color for text and icons on a card, on the page or on its `-soft` tint. `-soft` is a tinted fill for badges and selected states. The bare name (`--success`) is the solid fill for buttons, dots and chart marks, with `--on-solid` as its label color.
- **Borders:** `--border` is decorative only: dividers between rows and around sections, exempt from SC 1.4.11. Every control boundary uses `--border-control`.

| Token | Light | Dark |
|---|---|---|
| `--background` | `oklch(0.975 0.009 80)` #FAF6F0 | `oklch(0.205 0.007 60)` #1A1614 |
| `--inset` | `oklch(0.95 0.011 78)` #F3EEE6 | `oklch(0.18 0.006 60)` #14110F |
| `--card` | `oklch(0.995 0.003 85)` #FEFDFB | `oklch(0.235 0.008 60)` #211D1A |
| `--popover` | `oklch(0.995 0.003 85)` #FEFDFB | `oklch(0.265 0.009 60)` #292421 |
| `--input` | `oklch(0.995 0.003 85)` #FEFDFB | `oklch(0.205 0.007 60)` #1A1614 |
| `--sidebar` | `oklch(0.955 0.011 78)` #F4EFE8 | `oklch(0.18 0.006 60)` #14110F |
| `--sidebar-accent` | `oklch(0.995 0.003 85)` #FEFDFB | `oklch(0.265 0.009 60)` #292421 |
| `--border` | `oklch(0.905 0.012 75)` #E4DFD7 | `oklch(0.31 0.01 60)` #342F2B |
| `--border-control` | `oklch(0.62 0.016 70)` #8D857C | `oklch(0.57 0.014 65)` #7D766F |
| `--ring` | `oklch(0.52 0.085 205)` #117780 | `oklch(0.72 0.085 200)` #5DB5BA |
| `--foreground` | `oklch(0.24 0.014 60)` #241E19 | `oklch(0.935 0.012 80)` #EEE9E1 |
| `--muted-foreground` | `oklch(0.5 0.016 65)` #6A625A | `oklch(0.735 0.015 75)` #AFA89F |
| `--primary` | `oklch(0.455 0.075 205)` #0A626A | `oklch(0.74 0.08 200)` #69BABF |
| `--primary-foreground` | `oklch(0.99 0.004 85)` #FDFCF9 | `oklch(0.205 0.02 200)` #0C1A1B |
| `--primary-soft` | `oklch(0.94 0.022 205)` #DBF0F2 | `oklch(0.3 0.04 200)` #113436 |
| `--selected` | `oklch(0.962 0.016 205)` #E7F6F8 | `oklch(0.275 0.026 200)` #182C2D |
| `--primary-ink` | `oklch(0.42 0.07 205)` #05585F | `oklch(0.79 0.08 200)` #79CACF |
| `--success` | `oklch(0.47 0.095 145)` #356938 | `oklch(0.76 0.12 145)` #7FC581 |
| `--success-soft` | `oklch(0.945 0.035 140)` #E1F3DD | `oklch(0.29 0.045 145)` #1C311D |
| `--success-ink` | `oklch(0.42 0.085 145)` #2C592F | `oklch(0.82 0.11 145)` #96D798 |
| `--warning` | `oklch(0.56 0.115 70)` #9F6713 | `oklch(0.8 0.12 75)` #EBB25F |
| `--warning-soft` | `oklch(0.95 0.045 85)` #FCEDCD | `oklch(0.3 0.045 70)` #3C2A13 |
| `--warning-ink` | `oklch(0.47 0.1 65)` #804D0C | `oklch(0.85 0.11 80)` #F4C677 |
| `--info` | `oklch(0.47 0.11 255)` #2B5C97 | `oklch(0.76 0.09 255)` #8AB4EA |
| `--info-soft` | `oklch(0.945 0.025 250)` #E1EFFD | `oklch(0.295 0.045 255)` #1D2D43 |
| `--info-ink` | `oklch(0.44 0.11 258)` #28528E | `oklch(0.82 0.08 255)` #A1C7F8 |
| `--danger` | `oklch(0.5 0.16 28)` #AC312A | `oklch(0.72 0.14 28)` #EF7F72 |
| `--danger-soft` | `oklch(0.95 0.025 30)` #FFE9E5 | `oklch(0.3 0.055 28)` #46221E |
| `--danger-ink` | `oklch(0.47 0.15 28)` #9E2D26 | `oklch(0.8 0.11 28)` #FDA296 |
| `--gray` | `oklch(0.5 0.014 65)` #69625B | `oklch(0.72 0.014 75)` #AAA49B |
| `--gray-soft` | `oklch(0.935 0.01 75)` #EDE9E2 | `oklch(0.3 0.009 65)` #312D29 |
| `--gray-ink` | `oklch(0.43 0.014 65)` #554E48 | `oklch(0.81 0.012 75)` #C6C0B9 |
| `--chart-1` | `oklch(0.52 0.085 205)` #117780 | `oklch(0.72 0.085 200)` #5DB5BA |
| `--chart-2` | `oklch(0.64 0.12 65)` #BE7B32 | `oklch(0.8 0.12 75)` #EBB25F |
| `--chart-3` | `oklch(0.5 0.11 330)` #864A81 | `oklch(0.72 0.11 330)` #CC8BC5 |
| `--chart-4` | `oklch(0.56 0.1 145)` #4C844F | `oklch(0.76 0.11 145)` #84C485 |
| `--chart-5` | `oklch(0.5 0.11 255)` #3464A0 | `oklch(0.72 0.1 255)` #79A7E2 |

Not in the computed set:

- `--on-solid`: #FEFDFB in light, `oklch(0.205 0.02 60)` in dark. It is the label on solid semantic fills.
- `--overlay`: `oklch(0.24 0.014 60 / 0.42)` in light, `oklch(0.1 0.005 60 / 0.62)` in dark.
- Avatar tints: four fixed pairs, 6.9–8.7:1.

### Contrast

Ratios are WCAG 2 relative-luminance contrast, computed by a script from the sRGB values above rather than estimated. The script is a Python OKLCH → OKLab → linear sRGB conversion plus the WCAG formula. axe then confirmed the rendered specimen.

**Text, 4.5:1 or more.** The lowest pair is a white label on solid `warning` in light mode, at 4.67. A warning button therefore uses `--on-solid`, never a lighter label.

| Foreground | Background | Light | Dark |
|---|---|---|---|
| `foreground` | `background` | 15.30 | 14.87 |
| `foreground` | `inset` | 14.26 | 15.56 |
| `foreground` | `card` | 16.20 | 13.84 |
| `foreground` | `popover` | 16.20 | 12.70 |
| `foreground` | `input` | 16.20 | 14.87 |
| `foreground` | `sidebar` | 14.40 | 15.56 |
| `muted-foreground` | `background` | 5.56 | 7.64 |
| `muted-foreground` | `inset` | 5.18 | 7.99 |
| `muted-foreground` | `card` | 5.89 | 7.11 |
| `muted-foreground` | `popover` | 5.89 | 6.52 |
| `muted-foreground` | `input` | 5.89 | 7.64 |
| `muted-foreground` | `sidebar` | 5.23 | 7.99 |
| `gray-ink` | `inset` | 7.08 | 10.42 |
| `primary-ink` | `selected` | 7.37 | 7.77 |
| `danger-ink` | `selected` | 6.63 | 7.51 |
| `foreground` | `primary-soft` | 13.93 | 11.08 |
| `foreground` | `selected` | 14.85 | 12.09 |
| `muted-foreground` | `selected` | 5.40 | 6.21 |
| `primary-foreground` | `primary` | 6.90 | 7.95 |
| `primary-ink` | `card` | 8.05 | 8.89 |
| `primary-ink` | `background` | 7.60 | 9.55 |
| `primary-ink` | `primary-soft` | 6.92 | 7.12 |
| `foreground` | `sidebar-accent` | 16.20 | 12.70 |
| `primary-ink` | `sidebar-accent` | 8.05 | 8.16 |
| `success-ink` | `success-soft` | 7.01 | 8.28 |
| `success-ink` | `card` | 8.02 | 9.93 |
| `success-ink` | `background` | 7.57 | 10.67 |
| `warning-ink` | `warning-soft` | 6.08 | 8.61 |
| `warning-ink` | `card` | 6.92 | 10.51 |
| `warning-ink` | `background` | 6.54 | 11.29 |
| `info-ink` | `info-soft` | 6.68 | 7.98 |
| `info-ink` | `card` | 7.69 | 9.59 |
| `info-ink` | `background` | 7.26 | 10.30 |
| `danger-ink` | `danger-soft` | 6.31 | 7.15 |
| `danger-ink` | `card` | 7.23 | 8.59 |
| `danger-ink` | `background` | 6.83 | 9.23 |
| `gray-ink` | `gray-soft` | 6.75 | 7.57 |
| `gray-ink` | `card` | 8.04 | 9.27 |
| `gray-ink` | `background` | 7.59 | 9.96 |
| `on-success` | `success` | 6.40 | 8.73 |
| `on-warning` | `warning` | 4.67 | 9.47 |
| `on-info` | `info` | 6.71 | 8.38 |
| `on-danger` | `danger` | 6.40 | 6.80 |

**Boundaries, focus rings and graphics, 3:1 or more.** The lowest pair is `border-control` against `inset` in light mode, at 3.15.

| Foreground | Background | Light | Dark |
|---|---|---|---|
| `border-control` | `selected` | 3.28 | 3.27 |
| `ring` | `popover` | 5.20 | 6.42 |
| `border-control` | `popover` | 3.57 | 3.43 |
| `border-control` | `card` | 3.57 | 3.74 |
| `border-control` | `background` | 3.38 | 4.02 |
| `border-control` | `input` | 3.57 | 4.02 |
| `border-control` | `inset` | 3.15 | 4.20 |
| `ring` | `card` | 5.20 | 7.00 |
| `ring` | `background` | 4.91 | 7.52 |
| `ring` | `inset` | 4.58 | 7.87 |
| `ring` | `sidebar` | 4.62 | 7.87 |
| `primary` | `card` | 6.96 | 7.47 |
| `primary` | `background` | 6.57 | 8.02 |
| `chart-1` | `card` | 5.20 | 7.00 |
| `chart-2` | `card` | 3.40 | 8.82 |
| `chart-3` | `card` | 6.24 | 6.43 |
| `chart-4` | `card` | 4.38 | 8.14 |
| `chart-5` | `card` | 5.94 | 6.72 |
| `success` | `card` | 6.40 | 8.13 |
| `warning` | `card` | 4.67 | 8.82 |
| `info` | `card` | 6.71 | 7.80 |
| `danger` | `card` | 6.40 | 6.33 |

For comparison, the audit's probe p4 measured checkbox borders at 1.26:1, the focus ring at about 1.5:1 and input borders at 2.58:1 (DS-09). Chart series 1–5 are each 3.4:1 or more against the card, so a series never relies on its neighbour to be seen.

## Surfaces and elevation

Five levels are defined once and shared by both themes. Elevation comes from shadow in light mode and from lightness in dark mode, where shadows barely read.

| Level | Light | Dark | Used for |
|---|---|---|---|
| `inset` | Below the page | Darkest | Wells: table hover, file rows, kbd, segmented tracks |
| `sidebar` | Same family as `inset` | = `inset` | The navigation column |
| `background` | Paper | Charcoal | The page |
| `card` | Near white, `--shadow-card` | +0.03 L, a hairline and a 1 px top highlight | Sections, widgets, tables |
| `popover` | = `card`, `--shadow-popover` | +0.06 L | Menus, toasts, dialogs (`--shadow-dialog`) |

The sidebar's dark tone is `inset`, not a separate blue-ish value. That fixes the mixed dark surfaces of DS-08. The demo's `--sidebar` override then sets one token, not a parallel palette.

The shadows are layered and warm-tinted: a 7 % ring, a 1–2 px contact shadow and a soft ambient shadow, all `rgb(35 28 22 / a)` so that they don't grey out the paper. Cards have no border.

## Type

| Role | Face | Size / line | Weight | Notes |
|---|---|---|---|---|
| Page title (h1) | Newsreader | 34/40 (30/36 below `sm`) | 500 | `opsz` 48, −0.015em |
| Section, widget and dialog titles | Newsreader | 20/26, dialog 22/28 | 500 | |
| Stat value | Newsreader | 36/42 | 500 | Lining, tabular figures |
| Rich-editor body | Newsreader | 17/28 | 400 | WYSIWYG with the magazine; measure capped at 72ch |
| UI text, table cells | Inter | 14/20 | 400–550 | Optical sizing on |
| Labels | Inter | 13.5 | 550 | Required `*` in `danger-ink` |
| Meta, helper text, table secondary | Inter | 13/18, 12.5/17 | 400 | `muted-foreground` |
| Overlines (nav groups, eyebrows) | Inter | 11.5/16 | 600 | Uppercase, +0.06em |
| Code, slugs, handles | JetBrains Mono | 12.5–13.5 | 400–500 | |
| Inputs | Inter | 14, 16 on a coarse pointer | 400 | 16 px stops iOS from zooming on focus |

The fonts, checked against `google/fonts`'s `METADATA.pb` and `OFL.txt` and the projects' READMEs:

- **Newsreader** by Production Type, SIL OFL 1.1. A variable font with `opsz` 6–72 and `wght` 200–800, "intended for continuous on-screen reading in content-rich environments". It covers Vietnamese, which The Forge's `vi` locale needs.
- **Inter** by Rasmus Andersson, SIL OFL 1.1. A variable font with `opsz` 14–32 and `wght` 100–900. It is Filament's default, so hosts know it, and it has tabular figures and Vietnamese.
- **JetBrains Mono**, SIL OFL 1.1.

All three are self-hostable woff2 files. For `Panel::font(..)` (DS-03), Halogen would ship them in `dist/` and serve them same-origin, so CSP needs no `font-src` exception. The specimen loads them from Google Fonts only because it is a single static file. The serif is optional by design: `Panel::font(..).serif(None)` falls back to the sans everywhere, and the hierarchy still holds by size and weight.

## Radius

| Token | Value | Used for |
|---|---|---|
| `--radius-sm` | 6 px | Badges, chips, tags, small buttons inside controls |
| `--radius-md` | 8 px | Buttons, inputs, selects, nav items, file rows |
| `--radius-lg` | 10 px | Cards, toasts |
| `--radius-xl` | 14 px | Dialogs; 18 px top corners on bottom drawers |

Pills (fully round) are used only for removable filter chips and counts, so that they read as tokens, not buttons.

## Density

| Token | Fine pointer | Coarse pointer (`@media (pointer: coarse)`) |
|---|---|---|
| `--control-h` (buttons, inputs, selects) | 38 px | 44 px |
| `--control-h-sm` (row actions, pagination, toolbar icons) | 32 px | 44 px |
| `--hit` (invisible hit area of checkboxes, radios, switches, chip ×) | 24 px | 44 px |
| `--row-h` (table rows) | 56 px | 60 px |
| `--input-text` | 14 px | 16 px |
| Rich-editor toolbar buttons | 32 px | 44 px |

Checkboxes and radios stay 18 px visually and get their hit area from a centered pseudo-element, so a coarse pointer doesn't make forms look bloated. Spacing is a 4 px scale: 4, 8, 12, 16, 20, 24, 32, 40 and 64.

- **Page padding:** 40 px on desktop, 24 px on tablets and 16 px on phones.
- **Rhythm:** 24 px between sections and 20 px between fields. A label sits 6 px from its control.
- **Width:** content is capped at 1240 px (PNL-02).

Density presets for P42 and P48 are overrides of these five variables. A `compact` preset would be 32/28/24/44 px with 13 px text. That matches Filament's advice to compact only from `sm` up and keep mobile spacing.

## Iconography

Keep **Lucide** at 16 px with a 1.75 stroke: 14 px inside small buttons and 18 px in the top bar. Its rounded caps match Inter and the soft radius, it is what Halogen ships today, and `Panel::icons(..)` (DS-06) can swap aliases without changing the grid. Icons inherit `currentColor`; navigation icons are `muted-foreground` and turn `primary-ink` on the active item. Icons never carry meaning alone: stage badges have text, and the external-link glyph in the navigation has an accessible label.

## Motion

| Token | Value | Used for |
|---|---|---|
| `--duration-fast` | 120 ms | Hover, press, color changes |
| `--duration-base` | 180 ms | Switches, overlay fade, popovers |
| `--duration-slow` | 260 ms | Dialog rise, drawer and sidebar slide, toast in |
| `--ease-out` | `cubic-bezier(0.2, 0.8, 0.2, 1)` | Entering: a calm deceleration, no bounce |
| `--ease-in` | `cubic-bezier(0.4, 0, 1, 1)` | Leaving, at about 0.7× the duration |

- **Dialogs:** they rise 8 px and scale from 0.985. Nothing zooms more than that.
- **Charts:** they don't animate their data in. A chart that redraws on a filter change crossfades.
- **Pressed buttons:** they move 0.5 px.
- **Reduced motion (DS-11):** with `prefers-reduced-motion: reduce`, every duration token becomes 0 and transitions are removed. Dialogs, drawers, toasts and the sidebar keep only a 120 ms opacity fade, so a state change is still visible. This covers slides, zooms, pulses and chart animations, which is what the P44 acceptance test checks.

## Components

**Sidebar.** The sidebar sits on the `sidebar` tone and has no border.

- **Brand:** a monogram (DS-07) beside the brand name in Newsreader 19/600. The monogram is the brand's first letter, in the display face, in a 32 px `primary` square with a 9 px radius. It replaces the generic hexagon whenever there is no logo.
- **Groups:** labels are 11.5 px overlines. Every group is collapsible by one rule (UX-12), with its chevron shown on hover or focus.
- **Items:** items are 34 px (44 px on a coarse pointer), with a 16 px muted icon. The active item is a raised `sidebar-accent` pill with `--shadow-raised` and a `primary-ink` icon, rather than a colored fill.
- **Counts and links:** counts such as Comments' 40 are `warning-soft` pills. External links end with an external-link glyph.
- **Account:** the user sits at the foot, with their role under their name.
- **Below `lg`:** the sidebar is off-canvas, 300 px wide or 86 vw at most, over the dim overlay.

**Top bar.** It is sticky and 56 px high, on an opaque `background` with a bottom hairline, and carries the breadcrumbs. Search is a field-shaped trigger with ⌘K that opens P12's palette (UX-08). The bell has an unread dot. Below `sm`, the search collapses to an icon and the breadcrumbs keep only the current page.

**Page header.**

- **Title:** a Newsreader title with a one-line description, and an optional overline eyebrow ("Edit post", the date on the dashboard).
- **Meta line:** a record's header adds the stage badge, the publish state and the last save.
- **Actions:** secondary actions are outlined; the one primary action is solid teal. Below `sm`, secondary actions fold into a ⋯ button and the primary action fills the row.

**Tables.**

- **Layout:** the table sits in a card with no outer border.
- **Header:** 12 px semibold muted header cells, sticky inside the table's own scroll area, so the page never scrolls sideways (PNL-01). The sorted column is in `foreground` with its arrow.
- **Rows:** separated by `--border` hairlines. Hover tints the row toward `inset`. A selected row gets `--selected` and a 2 px `primary` inset bar on its leading edge, so selection is visible without color alone (TBL-03).
- **Cell content:** the title cell has the title at 550 weight over a one-line muted excerpt. Authors have initials avatars, and categories read "News › Releases". Stages are badges, tags are neutral chips, and dates use one format, "6 Aug 2026" (UX-10).
- **Empty values and money:** an empty value is a muted "—" with a screen-reader label. Money is right-aligned in tabular figures ("₫2,500,000").
- **Toolbar and bulk actions:** the toolbar is the search, a Filters button with a count and the My posts switch. Active filters are removable pills on their own row, so the toolbar never wraps or moves (TBL-53). Selecting rows swaps the toolbar for a bulk bar of the same height on `--selected`, with the count, Publish selected, Delete and Select all 60, so the rows never shift (ACT-19). The header checkbox shows the indeterminate state (TBL-04).
- **Row actions:** icon buttons, 32 px or 44 px.
- **Pagination:** "Showing 1–12 of 60", rows per page, and numbered pages with the current one on `primary-soft`.
- **Columns by width:** they drop by priority. Tags go below 1536 px, and category and published date below 1024 px.
- **Below `sm`:** each row becomes a stacked item: checkbox, title, then avatar · author · category, then the stage badge, date and fee, with a 44 px ⋯ menu (TBL-05). Filament presents rows as stacked content on small screens too.

**Forms.**

- **Layout:** a two-column page from 1280 px, with the main sections in a fluid column and a 340 px aside for the publishing state (LAY-01). Sections are cards with a Newsreader title and a one-line description. Fields sit in a two-column grid that becomes one column below `sm`.
- **Labels and inputs:** labels are 13.5/550 with a required `*` (FRM-05) and an "Optional" hint on the right where it helps. Inputs have a `border-control` boundary, and focus is a 2 px `ring` plus an 18 % halo.
- **Errors:** the field gets a `danger` boundary and a message with an icon above the helper text, linked with `aria-describedby`. The specimen shows the Excerpt's "A post needs an excerpt before it's ready."
- **Pickers:** selects show rich values, such as the stage badge or the reviewer's avatar and email. Date pickers are field-shaped buttons with a calendar icon, the value in "9 Dec 2026, 09:00" form and the time zone as a suffix, with no native seconds (FLD-07).
- **Tags:** tags are `primary-soft` chips inside the input. Prefixes and suffixes ("₫", "min") are separated by a hairline, so they don't read as typed text (FLD-05).
- **Rich editor:** its toolbar is grouped by dividers and never wraps. Below `sm`, low-priority tools move into a ⋯ menu (EDT-04). The body is set in Newsreader so writers see the magazine's type, and the footer has the word count and autosave time.
- **File upload:** the current file is a row with a thumbnail and Replace and Remove buttons, above a dashed drop zone.
- **Choices:** visibility uses radio cards (the selected card is outlined in `primary` on `--selected`). Comments use a segmented control, and Published a switch that turns `success` when on.
- **Sticky actions:** the form's actions are a sticky bar on an opaque `background` (UX-06): "Unsaved changes" on the left in `warning-ink` with a dot, and Cancel and Save changes ⌘S on the right. Below `sm`, the save button fills the row.
- **Relation managers:** they follow the form as their own titled section with Attach and New buttons. A lone manager is a heading, not a single tab (RM-04).

**Badges.** Badges are 22 px high with a 6 px radius, 12/600 text and a 6 px leading dot in the solid color, on the `-soft` fill with `-ink` text (all 6–8:1).

- **Stages** (`stage_colors`): Pitch `gray`, In review `warning`, Ready `success`.
- **Uncolored values:** Draft has no color in the demo, so it is an outline badge with a hollow dot. An uncolored value still reads as a state, distinct from Pitch.

**Toasts.** They appear bottom-right (full width less 16 px below `sm`), 380 px wide, on `popover` with `--shadow-popover`.

- **Content:** a status icon in a `-soft` circle, a semibold title, a muted body, text actions in `primary-ink`, and a dismiss button.
- **Motion:** they rise 12 px over 260 ms.
- **Example:** the specimen shows the real Publish result, "Published." with the post's title and "View post". It is persistent, as the action sets it.
- **Accessibility:** they are announced through `role="status"`.

**Modals and drawers.**

- **Overlay:** a plain `--overlay` dim with no `backdrop-filter` (DS-12).
- **Dialog:** `popover` with `--shadow-dialog` and a 14 px radius, at most 480 px wide for confirmations. The header has a 40 px tinted icon disc, a Newsreader title and a description that names the record ("Property-based testing: what changed goes live on the website. An Pham finds it in their notifications."). The body holds the action's fields (Publish at, "Leave it empty to publish now."). The footer is tinted, with Cancel and the confirm action.
- **Destructive confirmations:** they use a `danger` disc and button.
- **Below `sm`:** every dialog becomes a bottom drawer (DS-13): full width, with an 18 px top radius and a grabber. It is sized in `dvh` (at most 92 dvh) and pads for the safe area, and its buttons stack full-width with the confirm action on top. Long forms (manager create, Change author) take the full screen instead. The background is `inert` while a dialog is open, and focus returns to the trigger on close (PNL-23).
- **Slide-overs:** they use the same surface from the right, at most 480 px wide.

**Charts.**

- **Series:** `chart-1`…`chart-5`, each 3:1 or more against the card, in a fixed order: teal, ochre, plum, moss, ink.
- **Axes:** gridlines in `--border` and the zero line in `border-control`, with tick labels at 11 px, tabular and muted. Dates use the panel's formatter (WID-07, UX-10).
- **Daily counts:** drawn as columns with a muted 7-day average line, not a spline through integers, which drew false peaks in the audit's chart.
- **Doughnuts:** they have the total in Newsreader in the hole and a legend with values.
- **Accessibility:** every chart has a text summary as its accessible name and keeps "Show the data".

**Dashboard.** The header is a greeting in Newsreader with the date as an eyebrow. The filters collapse into one date-range button (WID-03). Stat cards are links with a corner arrow when they lead somewhere (WID-08), with Newsreader values, a trend in `success-ink`, a cumulative sparkline and a second line that fills the card. The table widget uses the list's table and its stacked form below `sm`.

## How the direction answers DS-01–DS-13

| ID | Gap | Answer in this direction |
|---|---|---|
| DS-01 | Semantic colors hard-coded | `primary`, `success`, `warning`, `info`, `danger` and `gray` are tokens in both themes, each as solid, `-soft`, `-ink` and `--on-solid`. Badges, buttons, toasts, counts and charts read only these. `Colors::success(..)` and the rest set the solid hue; the other three steps are derived at fixed L. |
| DS-02 | No palette from one brand color | The L and C ladder of each family (solid 0.455–0.56, ink 0.42–0.47, soft 0.94–0.95 in light; solid 0.72–0.80, ink 0.79–0.85, soft 0.29–0.30 in dark) is the generator. `Colors::register(name, hue)` applies it to any hue and clamps chroma to the gamut, so a registered color gets the same contrast table. This is Stripe's "same lightness curve per hue" approach. |
| DS-03 | Hard-coded font | Three roles: `sans` (Inter), `serif` (Newsreader, display only) and `mono` (JetBrains Mono), each OFL and self-hosted. `Panel::font(..)` sets each one, and `serif(None)` opts out. |
| DS-04 | Host components lack utilities and primitives | The tokens are plain CSS custom properties named as above, so a host's Tailwind preset maps `bg-card`, `text-muted-foreground`, `border-control`, `ring` and `shadow-card` one to one. The direction adds no utility that a host can't compile. |
| DS-05 | No stable CSS hooks | The specimen's structure (layout, sidebar, top bar, page header, card, table, toolbar, bulk bar, form section, form actions, dialog, toast) is the set of frozen `data-halogen-*` hooks. Each is one element with one token-driven style. |
| DS-06 | Icons can't be replaced | Lucide is kept, with every icon referenced by alias in one sprite. `Panel::icons(..)` swaps an alias without a layout change, because every slot is a fixed 14, 16 or 18 px box. |
| DS-07 | A generic hexagon without a logo | The serif monogram in a `primary` square, or no mark at all. |
| DS-08 | Mixed dark surfaces | Five surface levels from one warm neutral (hue 60, C 0.006–0.009). The sidebar is `inset`, and the demo's override sets that token. |
| DS-09 | Non-text contrast under 3:1 | `border-control` is 3.15–4.20:1 on every surface it meets, the ring 4.58–7.87:1, and checkbox, radio and switch boundaries use `border-control`. A computed table is above, and axe reports no violations. |
| DS-10 | Touch targets | `pointer: coarse` raises the control, small-control and hit-area tokens to 44 px, and inputs to 16 px text. Checkboxes, radios, switches and chip × buttons get invisible 44 px hit areas. Nothing is under 24 px on a fine pointer. |
| DS-11 | Reduced motion ignored | Motion tokens become 0 under `prefers-reduced-motion`. Overlays keep a 120 ms fade, and charts never animate their data in. |
| DS-12 | Blurred backdrops | A plain `--overlay` dim (42 % warm ink in light, 62 % near-black in dark) with no blur. |
| DS-13 | Centered dialogs on phones, sized in `vh` | Below `sm`, dialogs are bottom drawers sized in `dvh` with safe-area padding and stacked full-width buttons. Long forms go full screen. |

## Self-check

The specimen was checked with Playwright Chromium:

- **Pages and sizes:** each page plus the open Publish dialog, at 1440×900 and 390×844 (2×, touch, coarse pointer), in light and dark.
- **Screenshots:** the fold and the full page.
- **axe-core:** 4.x via `@axe-core/playwright`, with the WCAG 2.0, 2.1 and 2.2 A and AA rules and best practices.

| Viewport | Light | Dark |
|---|---|---|
| 1440 × 900: Posts, Post edit, Dashboard, Publish dialog | 0 violations | 0 violations |
| 390 × 844: Posts, Post edit, Dashboard, Publish drawer | 0 violations | 0 violations |

## Trade-offs

- **Two type families mean a second font download.** Newsreader appears only in titles, stats and the editor, so the panel can preload Inter alone and load Newsreader with `font-display: swap`.
- **A serif in an admin panel is a choice, not a default.** It suits a content-heavy panel like The Forge best. A host with a data-dense panel can drop it with `serif(None)`, and the system still holds by size and weight.
- **Warm neutrals tint everything.** A host's own photography and brand colors sit on paper, not pure white. Cards stay near white (C 0.003) so that images read true.
- **The dark primary is light teal (#69BABF) with a dark label.** It is quieter than a saturated button, but a primary action in dark mode is less loud than in light mode.

## Sources

- Stripe, "Designing accessible color systems": https://stripe.com/blog/accessible-color-systems. It covers perceptual scales, the same lightness curve across hues, "5 steps apart" for text contrast, and badges one step up.
- Stripe Apps, "Style your app": https://docs.stripe.com/stripe-apps/style. It covers the 4 px spacing scale (2/4/8/16/24/32/48) and token-only styling.
- Notion, "Updating the design of Notion pages": https://www.notion.com/blog/updating-the-design-of-notion-pages. It covers standardized spacing instead of baseline alignment, compact lists and roomier paragraphs.
- Production Type, Newsreader README: https://github.com/productiontype/Newsreader. It describes on-screen reading, Vietnamese support and the OFL.
- google/fonts `ofl/newsreader`, `ofl/inter` and `ofl/jetbrainsmono`: `METADATA.pb` and `OFL.txt` for licenses and axes.
- Filament 6 styling docs: `.claude/references/filament-6.x/docs/08-styling/` (the six default colors with 50–950 OKLCH shades, `font()`, CSS hooks, icon aliases, the compact theme's "only from `sm`" advice and stacked table rows on small screens).
- Mercury and Craft publish no first-party design principles that I could find. Third-party analyses (for example blakecrosley.com's guide to Mercury) describe calibrated weights, shadows and a custom display face. I used them only as a feel reference.
- Audit inputs: `docs/research/v1-audit-2026-12-04.md` §4 and the screenshots in `.claude/audit/2026-12-04/ui-desktop/` (`dashboard-*`, `res-posts-index-*`, `res-posts-edit-*`).
