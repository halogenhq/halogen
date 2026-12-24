# P64: The design system and a responsive layout that holds

- **Status:** done. D96 holds the look: its tokens, sizes, surfaces and patterns stand in place of this spec's.
- **Reopened:** on 2026-12-12 by wave Y2's E2E fixes (P36 T36.8) for T64.12; the earlier tasks stay done.
- **Effort:** about 14 lane-days (estimate)
- **Source:** the UI audit, the Filament design research and the frontend inventory of 2026-12-08 (`roadmap/research/ui-audit-2026-12-08.md`); D45, D39, D54, D57, D36
- **Milestone:** M6
- **Depends on:** wave O merged (P50, P34, P26, P37, P40). It runs alone, as wave O2, after wave O and before wave P, so that the pages of waves P–U are built once on it.
- **Upstream:** nothing in laravel-rust. UI SDK and shadcn are used at their pinned versions (D54).
- **Priority:** must-v1 (the maintainer's decision of 2026-12-08, D45)
- **Goal:** every page of a panel looks finished and holds at every width, from a 390 px phone to a 1920 px screen, inside a page, a modal, a slide-over or an aside. The renderer draws shadcn's `ui-sdk-nova` primitives as the registry ships them, Halogen's identity lives in tokens and in one layer of patterns and page templates, and every content region adapts to its own width through container queries.

**Why a rebuild of the layers above the primitives, not a round of fixes.** The audit of 2026-12-08 found 19 breakages and 19 UX problems over 21 pages, 6 widths and both themes. The page never overflows; components break inside it. The causes are structural:
- Content responds to the window's width, though the width it gets depends on the sidebar, the content width, a modal or an aside: 168 window-width variants against 2 container queries outside `ui/`, and 6 components that branch on a JavaScript copy of the breakpoints (`hooks/use-mobile.ts`).
- There is no pattern layer. Page headers, toolbars, sections, banners, cards and empty states are each built by hand where they're used, held together by hard-coded offsets (the top bar's height in four files, the page padding undone with `-mx-6`), with a colour-to-class map in 11 files and four sizes of `h2`.
- The Precision brief's type, radius, spacing and layout values were never tokens, so the code drifted from them, and 19 of the 37 primitives were edited by hand, which every UI SDK upgrade has to merge again.
- Layout defaults (form and widget columns, date widths, modal widths) live in the React renderer, not in the schema or core (D57).
- The schema expresses only window breakpoints, as a struct, with no container sizes and no order.
- The screenshot baselines skip every width between 834 and 1440 px, where the docked sidebar leaves content narrowest, and every edit page, modal, wizard and sheet.

**Binding rules (D45).**
- **The registry's primitives, unedited.** `packages/react/src/components/ui/**` is what `npx shadcn@<pinned> add` writes for the `ui-sdk-nova` style. Halogen changes how they look through tokens and through its own pattern components that compose them, never by editing the files. `npx shadcn@<pinned> add <every component> --diff` shows no difference, and the check runs in `npm run check`.
- **Container first.** Every content region (the page's content, a section, a card, a modal's body, a slide-over, an aside, a widget, a table) is an `@container`, and what it contains uses Tailwind's container variants (`@md:`, `@2xl:`). Window breakpoints (`sm:` to `2xl:`) appear only in the shell: the sidebar, the top bar and the page's padding. No JavaScript copy of a breakpoint: where a component must switch, such as a popover to a bottom sheet, it reads the CSS breakpoint through `matchMedia` on the theme's `--breakpoint-*` value.
- **Tokens for every value.** Type roles, spacing and layout sizes, radius, layers, density and motion are tokens in `packages/core/css`. No arbitrary values (`text-[11px]`, `w-[..]`, `top-14`) in Halogen's components; the check fails on them.
- **One pattern per job.** Each pattern below exists once, in core's CSS for its look and in the renderer for its behaviour, and every page uses it. A page builds no header, toolbar, section, banner or empty state of its own.
- **Defaults in the schema or core, never in the renderer (D57).**
- **Clean tree (D36).** What this phase replaces goes in it: the Precision brief and specimens, `Breakpoints<T>`, `use-mobile.ts`'s breakpoint copy, the edited primitives, the duplicated colour maps, the hard-coded offsets, and their tests and docs. Nothing is published that depends on them except 0.1.0, whose upgrade guide lists the changes (0.x, `upgrade.md`).

| Task | Scope | Owns | Status |
|---|---|---|---|
| T64.1 | **Foundations.** See the notes below. | `packages/core/css/**`, `packages/core/src/tokens*.ts`, `rust/halogen/src/branding.rs`, `rust/halogen/src/branding/**` | done |
| T64.2 | **The registry's primitives, unedited.** See the notes below. | `packages/react/src/components/ui/**`, `packages/react/components.json`, `packages/react/package.json` (`check`) | done |
| T64.3 | **Responsive columns in the schema.** See the notes below. | `rust/halogen-schema/src/components/**` (the layout props), `rust/halogen-schema/src/{lib,typescript}.rs`, `rust/halogen/src/form/{mod,actions,field}.rs`, `rust/halogen/src/form/layouts/**`, `rust/halogen/src/dashboard.rs`, `rust/halogen/src/entries/**` (layout), `rust/halogen/src/widgets/**` (columns), `packages/core/src/schema.gen.ts`, `packages/conformance/corpus/**`, `rust/halogen-schema/fixtures/**` | done |
| T64.4 | **Patterns.** See the notes below. | `packages/core/css/patterns/**`, `packages/core/src/color-map.ts`, `packages/react/src/components/patterns/**` | done |
| T64.5 | **The shell.** See the notes below. | `packages/react/src/layouts/**`, `packages/react/src/components/{app-sidebar,app-sidebar-header,nav-main,nav-user,brand-logo,network-status}.tsx`, `rust/halogen/src/http/middleware/**` (the sidebar cookie), `rust/halogen-schema/src/props/**` (the shared shell props), `packages/react/src/hooks/use-mobile.ts` | done |
| T64.6 | **Page templates.** See the notes below. | `packages/react/src/pages/**`, `packages/react/src/components/{resource-form,record-view,infolist-renderer,form-renderer,form-actions-bar}.tsx`, `packages/react/src/components/layouts/**`, `packages/react/src/components/{entries,widgets,relation-managers}/**` | done |
| T64.7 | **Lists on every width.** See the notes below. | `packages/react/src/components/{data-table*,column-manager,saved-views-menu}.tsx`, `packages/react/src/components/{filters,columns}/**`, `packages/core/src/table*.ts`, `rust/halogen/src/table/**` (card roles, filter layouts) | done |
| T64.8 | **Forms, modals and the audit's breakages.** See the notes below. | `packages/react/src/components/fields/**`, `packages/react/src/components/actions/**`, `packages/react/src/components/{command-palette,toaster}.tsx`, `packages/core/src/{form-store,format}.ts`, `rust/halogen/src/form/field.rs` (required inference) | done |
| T64.9 | **Visual verification.** See the notes below. | `rust/examples/demo/e2e/{visual,reflow,responsive-grid,form-width,accessibility}.spec.ts`, `rust/examples/demo/e2e/__screenshots__/**`, `packages/react/package.json` (`size-limit`) | done (Playwright and the baselines at six widths run in the batched E2E verify) |
| T64.10 | **The demo, docs and skills, each rewritten whole.** See the notes below. | `rust/examples/demo/src/**` (layout calls, card roles), `rust/examples/demo/resources/**` (its components' styles), `rust/examples/demo/README.md`, `rust/halogen/docs/{panel,fields,columns,resources,upgrade}.md`, `rust/halogen/resources/console/stubs/theme.css.stub`, `.agents/skills/{halogen-frontend,halogen-components}/**`, `rust/halogen/resources/agents/**`, `docs/design/**` (removed), `CHANGELOG.md` | done |
| T64.11 | **The arbitrary values that `values:check` still excludes.** Move the arbitrary values of the files that `values:check` excludes in `packages/react/package.json` (the badges' `text-[11px]` and `text-[0.625rem]`, the inputs' `rounded-[inherit]` affixes, `gap-[inherit]`, `modal-width.ts`'s `max-w-[calc(..)]` and the fields' and toaster's arbitrary values) onto tokens, and take each file off the list. | `packages/react/package.json` (`values:check`), the files it excludes | done: the values sit on tokens and core's utilities, and `values:check` excludes only the registry's `components/ui` and `hooks/use-mobile.ts` |
| T64.12 | **The type roles survive a class merge (found by P36 T36.8).** `cn` 0.5.2, which merges as tailwind-merge's default configuration does, doesn't know the preset's type roles (`text-count`, `text-small`, `text-label`, `text-section-title`, `text-page-title`, `text-stat`, `packages/core/css/preset.css`), so it takes them for text colors and drops one when a `text-*` color follows it in the same call: a badge action's count lost `text-count` until `action-trigger.tsx` joined its classes with `clsx`. `cn/config`'s `createCn` takes tailwind-merge's `{ extend }` shape, so the roles join the `font-size` group, which every `cn()` call of the renderer (about 100 files) then reads, and the joins written with `clsx` to keep a role go back to `cn`. The screenshots that a role reaches are taken again after their diffs are viewed. Demo: the comments' badge views and every trigger with a count. | `packages/react/src/lib/**`, `packages/react/src/components/**` | done |

**T64.1 notes**
- **Type roles:** body 14/20 (`text-sm`, the registry's size), small 12/16, label 14/20 medium, section title 16/24 semibold, page title 24/32 semibold with 20/28 below `sm`, stat value 30/36 semibold with tabular figures, code in the mono family. Rich content's headings sit below the page's own: its `h1` reads as a section title. Inter stays the UI font, self-hosted with its Vietnamese subset.
- **Spacing and layout tokens:** the page's padding (16 px below `sm`, 24 px from `sm`, 32 px from `xl`), the gap between page regions (24 px), between widgets and sections (24 px), inside a section (24 px, 16 px compact), between fields (24 px vertical, 16 px compact), the top bar's height (56 px), the sidebar's widths (open, icon rail), the content's maximum width (1280 px by default, `max_content_width` as today), the aside's width (320 px) and the column floor of T64.3 (14 rem).
- **Radius:** the registry's `--radius` and the scale it derives; Halogen's seven names collapse into it.
- **Layers:** the shell, sticky bars, overlays and toasts on a named scale, for what isn't in the top layer.
- **Density:** `Panel::density(Density::Comfortable)` by default, `Density::Compact` as the option: one set of token overrides (control height, row height, gaps and paddings), no per-component switch. The coarse-pointer block stays: on touch, every control and hit area is at least 44 px, whatever the density.
- **Colour:** the semantic colours, surfaces and the Rust palette derivation with its contrast fitting stay; `tokens.test.ts` keeps checking every pair in both themes and both densities.

**T64.2 notes**
- Every file in `components/ui/` is regenerated with the pinned shadcn CLI (`add <component> --overwrite`) for `ui-sdk-nova`, and Halogen's edits move out: coarse-pointer sizing and hit areas into tokens and the `hit-area` utility applied by the patterns, status colours into the patterns' colour map, the drawer below `sm` into the patterns' responsive dialog.
- A semantic API the registry lacks (a badge's or an alert's status colour, a card's variants) is a pattern component that composes the primitive with `cva`, as shadcn documents for extending a component, never a change to the primitive's file.
- The check: `npx shadcn@<pinned> add <every installed component> --diff` reports no change, in `npm run check`; an upgrade is then `add --overwrite` and the screenshots.

**T64.3 notes**
- **`Responsive<T>`, by container size,** replaces `Breakpoints<T>` and `Breakpoint`. Its steps are `ContainerSize`, Tailwind's container sizes in Rust spelling (`Xs` 20 rem, `Sm` 24, `Md` 28, `Lg` 32, `Xl` 36, `Xl2` 42, `Xl3` 48, `Xl4` 56, `Xl5` 64, `Xl6` 72, `Xl7` 80): `Responsive::new(1).at(ContainerSize::Md, 2).at(ContainerSize::Xl4, 4)`, and `Responsive::all(n)` for one value at every size. `columns`, `column_span`, `column_start` and the new `column_order` take it. The renderer turns the steps into `@container` variants. The schema holds no window breakpoint: a section in a modal and the same section on a page lay out by the space each has.
- **`columns(n)` with a bare number** gives `n` columns from the container size where each column keeps at least 14 rem: 2 columns from `Md` (28 rem), 3 from `Xl2` (42 rem), 4 from `Xl4` (56 rem), 5 from `Xl6` (72 rem), 6 and more from `Xl7` (80 rem), and one column below. Rust resolves the bare number into those steps, so the schema carries steps only and no renderer repeats the rule. It's documented as that rule, and a form that wants other steps writes them with `Responsive`.
- **`Flex::from(ContainerSize)`** sets where its children sit side by side, so a form's main column and aside are side by side only when the form's own region holds both (the main column's floor plus the 320 px aside), and stack otherwise, on a page, in a slide-over or beside a docked sidebar alike.
- **Defaults move to the schema:** a form's columns, a dashboard's widget columns, a filter form's columns, a modal's width and a date input's width are schema values with documented defaults that every renderer reads.
- **The corpus and fixtures** are regenerated, and the conformance suite asserts the new layout props (D31: schema v1 stays open until the gate).

**T64.4 notes**
Each pattern is one CSS definition in core (`packages/core/css/patterns/`, as `@utility` and `data-*` rules that any renderer uses) and one React component that composes the primitives:
- **PageHeader:** breadcrumbs, title, description, and the header actions, which collapse into a "More" menu as space runs out.
- **Section:** a card with a title, a description, header actions and its content as an `@container`; variants: flat, compact, collapsible, aside (its title beside its content when the section is wide).
- **Toolbar:** a row of controls that keeps the primary ones and moves the rest into a "More" menu by measured fit, with `ResizeObserver` (priority-plus), never by count. Used by page headers, table toolbars, row actions and bulk bars.
- **FilterTrigger:** a Filters button with the active count, opening a popover, or a bottom sheet on a phone, and the active filters as removable chips under the toolbar.
- **SelectionBar:** shown only while records are selected, in the toolbar's place, never over the table's header; it holds the count, select all, clear and the bulk actions through Toolbar.
- **EmptyState**, **Banner** (info, success, warning, danger), **DescriptionList** (label and value pairs for View pages and cards), **StickyActionBar** (a form's actions, clear of toasts), **StatusBadge**.
- **One colour map** from `Color` to the semantic tokens, in core, used by every pattern and component; the 11 copies go.

**T64.5 notes**
- **The top bar:** the sidebar toggle, breadcrumbs, the search field with its `⌘K` hint (it opens the command palette, and P12 adds records to it), the notifications bell, and the user menu as the avatar at the end (U9). The sidebar holds navigation only, with the tenant switcher at its top when P16 adds tenants.
- **The sidebar's state on the first paint:** shadcn's sidebar writes the `sidebar_state` cookie; the panel reads it on the server and shares it as a prop, so the first paint already has the open or icon-rail layout, with no flash and no client-only state.
- **The page's padding, the content's width and the sticky offsets** come from T64.1's tokens; nothing undoes a padding with a negative margin, and nothing finds the top bar through the DOM.

**T64.6 notes**
Each page kind is a template with named regions, all built from T64.4's patterns:
- **List:** header, header widgets, tabs, toolbar, the table, pagination.
- **Form (create and edit):** header, sections in a main column and an aside, the sticky action bar. The aside moves under the main column when the form's region can't hold both (T64.3), and the in-page section navigation shows the section in view (U6, U17).
- **View:** header and sections as cards, with the same main column and aside as its form; no entry sits loose on the page (U7).
- **Dashboard:** filters in a FilterTrigger, widgets in a container grid.
- **Auth, error, simple and custom pages,** each on the same tokens. The login form working from the first paint, so that a click before the page hydrates is never lost (U18), moved to P14 T14.9: it needs the server's auth frame to render a real form and the login handler to take a plain form post.
- **Header actions:** one primary action is filled, the others are outlined or in the "More" menu, and a destructive action sits apart at the menu's end (U8).

**T64.7 notes**
- **Cards on a phone, by priority.** A column takes a place on a card: `card_title`, `card_description`, `card_badge`, `card_meta`, or none. The defaults put the record's title column first, its first badge column as the badge, and one or two more columns as meta; the rest stay off the card and show on the record's page. A card is about 96–120 px, so a phone shows five to seven records. Selection keeps its checkbox; a card opens the record (U2).
- **The toolbar on one row:** search, then Filters, then a "View" menu with sort, group, columns and saved views, through Toolbar; on a phone, search and one button that opens the rest in a bottom sheet. The sort and group selects are labelled ("Sort by", "Group by"), and the sort select shows its value (U1, B5, B6).
- **Filters in a FilterTrigger by default,** with `above_content`, `above_content_collapsible` and `aside` as a table's opt-in layouts; the aside becomes the trigger when the table's region is narrow, so the table starts above the fold (U3, U13).
- **The selection bar** (T64.4) replaces the always-visible disabled bulk buttons and the invisible placeholders (B4, U4).
- **Pinned columns:** their offsets and the scroll shadows are measured by a `ResizeObserver` on the scroller itself, so a table mounted later or resized is measured again (B1, B15).
- **Pagination** adapts to the table's container: previous and next, then the numbers and the summary as space allows. A client-side table's summary counts the rows it shows (U12, B7).
- **Widgets' tables** draw their own heading above their tabs.
- **Pinned row actions** are icon buttons with their label as the accessible name and tooltip, or a menu, below the container size where their labels fit, so pinned columns never take most of a narrow table (U5).
- **Every control has a visible label or an icon with a tooltip and an accessible name:** group by, live updates, the View page's booleans (U10).

**T64.8 notes**
- **Field rows align:** labels, required marks, hints and affixes don't move an input's top; fields in one row share a baseline (B9).
- **Read-only and disabled** look different from editable fields, with contrast in dark mode (B18, U14).
- **Date and date-range inputs** are consistent: both ends have their trigger, and widths come from the schema (B14).
- **Numbers** read the same in a form, a card, a column and a widget: core's one formatter, with the panel's locale (U11).
- **Modals:** a dialog centred from `sm`, a bottom sheet below (U16); footers wrap their actions through Toolbar (B13). Confirmation icons follow the action's colour: a destructive action's icon is the danger one, a non-destructive action has none by default (U16).
- **The audit's form breakages:**
  - a form opens clean: fields normalise their value before the form takes its starting snapshot, so no form reads "Unsaved changes" untouched (B3);
  - a wizard on a locked record moves between steps without validating, and a 409 from validation is shown, never thrown (B2), and its step header keeps its place when a step shows errors (B10);
  - a non-`Option` numeric column without a form default is required by inference, or an empty input sends `null` where the column has a database default (B8);
  - a dropdown's group label aligns with its items (B11), the command palette's secondary text aligns (B12), and a toast never covers the sticky action bar (B19).

**T64.9 notes**
- **Baselines** at 390 and 768 (touch), 1024, 1280, 1440 and 1920, light and dark, comfortable and compact at 1440: the dashboard, a list, its cards, the filters popover and sheet, the selection bar, a create and an edit form with an aside, a View page, a wizard, a repeater, a relation manager, an action modal and its bottom sheet, the delete confirmation, the command palette, a toast, an empty list, an error page, the collapsed sidebar and the auth pages. Sticky chrome is captured as elements, not in full-page shots.
- **Layout assertions on every page of `reflow.spec.ts`,** with Playwright's own APIs: no horizontal overflow, no two interactive elements overlapping, no text clipped inside its box, every touch target at least 44 px on a touch viewport and 24 px with a mouse, and inputs in one form row sharing a top.
- **Budgets** are measured again; a change is recorded with its reason, as in P58 T58.4.

**T64.10 notes**
- **The demo** uses `Columns`, card roles, the filter layouts and the density where the magazine needs them, and its own components (the map picker, the calendar) use the tokens and patterns (B16, B17); the coverage map gains the cards, density and filter layouts.
- **Docs, rewritten whole:** `panel.md` (the shell, density, theming with shadcn's tokens), `fields.md` (layout and `Columns`), `columns.md` (card roles), `resources.md` (filter layouts), `upgrade.md` (`columns(n)`'s rule, `Breakpoints` to `Columns`, the regenerated primitives), and the skills.
- **The demo's own leftovers:** the sidebar's footnote, the Dashboard's navigation icon and the top-aligned Status and Received columns (U15, U19).
- **Removed:** `docs/design/` (the three directions and the specimens, which this decision supersedes; git keeps them) and the comments that cite it, `Breakpoints<T>` and `Breakpoint`, the breakpoint copy in `use-mobile.ts`, the edited primitives, the 11 colour maps, the hard-coded offsets and the always-visible bulk buttons, with their tests.

**T64.12 record (wave Y3c)**
- `packages/react/src/lib/cn.ts` is `createCn` from `cn/config` with the six roles in the `font-size` group; the renderer's 101 modules outside `components/ui/**` import it, and the registry's primitives keep the package's `cn`. `CountBadge` merges with it again, and `BrandMonogram`, which lost `text-small` before its `text-card`, keeps it (the write portal draws it).
- The renderer's oxlint refuses `import … from 'cn'` outside `components/ui/**`, whose override restates the other restricted imports alone.
- `src/lib/cn.test.ts` reads the roles from the preset's theme and holds each to a following text color and to the font sizes it replaces.
- Budgets (D54): `cn/config`'s engine is a chunk of its own, 10.65 kB gzip, which the layout, the pages and the fields import and the shell doesn't. The posts list's whole first load lists it and rises from 347.1 to 357.8 kB (measured 342.81 before, 353.46 after); the login page's first load in `posts-table.spec.ts` rises from 250 to 260.5 KB. `cn build`'s generated tables would cost about 1.1 kB, but cn's build guide leaves them out of published component libraries, which the renderer is.
- No visual baseline showed a role that the default merge dropped: `visual.spec.ts` visits `/admin`, whose brand has a logo. P72's T72.6 retook every baseline, in Chromium and WebKit, on the merged roles.

**Acceptance**
- `npx shadcn add --diff` reports no change in `components/ui/`, and the arbitrary-value check passes.
- Every page of the demo at the six widths, in both themes, passes T64.9's assertions, and its baselines are reviewed.
- The audit's 19 breakages are fixed, each with a test that fails without its fix.
- A section with `columns(2)` lays out in two columns on a page and in one in a 448 px modal, with no code of its own.
- A phone shows at least five records of the posts list on one screen, with the toolbar on one row.
