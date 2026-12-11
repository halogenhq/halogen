# P6: Remaining fields and layout

- **Milestone:** M3; the v1 audit additions (T6.11–T6.13) in M6
- **Status:** done
- **Reopened:** on 2026-12-04 by the v1 audit (`roadmap/research/v1-audit-2026-12-04.md`); its additions are T6.11–T6.13, and the earlier tasks stay done.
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
| T6.11 | **Designed date and time pickers (FLD-07–FLD-10).** UI SDK's calendar through shadcn's ui-sdk base (D54), with `@ui-sdk/react`'s `date-picker` and `time-input`, becomes the default for `DateTimePicker`, `DatePicker` and `TimePicker`: a date typed in the user's language or picked in the calendar, a time beside it, full keyboard support, ISO date strings, and `.native()` to opt back into the browser's input. The calendar's `range` mode draws `DateRangePicker`; react-day-picker is never added. `first_day_of_week`, `disabled_dates`, `hours_step`, `minutes_step` and `seconds_step` (server rules in the picker's zone, and a list of the stepped times in place of the time input), `close_on_date_selection` and `default_focused_date`; `TimePicker::min_time`, `max_time` and `minutes_step`; `DateRangePicker::new(start, end)` writing two typed columns of one kind of date, whole or empty, with after-or-equal implied. Below `sm` the zone note sits under the input. `display_format` waits on UI SDK (see Gaps). Demo: Meetup `starts_at` and `ends_at` as a `DateRangePicker` in 15-minute steps, `registration_closes_at`; AgendaItem `starts_at` in 5-minute steps; Post `published_at` and `expires_on`. | `crates/halogen/src/form/fields/{date_time_picker,date_picker,time_picker,date_range_picker}.rs` (range new), `packages/react/src/components/fields/{date-time-picker,time-picker,date-range-picker}.tsx`, `packages/react/src/components/ui/calendar.tsx` (shadcn's ui-sdk file) | done |
| T6.12 | **Text and choice details (FLD-03–FLD-06, FLD-11, FLD-12).** A typed `Mask` (`Pattern(..)`, `Money { thousands, decimal, precision }`) that keeps JSON numbers in the store and validates the unmasked value; `copyable`, `datalist`, typed `autocomplete`, `autocapitalize` and `current_password` (checked against the acting user's hash); text prefixes and suffixes as muted add-ons; `accepted()` and `declined()` shared by `Toggle` and `Checkbox`; `Textarea::cols` and `without_grammarly`; an empty `ColorPicker` that shows no color and offers a clear button, on `@ui-sdk/react/color-picker` (D54), which P28 T28.5's formats, alpha and swatches share. Demo: Meetup `price` and Post `fee` masked in đồng, Venue `phone` copyable, Venue `city` with a datalist, autocapitalization and autocomplete, the profile's current password, the Category `slug` prefix as an add-on, and Category `color` with the theme's swatches. | `crates/halogen/src/form/fields/{text_input,toggle,checkbox,textarea,color_picker}.rs`, their `.tsx` files | done |
| T6.13 | **`Slider` and `CodeEditor` (FLD-01, FLD-02).** `Slider::new(col)` on numeric columns and `Json<[T; 2]>` ranges, its bounds as server rules, on UI SDK's slider through shadcn's ui-sdk base (`ui/slider.tsx`); `CodeEditor::new(col).language(Language::Json)` on CodeMirror 6 in a lazy chunk (`codemirror` 6.0.2, `@codemirror/view` 6.44.2, `@codemirror/state` 6.7.6 and `@codemirror/lang-json` 6.0.2, verified on npm when the task started), validating JSON on the server for `Json<Value>` columns and for `Language::Json`. Demo: Settings `structured_data` becomes a `CodeEditor`; `Slider` goes in the coverage map's "Not placed" list until the magazine needs one. | `crates/halogen/src/form/fields/{slider,code_editor}.rs` (new), `packages/react/src/components/fields/{slider,code-editor}.tsx` (new), `packages/react/package.json` | done |

**T6.12 notes**

- **Masks are typed by the column.** `mask` takes an `InputMask<V>`: `Money { thousands, decimal, precision }` compiles on a `Numeric` column and `Pattern::new("ISSN 9999-9999")` on a `Text` one (`tests/ui/mask_of_another_kind_of_column.rs`). Core's `mask.ts` formats and parses both, with no mask library: the money input shows the grouped text and writes the JSON number that it reads, so the column's own rules check a number, and a pattern adds a `regex` rule that the server checks as well. The demo's `DONG` mask (`src/admin/mod.rs`) serves Meetup `price` and Post `fee`, and `a_writers_fee_reads_grouped_and_posts_as_a_number` asserts that a number saves and `"3,000,000"` doesn't.
- **Options that mean something on one kind of input only don't compile on another.** `datalist` and `autocapitalize` take a text column, `copyable` an unmasked input and `current_password` a password one (`TextInput`'s `Unmasked` and `Masked` states), as `text_details_on_a_number_column.rs` and `copyable_or_current_password_of_the_wrong_input.rs` show.
- **`current_password`** is a field rule that checks a filled value against the acting user's hash, under the throttle that the panel's password update uses (`http/handlers/passwords.rs`), and an empty value passes, so a page requires it where it needs it. The demo profile requires it once the email changes, and no longer calls `check_current_password` itself.
- **Prefixes and suffixes.** A text `prefix` or `suffix` sits on a muted add-on of its own (`bg-inset`), and an icon stays inside the box.
- **The color picker** composes the parts of `@ui-sdk/react/color-picker` in a popover, as shadcn's ui-sdk base has no file for it: the text input beside a swatch that opens the area, the hue slider, the alpha slider when the field has `alpha`, and the field's swatches. An empty value shows a crossed swatch, and a nullable column gets a clear button. It writes the color in the field's `ColorFormat`, whose rule the server checks; this is the half of P28 T28.5 that isn't the select.

## Acceptance

- Every component is used in the demo `Post` form and has a feature test.
- Each type bound has a `trybuild` test.
- At the `md` breakpoint and above, a `Grid::columns(Breakpoints { md: 2, .. })` renders two columns (E2E).

**Acceptance of the v1 audit additions**
- A Meetup start off its 15-minute step gets a 422, and the picker offers only steps (feature test, E2E).
- The designed picker works by keyboard alone and passes axe (E2E).
- A masked fee posts a JSON number, and invalid JSON in `structured_data` is rejected on the server.

**Gaps**

- **`display_format` (T6.11).** UI SDK's `DatePickerInput` formats a date by its `locale` alone, and takes no pattern of its own (`node_modules/@ui-sdk/react/docs/components/date-picker.md`, Language, at `0.1.0-beta.24`), so a picker can't show `d/m/Y` in an English page. Decision: the pickers follow the user's locale, `display_format` isn't offered, and it lands once UI SDK takes a format; ask for it on vercel-labs/ui.
- **Labels of composite controls.** UI SDK's `TimeInput` is a group of spinbuttons, a slider's thumbs are range inputs inside `SliderThumb`, which takes no `id`, and CodeMirror's content is its own element, so a `<label for>` names none of them. Decision: each takes `aria-label` from the field's label, or from the catalog for a range's ends and a time beside a date.
