---
title: Forms
description: Declare typed fields and layouts once for resource pages, modals and schema pages, with validation and writes enforced by the server.
type: explanation
related:
  - forms/field-basics
  - forms/validation
  - layouts/compose
  - concepts/writes
  - forms/text-input
prerequisites:
  - concepts
filament: Forms
---

Forms collect the values a panel user creates or edits. You bind fields to typed model columns, arrange them in layouts and declare their rules in Rust. The server authorizes, validates and writes each submission.

```mermaid
flowchart LR
    Columns[Typed columns] --> Form[Fields and layouts]
    Form --> Page[Form on the page]
    Page --> Check[Server validation and authorization]
    Check --> Write[Model write]
```

Typed columns select compatible fields. The form sends input to server validation and authorization before the model writes it.

## A form in a resource

A resource's `form` method receives an empty `Form<Model>` and returns its fields and layouts:

```rust,standalone_crate {title="src/admin/resources/customers.rs" preview="A customer’s edit form with Name, Email, Phone and Country inputs holding Ethan Carter’s details, the required ones marked with an asterisk."}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique(),
            TextInput::new(Customer::phone).tel().max_length(32),
            TextInput::new(Customer::country).required().max_length(100),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name).searchable(),))
    }
}
# fn main() {}
```

Halogen uses that definition on Create and Edit. View displays it read-only unless the resource defines an [infolist](../infolists/index.md).

## Fields bound to typed columns

A field identifies its column with a value such as `Customer::email`. The compiler rejects incompatible fields and methods: a toggle requires a boolean, while numeric bounds require numbers. The server decodes submitted values into the column's Rust type before calling its setter. Model hooks and events participate in the write.

## The server decides what's written

The browser evaluates expressions while users type; the server evaluates them again on save. Hidden, disabled and unauthorized fields are excluded from validation and writes. Each validation error appears beneath its field. At boot, required model columns must have a create requirement, a default or a server assignment.

## The same fields everywhere

[Action modals](../actions/modals.md), [schema pages](../pages/schema-pages.md) and [dashboard filters](../widgets/dashboards.md) bind fields to keys from a struct deriving `halogen::Input`. Resource forms can include those keys as [extra inputs](extra-inputs.md). Layouts respond to their container width, so the same definition fits pages, modals and narrow screens.

## Guides

- [Validate input](validation.md)
- [Show, hide and disable fields](conditions.md)
- [Make options follow other fields](dependent-options.md)
- [React to input on the server](live-fields.md)
- [Control who sees and changes a field](field-authorization.md)
- [Transform values on the way in and out](transforming-values.md)
- [Add inputs the record doesn't store](extra-inputs.md)
- [Keep drafts and autosave](drafts-and-autosave.md)
- [Lay out a form](../layouts/compose.md)

## Reference

[Field basics](field-basics.md) covers the options shared by fields.

Fields: [`TextInput`](text-input.md), [`Textarea`](textarea.md), [`OneTimeCodeInput`](one-time-code-input.md), [`Select`](select.md), [relationship selects](relationship-select.md), [`CheckboxList`](checkbox-list.md), [`Radio`](radio.md), [`ToggleButtons`](toggle-buttons.md), [`Toggle`](toggle.md), [`Checkbox`](checkbox.md), [`DateTimePicker` and `DatePicker`](date-time-picker.md), [`DateRangePicker`](date-range-picker.md), [`TimePicker`](time-picker.md), [`ColorPicker`](color-picker.md), [`Slider`](slider.md), [`Hidden`](hidden.md), [`FileUpload`](file-upload.md), [`RichEditor`](rich-editor.md), [`MarkdownEditor`](markdown-editor.md), [`CodeEditor`](code-editor.md), [`TagsInput`](tags-input.md), [`KeyValue`](key-value.md), [`Repeater`](repeater.md), [`Builder`](builder.md).

Layout components: [`Section`, `Fieldset` and `Group`](../layouts/section-and-fieldset.md), [`Grid`, `Flex` and container sizes](../layouts/grid-and-flex.md), [`FusedGroup`](../layouts/fused-group.md), [`Tabs`](../layouts/tabs.md), [`Wizard`](../layouts/wizard.md), [content among the fields](../layouts/content.md), [form actions](form-actions.md).
