# P44: Design system

- **Status:** in progress
- **Effort:** about 14 d (estimate), after the maintainer's choice
- **Source:** `docs/research/v1-audit-2026-12-04.md` (section 4.3, DS-01–DS-13)

- **Milestone:** M5 (T44.1–T44.2), M6 (T44.3–T44.6)
- **Depends on:** nothing for T44.1–T44.2; T44.3–T44.6 on the maintainer's choice in T44.2, P23 (T23.4–T23.7) and P35
- **Priority:** must-v1
- **Goal:** Halogen's own look, chosen by the maintainer, as one set of tokens and components that every page, host component and plugin uses. Today the UI is stock shadcn on Base UI with hard-coded semantic colors, mixed dark surfaces and controls below WCAG 2.2's non-text contrast and target sizes. **Nothing visual is built before the maintainer chooses a direction.**

| Task | Scope | Owns | Status |
|---|---|---|---|
| T44.1 | **Three directions.** See the notes below. | `docs/design/directions.md` (new), `docs/design/specimens/**` (new) | done |
| T44.2 | **The maintainer's choice**, recorded as a decision in `docs/roadmap/decisions.md` with the tokens it fixes and the layout defaults that P23 T23.4 and P29 T29.4 build (D39): the content width (PNL-02), the default form columns and width (LAY-01) and the breakpoint below which the sidebar goes off-canvas (PNL-03). No build task starts before it. | `docs/roadmap/decisions.md` | done (D45: Precision) |
| T44.3 | **Tokens (DS-01–DS-03, DS-08, DS-09, DS-11, DS-12).** Semantic colors (primary, success, warning, info, danger, gray) as tokens in both themes, used by badges, buttons, toasts and charts, with `Colors::success(..)` and the rest; accessible shades and foregrounds derived from one brand color and `Colors::register(name, ..)`; surface levels (background, inset, card, popover, input) defined once, the sidebar's dark tone derived from the same neutrals; boundaries and focus rings at 3:1 or more, checked by a token contrast test; `Panel::font(..)`, mono and serif, self-hosted and CSP-safe; motion tokens with `motion-reduce:` variants; the overlay's dim value; density presets that P42 and P48 use. Demo: the theme stylesheet `public/css/admin.css` follows the tokens. | `packages/react/src/css/app.css`, `crates/halogen/src/branding.rs`, `packages/react/src/components/columns/color.tsx`, `packages/react/src/components/widgets/chart-color.ts`, `packages/react/src/tests/tokens.test.ts` (new) | todo |
| T44.4 | **Components (DS-07, DS-10, DS-13).** The vendored shadcn components restyled to the direction; coarse-pointer sizing with 44 px hit areas for buttons, icon buttons, menu items, pagination, checkboxes, radios and switches; dialogs as bottom drawers or full-screen forms below `sm`, sized in `dvh`; a monogram or no mark when there is no logo; every `Color` styled for P8 T8.11's button mapping. Demo: every page, at 390, 834 and 1440 px. | `packages/react/src/components/ui/**`, `packages/react/src/components/app-sidebar.tsx`, `packages/react/src/layouts/auth-layout.tsx` | todo |
| T44.5 | **Host theming (DS-04–DS-06).** The shadcn primitives exported from `@halogenhq/react` as stable API; a Tailwind preset and an `@source` set-up so a host build compiles its own utilities against the tokens; `make:halogen-theme`, which writes the CSS entry and registers it with `Panel::theme`; frozen `data-halogen-*` hooks on the layout, page header, table, form and navigation; `Panel::icons([(IconAlias::.., Icon::..)])` and `Icon::custom(..)` from an asset module. Demo: the Calendar page and the NextMeetup widget use the exported primitives and their own utilities; The Forge's logo icon in navigation. | `packages/react/src/index.ts`, `packages/react/tailwind-preset.css` (new), `crates/halogen/src/console/make_theme.rs` (new), `crates/halogen/src/panel.rs` (`theme`, `icons`), `packages/react/src/components/icon.tsx` | todo |
| T44.6 | **Verification.** Screenshot baselines of the demo's dashboard, lists, forms, View pages, modals and auth pages in light and dark at 390, 834 and 1440 px; axe with non-text contrast and target-size checks in E2E; the token contrast test in CI. | `examples/demo/e2e/visual.spec.ts` (new), `examples/demo/e2e/__screenshots__/**` (new) | todo |

**T44.1 notes**
- **Research first, from primary sources:** Filament 6's theme and CSS hooks (`F6/docs/08-styling`), the shadcn registry and its themes (`UI/`), the starter kit (`.claude/references/react-starter-kit`), and the public design systems of products the maintainer names. Nothing comes from memory.
- **Three directions,** each a written brief: the principle, the palette (light and dark, with contrast ratios), surfaces, type scale and fonts, radius, density, iconography, motion, the content width, the default form columns and width, the sidebar's off-canvas breakpoint, and how tables, forms, the sidebar and toasts look.
- **Specimens:** each direction renders the same three demo pages (the Posts list, the Post edit form, the dashboard) in light and dark as static pages, without touching Halogen's components, so the maintainer compares like with like.
- **Inputs:** the audit's DS rows, its by-page table (section 4.1) and its screenshots.
- **Out of scope:** building anything. T44.2 records the choice; only then does T44.3 start.

**Design notes**
- **Why one system and not themes:** hosts and plugins need stable tokens and hooks to style against (DS-04, DS-05). A token set with one look is a contract; a set of interchangeable themes is not, until the tokens are frozen.
- **Visual fixes elsewhere (D39):** the shell's layout (P23 T23.4), form width (P29 T29.4) and the infolist hierarchy (P33 T33.4) are layout and semantics, not style, so they don't wait for this phase's build. T23.4 and T29.4 wait only for T44.2's layout defaults. Their colors, spacing and style do wait: they use today's tokens and add none, and T44.3–T44.4 restyle them.

**Acceptance**
- The maintainer's choice is recorded before any token or component changes (T44.2).
- Every token pair used for text passes 4.5:1, and every boundary and focus ring passes 3:1, in both themes (token test).
- No demo control is under 24 px, and touch controls hit 44 px on a coarse pointer (E2E).
- A host component built with the preset styles itself with utilities Halogen's bundle doesn't contain (E2E on the Calendar page).
- Reduced motion turns off slides, zooms and chart animations (E2E with emulated reduced motion).
