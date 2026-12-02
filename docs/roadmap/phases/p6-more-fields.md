# P6: Remaining field types and layout

- **Milestone:** M2
- **Status:** todo
- **Depends on:** P5
- **Effort:** 3 d
- **Branch:** `phase/P6`
- **Mode:** wave 1 is T6.0 alone; wave 2 fans out using the P3 lane template

| Task | Component | Column type bound | Status |
|---|---|---|---|
| T6.0 | Split the built-in component types in `crates/halogen-schema` into one module per component (`src/components/<name>.rs`, re-exported). Each later lane can then own its schema struct alongside its builder and React file. P3 lanes were blocked editing one shared `lib.rs`. | none | todo |
| T6.1 | `NumberInput` (`min`, `max`, `step`, integer vs decimal) | numeric types | todo |
| T6.2 | `Checkbox` | `bool` | todo |
| T6.3 | `Radio` (options, inline) | `T: Serialize + DeserializeOwned` | todo |
| T6.4 | `DatePicker` (date only, `Date` type) | `Date` | todo |
| T6.5 | `Password` (`revealable`, hashed on save, `hidden_on(Edit)` by default) | text | todo |
| T6.6 | `Hidden`, `Placeholder` (read-only text) | any or none | todo |
| T6.7 | Layout: `Section` (heading, description, collapsible), `Grid` (`columns(n)`, `column_span`) | none | todo |

Layout components nest other components. The schema uses `children` on `Component`, which P1 reserved.

## Acceptance

Each component appears in the demo `Post` form with a passing feature test and a `trybuild` bound test.

## Additions from the parity research

Source: `docs/research/filament-parity-2026-12-02.md`, section 5. These supersede the original rows (D9, D10).

- **T6.1 `NumberInput`:** superseded by R4.2. `TextInput` binds numeric columns, with `numeric`, `integer`, `min_value`, `max_value` and `step`.
- **T6.5 `Password`:** superseded by R4.2. Use `TextInput::password().revealable()`.
- **T6.6 `Placeholder`:** superseded by R4.3, `TextEntry`. `Hidden` stays.
- **T6.4 `DatePicker`:** becomes a thin alias for `DateTimePicker::new(col).without_time()`.
- **T6.2 Checkbox:** gains `declined()`.
- **T6.3 Radio:** gains `descriptions([(value, text)])`, `boolean()` and the shared OneOfOptions rule.
- **T6.7 Section and Grid:** gain:
  - `Form::columns(..)` and `Grid::columns(..)` with typed `Breakpoints { default, sm, md, lg, xl }`;
  - a breakpoint-aware `ColumnSpan` and `column_start`;
  - layouts generic over entries, for P33.
