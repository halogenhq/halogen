# P6: Remaining field types and layout

- **Milestone:** M2
- **Status:** todo
- **Depends on:** P5
- **Effort:** 3 d
- **Branch:** `phase/P6`
- **Mode:** fan-out using the P3 lane template

| Task | Component | Column type bound | Status |
|---|---|---|---|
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
