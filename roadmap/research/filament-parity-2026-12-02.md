# Halogen roadmap proposal: redo before features, then the must-v1 parity set

Evidence base: the 7 research reports supplied by the workflow, plus my own re-checks of the local clones and the Halogen repo on 2026-12-02. I modified no files.

Path shorthands used below:

| Short | Path |
|---|---|
| `F5` | `.claude/references/filament-5.x` |
| `F6` | `.claude/references/filament-6.x` |
| `FIP` | `.claude/references/filament-inertia-pages` |
| `LR` | `.claude/references/laravel-rust-framework` |
| `IN` | `.claude/references/inertia` |
| `UI` | `.claude/references/ui` |
| `TT` | `.claude/references/table` |
| `RA` | `.claude/references/react-admin` |
| `RF` | `.claude/references/refine` |
| `SK` | `.claude/references/react-starter-kit` |
| `REG` | `~/.cargo/registry/src/*/` |

Halogen paths are relative to the repository root. A path prefixed with `phase/p6-p7-p10:` refers to the in-flight integration branch, which is not yet merged to `main`.

---

## 0. State of the repo this proposal must account for

The roadmap marks P6, P7 and P10 as "in progress". The integration branch `phase/p6-p7-p10` exists, and `git log main..phase/p6-p7-p10` shows:

**Merged on the integration branch:**
- T6.0: schema split into `crates/halogen-schema/src/components/*.rs`.
- T7.2: Expr wire format, the React evaluator and live conditions.
- T10.1: `halogen::testing`.

**Lane commits not yet merged:**
- T6.2 Checkbox (`bb2ff02`).
- T6.3 Radio (`cde6215`).
- T6.7 Section/Grid (`378c623`).
- T7.1 Rust conditions (`d7e8340`).

**Uncommitted lane work in locked worktrees:**
- T6.1 `NumberInput`, in `.claude/worktrees/wf_48198fae-bf9-6` (`?? crates/halogen/src/form/fields/number_input.rs`).
- T6.6 `Hidden` plus `Placeholder`, in `.claude/worktrees/wf_48198fae-bf9-11` (`?? crates/halogen/src/form/fields/placeholder.rs`).
- T6.4 and T6.5 have no commits.

**Already fixed on the branch.** The research flagged the flat `Expr` placeholder (`crates/halogen-schema/src/lib.rs:429-438` on `main`) as outdated. On the integration branch it is now a recursive enum with `And { exprs }`, `Or { exprs }` and `Not { expr }` (`phase/p6-p7-p10:crates/halogen-schema/src/lib.rs:191-209`), shared with the fixture `fixtures/expr-cases.json`. No redo is needed. Only verify it when the branch merges.

**Still wrong on the branch:**
- The form renderer still reads values back from the DOM: `readInputs(grid.current)` and `value={record ? record[component.name] : component.default}` at `phase/p6-p7-p10:packages/react/src/components/form-renderer.tsx:40-90`. Submission still goes through `transformFormData` (`resource-form.tsx`).
- T10.1 shipped non-Filament helper names: `has_record`, `missing_record`, `has_column`, `form_has_field`, `toast` (`phase/p6-p7-p10:crates/halogen/src/testing/page.rs:56-123`).

---

## 1. Verified versions

| Tool | Version / commit (verified locally) | Local path | Notes |
|---|---|---|---|
| Filament 5.x | `520f707` (2026-12-01, "Merge branch '4.x' into 5.x"); `git describe --tags` = **v5.12.4** | `F5` | One report said the clone has no tags. Re-checked: the tag v5.12.4 is present. The release date beyond the commit date is unverified. |
| Filament 6.x | `b49192b` (2026-11-30, "Merge branch '5.x' into 6.x"); **no tag** | `F6` | Requires PHP ^8.3 (`F6/composer.json:6`) and Laravel 12+ (`F6/docs/14-upgrade-guide.md:11`). Still a development branch. |
| Filament feat/inertia-pages | `1efcefc` (2026-10-26) | `FIP` | Not merged into 5.x or 6.x. Update 2026-12-04: its PR closed unmerged and the branch is deleted; see the next section. |
| laravel-rust (0.x branch) | `3693a2d` (2026-12-01); workspace version **0.1.3** (`LR/Cargo.toml:213`) | `LR` | The branch lags the registry. |
| laravel-rust (registry) | 0.1.2, 0.1.3, **0.1.4** present | `REG/laravel-rust-0.1.{2,3,4}` | "crates.io latest is 0.1.4" is supported by the registry cache only; I did not query crates.io. |
| laravel-rust used by Halogen | `Cargo.lock` = **0.1.2**; requirement `"0.1.2"` (caret) | `Cargo.lock`, `Cargo.toml` | Between 0.1.2 and 0.1.4 nothing Halogen uses changed (audit report). |
| @inertiajs/react | **3.11.0** (`IN/packages/react/package.json:3`), commit `5d892c6` | `IN` | Halogen requires `^3.8.0` (`packages/react/package.json:18`), and its lock resolves 3.11.0. |
| TanStack Table | table-core **9.3.1** (`TT/packages/table-core/package.json:3`), commit `6d48b56` | `TT` | Halogen pins 9.3.1 (`packages/react/package.json:19`). |
| shadcn | **4.23.1** (`UI/packages/shadcn/package.json:3`), commit `c1ead5c` | `UI` | Halogen uses ^4.23.1 (base-nova on @base-ui/react). |
| React starter kit | `50a9f6c` (2026-11-25, "Add The Oxc React Compiler") | `SK` | |
| react-admin | **5.15.7** (`RA/packages/react-admin/package.json:3`), commit `696acfe` | `RA` | |
| refine | core **5.2.0**, commit `2352eb5` (2026-09-10) | `RF` | Possibly stale: the last commit is almost three months old. |
| lucide-react | 1.85.0, which ships `DynamicIcon` and `dynamicIconImports` | `packages/react/node_modules/lucide-react` | From the panels report. |
| Recharts (via shadcn chart) | 3.8.0 (`UI/apps/v4/package.json:93`) | `UI/apps/v4/registry/bases/base/ui/chart.tsx` | From the actions/widgets report. |
| Halogen | `main` = `169264b`; integration branch `phase/p6-p7-p10` = `c1c7be4` | repo | The reports were written against `2078850`. The two newer `main` commits touch docs and workflows only. |

**laravel-rust capabilities I re-checked (most were marked unverified in the reports):**

| Capability | Status | Evidence |
|---|---|---|
| BelongsToMany attach/sync | Exists | `LR/docs/model-relationships.md:171-181, 413-422, 961-963` |
| Domain routing | Exists | `LR/docs/routing.md:409` |
| `civil::Time` column type | Exists | `LR/crates/database/src/model/column.rs:481`, so a `TimePicker` is feasible |
| `db::transaction` | Exists | `LR/docs/database.md:722` |
| `UploadedFile` | Exists | `LR/docs/requests.md:337-340` |
| `storage::temporary_url` | Exists | `LR/docs/filesystem.md:322` |
| Model soft-delete scope | Not found | grep for `with_trashed`, `only_trashed`, `SoftDelete` in `LR/crates` and `LR/docs` returns nothing |
| Translation module | Not found | grep across `LR/crates` hits only head/search/error-renderer files |
| Precognition | Not found | grep returns nothing |
| TOTP primitive | Unverified | grep for totp/two-factor hits only `LR/docs/encryption.md`, which I did not inspect further |

---

## 2. Filament 6.x direction and what it means for Halogen

### What 6.x is

6.x is a cleanup and hardening major on Livewire 4, not a new architecture.

- **Still Livewire.** `F6/composer.json:20` requires livewire ^4.4.9. There is no move toward Inertia, React or an SPA. `grep -ril inertia F6/packages F6/docs` finds only a minified dist file identical to 5.x.
- **Removals of classes deprecated in 5.x** (`F6/docs/14-upgrade-guide.md:388-398`):
  - BadgeColumn and TagsColumn become `TextColumn::badge()`.
  - BooleanColumn becomes `IconColumn::boolean()`.
  - Placeholder becomes `TextEntry` with `state()`.
  - MultiSelect becomes `Select::multiple()`.
  - MultiSelectFilter becomes `SelectFilter::multiple()`.
  - RelationshipRepeater becomes `Repeater::relationship()`.
  - ButtonAction and IconButtonAction become `Action::button()` and `iconButton()`.
  - MenuItem becomes `Action`.
- **Renames** (`F6/docs/14-upgrade-guide.md:255-275`):
  - `actions()` becomes `recordActions()`; `bulkActions()` becomes `toolbarActions()`.
  - The column toggle becomes the "column manager".
  - Action `form()` becomes `schema()`; `mutateFormDataUsing` becomes `mutateDataUsing` (`:189-191`).
  - `reactive()` becomes `live()` (`:236`).
  - `SelectFilter::column()` becomes `attribute()`.
- **Safer defaults** (`F6/docs/14-upgrade-guide.md:112-160`):
  - FileUpload rejects paths not already stored on the record, and RichEditor rejects foreign attachment IDs.
  - Export cells and import-failure CSVs get formula-injection protection.
  - `maxSelectableRecords` defaults to 10,000.
  - Repeater and Builder process at most 500 items and RepeatableEntry 1,000, aborting with HTTP 413 above that.
  - Pagination options are enforced.
  - The query builder allows at most 100 rules at depth 5.
  - The TOTP window is ±1 period.
- **Authorization through policies and `Response` only.** Page `canCreate`/`canEdit`/`canView` overrides are dropped (`F6/docs/14-upgrade-guide.md:31-50`).
- **Migration tooling.** `vendor/bin/filament-v6` plus 27 Rector rules (`F6/packages/upgrade/src/Rector`; upgrade guide `:443-449`).
- **No new form field types and no "live list" feature** (forms and tables reports).

### feat/inertia-pages (Filament's only SPA work)

- An optional `InertiaPlugin` (`FIP/packages/panels/src/Inertia/InertiaPlugin.php`) renders React, Vue or Svelte islands inside the content area of Livewire custom pages.
- It **rejects resource pages** (`FIP/packages/panels/src/Pages/Concerns/InteractsWithInertia.php:44-45`: "Resource pages depend on the Livewire record lifecycle"; also `FIP/docs/06-navigation/02-custom-pages.md:63`).
- It requires unreleased Inertia `externalNavigation` APIs (`FIP/docs/06-navigation/02-custom-pages.md:45-47`), which are absent from Inertia 3.11.0.
- It requires a full Node, Vite and adapter setup in the host (`:110-172`).
- Partial reloads don't update the URL (`:330`).
- **Update 2026-12-04:** the branch no longer exists upstream. Its pull request, [filamentphp/filament#20504](https://github.com/filamentphp/filament/pull/20504), closed unmerged on 2026-12-02, as did [inertiajs/inertia#3259](https://github.com/inertiajs/inertia/pull/3259), which it depended on. [Discussion #20644](https://github.com/filamentphp/filament/discussions/20644) says JavaScript custom fields, schema components and widgets ship in Filament's next minor release, independently of Inertia, and that JavaScript pages are undecided. `crates/halogen/docs/positioning.md` cites the current state.

### Implications for Halogen

1. **All four differentiators still hold**: type safety, a real SPA, a JSON schema contract, and Rust. Halogen is the only one of the two that is Inertia across the whole panel, including resource CRUD, and needs no Node in the host. Protect this by keeping resource, auth and custom pages in one Inertia app. Never adopt an island or iframe model.
2. **The vocabulary is already stale against D7.** Halogen ships BadgeColumn and BooleanColumn (removed in 6.x) and DateColumn (never existed). P6 plans Placeholder (removed), NumberInput and Password (neither exists). The schema reserves `actions`/`bulkActions` and an Action `form` (both removed). D8 means nothing is published, so the rename is free now and breaking after v1. **Target the 6.x vocabulary and never ship a name 5.x deprecates.**
3. **Copy 6.x's safe defaults from day one, and go stricter where Halogen's types allow.** Specifically: file-path tamper protection with no v1 opt-out, formula injection on, item-processing caps, pagination enforcement, bulk-selection caps, and a ±1 TOTP window.
4. **The "React" story will be contested** once Filament merges Inertia pages. Halogen's lead then rests on:
   - (a) Inertia for resource pages, which Filament rejects;
   - (b) end-to-end generated types. Filament says "PHP signatures are not automatically translated into TypeScript" (`F5/packages/forms/docs/22-custom-fields.md:702`);
   - (c) zero Node for built-ins.

   Custom pages and host React components with ts-rs props must therefore ship before the schema freeze (new P34).
5. **Typed client reactivity is a clear lead.** Filament's `hiddenJs` and `visibleJs` are raw JS strings that the server ignores (`F5/packages/schemas/src/Components/Concerns/CanBeHidden.php:156-202`). Halogen's P7 applies the same expression on both sides.

---

## 3. Redo list: R phases (run before any new feature)

Every item classified `wrong` or `outdated` across the seven reports, deduplicated:

| # | Item | Class | Evidence | R phase |
|---|---|---|---|---|
| 1 | Index and edit send whole serialized models | wrong | `crates/halogen-macros/src/resource.rs:333-380, 404-406, 669-675`; Filament's warning: `F5/docs/03-resources/01-overview.md:682-700` | R1 |
| 2 | Shared `auth.user` is the whole user | wrong | `crates/halogen/src/http/middleware/handle_inertia_requests.rs:38` | R1 |
| 3 | Relationship SelectFilter options load with no related `view_any` check (`let _ = user;`) | wrong | `crates/halogen-macros/src/resource.rs:99-122, 643` vs the form path `crates/halogen/src/http/handlers/field_options.rs:11-29` | R1 |
| 4 | Row Edit/Delete/checkbox shown regardless of per-record policy | wrong | `packages/react/src/components/data-table.tsx:114-143`; `crates/halogen/src/http/handlers/resources.rs:19-22` | R1 |
| 5 | Install scaffold `AdminPolicy::view_panel` allows all (verified) users in every environment | wrong | `crates/halogen/src/console/install.rs:186-196` vs Filament's local-only default `F5/packages/panels/src/Http/Middleware/Authenticate.php:32-39`; `is_local` at `REG/laravel-rust-core-0.1.2/src/config/app.rs:126` | R1 |
| 6 | No history encryption and no `clear_history` on logout | missing, security default | `handle_inertia_requests.rs` has no `configure`; `crates/halogen/src/http/handlers/auth.rs:60-67`; `LR/docs/inertia.md:901-911` | R1 |
| 7 | `Panel.navigation: Vec<Resource>` carries every full schema on every response | wrong | `crates/halogen-schema/src/lib.rs:52`; `handle_inertia_requests.rs:20-40`; `LR/docs/inertia.md:362-398` | R2 |
| 8 | `navigation_icon` is a free string backed by a 4-icon map with a silent fallback | wrong | `crates/halogen-macros/src/args.rs:15`; `packages/react/src/components/nav-main.tsx:11-16` | R2 |
| 9 | Schema keys `actions`/`bulkActions` | outdated | `crates/halogen-schema/src/lib.rs:374-381`; `F5/packages/tables/src/Table/Concerns/HasRecordActions.php:150-157`, `HasBulkActions.php:48-53`; `F6/docs/14-upgrade-guide.md:257-260` | R2 |
| 10 | Reserved `Action` shape (`form`, no url or modal props) | outdated | `crates/halogen-schema/src/lib.rs:412-427`; `F5/packages/actions/src/Concerns/HasSchema.php:123-128` | R2 |
| 11 | Untyped `json!` flash toasts; `error` instead of `danger`; hand-written TS type | outdated | `crates/halogen/src/http/handlers/resources.rs:123,127`; `bulk_deletions.rs:42,56`; `packages/react/src/types/index.ts:56`; `F5/packages/notifications/src/Concerns/HasStatus.php:11-38` | R2 |
| 12 | `Panel::brand` and schema key `brand` (Filament: `brandName`) | outdated | `crates/halogen/src/panel.rs:44-47`; `F5/packages/panels/src/Panel/Concerns/HasBrandName.php:12` | R2 |
| 13 | `Form::schema` (Filament's documented builder is `components`) | outdated | `crates/halogen/src/form/mod.rs:63-66`; `F5/packages/schemas/src/Concerns/HasComponents.php:56,79` | R2 |
| 14 | Index resends the full resource schema; table visits have no `only` | outdated | `crates/halogen/src/http/handlers/resources.rs:9-25`; `packages/react/src/components/data-table.tsx:73-86`; `once`: `REG/inertia-laravel-rust-0.1.1/src/props/prop.rs:223-226` | R2 |
| 15 | Inertia floor ^3.8.0 (3.9.1 fixed same-origin XSRF and the encrypted-history IV); raw `fetch` in select | outdated | `packages/react/package.json:18`; `IN/CHANGELOG.md:56-61`; `packages/react/src/components/fields/select.tsx:226-249` | R2 |
| 16 | `BadgeColumn` | outdated | `crates/halogen/src/table/columns/badge_column.rs`; `F5/packages/tables/src/Columns/BadgeColumn.php:5-8` | R3 |
| 17 | `BooleanColumn` | outdated | `crates/halogen/src/table/columns/boolean_column.rs`; `F5/packages/tables/src/Columns/BooleanColumn.php:7-10` | R3 |
| 18 | `DateColumn` (never a Filament class) | wrong | `crates/halogen/src/table/columns/date_column.rs`; `F5/packages/tables/src/Columns/Concerns/CanFormatState.php:65-123` | R3 |
| 19 | Testing helper names (`has_record`, `form_has_field`, `toast`) | outdated vs D7 | `phase/p6-p7-p10:crates/halogen/src/testing/page.rs:56-123`; Filament `assertCanSeeTableRecords`, `assertFormFieldExists`, `assertNotified` (`F5/packages/tables/src/Testing/*`, `forms/src/Testing/TestsForms.php`, `notifications/src/Testing/TestsNotifications.php:17`) | R3 |
| 20 | Uncontrolled React form (DOM read-back, `defaultValue`, FormData transforms) | wrong | `phase/p6-p7-p10:packages/react/src/components/form-renderer.tsx:40-90`; `IN/packages/react/src/useForm.ts:35-112` | R4 |
| 21 | T6.1 `NumberInput` (not a Filament class; numeric columns have no field) | wrong | `roadmap/phases/p6-more-fields.md` T6.1; `F5/packages/forms/src/Components/TextInput.php:100-149`; `crates/halogen/src/form/fields/text_input.rs:23-27` | R4 |
| 22 | T6.5 `Password` (redundant; only `revealable()` missing) | wrong | `F5/packages/forms/src/Components/TextInput.php:166`; `F5/packages/forms/docs/01-overview.md:1633-1680` | R4 |
| 23 | T6.6 `Placeholder` | outdated | `F5/packages/forms/src/Components/Placeholder.php:8` ("Use `TextEntry` with the `state()` method"); `F6/docs/14-upgrade-guide.md:395` | R4 |
| 24 | P6 says `children` is reserved on `Component` (it is not) | wrong | `crates/halogen-schema/src/lib.rs:87-93`; Section/Grid exist only on lane `phase/p6-p7-p10-t6.7` (`378c623`) | R4 (verify) |
| 25 | Toggle `on_label`/`off_label` (Filament has icons, colors, inline) | wrong | `crates/halogen/src/form/fields/toggle.rs:39-49`; `F5/packages/forms/src/Components/Concerns/HasToggleIcons.php:15-22`, `HasToggleColors.php:13-20` | R4 |
| 26 | Post-create and post-save both redirect to the index | wrong | `crates/halogen/src/http/handlers/resources.rs:115-124`; `F5/packages/panels/src/Resources/Pages/CreateRecord.php:344-368`, `EditRecord.php:424-449` | R4 |
| 27 | Create page says "Create post" (title and button) | wrong | `packages/react/src/pages/Resources/Create.tsx:11`; `packages/react/src/components/resource-form.tsx:35`; `F5/packages/panels/resources/lang/en/resources/pages/create-record.php:5,18-20` | R4 |
| 28 | Flat `Expr` | outdated | `crates/halogen-schema/src/lib.rs:429-438` on `main` | **Resolved on the integration branch** (`phase/p6-p7-p10:crates/halogen-schema/src/lib.rs:191-209`). Acceptance only. |

### Step R0: realign the in-flight run (maintainer, about half a day)

- Drop T6.1, T6.5 and T6.6 from the `phase/p6-p7-p10` run. Discard the uncommitted `NumberInput` work in `.claude/worktrees/wf_48198fae-bf9-6` and the `Placeholder` half of `wf_48198fae-bf9-11`. Salvage `Hidden` (`crates/halogen/src/form/fields/hidden.rs`, `crates/halogen-schema/src/components/hidden.rs`) into the T6.6 rewrite.
- Do not run T7.3 yet. It needs R4's form store.
- Integrate T6.2, T6.3, T6.4 (as a thin alias, see P6 growth), T6.7, T7.1, T7.2 and T10.1. Pass the full checks and merge to `main`. All R phases branch from that `main`.
- Update `roadmap/phases/p6-more-fields.md` with the corrected T6.1, T6.5 and T6.6 text from R4.

### R1: Security defaults (4 d)

- **Milestone:** M2 (redo)
- **Depends on:** R0
- **Branch:** `phase/r1`
- **Mode:** three lanes, one wave

| Task | Scope | Owns |
|---|---|---|
| R1.1 | **Record projection.** The macro projects each index row to the route key, `recordTitleAttribute` and the declared table columns, and the edit `record` to the key, the title and the form's field columns. It builds a `Map<String, Value>` from typed getters instead of `to_value(model)`, and keeps the paginator metadata (framework-owned JSON, D6). Opt-out: `#[halogen::resource(without_projection)]` (D6 `without_`). **Authorized filter options.** `index_schema` uses `user` and calls `panel.can_view_related`; when access is denied the relationship filter renders with no options. **Per-record abilities.** For the rows on the page, compute `can: { [routeKey]: ["update", "delete"] }` with `check_record` (`crates/halogen-macros/src/resource.rs:295-301`). | `crates/halogen-macros/src/resource.rs`, `crates/halogen/src/resource.rs`, `crates/halogen/src/table/filters/select_filter.rs` |
| R1.2 | **Typed shared user:** `schema::PanelUser { id, name, email, avatarUrl }` instead of the serialized model. **History:** `HandleInertiaRequests::configure` returns `c.encrypt_history(true)`, with the opt-out `Panel::without_history_encryption()`; `auth::logout` calls `inertia::clear_history()?`. **React:** render the Edit item, Delete item, row link and selection cell only when `can` allows; hide the bulk bar when no row on the page is deletable; the edit page receives `can.delete` for the later header action. | `crates/halogen/src/http/middleware/handle_inertia_requests.rs`, `crates/halogen/src/http/handlers/{resources,auth}.rs`, `crates/halogen/src/panel.rs` (one opt-out), `crates/halogen-schema/src/components/panel_user.rs` (new), `packages/react/src/components/{data-table,data-table-bulk-bar}.tsx`, `packages/react/src/types/index.ts` |
| R1.3 | **Fail-closed install.** The scaffolded `view_panel` returns `laravel::config().app.env.is_local() && user.email_verified_at.is_some()`, or `is_local()` when there is no verified column. Print a warning naming the file to edit. Document `halogen::any_user` (`crates/halogen/src/panel.rs:127-130`) as development-only. | `crates/halogen/src/console/install.rs`, `examples/demo/tests/install.rs` |

**Acceptance**
- A demo model column that is neither in the table nor in the form (add one if needed, such as `api_token`) is absent from the index and edit Inertia props (feature test).
- The `auth.user` shared prop has exactly the `PanelUser` keys.
- A user who can list posts but lacks `view_any` on users gets an author filter with no options (feature test). The form `Select` behaviour is unchanged.
- A row whose `delete` policy denies has no Delete item and no checkbox (E2E). A forced request still returns 403 plus a toast (existing test).
- The page object has `encryptHistory: true`, and the logout response sets `clearHistory` (feature test).
- With `APP_ENV=production`, the scaffolded policy denies a verified user (install test).
- All existing tests, clippy `-D warnings`, `tsc --strict` and E2E pass.

### R2: Schema contract, before any new schema keys (4 d)

- **Milestone:** M2 (redo)
- **Depends on:** R1 (shares `handle_inertia_requests.rs` and `resources.rs`)
- **Branch:** `phase/r2`
- **Mode:** three lanes

| Task | Scope | Owns |
|---|---|---|
| R2.1 | **Schema types:**<br>- `NavigationGroup { label, icon, collapsible, items }` and `NavigationItem { label, url, icon, activePattern, badge, badgeColor, sort }`, with `Panel.navigation: Vec<NavigationGroup>`;<br>- `brandName` key;<br>- `Table { recordActions, toolbarActions, headerActions }`, with `actions` and `bulkActions` removed;<br>- `Action.schema` replaces `form`; `url`, `modalHeading`, `modalDescription`, `modalSubmitActionLabel` and `{ group: [...] }` are reserved for P8;<br>- `Operation::View`;<br>- `Notification { title, body, status }` with `Status::{Success, Warning, Danger, Info}`;<br>- `Icon` as a kebab-case string-literal union generated by ts-rs.<br>Regenerate `schema.gen.ts`. | `crates/halogen-schema/src/**`, `packages/react/src/types/schema.gen.ts` |
| R2.2 | **Server side:**<br>- Navigation items are built in `share` without serializing forms or tables (group and sort fields are filled from defaults until P23).<br>- `halogen::Icon` Rust enum; macro arg `navigation_icon = Icon::Users` (a string literal no longer compiles).<br>- `Panel::brand_name`; `Form::components` with `schema` kept as an alias.<br>- `halogen::Notification::new(..).status(Status::Success).send()?` wraps `inertia::flash("toast", ..)` (D6 key kept) and replaces every `json!` toast.<br>- The resource schema becomes `inertia::lazy(..).once_as("halogen.schema.{slug}.{hash}")`, plus `lazy` `canCreate`. | `crates/halogen/src/{panel,icon,notification}.rs`, `crates/halogen/src/http/middleware/handle_inertia_requests.rs`, `crates/halogen/src/http/handlers/{resources,bulk_deletions,auth}.rs`, `crates/halogen/src/form/mod.rs`, `crates/halogen/src/table/mod.rs`, `crates/halogen-macros/src/args.rs` |
| R2.3 | **React:**<br>- An icon resolver over lucide `DynamicIcon`/`dynamicIconImports` with code-split chunks, keeping the T4.5 initial-load budget.<br>- `nav-main.tsx` renders the groups; the hard-coded "Platform" label is removed.<br>- Table visits pass `only: ['records', 'query']`.<br>- `select.tsx` uses Inertia `http`/`useHttp` instead of raw `fetch`.<br>- `createInertiaApp({ strictMode: true })`.<br>- Raise `@inertiajs/react` to `^3.11.0`.<br>- `use-flash-toast.ts` maps `danger` to sonner's error. | `packages/react/src/components/{nav-main,app-sidebar,icon,data-table}.tsx`, `packages/react/src/components/fields/select.tsx`, `packages/react/src/app.tsx`, `packages/react/src/hooks/use-flash-toast.ts`, `packages/react/package.json`, `crates/halogen/dist/**` |

**Acceptance**
- No shared prop contains `form` or `table` (feature test). The shared payload for the demo is measured before and after and recorded in the PR.
- `navigation_icon = "nope"` fails to compile (trybuild).
- `generated_typescript_is_up_to_date` passes.
- The demo toasts assert `Status::Danger` and `Status::Success` through the typed API.
- A search keystroke triggers a partial reload of only `records` and `query` (E2E network assertion).
- `tsc --strict` passes. The dist drift check passes.

### R3: Table and testing vocabulary (3 d)

- **Milestone:** M2 (redo)
- **Depends on:** R2
- **Branch:** `phase/r3`. Runs in parallel with R4: the file sets are disjoint.
- **Mode:** three lanes

| Task | Scope | Owns |
|---|---|---|
| R3.1 | Delete `BadgeColumn`, `BooleanColumn` and `DateColumn`.<br>- `TextColumn::badge()`, `.color(Color)` and `.colors(impl IntoIterator<Item = (V, Color)>)` keyed by the column's own `V: Serialize` (no more `("true", Color)` strings).<br>- `impl<M, V: DateTime> TextColumn<M, V> { date(), date_time(), time(), since() }`.<br>- `IconColumn<M, V>` with `boolean()` on `V: Boolean`, `true_color`/`false_color` and `true_icon`/`false_icon` (typed `Icon`).<br>- Schema: one `TextColumn` (`badge`, `format`) and `IconColumn` (`boolean`).<br>- Fold the renderers into `text-column.tsx` and `icon-column.tsx`. | `crates/halogen/src/table/columns/**`, `crates/halogen-schema/src/components/{text_column,icon_column}.rs`, `packages/react/src/components/columns/**`, `crates/halogen/tests/ui/*column*` |
| R3.2 | The generator emits `TextColumn::..date_time()` and `IconColumn::..boolean()`. Update README.md:127,147,170,236-237 and the getting-started guide. Update the demo resources. | `crates/halogen/src/console/{make_resource,stub}.rs`, `README.md`, `docs/getting-started.md`, `examples/demo/src/admin/resources/*.rs` |
| R3.3 | Rename the helpers to Filament assertion names in snake_case:<br>- `has_record` → `assert_can_see_table_records([..])`;<br>- `missing_record` → `assert_can_not_see_table_records`;<br>- `has_column` → `assert_table_column_exists`;<br>- `form_has_field` → `assert_form_field_exists`;<br>- `toast` → `assert_notified(Status, "…")`.<br>Add `assert_count_table_records` and `assert_table_filter_exists`. Request helpers gain `.search()`, `.sort()` and `.filter()`, mirroring `searchTable`, `sortTable` and `filterTable` (`F5/packages/tables/src/Testing/TestsColumns.php:685-703`, `TestsFilters.php:24`). | `crates/halogen/src/testing/**`, `examples/demo/tests/*.rs`, the testing guide |

**Acceptance**
- `rg 'BadgeColumn|BooleanColumn|DateColumn'` over `crates`, `packages/react/src` and `docs` returns nothing, apart from CHANGELOG history.
- `.date()` on a `String` column and `.boolean()` on a non-bool column fail to compile (trybuild).
- The demo posts table renders the same cells (E2E DOM check).
- The demo tests use only the renamed helpers.

### R4: Form state, P6 vocabulary and page defaults (5 d)

- **Milestone:** M2 (redo)
- **Depends on:** R2
- **Branch:** `phase/r4`
- **Mode:** four lanes. Wave 1 is R4.1 alone; R4.2 to R4.4 follow in wave 2 because they consume its field contract.

| Task | Scope | Owns |
|---|---|---|
| R4.1 | **Controlled form store.** Use one Inertia `useForm` keyed by field name with JSON values (multipart only when a file is present, later in P30). Field components become `{ value, onChange, onBlur, id, ariaDescribedBy, error, disabled }`, which is also the future plugin-field contract. Remove `readInputs`, `defaultValue` and the `transformFormData` type fix-ups. The P7 evaluator (`lib/expr.ts`) reads the store. Errors are linked with `aria-describedby`. `isDirty` is exposed for P23's unsaved-changes guard. | `packages/react/src/components/{resource-form,form-renderer}.tsx`, `packages/react/src/components/fields/*.tsx`, `packages/react/src/lib/form-store.ts` (new), Vitest specs |
| R4.2 | **TextInput on numeric columns.** A sealed `TextInputValue` covers `String`, `PasswordHash`, `i16`/`i32`/`i64`/`f32`/`f64` and their `Option`s. A numeric column emits `type=number`, the input mode and the numeric/integer rule. Add `min_value`, `max_value` (laravel-rust `Rule::min_value`/`max_value`) and `step`, plus `revealable()` (valid only after `password()`). **Toggle:** replace `on_label`/`off_label` with `on_icon`, `off_icon`, `on_color`, `off_color` and `inline`. | `crates/halogen/src/form/fields/{text_input,toggle}.rs`, `crates/halogen/src/model_column.rs`, `crates/halogen-schema/src/components/{text_input,toggle}.rs`, `crates/halogen/tests/ui/*` |
| R4.3 | **TextEntry (replaces Placeholder) plus Hidden.** `TextEntry::new(Post::slug)` and `TextEntry::state(\|record\| ..)` are display-only and never dehydrated. They live in a shared `entries` module so P33 reuses them. Hidden carries a docs note that its value is client-controlled. | `crates/halogen/src/entries/{mod,text_entry}.rs` (new), `crates/halogen/src/form/fields/hidden.rs`, `crates/halogen-schema/src/components/{text_entry,hidden}.rs`, `packages/react/src/components/entries/text-entry.tsx` |
| R4.4 | **Page defaults.** `store` returns the new key and redirects to `/{slug}/{key}/edit` when `update` allows it, otherwise to the index. `update` redirects back to edit, or to the index if the user can no longer edit. Title "Create {Model Label}", button "Create", "Save changes" kept (`F5/packages/panels/resources/lang/en/resources/pages/create-record.php:5,18-20`). Check that the T6.7 Section/Grid schema actually nests children, and fix P6's wording. | `crates/halogen/src/http/handlers/resources.rs`, `packages/react/src/pages/Resources/{Create,Edit}.tsx` |

**Acceptance**
- Toggling `published` in the demo shows `published_at` with no request, now driven by the store (the existing P7 E2E passes).
- A Vitest suite covers each field renderer's `value`/`onChange`.
- `TextInput::new(Post::views).numeric().min_value(0)` compiles. `.min_value` on a text column fails (trybuild).
- `TextInput::new(User::password).password().revealable()` renders a reveal button.
- No `NumberInput`, `Password` or `Placeholder` symbol exists.
- After create the browser lands on edit with a "Created." toast; after save it stays on edit (feature tests).

---

## 4. Parity summary per area

Counts are per report and use the reports' own classifications. Items overlap across reports (for example the View page appears in four), so the columns are not additive across rows.

| Area (report) | Items | done | planned | partial | missing | wrong | outdated |
|---|---|---|---|---|---|---|---|
| Forms / schemas | 56 | 6 | 7 | 9 | 30 | 3 | 1 |
| Tables / query builder | 67 | 7 | 3 | 12 | 39 | 3 | 3 |
| Actions, infolists, notifications, widgets | 64 | 0 | 11 | 9 | 42 | 1 | 1 |
| Panels (resources, nav, theming, auth, tenancy, plugins, i18n) | 61 | 10 | 10 | 10 | 28 | 3 | 0 |
| DX, quality, security, a11y | 40 | 8 | 6 | 9 | 16 | 1 | 0 |
| Filament 6.x direction / inertia-pages | 28 | 6 | 4 | 4 | 8 | 1 | 5 |
| Audit of shipped P0–P5 | 55 | 14 | 1 | 12 | 14 | 8 | 6 |

The one item the Expr report counted as `outdated` (`Expr`) is resolved on the integration branch.

**Read-out:**
- Halogen's shipped core (typed builders, compile-time policies, whitelisted query state, per-record bulk delete, a cursor-safe sort, an embedded bundle, drift checks) is solid and often stricter than Filament.
- The gaps fall into three groups:
  - (a) security and contract defects in shipped code, handled by R1 and R2;
  - (b) a stale vocabulary, handled by R3 and R4;
  - (c) breadth. Most of the parity set is still missing: View page and infolists, file and rich-text inputs, repeaters, custom pages and components, i18n, and table breadth.

---

## 5. New phases (P22+) and growth of existing phases

Must-v1 and should-v1 gaps not covered by any existing phase or task. Priorities are the reports'; where they disagree I take the higher and say why.

### P22: Resource scoping, View page and write lifecycle (6 d)

- **Milestone:** M2
- **Depends on:** R1, R2
- **Priority:** must-v1
- **Goal:** the resource boundary Filament calls `getEloquentQuery` (`F5/docs/03-resources/01-overview.md:537-548, 666`), a read-only record page behind a `view` policy, and transactional writes with hooks.

| Task | Scope | Owns |
|---|---|---|
| T22.1 | **Query hook.** Optional `fn query(query: Builder<Post>, user: &User) -> Builder<Post>`, applied to `filtered`, `find`/`find_by_route_key` (show, edit, update, destroy), `matching_keys`, `destroy_many`, and to relationship options and filters that target this model. A record outside the scope returns 404. **Transactions and hooks:** `Panel::database_transactions()` plus a per-resource `database_transactions = false` override, wrapping validate→write in `db::transaction` (`LR/docs/database.md:722`). Optional `before_create`, `after_create`, `before_save` and `after_save(record, user)` hooks; an `Err` halts and shows a danger toast. First verify that model hooks and events inside the closure use the transaction connection (unverified). | `crates/halogen-macros/src/resource.rs`, `crates/halogen/src/{resource,panel}.rs` |
| T22.2 | **View page.** `GET {panel}/{resource}/{key}` (action `show`, D6) renders `Halogen/Resources/View`. An optional `view` policy method is declared with `#[halogen::resource(.., view = true)]`; without it the page falls back to `update`. The page renders the form read-only (`Operation::View`); infolists replace this in P33. Rows link to View when update is denied. Rename the macro's internal `show` that backs edit to `edit_record`. | `crates/halogen/src/routes.rs` (one line), `crates/halogen/src/http/handlers/resources.rs`, `crates/halogen-macros/src/args.rs`, `packages/react/src/pages/Resources/View.tsx` (new) |
| T22.3 | **Table defaults.**<br>- `Table::default_sort(Post::created_at, SortDirection::Desc)`, echoed in `query` so the header shows the arrow (`F5/packages/tables/docs/02-columns/01-overview.md:255-292`).<br>- Record URLs: rows are an Inertia `<Link>` to edit (or view) when allowed, with `Table::record_url(\|post\| ..)` (relative or http(s) only) and `without_record_url()`.<br>- Typed URL helpers `PostResource::url(ResourcePage::Edit(&key))`.<br>- "Create & create another" (`_another=1`), opted out with `without_create_another()`. | `crates/halogen/src/table/mod.rs`, `crates/halogen/src/resource_url.rs` (new), `packages/react/src/components/{data-table,resource-form}.tsx` |

**Acceptance**
- A demo `query` hook limits authors to their own posts on index, edit, bulk delete and options. Out-of-scope keys return 404 (feature tests).
- A user with `view` but no `update` opens a read-only page; a user without `view` gets 403.
- A failing `after_save` rolls back the write.
- The default sort arrow shows. Clicking a row opens edit. "Create another" returns to a blank create form with a toast.

### P23: Navigation, branding and panel shell (5 d)

- **Milestone:** M2
- **Depends on:** R2, R4
- **Priority:** must-v1 for groups; should-v1 for the rest

| Task | Scope | Owns |
|---|---|---|
| T23.1 | Navigation:<br>- `navigation_group = "Shop"` and `navigation_sort = 2` macro args;<br>- `Panel::navigation_groups([NavigationGroup::new("Shop").icon(Icon::ShoppingCart).collapsible()])`;<br>- an optional async `navigation_badge(user) -> Option<Badge>` sent as `inertia::defer`;<br>- `Panel::navigation_item(NavigationItem::new(..).url(..).group(..).visible(ability))`;<br>- `#[halogen::resource(navigation = false)]`.<br>Source: `F5/docs/06-navigation/01-overview.md:83-476`. | `crates/halogen/src/navigation.rs` (new), `crates/halogen-macros/src/args.rs`, `packages/react/src/components/nav-main.tsx` |
| T23.2 | Branding:<br>- `brand_logo`, `dark_brand_logo`, `brand_logo_height`, `favicon`;<br>- `Panel::colors(Colors::new().primary(..))` emitted as a `<style>` overriding shadcn tokens under `:root` and `.dark` (`UI/apps/v4/content/docs/(root)/theming.mdx:39-92`);<br>- `Panel::theme_stylesheet(url)`. | `crates/halogen/src/panel.rs` (branding), `crates/halogen/resources/views/app.html`, `packages/react/src/components/app-sidebar.tsx`, `packages/react/src/layouts/auth-layout.tsx` |
| T23.3 | Shell behaviour:<br>- `Panel::unsaved_changes_alerts()` (Inertia `before` event plus `beforeunload`, from the R4 `isDirty`);<br>- non-GET 404 and 5xx become an error toast plus `Redirect::back()` instead of replacing the page;<br>- a 419 middleware wraps `PreventRequestForgery` and, for `X-Inertia` requests, returns 303 back with a "page expired" toast (`LR/docs/inertia.md:852-890`);<br>- `Panel::middleware` and `Panel::auth_middleware`;<br>- user menu items (`MenuItem` with a url, icon and visibility ability) and `user_avatar`/`user_name` closures that feed `PanelUser`. | `crates/halogen/src/routes.rs`, `crates/halogen/src/http/middleware/page_expired.rs` (new), `crates/halogen/src/http/handlers/resources.rs` (`respond`), `packages/react/src/components/nav-user.tsx`, `packages/react/src/hooks/use-unsaved-changes.ts` (new) |

**Acceptance**
- Demo resources appear under two groups, ordered by sort. A badge loads deferred without blocking navigation.
- The primary color override is visible.
- Navigating away from a dirty form prompts.
- An expired CSRF token on save keeps the form and shows the toast (E2E).

### P24: Table columns and search (6 d)

- **Milestone:** M2
- **Depends on:** R3, P22
- **Priority:** must-v1 (relationship columns, formatting, authorized visibility, search fixes); should-v1 (the rest)

| Task | Scope | Owns |
|---|---|---|
| T24.1 | **Relationship columns.** `TextColumn::relationship(Post::user_id, User::name)`, with the same FK form as `Select::relationship`; the relation-typed form is deferred until generic naming is verified. The macro eager-loads with `with()` (`LR/crates/database/src/model/relation.rs:669`) and projects `user_id__name`; sort and search go through join or `has`. **Aggregates:** `TextColumn::count(Post::comments)`, `.exists`, `.sum` and `.avg`, mapped to laravel-rust `with_count` and friends (`relation.rs:689-811`). | `crates/halogen-macros/src/resource.rs`, `crates/halogen/src/table/columns/text_column.rs` |
| T24.2 | **Formatting:**<br>- `.numeric(decimals)` and `.money(currency)` on numeric `V`, rendered with Intl on the client;<br>- `.prefix` and `.suffix`;<br>- `.labels(..)` and a `halogen::HasLabel` trait for enum `V`;<br>- `.placeholder` and `.default`;<br>- `.description(col)`, `.icon`, `.color`, `.wrap`, `.line_clamp`;<br>- `.list().limit_list(n)`;<br>- `.tooltip` and `.header_tooltip`;<br>- `.alignment(Alignment::End)` (default for numeric);<br>- `.width`;<br>- `.visible_from(Breakpoint::Md)`.<br>Source: `F5/packages/tables/docs/02-columns/02-text.md`. | `crates/halogen/src/table/columns/**`, `packages/react/src/components/columns/**`, `packages/react/src/lib/format.ts` (new, shared with P33) |
| T24.3 | **Visibility and extra columns:**<br>- `.hidden()` and `.visible_when(PostPolicy::view_cost)`, evaluated per request; a hidden column leaves the schema, the projection and the search, sort and filter whitelists;<br>- `toggleable_hidden_by_default()`, with visibility persisted per panel and resource in localStorage (try/catch);<br>- `IconColumn::icons([(value, Icon)])`;<br>- `ImageColumn` for URL strings (`circular`, `size`, `default_url`, `stacked().limit(n)`);<br>- `TextColumn::computed("full_name", \|p\| ..)` with `.sortable_by([..])`. | `crates/halogen/src/table/{column,mod}.rs`, `crates/halogen/src/table/columns/{icon_column,image_column}.rs`, `packages/react/src/components/data-table.tsx` |
| T24.4 | **Search:**<br>- the schema carries whether anything is searchable, and the input is hidden otherwise (`packages/react/src/components/data-table.tsx:183-192`);<br>- whitespace term splitting with `Table::split_search_terms(false)` (`F5/packages/tables/docs/02-columns/01-overview.md:543-571`);<br>- `Table::searchable([Post::id])` with exact decoded matches for non-text columns. | `crates/halogen-macros/src/resource.rs` (`filtered`), `crates/halogen-schema/src/components/table.rs` |

**Acceptance**
- The demo posts table shows the author's name (sortable and searchable), a comment count, money formatting, and a cost column visible only to admins (feature test that it is absent from props for others).
- A table with no searchable column renders no search box.
- "rust release" matches records containing both words.

### P25: Table filters, pagination and list states (6 d)

- **Milestone:** M2
- **Depends on:** P24
- **Priority:** must-v1 (custom query filters); should-v1 (the rest)

| Task | Scope | Owns |
|---|---|---|
| T25.1 | **Custom filters.** `QueryFilter::new("mine").toggle()` in `table()`, plus a host method `#[filter("mine")] fn mine(q: Builder<Post>, user: &User, value: &FilterValue) -> Builder<Post>` wired by the macro; a declared name without a method is a compile error. `Constraint` gains `In`, `Gt`, `Gte`, `Lt`, `Lte` and `Between`. `TableQuery` keeps repeated keys (`filter[x][]`). | `crates/halogen-macros/src/resource.rs`, `crates/halogen/src/table/filter.rs`, `crates/halogen/src/resource.rs` (parser) |
| T25.2 | **Filter features:**<br>- `SelectFilter::multiple()`, `.searchable()` (over a new `filters/{filter}/options` endpoint authorized like the form one), `.preload()` and `has_empty_option()`;<br>- `DateFilter::new(Post::created_at)` (`from`/`until`) on `V: DateTime`;<br>- `.default(value)`;<br>- indicator chips and a Reset control;<br>- a Filters popover above three filters, with `Table::filters_layout(FiltersLayout::AboveContent)`. | `crates/halogen/src/table/filters/**`, `crates/halogen/src/http/handlers/filter_options.rs` (new), `packages/react/src/components/filters/**` |
| T25.3 | **Pagination and selection:**<br>- numbered links with ellipsis;<br>- `Table::paginated([10, 25, 50])` and `default_pagination_page_option(25)` sent in the schema, replacing the TS constant (`packages/react/src/components/data-table-pagination.tsx:6-7`);<br>- non-listed sizes snap to the default (6.x enforcement), with `MAX_PER_PAGE` kept as the hard cap;<br>- `PaginationMode::Simple` over `simple_paginate`;<br>- `Table::max_selectable_records(n)` (default 1000) and `select_current_page_only()`; the select-all banner hides above the cap. | `crates/halogen/src/table/pagination.rs`, `crates/halogen/src/http/handlers/bulk_deletions.rs`, `packages/react/src/components/{data-table-pagination,data-table-bulk-bar}.tsx` |
| T25.4 | **List states:**<br>- `empty_state_heading`, `empty_state_description` and `empty_state_icon`, with a create action, and a "no results" variant with Reset;<br>- skeleton rows during visits (router start/finish);<br>- the list query is carried to create and edit and restored after save or delete;<br>- `Table::poll(Duration)` via `usePoll` with `only: ['records']` (`IN/packages/react/src/index.ts`);<br>- list tabs (`Table::tabs([Tab::new("published").filter(..).badge_count()])`, `?tab=`). | `crates/halogen/src/table/mod.rs`, `crates/halogen/src/http/handlers/resources.rs` (redirect target), `packages/react/src/components/{data-table,data-table-empty,data-table-tabs}.tsx` |

**Acceptance**
- A "Mine" toggle filter works.
- `filter[status][]=draft&filter[status][]=published` returns both.
- `per_page=7` returns 10.
- After editing record 37 on page 3 with a filter, the user returns to page 3 with the filter.
- Polling preserves selection.

### P26: Inline-editable columns, reordering and summaries (5 d)

- **Milestone:** M3
- **Depends on:** P24, P8
- **Priority:** should-v1

| Task | Scope | Owns |
|---|---|---|
| T26.1 | `ToggleColumn` (`V: Boolean`), `CheckboxColumn`, `SelectColumn` (options or relationship) and `TextInputColumn` (rules). `PATCH {panel}/{resource}/{key}/columns/{name}` (action `update`) writes through the typed setters and **checks `update` by default**, which is stricter than Filament (`F5/packages/tables/docs/02-columns/01-overview.md:1166-1207`). Optimistic UI with rollback. | `crates/halogen/src/table/columns/{toggle,checkbox,select,text_input}_column.rs`, `crates/halogen/src/http/handlers/column_updates.rs` (new) |
| T26.2 | `Table::reorderable(Post::sort)` with `POST {panel}/{resource}/reorderings` (action `store`, body `{ keys }`), authorized by a `reorder` policy method (compile error when missing), written in a transaction. Drag and drop on rows. | `crates/halogen/src/http/handlers/reorderings.rs` (new), `crates/halogen-macros/src/resource.rs`, `packages/react/src/components/data-table-reorder.tsx` |
| T26.3 | Summaries: `.summarize([Sum::new(), Average::new(), Count::new(), Range::new()])` on numeric `V`, computed over the filtered query (`LR/crates/database/src/db/builder/execute.rs:360-421`), shown in a footer row. Cell `.url(..)` and `.url_to_related()`. | `crates/halogen/src/table/summaries.rs` (new), `packages/react/src/components/data-table-summary.tsx` |

**Acceptance:** a toggle on a row whose policy denies returns 403 and rolls back the UI; reorder persists; the footer shows the sum over all filtered rows.

### P27: Field behaviour, field authorization and validation (5 d)

- **Milestone:** M2
- **Depends on:** R4
- **Priority:** must-v1 (disabled/read-only enforced on the server; field-level authorization); should-v1 (the rest)

| Task | Scope | Owns |
|---|---|---|
| T27.1 | **Modifiers:** `disabled()`, `disabled_on(Operation)`, `read_only()` and `visible_on(Operation)`; disabled and read-only fields are dropped from `Form::writable` and `dehydrate` (`crates/halogen/src/form/mod.rs:78-99`). Presentation: `hint`, `hint_icon`, `hidden_label`, `autofocus`, `prefix_icon` and `suffix_icon`. **Field authorization:** `.visible_to(PostPolicy::publish)` and `.editable_by(PostPolicy::change_owner)`, evaluated per request when building the create and edit schema (today it is built without a user: `crates/halogen/src/http/handlers/resources.rs:36,56`) and enforced in validate and writable. | `crates/halogen/src/form/{field,mod}.rs`, `crates/halogen-schema/src/components/field.rs`, `packages/react/src/components/fields/*.tsx` |
| T27.2 | **Virtual fields and rules:**<br>- `TextInput::virtual_field("password_confirmation")`, never written;<br>- typed cross-field rules `.confirmed()`, `.same(User::email)`, `.required_if(Post::status, Status::Published)`, `.after(Post::starts_at)`, plus `in`, `not_in`, `gt`..`lte`, `alpha*`, `uuid`, `ip`, `json`, `hex_color`, `multiple_of` and `prohibited*` over laravel-rust constructors (`LR/crates/http/src/validation/rules.rs`), with client hints where HTML can express them;<br>- `.validation_attribute(..)` and `.validation_message(RuleKind, ..)`;<br>- `.unique_where(\|rule\| ..)` (needed by P16). | `crates/halogen/src/form/rules.rs`, `crates/halogen-macros/src/resource.rs:517-546` |
| T27.3 | **State hooks:**<br>- public `.format_state(\|v\| ..)` and `.dehydrate_state(\|v\| ..)` as `Arc<dyn Fn + Send + Sync>`;<br>- `DateTimePicker::min_date`, `max_date`, `without_seconds` and `timezone`;<br>- the typed client derivation `.derive_from(Post::title, Derive::Slug)` (`Slug`, `Copy`, `Lowercase`), applied only while the target is untouched;<br>- `disabled_when` enforced on the server (completes T7.1). | `crates/halogen/src/form/field.rs`, `crates/halogen/src/form/fields/date_time_picker.rs`, `packages/react/src/lib/derive.ts` (new) |

**Acceptance**
- Posting a value for a disabled or non-editable field leaves the column unchanged (feature test).
- A field hidden by `visible_to` is absent from the schema and not validated.
- A `password_confirmation` mismatch returns 422.
- The slug follows the title until the user edits it (E2E).

### P28: Relationship and choice inputs (6 d)

- **Milestone:** M2
- **Depends on:** P27, P22 (query scope for options)
- **Priority:** must-v1 (BelongsToMany select); should-v1 (the rest)

| Task | Scope | Owns |
|---|---|---|
| T28.1 | `Select::belongs_to_many(Post::tags, Tag::name)` on a laravel-rust `BelongsToMany`. After the write, `sync` runs inside the P22 transaction (`LR/docs/model-relationships.md:413-422`), with an exists check per key and the related resource's `view_any`. `CheckboxList` (with a relationship variant), `columns(n)` and `bulk_toggleable()`. | `crates/halogen/src/form/fields/{relation,checkbox_list}.rs`, `crates/halogen-macros/src/resource.rs` (sync) |
| T28.2 | Relationship select options: `modify_query(\|q, user\| ..)`, `searchable_columns([..])`, `option_label(\|r\| ..)`, `ignore_record()` and `preload()`. Select extras: option groups, `disable_option_when`, `min_items`, `max_items` and `boolean()`. `enum_options()` over a derivable `halogen::HasOptions`/`HasLabel` trait (Filament HasEnum: `F5/packages/forms/src/Components/Concerns/HasEnum.php`), shared with Radio and CheckboxList. | `crates/halogen/src/form/fields/select.rs`, `crates/halogen/src/options.rs` (new), `crates/halogen/src/http/handlers/field_options.rs` |
| T28.3 | New inputs:<br>- `ToggleButtons` (shadcn ToggleGroup, per-option color and icon);<br>- `TagsInput` (`List` column, or text with `separator`; `suggestions`);<br>- `KeyValue` (`Json<BTreeMap<String,String>>`);<br>- `ColorPicker` (hex by default with `Rule::hex_color`);<br>- `TimePicker` on `civil::Time` (`LR/crates/database/src/model/column.rs:481`). | `crates/halogen/src/form/fields/{toggle_buttons,tags_input,key_value,color_picker,time_picker}.rs`, `crates/halogen-schema/src/components/*`, `packages/react/src/components/fields/*` |

**Acceptance:** demo posts get tags synced through the pivot (feature test, including rollback on a failed sync); options exclude soft-scoped authors; each new input has a feature test and a trybuild bound test.

### P29: Layouts II: Tabs, Wizard, Fieldset, Group (4 d)

- **Milestone:** M2
- **Depends on:** R4, P6 (T6.7)
- **Priority:** must-v1 (Tabs); should-v1 (the rest)

| Task | Scope | Owns |
|---|---|---|
| T29.1 | `Tabs::new().tab(Tab::new("Details").icon(..).components((..)))`, with an error badge on tabs that contain invalid fields, `?tab=` persistence and vertical tabs. | `crates/halogen/src/form/layouts/tabs.rs`, `crates/halogen-schema/src/components/tabs.rs`, `packages/react/src/components/layouts/tabs.tsx` |
| T29.2 | `Fieldset` and `Group` (no chrome; columns, span and visibility only), plus `Callout` (shadcn Alert). | `crates/halogen/src/form/layouts/{fieldset,group,callout}.rs`, matching schema and React files |
| T29.3 | `Wizard::new().step(Step::new("Account").components(..))`. Each step is validated on the server against only its fields through `POST {panel}/{resource}/validations` (action `store`); submit happens on the last step; the step is kept in the URL. | `crates/halogen/src/form/layouts/wizard.rs`, `crates/halogen/src/http/handlers/validations.rs` (new), `packages/react/src/components/layouts/wizard.tsx` |

**Acceptance:** a 422 on a field in an inactive tab badges that tab; a wizard step with invalid input does not advance and makes one validate request.

### P30: FileUpload (6 d)

- **Milestone:** M2
- **Depends on:** R4, P27, P22 (transactions)
- **Priority:** must-v1

| Task | Scope | Owns |
|---|---|---|
| T30.1 | **Server.** `POST {panel}/uploads` (action `store`) validates through `UploadedFile` (`LR/docs/requests.md:337-433`) and returns an opaque token bound to the session. Store and update accept only fresh tokens from this session, paths already on the record (re-read from the database), or null. This is 6.x tamper protection (`F6/docs/14-upgrade-guide.md:112-130`) with **no v1 opt-out**. Files move to `disk`/`directory` on save inside the transaction, and replaced files are deleted after commit. | `crates/halogen/src/http/handlers/uploads.rs` (new), `crates/halogen/src/form/fields/file_upload.rs` |
| T30.2 | **Builder.** `FileUpload::new(Post::cover)` on `String`/`Option<String>` or a `List` column, with `disk`, `directory`, `visibility`, `image()`, `accepted_file_types`, `max_size_kb`, `multiple` and `reorderable`. Previews of private files use `storage::temporary_url` (`LR/docs/filesystem.md:322`) gated by the resource `view` policy. `ImageColumn::disk(..)` is upgraded to match. | `crates/halogen/src/form/fields/file_upload.rs`, `crates/halogen-schema/src/components/file_upload.rs`, `crates/halogen/src/table/columns/image_column.rs` |
| T30.3 | **React.** Drop zone, progress, preview, reorder and remove. The form store switches to multipart only when a file is pending. | `packages/react/src/components/fields/file-upload.tsx`, `packages/react/src/lib/form-store.ts` |

**Acceptance:** submitting another record's stored path or a forged token is rejected with 422 (feature test); a private-disk preview URL expires; the demo post cover uploads, replaces and deletes cleanly.

### P31: RichEditor and MarkdownEditor (4 d)

- **Milestone:** M2
- **Depends on:** P30
- **Priority:** must-v1 (RichEditor); should-v1 (MarkdownEditor)

| Task | Scope | Owns |
|---|---|---|
| T31.1 | `RichEditor::new(Post::body)` stores HTML, or TipTap JSON on `Json<Value>` with `json()`. The server sanitizes with an allow-list at dehydrate time, so stored content is safe whatever the client sends; the sanitizer crate is to be chosen and verified (unverified). Attachments go through the P30 pipeline, with attachment-ID tamper protection always on. Toolbar configuration. | `crates/halogen/src/form/fields/rich_editor.rs`, `packages/react/src/components/fields/rich-editor.tsx` |
| T31.2 | `MarkdownEditor::new(col)`: a textarea, toolbar and preview; sanitized only when rendered (`F5/packages/forms/docs/11-markdown-editor.md:17`). | `crates/halogen/src/form/fields/markdown_editor.rs`, `packages/react/src/components/fields/markdown-editor.tsx` |

**Acceptance:** a `<script>` or `onerror=` payload posted directly is stored stripped (feature test); a foreign attachment ID is rejected.

### P32: Repeater and Builder (6 d)

- **Milestone:** M2
- **Depends on:** R4, P27
- **Priority:** must-v1 (Repeater on a JSON column); should-v1 (has-many Repeater, Builder)

| Task | Scope | Owns |
|---|---|---|
| T32.1 | A struct-columns macro `halogen::columns!(Member)` for serde structs, so `Form<Member>` binds typed fields. `Repeater::new(Post::members).schema(\|item: Form<Member>\| ..)` on `Json<Vec<Member>>` with per-item validation on nested paths (`LR/docs/validation.md:1474-1560`), `min_items`/`max_items`, and `max_items_for_processing(500)` by default, returning 413 before deserializing (6.x: `F6/docs/14-upgrade-guide.md:155`). Add, delete, reorder, collapse and clone. | `crates/halogen/src/form/fields/repeater.rs`, `crates/halogen-macros/src/columns.rs`, `packages/react/src/components/fields/repeater.tsx` |
| T32.2 | `Repeater::has_many(Post::comments)` with `Form<Comment>`: children are written in the P22 transaction, each against its own policy, with an optional `order_column`. Document when to choose a relation manager instead. | `crates/halogen/src/form/fields/repeater_relationship.rs`, `crates/halogen-macros/src/resource.rs` |
| T32.3 | `Builder::new(Page::content).block("heading", \|b: Form<HeadingBlock>\| ..)` over `#[serde(tag = "type", content = "data")]` enums, sharing the repeater runtime. | `crates/halogen/src/form/fields/builder.rs`, `packages/react/src/components/fields/builder.tsx` |

**Acceptance:** 501 items return 413; a per-item error highlights the right item; has-many children roll back together.

### P33: Infolists and View entries (5 d)

- **Milestone:** M2
- **Depends on:** P22 (View page), R4 (TextEntry), P24 (shared formatter)
- **Priority:** must-v1 (TextEntry, IconEntry, relationship entries, common entry API); should-v1 (the rest)

| Task | Scope | Owns |
|---|---|---|
| T33.1 | `fn infolist()` in `#[halogen::resource]`; the View page renders it when present, otherwise the read-only form. `EntryBase` (label, hidden label, placeholder, `hidden_on`/`visible_on`, url with the scheme allow-list, tooltip, inline label, alignment, column span). The T6.7/P29 layouts are made generic over fields and entries. | `crates/halogen-macros/src/resource.rs`, `crates/halogen/src/entries/mod.rs`, `crates/halogen-schema/src/components/entry.rs`, `packages/react/src/pages/Resources/View.tsx` |
| T33.2 | `TextEntry` (badge, `date_time`, `since`, `numeric`, `money`, `limit`, `copyable`, lists) sharing `lib/format.ts`; `IconEntry::boolean()`; `TextEntry::relationship(Post::user_id, User::name)`; `KeyValueEntry`; `ImageEntry` (P30 URLs); `RepeatableEntry::relationship(..)` with a 1,000-item processing cap (`F6/packages/infolists/docs/08-repeatable-entry.md:173-205`). | `crates/halogen/src/entries/*.rs`, `packages/react/src/components/entries/*.tsx` |

**Acceptance:** the demo post View page shows author, status badge, dates and tags with no form inputs; a hidden entry's value is absent from props.

### P34: Custom pages and host React extensions (7 d)

- **Milestone:** M3. Must land before P18 (schema freeze).
- **Depends on:** R2, P23
- **Priority:** must-v1
- **Goal:** what Filament's feat/inertia-pages attempts (`FIP/docs/06-navigation/02-custom-pages.md:23-47`), done natively inside one SPA with typed props, plus the custom field, column and entry contract modeled on `JsField` (`F5/packages/forms/docs/22-custom-fields.md:301-660`).

| Task | Scope | Owns |
|---|---|---|
| T34.1 | **Schema pages, zero Node.** `#[halogen::page(slug = "settings", policy = SettingsPolicy::view)] impl SettingsPage { fn components(..) }` composes fields, tables, widgets and actions, with an optional typed submit handler. It renders as `Halogen/Pages/Show` and gets a nav item. This also covers singular resources and settings. | `crates/halogen-macros/src/page.rs` (new), `crates/halogen/src/page.rs` (new), `crates/halogen/src/routes.rs`, `packages/react/src/pages/Pages/Show.tsx` |
| T34.2 | **Library exports.** `@halogenhq/react` gains `exports` for `AppLayout`, the `LayoutProps` contract, `DataTable`, `FormRenderer`, the hooks and the generated types (`packages/react/package.json` has no `exports` today). | `packages/react/package.json`, `packages/react/src/index.ts` (new), `packages/react/vite.lib.config.ts` (new) |
| T34.3 | **Host registry.** `Panel::asset_module("/build/halogen-extensions.js")`; inside it, `registerHalogenComponent('MapPicker', lazy(() => import(..)))` and `registerHalogenPage('Reports', ..)`. The renderers look up the registry before `UnknownComponent` (`packages/react/src/components/form-renderer.tsx:41-45`). On the Rust side, a `CustomField`/`CustomColumn`/`CustomEntry` trait with `type Props: Serialize + TS`, exported by ts-rs into the host's `resources/js/halogen/*.gen.ts`. Generators: `make:halogen-page --react` and `make:halogen-component`. | `packages/react/src/lib/registry.ts` (new), `crates/halogen/src/custom.rs` (new), `crates/halogen/src/console/{make_page,make_component}.rs` (new) |

**Acceptance:** a demo schema page works with no Node; a demo host React page renders inside the persistent layout with no document swap (E2E checks that the sidebar does not remount); a host map field receives typed props and round-trips its value.

### P35: Localization and accessibility (5 d)

- **Milestone:** M3. Must land before P18.
- **Depends on:** R2, R4
- **Priority:** must-v1 (the key contract and the a11y baseline)

| Task | Scope | Owns |
|---|---|---|
| T35.1 | **Key contract.** Every UI and server message goes through keys (`halogen::resources.created`) with an embedded `en` catalog. `Panel::locale(..)` or a resolver closure shares the active catalog; React gets a `t()` helper; hosts add or override with `Panel::translations("vi", include_str!(..))`; `<html lang dir>` follows the locale. laravel-rust has no translation module (see section 1), so this is Halogen-owned and upstream ask U7 is filed. | `crates/halogen/src/i18n/**` (new), `crates/halogen/resources/lang/en.json`, every string site (`crates/halogen/src/http/handlers/*.rs`, `packages/react/src/**`) |
| T35.2 | **A11y.** `aria-sort` on sortable `th` (`packages/react/src/components/data-table.tsx:235-246`); focus on the first invalid field after a 422; a skip-to-content link; a route-change announcement and focus reset after Inertia visits; axe-core in E2E. State a WCAG 2.2 AA target. | `packages/react/src/layouts/app-layout.tsx`, `packages/react/src/components/data-table.tsx`, `examples/demo/e2e/**` |

**Acceptance:** `rg` finds no hard-coded user-facing English string outside the `en` catalog (a lint script); a `vi` override changes the toast; axe reports no serious violations on login, index, create, edit and view.

### P36: Release hardening: docs, CI gates, frontend tests, generators (5 d)

- **Milestone:** M4
- **Depends on:** P35
- **Priority:** must-v1 (SECURITY.md, E2E in CI, Vitest, security guide); should-v1 (the rest)

| Task | Scope | Owns |
|---|---|---|
| T36.1 | Root `SECURITY.md`; `docs/version-support-policy.md`; `docs/security.md` covering the compile-time policies, panel defaults, projection, history encryption, CSRF and throttle, bulk caps, upload tokens, and formula injection (structure after `F5/docs/09-advanced/06-security.md`). | `SECURITY.md`, `docs/security.md`, `docs/version-support-policy.md` |
| T36.2 | CI: `rust-version` in `[workspace.package]`; `cargo deny` or `cargo audit`; `npm audit`; `#![warn(missing_docs)]` with `RUSTDOCFLAGS=-D warnings cargo doc`; a Playwright `@playwright/test` package running the demo against Postgres with axe (today `examples/demo/e2e/posts-table.mjs` is not in CI); Vitest plus RTL in `assets.yml`. | `Cargo.toml`, `.github/workflows/{tests,assets}.yml`, `examples/demo/e2e/**`, `packages/react/package.json` |
| T36.3 | Generators:<br>- `make:halogen-user` (`--name`, `--email`, `--password` hidden prompt, `--verified`; host-generated so `halogen` stays driver-free);<br>- `make:halogen-resource` gets `-G`/`-F` short flags, `--record-title-attribute`, `--view`, and a model prompt (`LR/docs/console.md:325-414`);<br>- the generated policy prints an allow-all warning;<br>- the CSP nonce meta in `app.html`, passed to `<ThemeProvider nonce>`;<br>- a URL scheme allow-list shared by URL actions, record URLs and entries. | `crates/halogen/src/console/**`, `crates/halogen/resources/views/app.html`, `packages/react/src/app.tsx`, `crates/halogen/src/url.rs` (new) |

**Acceptance:** CI fails on an advisory, a missing doc or an axe violation; `make:halogen-user` creates a user who can log in; a `javascript:` record URL is rejected in Rust and in Vitest.

### P37: Soft deletes (4 d)

- **Milestone:** M3
- **Depends on:** P8, P22
- **Priority:** should-v1

| Task | Scope | Owns |
|---|---|---|
| T37.1 | Opt-in `#[halogen::resource(soft_deletes = Post::deleted_at)]` on `Column<M, Option<Timestamp>>`. Destroy sets the column, and the generated `query` excludes trashed rows unless `TrashedFilter` says with or only. `RestoreAction`, `ForceDeleteAction` and their bulk forms, under `restore`/`force_delete` policies. File upstream ask U6 for model-level soft deletes (none found in `LR`). | `crates/halogen-macros/src/resource.rs`, `crates/halogen/src/table/filters/trashed_filter.rs`, `crates/halogen/src/actions/{restore,force_delete}.rs` |

**Acceptance:** delete, restore and force-delete in the demo respect their policies; trashed rows are absent by default.

### P38: Realtime tables and performance evidence (4 d)

- **Milestone:** M4
- **Depends on:** P25, P13
- **Priority:** should-v1

| Task | Scope | Owns |
|---|---|---|
| T38.1 | `Table::live_on::<PostSaved>()`: records become `.live(inertia::on(..))`, refreshing over broadcasting (`REG/laravel-rust-http-0.1.2/src/inertia/mod.rs:565-596`; `REG/inertia-laravel-rust-0.1.1/src/props/prop.rs:285`). Something Livewire Filament 6 lacks. | `crates/halogen/src/table/mod.rs`, `crates/halogen-macros/src/resource.rs` |
| T38.2 | A benchmark harness in `examples/demo`: p50/p99 latency and memory for index at 10k and 1M rows (search, sort, filter), store and bulk delete, plus bundle size and payload per visit. Runs in CI as non-blocking; P19 publishes the numbers. | `examples/demo/benches/**`, `.github/workflows/bench.yml` |

**Acceptance:** a second browser sees a new post without polling; the benchmark numbers are committed in a report artifact.

### Existing phases whose scope must grow (exact additions)

| Phase | Additions |
|---|---|
| **P6** | - T6.1 becomes "TextInput on numeric columns" (done in R4.2).<br>- T6.5 is dropped (`revealable` in R4.2).<br>- T6.6 becomes Hidden plus TextEntry (R4.3).<br>- T6.4 `DatePicker` is a thin alias for `DateTimePicker::new(col).without_time()`.<br>- T6.2 Checkbox gains `declined()`.<br>- T6.3 Radio gains `descriptions([(value, text)])`, `boolean()` and the shared OneOfOptions rule.<br>- T6.7 gains `Form::columns(..)`/`Grid::columns(..)` with typed `Breakpoints { default, sm, md, lg, xl }`, breakpoint-aware `ColumnSpan` (today any span other than 1 is full width: `packages/react/src/components/form-renderer.tsx:29,136-138`) and `column_start`, plus layouts generic over entries (P33). |
| **P7** | - T7.1: `disabled_when` also drops the field from writes (finished in T27.3).<br>- T7.3: run after R4; the server re-applies the parent scope during validation (exists plus scope).<br>- Document `visible_when`/`derive_from` as Halogen-owned names (Filament uses JS strings: `F5/packages/forms/docs/01-overview.md:312-335`). |
| **P8** (effort 4–5 d → 8 d; split into T8.1–T8.6) | - Builders target the R2 keys `record_actions`, `toolbar_actions` and `header_actions`.<br>- `Action::schema([..])` (not `form`) with a typed `#[derive(halogen::Input)]` modal input that generates `ModelColumn<Input>` keys, also reused by dashboard filters and import options.<br>- `.url(\|r\| ..)` with the scheme allow-list and `open_url_in_new_tab`.<br>- `modal_heading`, `modal_description`, `modal_submit_action_label`, `modal_icon`, `slide_over()` (Sheet) and `modal_width(ModalWidth)`.<br>- `ActionGroup` and `BulkActionGroup` (the row "..." menu becomes schema-driven).<br>- `.button()`, `.link()`, `.icon_button()`, `.tooltip()`.<br>- `.disabled(\|r\| ..)` and `.authorization_tooltip()` carrying `Access::deny` messages (`REG/laravel-rust-http-0.1.2/src/auth/policy.rs:48`).<br>- Per-record availability sent as `recordActions: { [key]: string[] }`.<br>- Built-in `EditAction`, `ViewAction` (with `in_modal()`), `DeleteAction` and `DeleteBulkAction` objects; `DeleteAction` is a default **Edit page header action** (`F5/packages/panels/src/Commands/FileGenerators/Resources/Pages/ResourceEditRecordPageClassGenerator.php:80`).<br>- `BulkAction::authorize_individual_records` on by default, a `BulkOutcome` summary toast, `deselect_records_after_completion`, and chunked processing.<br>- `.rate_limit(n)` with the framework limiter.<br>- `halogen::Color` promoted from `table::columns`.<br>- `ActionResult { notification, redirect }` using the typed `Notification`. |
| **P9** | - Authorize the owner record (`update` on edit, `view` on View) and apply the related resource's `query` scope.<br>- Generalize `TableQuery::parse` with a namespace prefix (also used by P11 table widgets).<br>- `AttachAction`, `DetachAction`, `AssociateAction` and `DissociateAction` (BelongsToMany attach/sync verified: `LR/docs/model-relationships.md:413-422, 961-963`).<br>- Read-only managers on the View page.<br>- New **T9.3** `make:halogen-relation-manager User posts --generate`. |
| **P10** | After R3's renames:<br>- `assert_table_filter_exists`, `assert_form_field_hidden` (evaluating `Expr` server-side), `assert_form_field_is_disabled`, `assert_has_form_errors([..])` and `assert_has_no_form_errors`;<br>- `assert_forbidden` helpers per ability;<br>- after P8: `call_action`, `call_bulk_action` and `assert_record_action_visible`/`hidden`;<br>- after P13: `assert_database_notification_sent::<User>`. |
| **P11** | Spec to include:<br>- `.can_view(ability)` checked before computing props and on every partial reload;<br>- each widget prop as `inertia::defer(..).group(name).rescue()` (`REG/inertia-laravel-rust-0.1.1/src/props/prop.rs:152-167`) with Skeleton placeholders and an `.eager()` opt-out;<br>- opt-in `.poll(..)` (default off);<br>- dashboard filters as a typed `halogen::Input` struct in the query string, always validated;<br>- charts on vendored shadcn `chart.tsx`/Recharts (not Chart.js), must-v1 types line, bar, area, pie and doughnut, with an accessibility layer and empty state;<br>- table widgets with a namespaced query;<br>- `header_widgets()` and `footer_widgets()` on resources (record or TableQuery aware);<br>- `CustomWidget` via the P34 registry;<br>- the dashboard built on the P34 schema-page mechanism;<br>- `make:halogen-widget --stats\|--chart\|--table`. |
| **P12** | Opt-in `#[halogen::resource(globally_searchable)]` with typed columns (default: the title attribute); per resource apply `view_any` plus the `query` hook and a limit; results link to View or Edit by policy; cmd+K via shadcn Command with a debounce. |
| **P13** | - A package channel `#[notification::channel(name = "halogen")]` (`REG/laravel-rust-notifications-0.1.2/src/notification.rs:223`); `halogen:install` publishes the migration, and store access lives in host-generated code.<br>- Bell, list, mark read and unread, mark all.<br>- Unread count as a live prop when broadcasting is configured, otherwise `usePoll(30000, { only: ['notifications'] })`.<br>- **Broadcast toasts** via `Notification::broadcast(&user)` on a private per-user channel.<br>- Notification actions with sanitized URLs; `duration` and `persistent`. |
| **P14** | - `Panel::password_reset()` (2/min throttle, matching Filament: `F5/packages/panels/src/Auth/Pages/RequestPasswordReset.php:65`) with pages modeled on `SK/resources/js/pages/auth/forgot-password.tsx` and `reset-password.tsx`.<br>- `Panel::email_verification().required()` with middleware.<br>- `Panel::profile()` with an extensible `Form<U>` and password change.<br>- Depends on U4. |
| **P15** | ±1 period TOTP window (`F6/packages/panels/src/Auth/MultiFactor/App/AppAuthentication.php:52`), replay protection (last used step per user in a shared cache), the secret and recovery codes in `Encrypted<T>`, `.required()` with a set-up page, `OneTimeCodeInput`. Verify which TOTP primitive to use (unverified). |
| **P16** | - `Panel<U, P: PanelId = Admin>` marker type, with per-panel URL generation.<br>- Tenancy built on the P22 `query` hook (`tenant_column = Post::team_id`, set on create, tenant-scoped `unique_where`/`exists`).<br>- `Panel::domain(..)` (domain routing exists: `LR/docs/routing.md:409`).<br>- Decide whether U5 is truly required, given that the route closure already captures the panel (`crates/halogen/src/routes.rs:14`).<br>- `make:halogen-panel`. |
| **P17** | - Depends on P13 and P30 (storage) plus `queue::batch` (`REG/laravel-rust-queue-0.1.2/src/queue.rs:780`).<br>- The export query is the policy-checked index query with whitelisted search and filters; panel access is re-checked per chunk; downloads go only to the initiator.<br>- **Formula-injection protection on** for export cells and import-failure CSVs, opted out with `ExportColumn::without_formula_injection_protection()` (`F6/docs/14-upgrade-guide.md:136-148`).<br>- The import checks `create` or `update` per row.<br>- Default `max_rows` and `chunk_size`; `resolve_record` upsert; relationship lookup.<br>- `make:halogen-exporter` and `make:halogen-importer`.<br>- The XLSX crate is a should-v1 decision (unverified). |
| **P18** | - Depends on P34 and P35.<br>- `trait halogen::Plugin<U> { fn id(); fn register(panel) -> Panel<U> }` adds resources, pages, navigation items, render hooks, assets and registry modules.<br>- **Render hooks:** a typed `RenderHook` enum over a small documented set (head, body end, before/after the login form, sidebar navigation start/end, content before/after, user menu before/after).<br>- Deprecation policy: `#[deprecated(since, note)]` aliases for one minor, an UPGRADE.md section per minor, and a decision whether the renderer accepts schema `v` N-1. |
| **P19** | Pages: installation, resources, one page each for fields, columns, filters, actions and entries, panel configuration, security (from P36), testing, deployment (no asset step; nothing to cache), upgrade, version support, contributing, plugins, a positioning page against Filament 6 and the inertia-pages branch with citations, and the P38 numbers. Examples compile as doctests or `examples/`. |
| **P20** | Ejected components keep type-checking against `schema.gen.ts`. Registry entries for the P34 extension points. |
| **P21** | Published only after the D8 gate (section 6). |

Must-v1 gaps covered by these growth items rather than new phases: Delete on the Edit page (P8), per-record action visibility (R1 plus P8), typed modal input (P8), URL actions (P8), the export and import security defaults (P17), widget authorization (P11), password reset and profile (P14), and render hooks (P18).

---

## 6. Proposed ordering under D8

The D8 gate is: publish to crates.io and npm only after every **must-v1** phase below is complete and verified. Should-v1-only phases may follow in 1.x minors (see D16 in section 8).

```
R0 (realign in-flight P6/P7/P10, merge)            ~0.5 d
 └─▶ R1 security defaults                          4 d
      └─▶ R2 schema contract                       4 d
           ├─▶ R3 table/testing vocabulary         3 d   ┐ parallel (disjoint files)
           └─▶ R4 form store + P6 vocabulary       5 d   ┘
                │
Wave B ─▶ P22 resource core ‖ P35 i18n + a11y ‖ P6 rest (T6.4 alias, T6.7 breakpoints)
Wave C ─▶ P8 actions (grown) ‖ P24 table columns ‖ P27 field behaviour ‖ P7 T7.3
Wave D ─▶ P9 relation managers ‖ P25 filters/pagination ‖ P28 relationship inputs ‖ P29 tabs/wizard
Wave E ─▶ P30 FileUpload ‖ P33 infolists ‖ P23 navigation/shell ‖ P10 (grown)
Wave F ─▶ P31 RichEditor ‖ P32 Repeater ‖ P34 custom pages/extensions
M3     ─▶ P11 widgets ‖ P13 notifications ‖ P14 auth pages
M4     ─▶ P17 import/export ‖ P36 release hardening ─▶ P18 plugin API + schema v1 freeze ─▶ P19 docs
        ══ D8 gate: publish ══ ─▶ P21 launch
1.x    ─▶ P12 global search · P15 MFA · P16 panels/tenancy · P20 eject · P26 inline edit · P37 soft deletes · P38 realtime/bench
```

**Why this order:**
- R1 and R2 change `handle_inertia_requests.rs`, `resources.rs` and the schema, which every later phase builds on, so they come first and run in sequence.
- R4's store is a prerequisite for P7 T7.3, P27–P32 and P34's field contract.
- P22's query hook and transactions are prerequisites for P9, P12, P16, P17, P28 and P32.
- P34 and P35 must precede P18, because the freeze locks the extension contract and the message-key contract.
- Within a wave, phases are chosen to own disjoint files, so lanes don't collide. The exception is `crates/halogen-macros/src/resource.rs`: P22, P24, P25 and P28 all touch it. Run those in different waves, as above, or give that file to one lane per run.

**Must-v1 gate set:**
- R1–R4;
- P6, P7, P8, P9, P10 (grown);
- P11, P13, P14, P17, P18, P19;
- P22, P23, P24, P25, P27, P28, P29, P30, P31, P32, P33, P34, P35, P36.

P20 is should-v1. P21 is the launch.

**Should-v1-only phases (after publish, 1.x):** P12, P15, P16, P20, P26, P37, P38. Several reports rated P12 global search and P16 multiple panels as should-v1. If the maintainer considers them table stakes, move them into the gate. That would add about 9 days.

**Rough effort:** R0–R4 about 16.5 d. Remaining must-v1 phases (with growth) about 110–125 agent-days, run across about 10 waves with 3–4 parallel phases each. This is an estimate, not a commitment; D5's 2027-01-12 date covered M1 only and no longer bounds the release.

---

## 7. Naming corrections (D6/D7) against the latest Filament vocabulary

| Halogen today or planned | Correct name (Rust form) | Source |
|---|---|---|
| `BadgeColumn::new(c).colors(..)` | `TextColumn::new(c).badge().colors(..)` | `F5/packages/tables/src/Columns/BadgeColumn.php:5-8`; `F6/docs/14-upgrade-guide.md:396` |
| `BooleanColumn` | `IconColumn::new(c).boolean()`, `true_color`, `false_color`, `true_icon`, `false_icon` | `F5/packages/tables/src/Columns/BooleanColumn.php:7-10`; `F5/packages/tables/src/Columns/IconColumn.php:58-124`; `F6/docs/14-upgrade-guide.md:397` |
| `DateColumn` (`since()`, format) | `TextColumn::..date()`, `date_time()`, `time()`, `since()`, `timezone()` | `F5/packages/tables/src/Columns/Concerns/CanFormatState.php:65-123, 299-321` |
| `NumberInput` (planned T6.1) | `TextInput::new(c).numeric()`, `integer()`, `min_value()`, `max_value()`, `step()` | `F5/packages/forms/src/Components/TextInput.php:100-149`; `F5/packages/forms/src/Components/Concerns/HasStep.php:11` |
| `Password` (planned T6.5) | `TextInput::new(c).password().revealable()` | `F5/packages/forms/src/Components/TextInput.php:166` |
| `Placeholder` (planned T6.6) | `TextEntry::new(..)` / `TextEntry::state(..)` | `F5/packages/forms/src/Components/Placeholder.php:8`; `F6/docs/14-upgrade-guide.md:395` |
| Toggle `on_label`, `off_label` | `on_icon`, `off_icon`, `on_color`, `off_color`, `inline` | `F5/packages/forms/src/Components/Concerns/HasToggleIcons.php:15-22`, `HasToggleColors.php:13-20` |
| Schema `actions`, `bulkActions` | `recordActions`, `toolbarActions` (plus `headerActions`) | `F5/packages/tables/src/Table/Concerns/HasRecordActions.php:150-157`, `HasBulkActions.php:48-53`; `F6/docs/14-upgrade-guide.md:257-260` |
| Action `form([...])` (P8 spec, schema) | `Action::schema([...])` | `F5/packages/actions/src/Concerns/HasSchema.php:123-128`; `F6/docs/14-upgrade-guide.md:189-191` |
| Multi-value select filter (future) | `SelectFilter::multiple()` (never `MultiSelectFilter`) | `F6/docs/14-upgrade-guide.md:398` |
| Column toggle UI wording | "Column manager" | `F6/docs/14-upgrade-guide.md:262-264` |
| `Panel::brand`, key `brand` | `Panel::brand_name`, key `brandName` | `F5/packages/panels/src/Panel/Concerns/HasBrandName.php:12` |
| `Form::schema(..)` | `Form::components(..)` (keep `schema` as an alias, as Filament does) | `F5/packages/schemas/src/Concerns/HasComponents.php:56,79`; `F5/docs/03-resources/01-overview.md:138-150` |
| Toast `type: 'error'` | Status `danger` (`success`, `warning`, `danger`, `info`); flash key `toast` kept (D6) | `F5/packages/notifications/src/Concerns/HasStatus.php:11-38` |
| `navigation_icon = "users"` (string) | `navigation_icon = Icon::Users` (typed; Filament types it `string \| BackedEnum`) | `F5/docs/03-resources/01-overview.md:364-380` |
| Testing `has_record`, `missing_record` | `assert_can_see_table_records`, `assert_can_not_see_table_records` | `F5/packages/tables/src/Testing/TestsRecords.php` |
| Testing `has_column` | `assert_table_column_exists` | `F5/packages/tables/src/Testing/TestsColumns.php` |
| Testing `form_has_field` | `assert_form_field_exists` (plus `assert_form_field_hidden`, `assert_has_form_errors`) | `F5/packages/forms/src/Testing/TestsForms.php` |
| Testing `toast(kind, msg)` | `assert_notified(Status, msg)` | `F5/packages/notifications/src/Testing/TestsNotifications.php:17` |
| Testing request helpers | `.search()`, `.sort()`, `.filter()` mirroring `searchTable`, `sortTable`, `filterTable` | `F5/packages/tables/src/Testing/TestsColumns.php:685-703`; `TestsFilters.php:24` |
| `cursor_paginate()` only | `Table::pagination_mode(PaginationMode::Cursor\|Simple)`; keep `cursor_paginate()` as sugar | `F5/packages/tables/docs/01-overview.md:316-345` |
| Global per-page constants | `Table::paginated([..])`, `default_pagination_page_option(n)` | `F5/packages/tables/docs/01-overview.md:200-258` |
| Hard-coded bulk cap | `Table::max_selectable_records(n)` | `F5/packages/tables/docs/04-actions.md:406-442` |
| `make:halogen-resource --generate --force` | Add `-G` and `-F` short flags, `--record-title-attribute`, `--view` | `F5/packages/panels/src/Commands/MakeResourceCommand.php:39-42, 118-240` |

**Kept deliberately:**
- `new`, not `make` (D7).
- `without_*` opt-outs (D6).
- Typed columns instead of `attribute()`/`column()` strings.
- `visible_when`, `required_when`, `disabled_when` and `derive_from`. These are Halogen-owned names, because Filament's equivalents are JS strings (`hiddenJs`, `afterStateUpdatedJs`) that Halogen intentionally does not copy.
- PascalCase page files. D6 ranks laravel-rust above the starter kit; the starter kit now uses lowercase (`SK/resources/js/pages/auth/login.tsx`).

---

## 8. Decisions to record

| ID | Decision | Recommendation | Reason |
|---|---|---|---|
| D9 | Redo before features | R1–R4 run before any new P-phase. Stop T6.1, T6.5 and T6.6 in the in-flight run and discard their uncommitted lane work (section 0). | Shipped code has security and contract defects (section 3, items 1–15). Every later phase builds on those files, and D8 makes fixing now free. |
| D10 | Vocabulary baseline | Halogen targets Filament **6.x** vocabulary. A name that 5.x marks `@deprecated` is never shipped. Re-check the 6.x upgrade guide at each phase spec. | 5.x deprecations are removed in 6.x (`F6/docs/14-upgrade-guide.md:388-398`). D7 says Filament supplies the vocabulary, and renames after v1 break schema v1. |
| D11 | Browser payload projection | Records reach the browser projected to the declared columns, fields, route key and title. The shared user is a typed `PanelUser`. Opt-out: `without_projection`. | Stricter than Filament's whole-model exposure (`F5/docs/03-resources/01-overview.md:682-700`). Halogen knows the columns at compile time, and an SPA puts props into page JSON and history. |
| D12 | Secure defaults stricter than Filament | Defaults:<br>- per-record bulk authorization;<br>- inline edits check `update`;<br>- history encryption on;<br>- fail-closed install policy outside `local`;<br>- file-path and attachment tamper protection with no v1 opt-out;<br>- formula injection on;<br>- processing caps (500/500/1,000);<br>- pagination enforcement;<br>- the TOTP ±1 window;<br>- dashboard filters always validated. | Matches or exceeds 6.x (`F6/docs/14-upgrade-guide.md:112-160`). Type safety lets Halogen enforce these at compile or boot time. |
| D13 | Icons | Typed `halogen::Icon` (lucide names, ts-rs union), resolved through lucide `DynamicIcon`/`dynamicIconImports` as code-split chunks. | Removes the silent 4-icon fallback (`packages/react/src/components/nav-main.tsx:11-16`) and keeps the T4.5 initial-load budget. One report proposed a static map, which I reject because it would bloat the bundle. |
| D14 | Form state | One Inertia `useForm` store with JSON values; multipart only when files are pending. The field props contract `{ value, onChange, onBlur, id, ariaDescribedBy, error, disabled }` is also the plugin-field contract. | DOM read-back (`phase/p6-p7-p10:packages/react/src/components/form-renderer.tsx:40-90`) blocks repeaters, files, dirty tracking and plugin fields (`IN/packages/react/src/useForm.ts:35-112`). |
| D15 | Extension contract before the freeze | Custom pages (schema pages with no Node; host React pages through a registered ES module) and custom field, column and entry components with ts-rs props ship in P34, before P18. Zero Node remains the default path. | This is the ground Filament's inertia-pages branch contests (`FIP/docs/06-navigation/02-custom-pages.md:23-47`). Filament cannot generate types for it (`F5/packages/forms/docs/22-custom-fields.md:702`). |
| D16 | Release gate refinement (amends D8) | must-v1 = the phases listed in section 6 and gates publishing. should-v1 = 1.x minors. later = backlog. This document is the parity definition D8 refers to. | D8 says "must-v1 as defined by the parity research". This makes the set explicit and stops scope creep from blocking release indefinitely. |
| D17 | Localization | A Halogen-owned key contract with an embedded `en` catalog and host overrides; locale resolved per request. D82 sets English and Vietnamese as the official v1 locales. P35 covers right-to-left layouts. File U7 upstream for a translation module. | laravel-rust has no translation module (grep in `LR/crates`). Message keys must exist before the schema freeze. |
| D18 | Charts | Vendor shadcn `chart.tsx` on Recharts 3.8.0, not Chart.js. | Matches the shadcn stack (`UI/apps/v4/registry/bases/base/ui/chart.tsx`; `UI/apps/v4/package.json:93`). |
| D19 | Soft deletes | Halogen-level opt-in (`soft_deletes = Post::deleted_at`) until upstream U6 lands, then delegate. | laravel-rust has only the `soft_deletes()` migration helper (`REG/laravel-rust-database-0.1.4/src/db/schema/blueprint.rs:331-334`). |
| D20 | Version floors | Keep the `laravel-rust = "0.1.2"` caret floor, since no 0.1.3 or 0.1.4 API is used and CI already tests minimum and latest. Revisit at publish. Raise `@inertiajs/react` to `^3.11.0`. | 0.1.2→0.1.4 changed nothing Halogen uses (audit report). Inertia 3.9.1 fixed same-origin XSRF and the history-encryption IV (`IN/CHANGELOG.md:56-61`), and the lock already resolves 3.11.0. |
| D21 | Relationship naming form | Relationship columns, entries and filters use the FK form `(Post::user_id, User::name)`, consistent with `Select::relationship`. A relation-typed overload `(Post::user, ..)` is added only after verifying that typed relation values can be named generically in the driver-free crate. | Keeps one consistent, already-working typed form. The relation form is unverified (audit report). |
| D22 | Persistence of per-viewer table state | Column visibility and the last list query live in localStorage (try/catch). Shareable state (search, sort, filters, page, tab) stays in the URL. No server session persistence in v1. | The URL is already the single source of table state (`crates/halogen/src/resource.rs:139-176`). localStorage suits per-viewer conveniences only. |

**Upstream additions to the U table:**

| ID | Ask | Unblocks |
|---|---|---|
| U6 | Model-level soft deletes | P37, the TrashedFilter |
| U7 | A translation module | P35 consolidation |
| U8 | Precognition support | later live validation; grep of `LR` found none |

**Still unverified after my re-checks; resolve these in the phase specs:**
- whether model hooks inside `db::transaction` use the transaction connection (P22);
- the TOTP primitive (P15);
- the XLSX writer crate (P17);
- the HTML sanitizer crate (P31);
- generic naming of typed relations (D21);
- whether `#[laravel::query]` can capture a dynamic `filter[..]` map;
- crates.io's latest laravel-rust beyond the local registry cache;
- the 6.x release date.