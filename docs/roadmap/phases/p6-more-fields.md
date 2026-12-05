# P6: Remaining fields and layout

- **Milestone:** M3; the v1 audit additions (T6.11–T6.13) in M6
- **Status:** todo
- **Reopened:** on 2026-12-04 by the v1 audit (`docs/research/v1-audit-2026-12-04.md`); its additions are T6.11–T6.13, and the earlier tasks stay done.
- **Effort:** +8 d for the v1 audit additions
- **Depends on:** P5; T6.8–T6.10 also depend on R4; T6.11 and T6.12 on P58 (UI SDK's date, time and color pickers)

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
| T6.8 | Choice details:<br>- `Checkbox::declined()`;<br>- `Radio::descriptions([(value, text)])` and `boolean()`;<br>- a shared one-of-options rule for `Select` and `Radio` | `form/fields/{checkbox,radio,select}.rs`, their `.tsx` files | done |
| T6.9 | `DatePicker` becomes a thin alias for `DateTimePicker::new(col).without_time()`, with one renderer | `form/fields/{date_picker,date_time_picker}.rs`, `fields/date-picker.tsx` | done |
| T6.10 | Responsive layout:<br>- typed `Breakpoints { default, sm, md, lg, xl }` for `Form::columns` and `Grid::columns`;<br>- a breakpoint-aware `ColumnSpan` and `column_start`;<br>- layouts generic over entries, so P33 can reuse them | `form/layouts/**`, `form-renderer.tsx` | done |
| T6.11 | **Designed date and time pickers (FLD-07–FLD-10).** A shadcn Calendar in a Popover with a time input and full keyboard support becomes the default for `DateTimePicker`, `DatePicker` and `TimePicker`, and `.native()` opts back into the browser's input. On P58's base (D54) these are shadcn's ui-sdk `calendar` and `@ui-sdk/react`'s `date-picker`, `date-input` and `time-input`, in ISO date strings, with the Calendar's `range` mode for `DateRangePicker`; react-day-picker is never added. `display_format`, `first_day_of_week`, `disabled_dates`, `hours_step`, `minutes_step` and `seconds_step` (server `multiple_of` rules), `close_on_date_selection` and `default_focused_date`; `TimePicker::min_time`, `max_time` and `minutes_step`; `DateRangePicker::new(start, end)` writing two typed columns with after-or-equal implied. Below `sm` the zone note sits under the input. Demo: Meetup `starts_at` and `ends_at` as a `DateRangePicker` in 15-minute steps, `registration_closes_at`; AgendaItem `starts_at` in 5-minute steps; Post `published_at` and `expires_on`. | `crates/halogen/src/form/fields/{date_time_picker,date_picker,time_picker,date_range_picker}.rs` (range new), `packages/react/src/components/fields/{date-time-picker,time-picker,date-range-picker}.tsx`, `packages/react/src/components/ui/calendar.tsx` (vendored) | todo |
| T6.12 | **Text and choice details (FLD-03–FLD-06, FLD-11, FLD-12).** A typed `Mask` (`Pattern(..)`, `Money { thousands, decimal, precision }`) that keeps JSON numbers in the store and validates the unmasked value; `copyable`, `datalist`, typed `autocomplete`, `autocapitalize` and `current_password` (checked against the acting user's hash); text prefixes and suffixes as muted add-ons; `accepted()` and `declined()` shared by `Toggle` and `Checkbox`; `Textarea::cols` and `disable_grammarly`; an empty `ColorPicker` that shows no color and offers a clear button, on `@ui-sdk/react/color-picker` (D54), which P28 T28.5's formats, alpha and swatches share. Demo: Meetup `price` and Post `fee` masked, Venue `phone`, Staff `api_token` copyable, Venue `city` with a datalist, the profile's current password, Category `slug` prefix and `color`. | `crates/halogen/src/form/fields/{text_input,toggle,checkbox,textarea,color_picker}.rs`, their `.tsx` files | todo |
| T6.13 | **`Slider` and `CodeEditor` (FLD-01, FLD-02).** `Slider::new(col)` on numeric columns and `Json<[T; 2]>` ranges, its bounds as server rules, on a vendored shadcn slider; `CodeEditor::new(col).language(Language::Json)` on CodeMirror 6 in a lazy chunk (versions verified on npm when the task starts), validating JSON on the server for `Json<Value>` columns. Demo: Settings `structured_data` becomes a `CodeEditor`; `Slider` goes in the coverage map's "Not placed" list until the magazine needs one. | `crates/halogen/src/form/fields/{slider,code_editor}.rs` (new), `packages/react/src/components/fields/{slider,code-editor}.tsx` (new), `packages/react/package.json` | todo |

## Acceptance

- Every component is used in the demo `Post` form and has a feature test.
- Each type bound has a `trybuild` test.
- At the `md` breakpoint and above, a `Grid::columns(Breakpoints { md: 2, .. })` renders two columns (E2E).

**Acceptance of the v1 audit additions**
- A Meetup start off its 15-minute step gets a 422, and the picker offers only steps (feature test, E2E).
- The designed picker works by keyboard alone and passes axe (E2E).
- A masked fee posts a JSON number, and invalid JSON in `structured_data` is rejected on the server.
