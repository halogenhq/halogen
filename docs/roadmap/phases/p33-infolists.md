# P33: Infolists and View entries

- **Status:** todo
- **Reopened:** on 2026-12-04 by the v1 audit (`docs/research/v1-audit-2026-12-04.md`); its additions are T33.3–T33.4, and the earlier tasks stay done.
- **Effort:** 5 d (+6 d for the v1 audit additions)
- **Source:** `docs/research/filament-parity-2026-12-02.md`

- **Milestone:** M3; the v1 audit additions (T33.3–T33.4) in M6
- **Depends on:** P22 (View page), R4 (TextEntry), P24 (shared formatter)
- **Priority:** must-v1 (the maintainer's decision of 2026-12-04 moved every should-v1 item into v1)

| Task | Scope | Owns | Status |
|---|---|---|---|
| T33.1 | `fn infolist()` in `#[halogen::resource]`; the View page renders it when present, otherwise the read-only form. `EntryBase` (label, hidden label, placeholder, `hidden_on`/`visible_on`, url with the scheme allow-list, tooltip, inline label, alignment, column span). The T6.7/P29 layouts are made generic over fields and entries. `Section::lazy()` sends a section's entries as an `inertia::optional(..)` prop rendered inside `<WhenVisible>` (D33). | `crates/halogen-macros/src/resource.rs`, `crates/halogen/src/entries/mod.rs`, `crates/halogen-schema/src/components/entry.rs`, `packages/react/src/pages/Resources/View.tsx` | done |
| T33.2 | `TextEntry` (badge, `date_time`, `since`, `numeric`, `money`, `limit`, `copyable`, lists) sharing `lib/format.ts`; `IconEntry::boolean()`; `TextEntry::relationship(Post::user, User::name)`, relation-typed for reads (D21); `KeyValueEntry`; `ImageEntry` (P30 URLs; requires `alt(..)` or `decorative()`, T35.3); `RepeatableEntry::relationship(..)` with a 1,000-item processing cap (`F6/packages/infolists/docs/08-repeatable-entry.md:173-205`). | `crates/halogen/src/entries/*.rs`, `packages/react/src/components/entries/*.tsx` | done |
| T33.3 | **Content, visibility and actions (INF-01, INF-02, INF-05, INF-06).** `TextEntry::html()` with RichEditor's allow-list and `markdown()` through the sanitizer, under the strict CSP; `visible_to(ability)` withholding the value and `visible(\|record\| ..)` on entries and layouts; Section `header_actions(..)` and entry `suffix_action::<A>()` with per-record states; `RepeatableEntry::new(col)` over `Json<Vec<T>>`, `.table([..])` and `.without_container()`. Demo: the article on the Post View; Fee for admins only; Publish in "Publishing"; "Open original" on the canonical URL; Meetup speakers as a table. | `crates/halogen/src/entries/**`, `packages/react/src/components/entries/**` | todo |
| T33.4 | **Presentation (INF-03, INF-04, INF-07–INF-11, TBL-28).** Values in the foreground color and labels small and muted; a View without an infolist renders each field's read-only presentation (text, option label or "—", rendered Markdown and rich text, a swatch) with no hints, placeholders or toolbars; `ColorEntry` and `CodeEntry`; TextEntry size, weight, font, words, expandable lists, separator, date tooltip, zone, icon color and position and wrapping, sharing `lib/format.ts` with columns; typed `count`, `sum`, `avg` and `exists`; Icon and Image entry options; inline labels in a fixed label column; icon-only values shown with their labels or a tooltip, in entries and columns. Demo: the Post, Venue and Subscriber Views; the Comment View and the Category view modal; Category color; meetups held on the Venue View. | `packages/react/src/components/entries/**`, `packages/react/src/components/form-renderer.tsx` (view mode), `crates/halogen/src/entries/**`, `packages/react/src/components/columns/icon-column.tsx` | todo |

**Acceptance:** the demo post View page shows author, status badge, dates and tags with no form inputs; a hidden entry's value is absent from props; a `lazy()` section's entries are absent from the first response and load when the section becomes visible.

**Acceptance of the v1 audit additions**
- A `<script>` in a post body renders inert on its View page under the CSP (E2E).
- A Fee entry hidden by `visible_to` is absent from the props (feature test).
