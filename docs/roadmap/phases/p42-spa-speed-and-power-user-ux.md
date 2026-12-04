# P42: SPA speed and power-user UX

- **Status:** todo
- **Effort:** 8 d
- **Source:** `docs/research/rust-first-differentiators-2026-12-02.md`

- **Milestone:** M6
- **Depends on:** R4, P22, P23, P8, P24, P35
- **Priority:** must-v1 (moved into v1 by the maintainer's decision of 2026-12-04)
- **Goal:** fast navigation, no lost drafts, and keyboard-first triage, built on Inertia 3 primitives (D33). The phase is React-only apart from `key_binding.rs`.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T42.1 | **Draft recovery.** Forms remember unsaved input across reloads and network failures, never for secrets. See the notes below. | `packages/react/src/components/resource-form.tsx`, `packages/react/src/lib/remember.ts` (new) | todo |
| T42.2 | **Instant Create.** The Create button is `<Link component="Halogen/Resources/Create" pageProps={(p) => ({ resource: p.resource })}>`, rendered from the `once` schema prop (R2.2; `IN/packages/core/src/router.ts:345-363,658-670`). Seeding the Edit page from row data is later work, because the inputs could be replaced while the user types. | `packages/react/src/pages/Resources/Index.tsx`, `packages/react/src/components/data-table.tsx` | todo |
| T42.3 | **Typed key bindings.** See the notes below. | `crates/halogen/src/action/key_binding.rs` (new), `crates/halogen-schema/src/components/key_binding.rs` (new), `packages/react/src/hooks/use-key-bindings.ts` (new), `packages/react/src/components/shortcut-sheet.tsx` (new) | todo |
| T42.4 | **Navigation command palette.** See the notes below. | `packages/react/src/components/command-palette.tsx` (new), `packages/react/src/layouts/app-layout.tsx` | todo |
| T42.5 | **Column manager.** Column order, pinning, sizing and density, using TanStack v9 features (`TT/packages/table-core/src/features/{column-ordering,column-pinning,column-sizing}`). The state is stored in `localStorage` per panel and resource (D22, wrapped in try/catch), and unknown keys are dropped on load. Named saved views are not in core (D34). | `packages/react/src/components/{data-table,column-manager}.tsx` (manager new) | todo |

**T42.1 notes**
- **Remembered form:** ``useForm(`halogen:${slug}:${key ?? 'new'}`, ..)`` with a `rememberKey` (`IN/packages/react/src/useForm.ts:108-131`).
- **Excluded fields:** `dontRemember` is derived from the schema for password, file and secret fields.
- **Clearing:** a draft is discarded after a save and when the record's version changes (T22.4).
- **Network failures:** `onNetworkError` keeps the form, and the save retries once on the `online` event. This is safe because writes are version-guarded.
- **Restored drafts** show a "Restored unsaved changes · Discard" bar.
- **Safety:** drafts live in encrypted history (D12).

**T42.3 notes**
- **API:** `Action::key_bindings([KeyBinding::primary(Key::S)])`, serialized as the `keyBindings` key reserved in R2.1.
- **Boot check:** conflicting bindings on one page fail at boot (T36.4), naming both actions.
- **Shortcut sheet** opens on `?`, rendered with the shadcn `Kbd` component.
- **WCAG 2.1.4:** single-key shortcuts can be turned off per user.
- **Implementation:** an in-house hook, not `@tanstack/react-hotkeys`, which is pre-1.0.

**T42.4 notes**
- **Opens on** cmd+K or ctrl+K, using shadcn `Command` (cmdk 1.1.1).
- **Contents:**
  - navigation items, already filtered by policy;
  - "Create {Model}" wherever `canCreate` holds;
  - header actions that declare key bindings;
  - recently visited records, as titles and keys only, in `localStorage` and cleared on logout.
- **Record search** stays in P12.

**Acceptance**
- **Drafts:** a reload while writing a demo post restores the draft, and a reload of the Staff form never restores the password (E2E).
- **Instant Create:** the empty form paints before the response arrives (E2E with a throttled network).
- **Key bindings:** the demo's `Publish` on posts and `Approve` on comments declare bindings, and a conflicting binding fails at boot.
- **Palette:** it hides resources the user can't list.
- **Column manager:** on the demo's posts table, the layout survives a reload, and a removed column doesn't crash it.
