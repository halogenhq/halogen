# P33: Infolists and View entries

- **Status:** review
- **Effort:** 5 d
- **Source:** `docs/research/filament-parity-2026-12-02.md`

- **Milestone:** M3
- **Depends on:** P22 (View page), R4 (TextEntry), P24 (shared formatter)
- **Priority:** must-v1 (TextEntry, IconEntry, relationship entries, common entry API); should-v1 (the rest)

| Task | Scope | Owns | Status |
|---|---|---|---|
| T33.1 | `fn infolist()` in `#[halogen::resource]`; the View page renders it when present, otherwise the read-only form. `EntryBase` (label, hidden label, placeholder, `hidden_on`/`visible_on`, url with the scheme allow-list, tooltip, inline label, alignment, column span). The T6.7/P29 layouts are made generic over fields and entries. `Section::lazy()` sends a section's entries as an `inertia::optional(..)` prop rendered inside `<WhenVisible>` (D33). | `crates/halogen-macros/src/resource.rs`, `crates/halogen/src/entries/mod.rs`, `crates/halogen-schema/src/components/entry.rs`, `packages/react/src/pages/Resources/View.tsx` | done |
| T33.2 | `TextEntry` (badge, `date_time`, `since`, `numeric`, `money`, `limit`, `copyable`, lists) sharing `lib/format.ts`; `IconEntry::boolean()`; `TextEntry::relationship(Post::user, User::name)`, relation-typed for reads (D21); `KeyValueEntry`; `ImageEntry` (P30 URLs; requires `alt(..)` or `decorative()`, T35.3); `RepeatableEntry::relationship(..)` with a 1,000-item processing cap (`F6/packages/infolists/docs/08-repeatable-entry.md:173-205`). | `crates/halogen/src/entries/*.rs`, `packages/react/src/components/entries/*.tsx` | done |

**Acceptance:** the demo post View page shows author, status badge, dates and tags with no form inputs; a hidden entry's value is absent from props; a `lazy()` section's entries are absent from the first response and load when the section becomes visible.
