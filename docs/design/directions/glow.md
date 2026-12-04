# Direction: Glow

One of three candidate directions for T44.1. The specimen is [`../specimens/glow.html`](../specimens/glow.html): The Forge's Posts list, Post edit form and dashboard, in light and dark, at desktop and phone widths, with a Publish modal, a toast and the bulk-selection state. It loads its fonts from Google Fonts and needs nothing else.

## Principle

Glow is named after the lamp: a warm filament inside a cool, precise housing. The surfaces are crisp, cool neutrals that stay out of the way of dense data, and a deep warm-charcoal sidebar frames them in both themes. The amber "glow" is kept for the few things that should catch the eye: the primary action, the focus ring, the current page, the selection and the chart series that matters. It reads friendly and confident without being loud, in the way Filament's default amber panel does, and borrows the precise, keyboard-first feel of Raycast and Resend. Accessibility is part of the look: every boundary and focus ring meets 3:1, every text pair meets 4.5:1 (checked by script, below), touch targets grow to 44 px on a coarse pointer, and reduced motion turns every slide, zoom, pulse and chart animation off.

## Research

Primary sources, read for principles rather than branding:

- **Filament 6** (`.claude/references/filament-6.x/docs/08-styling/03-colors.md`): six semantic colors (primary, success, warning, danger, info, gray), each a full 50–950 palette, and shades picked per component from WCAG 2.1 thresholds (4.5:1 for text-bearing components, 3:1 for icon-only ones). Its default primary is amber, so Glow continues Filament's friendliest default rather than inventing a new mood. Glow keeps that model: one brand color in, accessible shades out (DS-02).
- **Supabase design system** ([color usage](https://supabase.com/design-system/docs/color-usage)): numbered surface levels for panels and grids, distinct border strengths for controls, and a functional primary that is darkened for text in light mode and bright in dark mode, with a separate solid fill and a bright focus ring. Glow's `primary`, `primary-text`, `primary-edge` and `ring` split follows the same reasoning.
- **Radix Colors** ([understanding the scale](https://www.radix-ui.com/colors/docs/palette-composition/understanding-the-scale)): steps 9–10 of amber and yellow are designed for dark foreground text, not white. That is why Glow's primary button is bright amber with near-black ink, rather than a darkened orange with white text.
- **Raycast** ([extension colors](https://developers.raycast.com/api-reference/user-interface/colors)): colors adapt to the theme and are adjusted for contrast automatically. Glow's dark theme does not reuse light-theme hues; every token has its own dark value.
- **Resend** ([design.md](https://resend.com/design.md), [brand guidelines](https://resend.com/design)): "precision and focus over decoration", semantic colors that "communicate state, not style", and a split between a display face for headlines, Inter for body text and a monospace for code. Glow uses the same three-face split, and keeps amber off anything that is merely decorative.

## Palette

Hex is the source value; OKLCH is computed from it (CSS Color 4 OKLab). The sidebar tokens are the same family in both themes, so the frame never flips with the theme.

The accent: **`#ff8a1c` (light) / `#ffa040` (dark)**, a warm amber-orange (OKLCH hue 56–62). It is distinct from `warning` (yellow, hue 84–90) and `danger` (red, hue 27–28), so a primary button never reads as a warning. Text on light surfaces uses `primary-text` `#a84b00`, and the light focus ring and the button's rim use `primary-edge` `#c25a00`.

| Role | Tokens |
|---|---|
| Surfaces | `background` (page), `inset` (wells, table heads, tab tracks, code), `card`, `popover`, `input` |
| Lines | `border` (decorative hairlines), `border-control` (inputs, checkboxes, switches, outline buttons: 3:1), `ring` (focus) |
| Text | `foreground`, `muted-foreground` |
| Primary | `primary` (fill), `primary-hover`, `primary-foreground` (ink on the fill), `primary-edge` (rim and light ring), `primary-text` (links, active labels), `primary-subtle` (selected rows, chips) |
| Semantic | `success`, `warning`, `info`, `danger`, `gray`, each with `-foreground` (ink on the solid), `-text` (text and icons on surfaces) and `-subtle` (badge and alert fill) |
| Sidebar | `sidebar`, `sidebar-foreground`, `sidebar-muted`, `sidebar-accent` (hover), `sidebar-active`, `sidebar-active-foreground`, `sidebar-border`, `sidebar-ring`, `sidebar-danger` |
| Charts | `chart-1` (the highlighted series, amber) to `chart-5` (neutral "the rest") |
| Overlay | `overlay`: `rgb(16 20 27 / 0.48)` light, `rgb(0 0 0 / 0.62)` dark; plain dim, no blur (DS-12) |
| Glow | `glow`: `rgb(255 138 28 / 0.35)` light, `rgb(255 160 64 / 0.32)` dark; a soft halo used only outside a 3:1 ring or edge, never as the only boundary |

## Surfaces and elevation

Four levels, defined once and shared by every page, host component and plugin (DS-08):

| Level | Light | Dark | Used for |
|---|---|---|---|
| `inset` | `#eaecf0` | `#0a0c0f` | tab-count pills, code, kbd, dropzones, summaries in dialogs |
| `background` | `#f4f5f7` | `#0f1216` | the page canvas and the sticky top bar (86 % opaque, blurred under scroll only) |
| `card` / `input` | `#ffffff` | `#161a20` / `#12161b` | sections, widgets, tables; inputs sit one step *below* a dark card so they read as wells |
| `popover` | `#ffffff` | `#1c2129` | menus, toasts, dialogs, the chart tooltip |

- **Light** separates levels with tone plus a soft shadow (`shadow-sm` on cards, `shadow-md` on popovers, `shadow-lg` on dialogs and toasts).
- **Dark** lifts levels by lightness, never by shadow alone: each step up is about 0.03 lighter in OKLCH, and shadows add a 1 px white hairline at 2–4 % so edges survive on OLED.
- **The sidebar** is a deep warm charcoal (`#18130e` / `#0c0a07`, hue about 70) in both themes. In light it frames the cool page; in dark it sits a little *below* the page and is warm where the page is cool, so it still reads as the housing. Its hairline is `sidebar-border`.
- **Overlay:** a plain dim (`overlay`), no `backdrop-filter` (DS-12). Only the top bar uses a light blur, so that content scrolling under it stays legible.

## Typography

| Face | Role | License |
|---|---|---|
| **Space Grotesk** 500–700 | Page titles, section headings, dialog titles, stat values, the brand monogram | SIL OFL 1.1, © 2020 The Space Grotesk Project Authors ([OFL.txt](https://github.com/floriankarsten/space-grotesk/blob/master/OFL.txt)) |
| **Inter** 400–700, optical sizes 14–32 | All UI text: labels, tables, inputs, body, buttons | SIL OFL 1.1, © 2016 The Inter Project Authors ([LICENSE.txt](https://github.com/rsms/inter/blob/master/LICENSE.txt)) |
| **JetBrains Mono** 400–500 | Slugs, handles, code in the editor, IDs | SIL OFL 1.1, © 2020 The JetBrains Mono Project Authors ([OFL.txt](https://github.com/JetBrains/JetBrainsMono/blob/master/OFL.txt)) |

Why: Space Grotesk's squared terminals and distinctive numerals give titles and big numbers character that fits a software magazine and a Rust framework, at sizes (17 px and up) where its quirks help rather than hurt. Inter is the most legible free UI face at 12–15 px and has tabular figures, so tables and money columns align. All three are OFL, so `Panel::font(..)` can ship them as `woff2` from the panel's own asset path under `font-src 'self'` (DS-03); the specimen loads them from Google Fonts only for convenience. Tables, stats and money use `tabular-nums`.

| Token | Size / line | Weight | Face | Used for |
|---|---|---|---|---|
| `text-2xl` | 26 / 32, tracking −0.022em | 600 | Space Grotesk | Page title |
| `text-stat` | 30 / 36, tracking −0.025em | 600 | Space Grotesk | Stat values |
| `text-xl` | 21 / 28 | 600 | Space Grotesk | (reserved: View page record title) |
| `text-lg` | 17 / 24 | 600 | Space Grotesk | Section and dialog titles |
| `text-md` | 15 / 24 | 400 | Inter | Rich-editor prose |
| `text-base` | 14 / 20 | 400–600 | Inter | Base UI text, cells, inputs, buttons (550) |
| `text-sm` | 13 / 18 | 400–550 | Inter | Hints, descriptions, secondary cells |
| `text-xs` | 12 / 16 | 500–600 | Inter | Badges, table headers, group labels (11 px uppercase, +0.06em) |

## Radius

| Token | Value | Used for |
|---|---|---|
| `radius-xs` | 4 px | Inline code, focus outline of text links |
| `radius-sm` | 6 px | Tag chips, segmented items, menu items, checkboxes (5 px) |
| `radius` | 8 px | Buttons, inputs, selects, nav items, file rows |
| `radius-lg` | 12 px | Cards, sections, toasts, the bulk bar, sticky form bar |
| `radius-xl` | 16 px | Dialogs; the bottom drawer's top corners |
| `radius-full` | pill | Badges, counts, filter chips, switches, avatars |

## Density

Medium: 14 px base text, 36 px controls, 56 px table rows (title plus excerpt), 24 px gaps between cards, 18 px between fields.

| Token | Fine pointer | Coarse pointer (`@media (pointer: coarse)`) |
|---|---|---|
| `control-h` | 36 px | 44 px |
| `control-h-sm` (pager, small buttons) | 30 px | 40 px |
| `icon-button` | 32 px | 44 px |
| `hit` (minimum hit area of checkboxes, chips' remove buttons, tabs, nav items) | 24 px | 44 px |
| Switch track | 36 × 20 | 44 × 26 |
| Table row | 56 px | 60 px |

A checkbox stays 18 px to the eye; its input is stretched to the `hit` area by an invisible overlay, so the list keeps its rhythm while a thumb still lands (DS-10). P42 and P48 can add a compact preset by overriding only these tokens.

## Iconography

Keep **Lucide** (the renderer already uses `lucide-react`; the specimen's sprite is generated from the installed 1.x icons, including its renamed `circle-exclamation-point`, `trash` and `letter-b`). 16 px at stroke 2 in UI, 14 px inline with small text, 18 px in the top bar. Icons are `currentColor`: muted by default, `foreground` on hover, `primary-text` or `sidebar-active-foreground` when current. Nav groups carry no icon of their own, only their items do, which also fixes PNL-13's doubled icons. A panel with no logo gets a monogram tile (the specimen's amber "F") instead of the generic hexagon (DS-07).

## Motion

Lively but purposeful: things that appear rise a few pixels and settle; toggles and checks have a slight spring; nothing loops except the unsaved-changes dot.

| Token | Value | Used for |
|---|---|---|
| `duration-fast` | 120 ms | Hover, press, colour changes |
| `duration` | 180 ms | Menus, overlay fade, switch thumb, tab underline |
| `duration-slow` | 260 ms | Dialogs, drawers, toasts, the bulk bar |
| `duration-chart` | 700 ms | Bars grow from the axis, staggered 14 ms per bar |
| `ease-out` | `cubic-bezier(0.2, 0.8, 0.2, 1)` | Entrances |
| `ease-in` | `cubic-bezier(0.4, 0, 1, 1)` | Exits |
| `ease-spring` | `cubic-bezier(0.34, 1.4, 0.64, 1)` | Checkmarks, radio dots, switch thumb, toast entrance |

**Reduced motion** (`prefers-reduced-motion: reduce`, DS-11): every animation and transition drops to 1 ms (verified in the specimen with Playwright's `reducedMotion: 'reduce'`), so dialogs and drawers appear in place, charts render complete, the toast timer bar is hidden, the dirty-state pulse stops and cards don't lift on hover. State still changes instantly; nothing is hidden.

## Components

**Sidebar.** 244 px, warm charcoal in both themes, sticky and independently scrolling, and it fits all of The Forge's 15 items at 1440 × 900 without scrolling. Groups (Newsroom, Events, Audience, Administration) all follow one rule: an uppercase 11 px label that collapses (UX-12). The current page gets the `sidebar-active` fill, amber text and a 3 px amber bar on the outer edge with a soft glow, the only lit element in the frame. Counts (Comments 40) are quiet pills. External links (Analytics) carry an arrow and "opens another site" for screen readers. Plugin render hooks get a styled footer slot (the Redirects note, UX-11), above the user chip with avatar, name and role. Below 1024 px it becomes an off-canvas drawer behind a menu button, with the same dim overlay.

**Top bar.** Sticky, 56 px: breadcrumbs (only the current page below 640 px), a search field that opens the command palette (UX-08), theme toggle and notifications with an amber unread dot.

**Page header.** An amber eyebrow (the navigation group, or status badges on a record), a Space Grotesk title with a count pill, and actions on the right: outline buttons, then the one primary. Below 640 px secondary actions collapse to labelled icon buttons and the primary fills the row.

**Buttons.** Primary is a bright amber fill with a top-lit gradient, a darker `primary-edge` rim (4.4:1, so its shape meets 3:1 even though the fill alone is 2.3:1 against white) and near-black ink (7.8:1); hover brightens it and adds the glow halo. Secondary is a card-coloured outline at `border-control`. Ghost has no rim until hover. Danger is red with white ink in light and pale red with dark ink in dark. Disabled is 50 % opacity with no shadow and `not-allowed`. A pending button swaps its icon for a spinner and keeps its width (FRM-19).

**Badges.** Pills with a 6 px status dot, `-subtle` fill, `-text` label and a faint inner ring: Ready is success, In review is warning, Pitch is gray, Draft is an outline (no colour, as the demo maps it). The dot plus the word means colour is never the only cue.

**Tables.** The card holds stage tabs with counts, a toolbar (search with `/` hint, Filters with an active-count badge, the "My posts" switch, Columns) and a row of removable filter chips with Clear all, so filters never reflow the toolbar (TBL-53). The header is sticky, sortable headers show their direction, the sorted column is in `foreground`. Rows: checkbox, title with one-line excerpt, author with initials avatar, category with its colour, stage badge, first tag plus "+n", date with time beneath, right-aligned tabular fee (₫0 muted), and a row menu. Selected rows get `primary-subtle` and an amber inner edge; the header checkbox shows a real indeterminate dash (TBL-04). The bulk bar floats at the bottom of the table in the sidebar's charcoal with Publish selected, Delete and Clear, so selecting never shifts the rows (TBL-03, ACT-19). **Below 640 px the table becomes a stacked list:** checkbox, title and menu on the first line, a two-line excerpt, then stage and date, then author and fee, with the selected edge on the card (TBL-05). The latest-posts widget instead drops its Author and Published columns, and the relation manager drops its count column.

**Forms.** Two columns from 1024 px: the article (Article, Filing, Cover) on the left, and Publishing, Details, Search engines and Activity in a 340 px aside (LAY-01). Labels sit above fields at 14 px/550; required fields have a red asterisk and `required` (FRM-05). Hints are 13 px muted; errors are 13 px `danger-text` with an icon, tied by `aria-describedby`, the field gets a red rim and halo, and an alert at the top links to the first invalid field. Inputs are 36 px with a `border-control` rim; focus swaps the rim to `ring` with a glow halo. Selects are comboboxes that can show rich values (a badge, an avatar, a category colour). Tags are chips inside the input. The date-time field shows a formatted value with its time zone as an affix, never a native picker with seconds (FLD-07). Visibility uses radio cards; Comments uses a segmented control. The rich editor's toolbar is one row that moves overflow into a "more" menu, never wrapping (EDT-04). File upload shows the current file with a thumbnail, size and actions above a dashed dropzone. **The action bar is sticky** at the bottom of the viewport with the unsaved-changes dot (pulsing amber), Cancel and Save with its `⌘S` hint (UX-06); on a phone it spans the width with Save filling it. Relation managers sit in a card below the form, as tabs with counts.

**Toasts.** Bottom right on desktop and above the bulk bar on a phone, on `popover` with `shadow-lg`: a tinted status icon, title, one line of detail, inline actions (Undo, Open post), a close button and a 2 px amber timer bar that shrinks over 6 s (the real component pauses it on hover and focus). `role="status"`, `aria-live="polite"`.

**Modals and drawers.** Centered 460 px dialogs with a 16 px radius, an icon tile, a Space Grotesk title that names the record and a description that states the consequence (ACT-21), an optional summary list, and Cancel before the primary. Focus starts on the primary, is trapped, Escape closes and focus returns to the opener. **Below 640 px every dialog is a bottom drawer** with a grabber, top corners rounded, `max-height: 88dvh`, safe-area padding and full-width stacked buttons, primary on top (DS-13). Slide-overs use the same treatment from the right on desktop.

**Dashboard.** A greeting with the date, the period as a segmented control plus a date-range button, so the filter form is closed by default (WID-03). Stats are linkable cards (WID-08) with an icon label, a Space Grotesk value, a trend and, for the key stat, an amber sparkline and a faint glow wash; two per row on a phone. Charts use real axes and grid lines, and bars rather than an overshooting spline for daily counts (WID-07): the last seven days are amber, earlier days neutral, today glows with a tooltip. The doughnut's largest segment is amber, with a legend that lists counts and shares. Every chart has a text description and a "Show the data" disclosure.

## How Glow answers DS-01 to DS-13

| ID | Answer |
|---|---|
| DS-01 | `success`, `warning`, `info`, `danger` and `gray` are tokens in both themes, each with `-foreground`, `-text` and `-subtle`; badges, buttons, toasts, alerts and charts read only these. The stage badges use them. |
| DS-02 | One brand colour in produces the six primary tokens: `primary` (as given), `primary-hover` (+0.03 L), `primary-foreground` (near-black or white, whichever is higher contrast), `primary-edge` and `ring` (darkened until 3:1 on `card` and `background`), `primary-text` (darkened until 4.5:1 on `background` and `primary-subtle`) and `primary-subtle` (L 0.965, chroma ÷ 7). The same derivation serves `Colors::register(name, ..)`. The Forge's own blue would go through it unchanged; amber is Halogen's default. |
| DS-03 | Three OFL families with fixed roles (sans, display, mono), self-hosted `woff2` behind `Panel::font(..)`, so a strict CSP needs only `font-src 'self'`. |
| DS-04 | The specimen uses only CSS custom properties named like the tokens; the Tailwind preset maps them to utilities (`bg-card`, `text-primary-text`, `ring-ring`) for host builds. |
| DS-05 | The specimen's class names mark the places Glow expects frozen `data-halogen-*` hooks: sidebar, nav group, page header, table toolbar, bulk bar, form section, sticky actions. |
| DS-06 | Lucide stays the default set; every icon is a named alias, so `Panel::icons(..)` can swap it. |
| DS-07 | No logo: an amber monogram tile from the brand name's first letter, in Space Grotesk. |
| DS-08 | One surface ladder per theme (table above); dark lifts by lightness, and the sidebar is the same warm family in both themes. |
| DS-09 | `border-control` is 3.11–3.39:1 in light and 3.47–4.03:1 in dark; the focus ring is 3.73–4.42:1 in light and 7.9–9.7:1 in dark; checkboxes, radios and switches use `border-control` unchecked and `primary-edge` checked. All pairs are in the tables below. |
| DS-10 | `pointer: coarse` raises controls to 44 px and hit areas to 44 × 44; the 390 px specimen has no axe `target-size` violation. |
| DS-11 | Motion tokens with a reduced-motion override that turns off slides, zooms, pulses and chart animation. |
| DS-12 | `overlay` is a plain dim with no blur. |
| DS-13 | Dialogs become bottom drawers below 640 px, sized in `dvh` with safe-area padding. |

## Contrast

Computed by script with the WCAG 2.x relative-luminance formula, `(L1 + 0.05) / (L2 + 0.05)`, from the hex values above; nothing is estimated. Text needs 4.5:1, boundaries, focus rings, icons and chart marks need 3:1 (SC 1.4.11). Decorative hairlines between cards and rows are listed separately: they are exempt because cards are identified by tone and content, and every *interactive* boundary uses `border-control`. The primary fill against white (2.3:1) is also exempt as a boundary, because its rim (`primary-edge`) carries the 3:1 and its label identifies it.

The specimen was checked with axe-core 4.14.1 through Playwright 1.65.2 (WCAG 2.0, 2.1 and 2.2 A/AA plus best practices, which include `color-contrast` and `target-size`) on all three pages, light and dark, at 1440 × 900 and 390 × 844 with a coarse pointer, plus the open modal and the open navigation drawer: 16 runs, no violations.

### Tokens

| Token | Light | Dark |
|---|---|---|
| `--background` | `#f4f5f7` `oklch(0.970 0.003 264.5)` | `#0f1216` `oklch(0.181 0.010 255.6)` |
| `--inset` | `#eaecf0` `oklch(0.943 0.006 264.5)` | `#0a0c0f` `oklch(0.153 0.007 258.4)` |
| `--card` | `#ffffff` `oklch(1.000 0 0)` | `#161a20` `oklch(0.216 0.013 258.4)` |
| `--popover` | `#ffffff` `oklch(1.000 0 0)` | `#1c2129` `oklch(0.246 0.017 259.8)` |
| `--input` | `#ffffff` `oklch(1.000 0 0)` | `#12161b` `oklch(0.198 0.012 254.1)` |
| `--border` | `#e0e3e8` `oklch(0.915 0.008 260.7)` | `#262c35` `oklch(0.291 0.019 258.4)` |
| `--border-control` | `#848c99` `oklch(0.638 0.022 260.2)` | `#6b7584` `oklch(0.559 0.026 258.4)` |
| `--ring` | `#c25a00` `oklch(0.587 0.155 50.0)` | `#ffa040` `oklch(0.787 0.155 61.9)` |
| `--foreground` | `#10141b` `oklch(0.190 0.016 261.6)` | `#edf0f4` `oklch(0.954 0.006 255.5)` |
| `--muted-foreground` | `#596273` `oklch(0.495 0.029 263.2)` | `#9aa3b1` `oklch(0.713 0.023 259.2)` |
| `--primary` | `#ff8a1c` `oklch(0.748 0.176 55.7)` | `#ffa040` `oklch(0.787 0.155 61.9)` |
| `--primary-foreground` | `#1e1100` `oklch(0.191 0.040 76.2)` | `#1e1100` `oklch(0.191 0.040 76.2)` |
| `--primary-edge` | `#c25a00` `oklch(0.587 0.155 50.0)` | `#ffa040` `oklch(0.787 0.155 61.9)` |
| `--primary-hover` | `#ff9b3d` `oklch(0.778 0.158 59.6)` | `#ffb05f` `oklch(0.818 0.134 64.6)` |
| `--primary-text` | `#a84b00` `oklch(0.524 0.141 48.8)` | `#ffb466` `oklch(0.826 0.129 65.4)` |
| `--primary-subtle` | `#fff1e3` `oklch(0.965 0.024 67.5)` | `#2c1f10` `oklch(0.251 0.032 69.4)` |
| `--success` | `#13793b` `oklch(0.507 0.130 150.7)` | `#3dd47e` `oklch(0.772 0.175 153.5)` |
| `--success-foreground` | `#ffffff` `oklch(1.000 0 0)` | `#04170b` `oklch(0.184 0.036 154.8)` |
| `--success-text` | `#11733a` `oklch(0.489 0.123 151.5)` | `#5fdb94` `oklch(0.803 0.151 155.5)` |
| `--success-subtle` | `#e6f6ec` `oklch(0.959 0.021 158.6)` | `#11281b` `oklch(0.253 0.039 157.4)` |
| `--warning` | `#f5b800` `oklch(0.816 0.167 84.4)` | `#ffcf33` `oklch(0.872 0.166 90.2)` |
| `--warning-foreground` | `#1e1600` `oklch(0.204 0.042 91.4)` | `#1e1600` `oklch(0.204 0.042 91.4)` |
| `--warning-text` | `#855800` `oklch(0.497 0.105 74.7)` | `#ffd75c` `oklch(0.891 0.146 91.1)` |
| `--warning-subtle` | `#fdf3d4` `oklch(0.964 0.042 92.2)` | `#2b2410` `oklch(0.263 0.035 90.6)` |
| `--info` | `#2058d0` `oklch(0.501 0.195 262.7)` | `#6fa4ff` `oklch(0.721 0.145 260.6)` |
| `--info-foreground` | `#ffffff` `oklch(1.000 0 0)` | `#06132b` `oklch(0.191 0.052 260.8)` |
| `--info-text` | `#1d55c9` `oklch(0.488 0.190 262.4)` | `#86b3ff` `oklch(0.765 0.120 260.5)` |
| `--info-subtle` | `#e7effd` `oklch(0.950 0.021 261.8)` | `#14223b` `oklch(0.253 0.051 261.3)` |
| `--danger` | `#cf2a24` `oklch(0.556 0.201 28.2)` | `#ff6b61` `oklch(0.710 0.183 26.6)` |
| `--danger-foreground` | `#ffffff` `oklch(1.000 0 0)` | `#2b0503` `oklch(0.192 0.064 29.4)` |
| `--danger-text` | `#bd2520` `oklch(0.519 0.188 28.1)` | `#ff8a82` `oklch(0.760 0.143 25.1)` |
| `--danger-subtle` | `#fdebea` `oklch(0.954 0.020 21.4)` | `#341614` `oklch(0.244 0.049 25.2)` |
| `--gray` | `#5b6472` `oklch(0.501 0.025 259.2)` | `#9aa3b1` `oklch(0.713 0.023 259.2)` |
| `--gray-foreground` | `#ffffff` `oklch(1.000 0 0)` | `#0f1216` `oklch(0.181 0.010 255.6)` |
| `--gray-text` | `#4b5361` `oklch(0.440 0.025 261.7)` | `#b7bfcb` `oklch(0.802 0.019 258.4)` |
| `--gray-subtle` | `#edeff2` `oklch(0.951 0.005 258.3)` | `#232931` `oklch(0.279 0.017 255.7)` |
| `--sidebar` | `#18130e` `oklch(0.191 0.013 66.9)` | `#0c0a07` `oklch(0.146 0.008 80.5)` |
| `--sidebar-foreground` | `#efe9e1` `oklch(0.937 0.013 75.4)` | `#ece6dd` `oklch(0.927 0.014 78.3)` |
| `--sidebar-muted` | `#a59c8f` `oklch(0.697 0.021 77.3)` | `#9c9386` `oklch(0.667 0.022 77.2)` |
| `--sidebar-accent` | `#2a231b` `oklch(0.261 0.018 70.7)` | `#1d1813` `oklch(0.213 0.012 67.1)` |
| `--sidebar-active` | `#3a2914` `oklch(0.296 0.042 70.8)` | `#2e2112` `oklch(0.259 0.032 69.6)` |
| `--sidebar-active-foreground` | `#ffb766` `oklch(0.831 0.129 67.7)` | `#ffb466` `oklch(0.826 0.129 65.4)` |
| `--sidebar-border` | `#2d261e` `oklch(0.274 0.018 70.7)` | `#241e17` `oklch(0.240 0.016 71.3)` |
| `--sidebar-ring` | `#ff9b3d` `oklch(0.778 0.158 59.6)` | `#ffa040` `oklch(0.787 0.155 61.9)` |
| `--sidebar-danger` | `#ff9a92` `oklch(0.788 0.122 25.1)` | `#ff9a92` `oklch(0.788 0.122 25.1)` |
| `--chart-1` | `#e06c00` `oklch(0.658 0.171 51.3)` | `#ff9a33` `oklch(0.775 0.163 60.8)` |
| `--chart-2` | `#3f6ad8` `oklch(0.554 0.176 265.1)` | `#6f97ff` `oklch(0.695 0.159 266.5)` |
| `--chart-3` | `#169a8a` `oklch(0.618 0.107 181.8)` | `#2fc2ad` `oklch(0.735 0.123 180.7)` |
| `--chart-4` | `#9a5bd6` `oklch(0.598 0.185 305.1)` | `#b98cf0` `oklch(0.722 0.148 303.7)` |
| `--chart-5` | `#8a93a1` `oklch(0.661 0.023 259.2)` | `#7d8695` `oklch(0.618 0.025 260.7)` |

### Light theme: text pairs (minimum 4.5:1)

| Text | On | Ratio | |
|---|---|---:|---|
| `foreground` | `background` | 16.92:1 | pass |
| `foreground` | `inset` | 15.60:1 | pass |
| `foreground` | `card` | 18.45:1 | pass |
| `foreground` | `popover` | 18.45:1 | pass |
| `foreground` | `input` | 18.45:1 | pass |
| `muted-foreground` | `background` | 5.63:1 | pass |
| `muted-foreground` | `inset` | 5.19:1 | pass |
| `muted-foreground` | `card` | 6.14:1 | pass |
| `muted-foreground` | `popover` | 6.14:1 | pass |
| `muted-foreground` | `input` | 6.14:1 | pass |
| `primary-foreground` | `primary` | 7.84:1 | pass |
| `primary-foreground` | `primary-hover` | 8.81:1 | pass |
| `primary-text` | `background` | 5.24:1 | pass |
| `primary-text` | `card` | 5.72:1 | pass |
| `primary-text` | `primary-subtle` | 5.16:1 | pass |
| `foreground` | `primary-subtle` | 16.65:1 | pass |
| `muted-foreground` | `primary-subtle` | 5.54:1 | pass |
| `success-foreground` | `success` | 5.49:1 | pass |
| `success-text` | `background` | 5.44:1 | pass |
| `success-text` | `card` | 5.94:1 | pass |
| `success-text` | `success-subtle` | 5.30:1 | pass |
| `warning-foreground` | `warning` | 10.03:1 | pass |
| `warning-text` | `background` | 5.67:1 | pass |
| `warning-text` | `card` | 6.19:1 | pass |
| `warning-text` | `warning-subtle` | 5.58:1 | pass |
| `info-foreground` | `info` | 6.23:1 | pass |
| `info-text` | `background` | 6.03:1 | pass |
| `info-text` | `card` | 6.57:1 | pass |
| `info-text` | `info-subtle` | 5.68:1 | pass |
| `danger-foreground` | `danger` | 5.24:1 | pass |
| `danger-text` | `background` | 5.58:1 | pass |
| `danger-text` | `card` | 6.09:1 | pass |
| `danger-text` | `danger-subtle` | 5.29:1 | pass |
| `gray-foreground` | `gray` | 5.98:1 | pass |
| `gray-text` | `background` | 7.11:1 | pass |
| `gray-text` | `card` | 7.75:1 | pass |
| `gray-text` | `gray-subtle` | 6.73:1 | pass |
| `sidebar-foreground` | `sidebar` | 15.30:1 | pass |
| `sidebar-foreground` | `sidebar-accent` | 12.85:1 | pass |
| `sidebar-muted` | `sidebar` | 6.81:1 | pass |
| `sidebar-muted` | `sidebar-accent` | 5.72:1 | pass |
| `sidebar-active-foreground` | `sidebar-active` | 8.11:1 | pass |
| `sidebar-foreground` | `sidebar-active` | 11.55:1 | pass |
| `sidebar-danger` | `sidebar` | 9.04:1 | pass |
| `sidebar-danger` | `sidebar-accent` | 7.60:1 | pass |

### Light theme: boundaries, focus rings and chart marks (minimum 3:1)

| Mark | Against | Ratio | |
|---|---|---:|---|
| `border-control` | `background` | 3.11:1 | pass |
| `border-control` | `card` | 3.39:1 | pass |
| `border-control` | `input` | 3.39:1 | pass |
| `border-control` | `popover` | 3.39:1 | pass |
| `ring` | `background` | 4.05:1 | pass |
| `ring` | `inset` | 3.73:1 | pass |
| `ring` | `card` | 4.42:1 | pass |
| `ring` | `popover` | 4.42:1 | pass |
| `ring` | `primary-subtle` | 3.98:1 | pass |
| `primary-edge` | `background` | 4.05:1 | pass |
| `primary-edge` | `card` | 4.42:1 | pass |
| `primary` | `sidebar` | 7.82:1 | pass |
| `sidebar-ring` | `sidebar` | 8.79:1 | pass |
| `sidebar-ring` | `sidebar-accent` | 7.39:1 | pass |
| `chart-1` | `card` | 3.33:1 | pass |
| `chart-2` | `card` | 4.92:1 | pass |
| `chart-3` | `card` | 3.49:1 | pass |
| `chart-4` | `card` | 4.34:1 | pass |
| `chart-5` | `card` | 3.10:1 | pass |
| `success` | `card` | 5.49:1 | pass |
| `info` | `card` | 6.23:1 | pass |
| `danger` | `card` | 5.24:1 | pass |

### Light theme: decorative separators (exempt from 1.4.11, listed for reference)

| Line | Against | Ratio |
|---|---|---:|
| `border` | `background` | 1.18:1 |
| `border` | `card` | 1.29:1 |
| `sidebar-border` | `sidebar` | 1.24:1 |
| `card` | `background` | 1.09:1 |

### Dark theme: text pairs (minimum 4.5:1)

| Text | On | Ratio | |
|---|---|---:|---|
| `foreground` | `background` | 16.43:1 | pass |
| `foreground` | `inset` | 17.13:1 | pass |
| `foreground` | `card` | 15.27:1 | pass |
| `foreground` | `popover` | 14.14:1 | pass |
| `foreground` | `input` | 15.89:1 | pass |
| `muted-foreground` | `background` | 7.37:1 | pass |
| `muted-foreground` | `inset` | 7.69:1 | pass |
| `muted-foreground` | `card` | 6.86:1 | pass |
| `muted-foreground` | `popover` | 6.35:1 | pass |
| `muted-foreground` | `input` | 7.13:1 | pass |
| `primary-foreground` | `primary` | 9.12:1 | pass |
| `primary-foreground` | `primary-hover` | 10.24:1 | pass |
| `primary-text` | `background` | 10.70:1 | pass |
| `primary-text` | `card` | 9.95:1 | pass |
| `primary-text` | `primary-subtle` | 9.14:1 | pass |
| `foreground` | `primary-subtle` | 14.02:1 | pass |
| `muted-foreground` | `primary-subtle` | 6.29:1 | pass |
| `success-foreground` | `success` | 9.64:1 | pass |
| `success-text` | `background` | 10.77:1 | pass |
| `success-text` | `card` | 10.02:1 | pass |
| `success-text` | `success-subtle` | 8.97:1 | pass |
| `warning-foreground` | `warning` | 12.16:1 | pass |
| `warning-text` | `background` | 13.53:1 | pass |
| `warning-text` | `card` | 12.58:1 | pass |
| `warning-text` | `warning-subtle` | 11.10:1 | pass |
| `info-foreground` | `info` | 7.42:1 | pass |
| `info-text` | `background` | 8.86:1 | pass |
| `info-text` | `card` | 8.24:1 | pass |
| `info-text` | `info-subtle` | 7.49:1 | pass |
| `danger-foreground` | `danger` | 6.69:1 | pass |
| `danger-text` | `background` | 8.23:1 | pass |
| `danger-text` | `card` | 7.66:1 | pass |
| `danger-text` | `danger-subtle` | 7.25:1 | pass |
| `gray-foreground` | `gray` | 7.37:1 | pass |
| `gray-text` | `background` | 10.13:1 | pass |
| `gray-text` | `card` | 9.42:1 | pass |
| `gray-text` | `gray-subtle` | 7.91:1 | pass |
| `sidebar-foreground` | `sidebar` | 15.94:1 | pass |
| `sidebar-foreground` | `sidebar-accent` | 14.20:1 | pass |
| `sidebar-muted` | `sidebar` | 6.53:1 | pass |
| `sidebar-muted` | `sidebar-accent` | 5.81:1 | pass |
| `sidebar-active-foreground` | `sidebar-active` | 8.92:1 | pass |
| `sidebar-foreground` | `sidebar-active` | 12.61:1 | pass |
| `sidebar-danger` | `sidebar` | 9.69:1 | pass |
| `sidebar-danger` | `sidebar-accent` | 8.63:1 | pass |

### Dark theme: boundaries, focus rings and chart marks (minimum 3:1)

| Mark | Against | Ratio | |
|---|---|---:|---|
| `border-control` | `background` | 4.03:1 | pass |
| `border-control` | `card` | 3.74:1 | pass |
| `border-control` | `input` | 3.89:1 | pass |
| `border-control` | `popover` | 3.47:1 | pass |
| `ring` | `background` | 9.26:1 | pass |
| `ring` | `inset` | 9.66:1 | pass |
| `ring` | `card` | 8.61:1 | pass |
| `ring` | `popover` | 7.97:1 | pass |
| `ring` | `primary-subtle` | 7.90:1 | pass |
| `primary-edge` | `background` | 9.26:1 | pass |
| `primary-edge` | `card` | 8.61:1 | pass |
| `primary` | `sidebar` | 9.75:1 | pass |
| `sidebar-ring` | `sidebar` | 9.75:1 | pass |
| `sidebar-ring` | `sidebar-accent` | 8.68:1 | pass |
| `chart-1` | `card` | 8.25:1 | pass |
| `chart-2` | `card` | 6.27:1 | pass |
| `chart-3` | `card` | 7.85:1 | pass |
| `chart-4` | `card` | 6.71:1 | pass |
| `chart-5` | `card` | 4.75:1 | pass |
| `success` | `card` | 9.08:1 | pass |
| `info` | `card` | 7.01:1 | pass |
| `danger` | `card` | 6.26:1 | pass |

### Dark theme: decorative separators (exempt from 1.4.11, listed for reference)

| Line | Against | Ratio |
|---|---|---:|
| `border` | `background` | 1.34:1 |
| `border` | `card` | 1.24:1 |
| `sidebar-border` | `sidebar` | 1.20:1 |
| `card` | `background` | 1.08:1 |
