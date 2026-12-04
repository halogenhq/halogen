# Direction: Precision

Specimen: [`../specimens/precision.html`](../specimens/precision.html). It is one static file with the Posts list, the Post edit form and the Dashboard of The Forge, in light and dark, at desktop and phone widths. A spec bar at the top switches the page and the theme and opens the Publish modal and the toast. URL parameters (`?page=edit&theme=dark&modal=1`) open each state directly.

## Principle

Precision treats the panel as an instrument for people who spend their working day in it. Surfaces are neutral graphite with only a trace of blue in them. One cool accent marks what you can act on and what is selected, and nothing else. Separation comes from 1 px hairlines, not shadows or tints. Type is compact Inter with tabular figures, so the columns of numbers, dates and fees line up. Motion only confirms that something changed. Accessibility is a structural part of that precision, not decoration: every text pair passes 4.5:1, every control boundary and focus ring passes 3:1 in both themes, and the same layout grows to 44 px targets on a coarse pointer. Linear (an LCH-built theme, Inter Display headings, a dense sidebar), Vercel's Geist (a gray scale, 6 px everyday radius, materials by elevation) and GitHub Primer (control-size primitives, tabular data) set the bar. Precision copies none of their branding.

## Accent: Forge cobalt, `oklch(0.505 0.2 268)` (`#3654d5`)

- **One hue, 268, between Tailwind's blue-600 (≈263) and indigo-600 (≈277).** The hue is cool enough to read as "interactive" next to the graphite neutrals (hue 265, chroma ≤ 0.014), so the accent and the neutrals feel like one family.
- **It stays clear of the semantic hues.** Info moves to cyan (225) so that it can't be mistaken for the primary. Success (152), warning (75) and danger (25) sit far away on the hue wheel.
- **It fits The Forge.** The seed's News blue (`#1d4ed8`) is the nearest category colour, so the demo needs no brand override to look right. DS-02's "The Forge's blue" lands on the same token.
- **It holds contrast in both themes without a second hue.** White text on the light accent is 6.04:1, and 4.88:1 on the dark accent. Links use a separate `--primary-text` slot: 6.66:1 on a light card and 8.25:1 on a dark one.

## Palette

The values are authored in OKLCH and shipped as sRGB hex. Every hex is the gamut-checked conversion; tints that would clip were brought inside sRGB by lowering their chroma. `--overlay` is `rgb(15 18 22 / 0.44)` in light and `rgb(0 0 0 / 0.6)` in dark: a plain dim with no blur (DS-12). Shadows are listed under *Surfaces*.

| Token | Light hex | Light oklch | Dark hex | Dark oklch |
|---|---|---|---|---|
| **Surfaces** | | | | |
| `--background` | `#f8f9fb` | `oklch(0.982 0.003 265)` | `#0d0e11` | `oklch(0.165 0.005 265)` |
| `--inset` | `#f2f4f6` | `oklch(0.966 0.004 265)` | `#121315` | `oklch(0.185 0.005 265)` |
| `--card` | `#ffffff` | `oklch(1 0 0)` | `#16171a` | `oklch(0.205 0.006 265)` |
| `--popover` | `#ffffff` | `oklch(1 0 0)` | `#1c1e21` | `oklch(0.235 0.007 265)` |
| `--input` | `#ffffff` | `oklch(1 0 0)` | `#121417` | `oklch(0.19 0.006 265)` |
| `--sidebar` | `#f8f9fb` | `oklch(0.982 0.003 265)` | `#0d0e11` | `oklch(0.165 0.005 265)` |
| **Lines and focus** | | | | |
| `--border` | `#e2e4e7` | `oklch(0.918 0.005 265)` | `#26282c` | `oklch(0.275 0.008 265)` |
| `--border-strong` | `#83868e` | `oklch(0.62 0.012 265)` | `#656970` | `oklch(0.52 0.012 265)` |
| `--input-border` | `#868991` | `oklch(0.63 0.012 265)` | `#6a6d74` | `oklch(0.535 0.012 265)` |
| `--ring` | `#4364df` | `oklch(0.55 0.19 268)` | `#7699fb` | `oklch(0.7 0.15 268)` |
| `--sidebar-border` | `#e2e4e7` | `oklch(0.918 0.005 265)` | `#212327` | `oklch(0.255 0.008 265)` |
| **Text** | | | | |
| `--foreground` | `#17191f` | `oklch(0.215 0.012 265)` | `#eff0f3` | `oklch(0.955 0.004 265)` |
| `--muted-foreground` | `#61656d` | `oklch(0.505 0.014 265)` | `#9ea2a9` | `oklch(0.71 0.012 265)` |
| `--sidebar-foreground` | `#32353c` | `oklch(0.33 0.012 265)` | `#c1c4c9` | `oklch(0.82 0.008 265)` |
| `--sidebar-muted` | `#60636a` | `oklch(0.5 0.012 265)` | `#8f929a` | `oklch(0.66 0.012 265)` |
| `--sidebar-accent` | `#e7e9ee` | `oklch(0.935 0.006 265)` | `#1f2024` | `oklch(0.245 0.008 265)` |
| `--sidebar-accent-foreground` | `#111419` | `oklch(0.19 0.012 265)` | `#f4f5f7` | `oklch(0.97 0.003 265)` |
| `--inverse` | `#17191f` | `oklch(0.215 0.012 265)` | `#eff0f3` | `oklch(0.955 0.004 265)` |
| `--inverse-foreground` | `#ffffff` | `oklch(1 0 0)` | `#0d0e11` | `oklch(0.165 0.005 265)` |
| **Primary** | | | | |
| `--primary` | `#3654d5` | `oklch(0.505 0.2 268)` | `#4366e8` | `oklch(0.56 0.2 268)` |
| `--primary-foreground` | `#fbfcfe` | `oklch(0.99 0.003 268)` | `#ffffff` | `oklch(1 0 0)` |
| `--primary-hover` | `#2c46be` | `oklch(0.455 0.19 268)` | `#3756d6` | `oklch(0.51 0.2 268)` |
| `--primary-subtle` | `#ebf0fd` | `oklch(0.955 0.019 268)` | `#18213b` | `oklch(0.255 0.05 268)` |
| `--primary-text` | `#324fcf` | `oklch(0.49 0.2 268)` | `#90aefe` | `oklch(0.76 0.12 268)` |
| **Semantic** | | | | |
| `--success` | `#1e8347` | `oklch(0.54 0.13 152)` | `#329d5a` | `oklch(0.62 0.14 152)` |
| `--success-foreground` | `#ffffff` | `oklch(1 0 0)` | `#051309` | `oklch(0.17 0.03 152)` |
| `--success-subtle` | `#def9e4` | `oklch(0.958 0.04 152)` | `#112d1a` | `oklch(0.27 0.05 152)` |
| `--success-text` | `#126635` | `oklch(0.45 0.11 152)` | `#71d790` | `oklch(0.8 0.14 152)` |
| `--warning` | `#efa30f` | `oklch(0.77 0.16 75)` | `#f2ab35` | `oklch(0.79 0.15 75)` |
| `--warning-foreground` | `#331b06` | `oklch(0.25 0.05 60)` | `#2b1401` | `oklch(0.22 0.05 60)` |
| `--warning-subtle` | `#fff3d6` | `oklch(0.965 0.04 88)` | `#3b260c` | `oklch(0.29 0.05 70)` |
| `--warning-text` | `#8d4f0c` | `oklch(0.49 0.11 60)` | `#fac463` | `oklch(0.85 0.13 80)` |
| `--info` | `#127d9d` | `oklch(0.55 0.1 225)` | `#1aa1c9` | `oklch(0.66 0.12 225)` |
| `--info-foreground` | `#ffffff` | `oklch(1 0 0)` | `#011219` | `oklch(0.17 0.03 225)` |
| `--info-subtle` | `#e1f6ff` | `oklch(0.96 0.025 225)` | `#012b39` | `oklch(0.27 0.05 225)` |
| `--info-text` | `#0c6383` | `oklch(0.47 0.09 230)` | `#70ccee` | `oklch(0.8 0.1 225)` |
| `--danger` | `#c9222b` | `oklch(0.54 0.2 25)` | `#d53136` | `oklch(0.575 0.2 25)` |
| `--danger-foreground` | `#ffffff` | `oklch(1 0 0)` | `#ffffff` | `oklch(1 0 0)` |
| `--danger-subtle` | `#feeeee` | `oklch(0.962 0.017 20)` | `#451819` | `oklch(0.28 0.07 22)` |
| `--danger-text` | `#b71824` | `oklch(0.5 0.19 25)` | `#f89996` | `oklch(0.78 0.115 22)` |
| `--gray` | `#656970` | `oklch(0.52 0.012 265)` | `#7d8088` | `oklch(0.6 0.012 265)` |
| `--gray-foreground` | `#ffffff` | `oklch(1 0 0)` | `#0c0d0f` | `oklch(0.16 0.005 265)` |
| `--gray-subtle` | `#eff0f3` | `oklch(0.955 0.004 265)` | `#25262a` | `oklch(0.27 0.007 265)` |
| `--gray-text` | `#4f5359` | `oklch(0.44 0.012 265)` | `#c1c4c9` | `oklch(0.82 0.008 265)` |
| **Charts** | | | | |
| `--chart-1` | `#3e5ed8` | `oklch(0.53 0.19 268)` | `#668af9` | `oklch(0.66 0.17 268)` |
| `--chart-2` | `#1d9999` | `oklch(0.62 0.1 195)` | `#36baba` | `oklch(0.72 0.11 195)` |
| `--chart-3` | `#d27908` | `oklch(0.66 0.15 62)` | `#f0a646` | `oklch(0.78 0.14 70)` |
| `--chart-4` | `#c34189` | `oklch(0.58 0.18 350)` | `#e670ac` | `oklch(0.7 0.16 350)` |
| `--chart-5` | `#7c808a` | `oklch(0.6 0.015 265)` | `#828690` | `oklch(0.62 0.015 265)` |

### How a palette comes from one brand colour (DS-02)

Each colour has five fixed slots: solid, foreground-on-solid, hover, subtle (badge or selection background) and text (on card or subtle). `Colors::register(name, brand)` keeps the brand's hue and chroma and puts each slot at a fixed lightness:

| Slot | Light L | Dark L |
|---|---|---|
| solid | 0.505–0.54 | 0.56–0.66 |
| hover | 0.455 | 0.51 |
| subtle | 0.955–0.965 | 0.255–0.29 |
| text | 0.45–0.5 | 0.76–0.85 |

Chroma is clamped to sRGB. The foreground-on-solid is white or the near-black graphite, whichever passes. The token contrast test (T44.3) then nudges each slot's L until every pair below passes. Warning is the exception: its solid is light, so its foreground is dark brown.

## Contrast

The ratios below are computed with the WCAG 2.x relative-luminance formula on the shipped hex values, by script, not estimated. Every text pair is at least 4.5:1. Every control boundary, selected-state fill, focus ring and chart mark is at least 3:1 (SC 1.4.11 Non-text Contrast, AA).

- **Decorative hairlines are exempt, and named so.** The 1 px `--border` between rows, around cards and under the top bar separates content but isn't needed to find or operate a control, so SC 1.4.11 doesn't apply. Its ratio is listed for honesty. Anything that *is* a control's only boundary uses `--input-border` (inputs, checkboxes, radios, the switch track) or `--border-strong` (dashed filter chips, the upload drop zone).
- **The warning solid is fill only.** At 2.12:1 on a light card, `--warning` is used only as a status dot and meter fill, always next to a text label in `--warning-text`, which passes.

| Pair (foreground on background) | Kind | Minimum | Light | Dark |
|---|---|---|---|---|
| `foreground` on `background` | text | 4.5:1 | 16.68 | 16.94 |
| `foreground` on `card` | text | 4.5:1 | 17.57 | 15.73 |
| `foreground` on `inset` | text | 4.5:1 | 15.93 | 16.31 |
| `foreground` on `popover` | text | 4.5:1 | 17.57 | 14.66 |
| `foreground` on `input` | text | 4.5:1 | 17.57 | 16.19 |
| `muted-foreground` on `background` | text | 4.5:1 | 5.55 | 7.53 |
| `muted-foreground` on `card` | text | 4.5:1 | 5.85 | 6.99 |
| `muted-foreground` on `inset` | text | 4.5:1 | 5.30 | 7.25 |
| `muted-foreground` on `popover` | text | 4.5:1 | 5.85 | 6.52 |
| `muted-foreground` on `input` | text | 4.5:1 | 5.85 | 7.20 |
| `primary-foreground` on `primary` | text | 4.5:1 | 6.04 | 4.88 |
| `primary-foreground` on `primary-hover` | text | 4.5:1 | 7.50 | 6.06 |
| `primary-text` on `card` | text | 4.5:1 | 6.66 | 8.25 |
| `primary-text` on `background` | text | 4.5:1 | 6.32 | 8.89 |
| `primary-text` on `primary-subtle` | text | 4.5:1 | 5.84 | 7.33 |
| `success-foreground` on `success` | text | 4.5:1 | 4.78 | 5.53 |
| `success-text` on `success-subtle` | text | 4.5:1 | 6.31 | 8.36 |
| `success-text` on `card` | text | 4.5:1 | 7.05 | 10.09 |
| `warning-foreground` on `warning` | text | 4.5:1 | 7.63 | 8.85 |
| `warning-text` on `warning-subtle` | text | 4.5:1 | 5.85 | 8.95 |
| `warning-text` on `card` | text | 4.5:1 | 6.45 | 11.22 |
| `info-foreground` on `info` | text | 4.5:1 | 4.72 | 6.34 |
| `info-text` on `info-subtle` | text | 4.5:1 | 6.02 | 8.22 |
| `info-text` on `card` | text | 4.5:1 | 6.71 | 9.87 |
| `danger-foreground` on `danger` | text | 4.5:1 | 5.60 | 4.86 |
| `danger-text` on `danger-subtle` | text | 4.5:1 | 5.89 | 7.15 |
| `danger-text` on `card` | text | 4.5:1 | 6.63 | 8.53 |
| `gray-foreground` on `gray` | text | 4.5:1 | 5.51 | 4.92 |
| `gray-text` on `gray-subtle` | text | 4.5:1 | 6.79 | 8.64 |
| `gray-text` on `card` | text | 4.5:1 | 7.74 | 10.25 |
| `sidebar-foreground` on `sidebar` | text | 4.5:1 | 11.66 | 11.04 |
| `sidebar-accent-foreground` on `sidebar-accent` | text | 4.5:1 | 15.19 | 14.92 |
| `sidebar-muted` on `sidebar` | text | 4.5:1 | 5.71 | 6.20 |
| `primary-text` on `sidebar-accent` | text | 4.5:1 | 5.48 | 7.50 |
| `input-border` on `input` | boundary | 3:1 | 3.50 | 3.56 |
| `input-border` on `card` | boundary | 3:1 | 3.50 | 3.46 |
| `input-border` on `background` | boundary | 3:1 | 3.32 | 3.72 |
| `input-border` on `inset` | boundary | 3:1 | 3.17 | 3.59 |
| `input-border` on `popover` | boundary | 3:1 | 3.50 | 3.22 |
| `primary` on `primary-subtle` | boundary | 3:1 | 5.44 | 3.26 |
| `ring` on `primary-subtle` | focus | 3:1 | 4.46 | 5.85 |
| `inverse-foreground` on `inverse` | text | 4.5:1 | 17.57 | 16.94 |
| `border-strong` on `card` | boundary | 3:1 | 3.64 | 3.25 |
| `border-strong` on `inset` | boundary | 3:1 | 3.30 | 3.37 |
| `ring` on `card` | focus | 3:1 | 5.09 | 6.59 |
| `ring` on `background` | focus | 3:1 | 4.83 | 7.10 |
| `ring` on `inset` | focus | 3:1 | 4.62 | 6.83 |
| `ring` on `sidebar` | focus | 3:1 | 4.83 | 7.10 |
| `ring` on `popover` | focus | 3:1 | 5.09 | 6.14 |
| `primary` on `card` | boundary | 3:1 | 6.20 | 3.67 |
| `success` on `card` | boundary | 3:1 | 4.78 | 5.21 |
| `danger` on `card` | boundary | 3:1 | 5.60 | 3.69 |
| `gray` on `card` | boundary | 3:1 | 5.51 | 4.54 |
| `chart-1` on `card` | graphic | 3:1 | 5.53 | 5.61 |
| `chart-2` on `card` | graphic | 3:1 | 3.46 | 7.59 |
| `chart-3` on `card` | graphic | 3:1 | 3.24 | 8.75 |
| `chart-4` on `card` | graphic | 3:1 | 4.73 | 6.21 |
| `chart-5` on `card` | graphic | 3:1 | 3.95 | 4.92 |
| `foreground` on `primary-subtle` | text | 4.5:1 | 15.41 | 13.97 |
| `muted-foreground` on `primary-subtle` | text | 4.5:1 | 5.13 | 6.21 |
| `sidebar-muted` on `sidebar-accent` | text | 4.5:1 | 4.95 | 5.23 |
| `primary-text` on `inset` | text | 4.5:1 | 6.04 | 8.56 |
| `border` on `card` | decorative | none (decorative) | 1.27 | 1.21 |
| `border` on `background` | decorative | none (decorative) | 1.21 | 1.31 |
| `sidebar-border` on `sidebar` | decorative | none (decorative) | 1.21 | 1.23 |

The specimen also checks these pairs that come from component states rather than from the token list:

| Pair | Light | Dark |
|---|---|---|
| `--inverse-foreground` on `--inverse` (selection bar on phones) | 17.57 | 16.94 |
| `--primary` checkbox fill on `--primary-subtle` (a selected row) | 5.44 | 3.26 |
| `--ring` on `--primary-subtle` (focus inside a selected row) | 4.46 | 5.85 |
| `--input-border` on `--popover` (a field in a modal) | 3.50 | 3.22 |
| `#ffffff` switch thumb on the `--input-border` track (off) | 3.50 | 5.18 |

## Surfaces and elevation

Precision has four levels, defined once and used by both themes (DS-08):

| Level | Token | Light | Dark | Used for |
|---|---|---|---|---|
| 0 Chrome | `--background`, `--sidebar` | near-white `#f8f9fb` | darkest `#0d0e11` | the page, the sidebar, the top bar |
| −1 Inset | `--inset` | `#f2f4f6` | `#121315` | table headers, toolbars, code, prefixes and suffixes, segmented controls |
| 1 Card | `--card`, `--input` | white | `#16171a` | sections, widgets, tables, inputs |
| 2 Popover | `--popover` | white | `#1c1e21` | menus, date pickers, toasts, modals |

- **The sidebar is the chrome tone, not a separate colour.** It differs from the page only by its 1 px `--sidebar-border`, so it matches the canvas in both themes. The demo's `--sidebar` override in `public/css/admin.css` goes away.
- **Light theme: elevation is shadow; dark theme: elevation is lightness.** Light cards carry `--shadow-xs: 0 1px 1px rgb(15 18 22 / .04)`. Popovers carry `--shadow-md: 0 1px 2px rgb(15 18 22 / .06), 0 6px 16px -4px rgb(15 18 22 / .12)` and modals `--shadow-lg: 0 2px 4px rgb(15 18 22 / .06), 0 16px 40px -8px rgb(15 18 22 / .22)`. In dark, each step up is about 0.03 L lighter. Shadows there are only a 1 px black outline plus a deep drop, because a soft grey shadow disappears on near-black.
- **Inverse surface.** `--inverse` (graphite in light, off-white in dark) is used for one thing: the phone's bulk-selection bar, which floats over content and must not be mistaken for a card.

## Type

| Role | Size / line | Weight | Tracking | Notes |
|---|---|---|---|---|
| Page title | 20 / 28 (18 / 26 below sm) | 600 | −0.015em | Inter's `opsz` axis switches to the Display cut by itself |
| Stat value | 24 / 32 | 600 | −0.02em | tabular |
| Section or card title | 14 / 20 | 600 | −0.005em | |
| Body, table cell, label, button | **13 / 20** | 400, 500 | 0 | the base size |
| Input text | 13 / 20 fine, **16** coarse | 400 | 0 | 16 px keeps iOS from zooming on focus |
| Helper, error, badge, table header, group label | 12 / 16 | 400, 500 | 0 | |
| Axis tick, kbd | 11 / 16 | 500 | 0 | tabular |
| Rich-editor body | 14 / 22 | 400 | 0 | prose reads better a step up |

- **Sans: Inter 4** (`opsz` 14–32, weights 400–700). SIL Open Font License 1.1, "Copyright (c) 2016 The Inter Project Authors". Self-hosted woff2 subsets (latin, latin-ext, vietnamese: The Forge's staff write in Vietnamese) behind `Panel::font(..)` (DS-03). Inter beats the current Geist here for three reasons:
  - Its large x-height holds up at 13 px.
  - The optical-size axis gives true Display headings without a second family.
  - `tnum` and slashed `zero` are built in.
- **Mono: JetBrains Mono** (400–500), SIL OFL 1.1, "Copyright 2020 The JetBrains Mono Project Authors". It sets slugs, tag handles, code and API tokens at 12 px.
- **Numbers.** `font-variant-numeric: tabular-nums` applies to every table cell, stat, date, count, pager and axis. Numeric columns align right.
- **The specimen loads both fonts from Google Fonts,** as the brief allows. A Halogen build ships the woff2 files with `font-display: swap`, so it stays CSP-safe with no third-party origin.

## Radius

| Token | Value | Used for |
|---|---|---|
| `--radius-sm` | 4 px | badges, tag chips, checkboxes, kbd, toolbar buttons |
| `--radius` | 6 px | buttons, inputs, nav items, filter chips, radio cards |
| `--radius-lg` | 8 px | cards, tables, menus, popovers, toasts, modals |
| `--radius-xl` | 12 px | only the top corners of the bottom drawer below sm |

Geist uses 12 px for menus and modals. Precision stops at 8 px so that floating surfaces look as sharp as the cards under them.

## Density

| Token | Fine pointer | Coarse pointer (`@media (pointer: coarse)`) |
|---|---|---|
| `--control-h` (button, input, select) | 32 px | 44 px |
| `--control-h-sm` (filter chip, pager, row button) | 28 px | 36 px, with a 44 px hit area |
| `--control-h-lg` (user menu) | 36 px | 44 px |
| `--hit` (invisible hit area of small controls) | 24 px | 44 px |
| `--row-h` (table row) | 44 px (52 px with an excerpt) | 52 px |
| `--nav-item-h` | 30 px | 44 px |
| Checkbox, radio, switch | 16, 14, 30×18 px visual | same visual, 44 px hit area |

- **Small controls keep their visual size; the hit area grows.** Row "…" buttons, tag "×" buttons, the filter chip's "×", checkboxes and switches carry an `::after` box sized `var(--hit)`. No control is under WCAG 2.2's 24 px (SC 2.5.8, AA), and on a coarse pointer every control reaches 44 px (SC 2.5.5's AAA size) with the same layout (DS-10).
- **The steps follow Primer.** Primer's control sizes are 24, 28, 32, 40 and 48 px, and Precision uses 28, 32 and 36 on a fine pointer.
- **Spacing.** It runs on a 4 px grid: 4, 8, 12, 16, 20, 24. Card padding is 16, gaps between widgets are 16 and between form sections 20, and the page padding is 24 (16 below sm). Content stops at 1280 px (PNL-02).
- **Density presets for P42 and P48.** *Comfortable* adds 4 px to `--control-h` and `--row-h`. *Compact* is the default above.

## Iconography

- **Lucide stays.** It's already Halogen's set (`Icon::..` maps to it), ISC-licensed, and its 24-grid geometric strokes match Inter.
- **Sizes and stroke.** Icons are drawn at 16 px with a stroke of 1.75 (Lucide's default 2 is too heavy at 13 px text), 14 px in dense spots and 12 px with stroke 2 inside chips.
- **Icons sit in muted foreground.** They turn foreground on hover and accent in the active nav item.
- **One icon per idea.** Navigation groups carry no icons when their items do, because two icons stacked are noise (PNL-13). An icon-only control always has an accessible name.
- **The specimen's icons** are inlined from `lucide-static` 1.87.0 as an SVG sprite.

## Motion

| Token | Value | Used for |
|---|---|---|
| `--duration-fast` | 100 ms | hover, press and colour changes |
| `--duration-base` | 160 ms | menus and popovers (fade + 2 px rise + 0.98 scale), the switch, chevrons |
| `--duration-slow` | 220 ms | modal, drawer, sidebar sheet, toast |
| `--ease-out` | `cubic-bezier(0.2, 0, 0, 1)` | everything that enters |
| `--ease-in` | `cubic-bezier(0.4, 0, 1, 1)` | exits, which run 80 % as long as the entrance |

- **Chart marks grow once on first paint.** Bars rise over 420 ms, staggered 8 ms apart. They never animate again on refresh or polling.
- **Reduced motion (DS-11).** Under `prefers-reduced-motion: reduce`:
  - Every slide, zoom, grow and stagger is removed.
  - Overlays and toasts cross-fade in 100 ms or less, so the change is still visible.
  - The sidebar sheet and the bottom drawer appear in place.
  - Charts draw complete, and skeletons don't pulse.
  - The specimen implements the parts it shows: the modal, drawer, menus, toast, sidebar sheet, selection bar and chart growth. Its screenshots were taken with reduced motion emulated.

## Components

### Tables

- **Header.** The header row is `--inset` with 12 px medium muted labels. It sticks under the top bar (TBL-01). Sortable headers show a two-way arrow; the active one shows its direction in foreground, with `aria-sort`.
- **Rows.** Rows are 44 px, separated by hairlines, and hover to a 70 % `--inset`. A title cell can carry a one-line muted excerpt (52 px row).
- **Columns.** Numeric columns (fee, counts) align right and tabular. Dates show the date with the time beneath in muted 12 px.
- **Empty values.** They are a muted em dash with an accessible name ("Not published", "No fee"). A real zero stays "0" in muted text.
- **Selection.** A selected row is `--primary-subtle` with a 2 px accent bar on its leading edge (TBL-03).
  - On desktop, the bulk bar *replaces the column header row in place*: "2 selected · Publish selected · Delete … Select all 35 · Clear". The bar is the header's height, so no row moves (ACT-19). The header checkbox shows the indeterminate dash (TBL-04).
  - On phones, the bar docks above the bottom edge as an inverse, 52 px floating bar, within thumb reach.
- **Row actions.** They follow the demo: an inline ghost **Publish** on unpublished rows, then a "…" menu with Change author, Open the original, Edit and Delete (danger, after a separator).
- **Toolbar.** The toolbar is one line that never wraps (TBL-53): search; dashed "+ Filter" chips that become solid "Category is Tutorials ×" when set; then the "My posts" switch and Columns. Stage tabs with counts sit above it.
- **Footer.** It holds the range ("Showing 1–12 of 35"), Per page and a compact pager.
- **Below sm (TBL-05).** The table becomes stacked rows: the checkbox on the left; the title (two lines) and excerpt; a meta line with the author, the stage badge, the date and the fee; the "…" at the top right. Tags, category and comments drop out. Each table declares which columns survive, rather than scrolling a 4× wide table sideways.

### Forms

- **Layout.** A main column of sections (Article, Content) and a 320 px aside (Publishing, Search engines, Details) fill the 1280 px content width (LAY-01). Below 1100 px the aside moves under the main column. Below sm every grid is one column.
- **Sections.** Each section is a card with a 14 px title and a muted description in a hairline-separated header. Collapsible sections rotate a chevron.
- **Labels and hints.** Labels are 13 px medium, above the field. The required marker is a red asterisk (FRM-05), backed by `aria-required`. Counters ("25 / 255") and hints sit right-aligned on the label line.
- **Inputs.** Inputs have a 1 px `--input-border` (≥ 3:1). Focus turns the border into the ring with a 1 px inner ring, for 2 px in all. Prefixes and suffixes ("₫", "min") are `--inset` addons with a divider, so they don't read as typed text (FLD-05).
- **Errors.** The border turns `--danger`, and a 12 px `--danger-text` message with an alert icon sits above the helper text, joined by `aria-describedby`. The sticky bar also counts the fields that need attention.
- **Selects and date pickers.**
  - Selects are select-only comboboxes (APG pattern) with an up-down chevron, and options can be rich (a stage badge, an avatar and an email).
  - Date pickers are a trigger with a calendar icon and a formatted date ("Jun 30, 2027", never the native widget with seconds, FLD-07). The trigger opens a popover month grid: today is ringed, the selected day is the accent fill.
- **Tags input.** Removable 22 px chips sit in the field, each with a 24/44 px "×" hit area.
- **Rich editor.** One toolbar row on `--inset` with grouped, separated buttons. Pressed buttons lift to the card colour. The row scrolls sideways and never wraps (EDT-04). Undo and redo sit at the far end, and a footer shows the word count and the local-draft time.
- **File upload.** The current file is a row (thumbnail, name, dimensions, size, replace, remove). A dashed drop zone underneath gives the accepted types and the limit.
- **Choices.** Toggle (30×18 track, accent when on), checkbox with helper, radio *cards* for options with descriptions (accent border and tint when checked), and a segmented control for short boolean choices (Comments: Yes, No).
- **Sticky actions (UX-06).** An opaque card-coloured bar sticks to the bottom: a dirty-state dot with "Unsaved changes", the error count, Cancel, and **Save changes ⌘S**. Below sm its buttons fill the width, above the safe-area inset.
- **Relation managers.** They sit below the form, under their own 16 px heading with a count and a header action. A single manager is a heading, not a lone tab (RM-04). Two or more become tabs in the tab style below.

### Sidebar

- **Size and parts.** It is 232 px of the chrome tone and sticky to the viewport. At the top: a 48 px brand row with the logo, or a 24 px graphite monogram tile ("TF") when there's none (DS-07). At the bottom: the user row (initials avatar, name, role, chevrons).
- **Groups.** Group labels are 12 px medium muted with no icon. Collapsible groups end in a chevron that rotates (UX-12's single rule: a group that can collapse shows it).
- **Items.** Items are 30 px (44 coarse), with a 16 px muted icon. Hover and active both use `--sidebar-accent`; the active item's icon turns accent.
- **Badges and links.** A count badge uses the semantic subtle colours (warning for the comment queue). External links end in a 12 px external-link icon. Sidebar-footer render hooks get a dashed, styled slot (UX-11).
- **Below lg (1024 px)** it is an off-canvas sheet, at most 300 px or 86 vw wide, over the plain dim overlay, opened from a menu button in the top bar.

### Toasts

- **Placement and look.** Toasts sit bottom-right at 360 px; below sm they are full width with a 12 px margin. A toast lifts itself above the sticky form bar or the selection bar when either is showing. It is a popover surface with an 8 px radius, `--shadow-lg` and a 16 px status icon in the semantic solid colour.
- **Content.** A 13 px semibold title, a muted body, text-link actions in `--primary-text` ("View post") and a dismiss button.
- **Behaviour.** A toast is announced through `role="status"`. A persistent toast, like the demo's "Published.", stays until it is dismissed or followed.

### Badges

- **Status badges.** They are 20 px high, 4 px radius, 12 px medium: subtle background, text colour and a 6 px solid dot (DS-01). The demo's stages map to `gray` (Pitch, Draft), `warning` (In review) and `success` (Ready).
- **Dot-less variants.** Counts ("2"), "Not published" and "In 7 days" drop the dot.
- **Other chips.** Tag chips are outlined in the hairline, and avatars use the same subtle and text pairs with a 22 % ring, so they hold on a tinted row.

### Modals and drawers

- **sm and up.** A modal is a 460 px dialog at 14 vh from the top: an 8 px radius, `--shadow-lg`, a title, a close button, the body, and a footer on the chrome tone with the actions right-aligned (primary last). The overlay is a plain dim with no blur (DS-12).
- **Below sm (DS-13).** The same dialog becomes a bottom drawer: full width, 12 px top radius, a grab handle, `max-height: 88dvh`, the safe-area inset and two equal buttons.
- **Shared behaviour.** Focus moves into the dialog and is trapped there, Escape closes it, and focus returns to the opener.
- **Slide-overs** use the drawer's rules from the right edge at sm and up. Long forms below sm open full-screen.

### Charts

- **Daily counts are bars, not curves (WID-07).** A smoothed line through integer counts overshoots and suggests values that never happened. The chart draws:
  - 30 bars with 2 px rounded tops, in `--chart-1`;
  - a dashed average line;
  - three horizontal gridlines in the hairline colour;
  - 11 px tabular axis labels in the panel's date format (UX-10);
  - a tooltip that follows the pointer and dims the other bars.
- **Doughnut.** It shows a total in the middle and a legend table with values and percentages.
- **Palette.** It is `--chart-1` to `--chart-5`, each ≥ 3:1 against the card in both themes. Every chart has a text alternative and a "Show the data" table.
- **Stats.** They sit in one bordered strip divided by hairlines, not in half-empty cards (WID-08): label, 24 px value, sparkline or description, and a text link to the list behind the number.

## How Precision answers DS-01 to DS-13

| ID | Answer |
|---|---|
| DS-01 | `primary`, `success`, `warning`, `info`, `danger` and `gray` are tokens in both themes, each with solid, foreground, subtle and text slots. Badges, buttons, toasts, avatars, the nav count and the charts read only those tokens; no Tailwind palette is hard-coded. |
| DS-02 | The slot lightness table above derives every shade and foreground from one brand colour, and `Colors::register(name, ..)` uses the same derivation. The token test nudges L until all pairs pass. The Forge's blue is the default accent. |
| DS-03 | `Panel::font(..)` takes the sans, mono and serif families as self-hosted woff2 with `font-display: swap`: Inter 4 with `opsz` and JetBrains Mono, both OFL 1.1, with the Vietnamese subset. |
| DS-04 | Every value here is a CSS custom property with the token's name (`--card`, `--input-border`, `--control-h`, `--duration-base` and so on), ready for T44.5's Tailwind preset. |
| DS-05 | The specimen's structural classes (`page-header`, `toolbar`, `table-card`, `selbar`, `form-actions`, `nav-group`) are the places where T44.5's `data-halogen-*` hooks go. |
| DS-06 | Lucide stays, with fixed sizes and stroke rules. A custom icon only has to follow the 24-grid and `currentColor` stroke to fit. |
| DS-07 | A panel without a logo gets a 24 px graphite monogram tile with the panel name's initials, not a generic hexagon. |
| DS-08 | Four surface levels (chrome, inset, card, popover) are defined once per theme. The sidebar is the chrome tone, and dark elevation steps by lightness, so there are no stray tones. |
| DS-09 | Input, checkbox, radio and switch boundaries use `--input-border` (3.17–3.50:1 light, 3.22–3.72:1 dark on every surface they sit on). The focus ring is 4.46–5.09:1 in light and 5.85–7.10:1 in dark. The contrast tables above are the token test's expected values. |
| DS-10 | `@media (pointer: coarse)` raises `--control-h`, `--hit`, `--row-h` and `--nav-item-h` to 44 px. Small controls get a `var(--hit)` hit area, so nothing is under 24 px anywhere. |
| DS-11 | Slides, zooms, chart growth, staggers and pulses stop under `prefers-reduced-motion`, and changes still cross-fade in 100 ms or less. |
| DS-12 | Modal, drawer and sheet overlays are a plain dim (`--overlay`, 44 % or 60 %) with no `backdrop-filter`. |
| DS-13 | Below sm, dialogs are bottom drawers sized in `dvh` with a handle and full-width actions. Long forms go full-screen. |

## The specimen and the demo

The specimen uses the demo's real navigation (groups, items, icons, the Comments queue badge, the Analytics link, the Redirects plugin's sidebar hook). It also uses:

- the Post resource's form fields, helper texts, filters, record and bulk actions and its Tags relation manager;
- the Publish action's confirmation ("Publish at", "Leave it empty to publish now.") and its persistent "Published." toast with "View post";
- the seeded staff, readers, subjects, headline angles, tags, sections and comments;
- the dashboard's widgets in their order: Audience, Writer fees, New subscribers, Posts by section, Pending comments and Next meetup, with the seeded agenda.

Where the specimen goes beyond today's demo, it is marked here so nobody mistakes it for a feature:

- **The stage tabs on the Posts list** aren't defined in the demo. The comments list has the equivalent tabs.
- **"Edited 2 hours ago by Minh Nguyen" and "Saved locally"** are illustrative. The second is P42 T42.1's local draft.
- **The figures** are plausible, not computed from the seed: counts, fees, subscribers per day.
- **Excerpt error text.** The demo's rule is `required_if(stage, Ready)`, and the message wording is the specimen's.
- **The dashboard's table widget is Pending comments, not a "latest posts" table,** because that's the demo's only table widget.

## Verification

Playwright with Chromium rendered the specimen at 1440 × 900 and at 390 × 844 (with `isMobile` and `hasTouch`, so `pointer: coarse` applies). It ran each in light and dark, with reduced motion emulated. It covered each page above and below the fold, the Publish modal (dialog and drawer), the toast with an open row menu, the open date picker, and the off-canvas navigation.

axe-core ran 24 states with the WCAG 2.0, 2.1 and 2.2 A and AA rules plus best practices, including `target-size` and `color-contrast`, and found no violations.

## Sources

- **Linear.** [How we redesigned the Linear UI](https://linear.app/now/how-we-redesigned-the-linear-ui) (March 2024): LCH-generated themes from base, accent and contrast; Inter Display for headings, Inter for the rest; a denser, aligned sidebar.
- **Vercel Geist.** [Introduction](https://vercel.com/geist/introduction) and [Materials](https://vercel.com/geist/materials): a high-contrast colour system; radius 6 px for surfaces and 12 px for menus and modals; elevation through materials.
- **GitHub Primer.** [Size primitives](https://primer.style/product/primitives/size/): control heights of 24, 28, 32, 40 and 48 px, with density paddings. [Layout](https://primer.style/foundations/layout): 16 to 24 px content padding and a 1280 px maximum width.
- **WCAG 2.2** (from `w3c/wcag` `guidelines/sc`): 1.4.11 Non-text Contrast (3:1, AA), 2.5.8 Target Size (Minimum) (24 by 24 CSS px, AA), 2.5.5 Target Size (Enhanced) (44 by 44 CSS px, AAA), 2.4.13 Focus Appearance (a 2 CSS px perimeter at 3:1, AAA).
- **Licences.**
  - [Inter](https://github.com/rsms/inter/blob/master/LICENSE.txt): OFL 1.1.
  - [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono/blob/master/OFL.txt): OFL 1.1.
  - Lucide: ISC (`lucide-static` 1.87.0 `LICENSE`).
  - Google Fonts serves Inter with the `opsz` axis (14–32) and a Vietnamese subset, verified against its CSS2 API.
- **Filament 6 styling** (`.claude/references/filament-6.x/docs/08-styling/03-colors.md`): the six default colours. Precision keeps their names and replaces Filament's 11-shade palettes with five contrast-tested slots per colour.
- **The audit.** Section 4 of `docs/research/v1-audit-2026-12-04.md` and its screenshots under `.claude/audit/2026-12-04/`.
