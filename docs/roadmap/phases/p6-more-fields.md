# P6: Remaining fields and layout

- **Milestone:** M3
- **Status:** in progress
- **Depends on:** P5; T6.8–T6.10 also depend on R4

T6.1, T6.5 and T6.6 were planned as separate components. The parity research (D9, D10) replaced them: Filament has no `NumberInput` or `Password` class, and it deprecated `Placeholder`. R4 builds the replacements instead.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T6.0 | Split the built-in schema types into one module per component (`crates/halogen-schema/src/components/<name>.rs`) | `crates/halogen-schema/src/**` | done |
| T6.1 | Numeric input: superseded by R4.2 (`TextInput` on numeric columns, `numeric`, `integer`, `min_value`, `max_value`, `step`) | — | superseded |
| T6.2 | `Checkbox` on `bool` columns | `form/fields/checkbox.rs`, `fields/checkbox.tsx` | done |
| T6.3 | `Radio` with options and inline layout | `form/fields/radio.rs`, `fields/radio.tsx` | done |
| T6.4 | `DatePicker` for date columns | `form/fields/date_picker.rs`, `fields/date-picker.tsx` | done |
| T6.5 | Password: superseded by R4.2 (`TextInput::password().revealable()`) | — | superseded |
| T6.6 | `Hidden` stays; `Placeholder` is superseded by R4.3 (`TextEntry`) | `form/fields/hidden.rs` | done |
| T6.7 | `Section` (heading, description, `collapsible`, `collapsed`, `column_span`) and `Grid` (`columns`, `column_span`). Each nests the components that its `schema(..)` adds in the `children` of its own schema type (`halogen_schema::{Section, Grid}`), which the renderer lays out and the form validates and writes as its own fields. `Component` has no reserved `children` key. | `form/layouts/**`, `form-renderer.tsx` | done |
| T6.8 | Choice details:<br>- `Checkbox::declined()`;<br>- `Radio::descriptions([(value, text)])` and `boolean()`;<br>- a shared one-of-options rule for `Select` and `Radio` | `form/fields/{checkbox,radio,select}.rs`, their `.tsx` files | todo |
| T6.9 | `DatePicker` becomes a thin alias for `DateTimePicker::new(col).without_time()`, with one renderer | `form/fields/{date_picker,date_time_picker}.rs`, `fields/date-picker.tsx` | todo |
| T6.10 | Responsive layout:<br>- typed `Breakpoints { default, sm, md, lg, xl }` for `Form::columns` and `Grid::columns`;<br>- a breakpoint-aware `ColumnSpan` and `column_start`;<br>- layouts generic over entries, so P33 can reuse them | `form/layouts/**`, `form-renderer.tsx` | todo |

## Acceptance

- Every component is used in the demo `Post` form and has a feature test.
- Each type bound has a `trybuild` test.
- At the `md` breakpoint and above, a `Grid::columns(Breakpoints { md: 2, .. })` renders two columns (E2E).
