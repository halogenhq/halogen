---
title: Forms
description: Collect typed input in resource pages, modals and schema pages, with server validation and controlled writes.
type: explanation
related:
  - forms/form-state
  - forms/validation
  - forms/field-basics
  - layouts/compose
  - testing/forms
prerequisites:
  - concepts/type-safety
filament: Forms
---

Forms collect the values your panel users create or edit. Choose model columns for record data and input structs for values an action or page receives. Declare compatible fields, compose their layout and put constraints beside the input they validate.

```mermaid
flowchart LR
    Columns[Typed columns] --> Form[Fields and layouts]
    Form --> Page[Form on the page]
    Page --> Check[Server validation and authorization]
    Check --> Write[Model write]
```

The server authorizes each submission, resolves field access and expressions, validates the participating values and writes through model setters. A control’s appearance does not grant write access.

## Declare a resource form

The resource’s `form` method receives a `Form<Model>` and returns its fields and layouts. Create and Edit share the declaration; View shows read-only values unless the resource defines an infolist.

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

Typed columns determine compatible controls and modifiers. A boolean uses a toggle or checkbox; a number accepts numeric bounds. The compiler rejects incompatible declarations. Read [Form values and their lifecycle](form-state.md) before choosing defaults or transformation hooks.

Action modals, schema pages and dashboard filters use keys from structs deriving `halogen::Input`. Resource forms can collect extra inputs without storing them as columns. Layouts adapt to their container, including modal and narrow-screen forms.

## Guides

- [Validate input](validation.md) and word field errors.
- [Show, hide and disable fields](expressions.md) with shared expressions.
- [Make options follow other fields](dependent-options.md).
- [React to input on the server](live-fields.md).
- [Control who sees and changes a field](field-authorization.md).
- [Transform values on the way in and out](transforming-values.md).
- [Add inputs the record doesn’t store](extra-inputs.md).
- [Keep drafts and autosave](drafts-and-autosave.md).
- [Select parents and related records from a tree](tree-selects.md).

## Reference

Start with [Field basics](field-basics.md), [Validation rules](validation-rules.md) and [Form actions](form-actions.md).

Text: [TextInput](text-input.md), [Textarea](textarea.md), [OneTimeCodeInput](one-time-code-input.md), [Hidden](hidden.md).

Choices: [Select](select.md), [relationship selects](relationship-select.md), [CheckboxList](checkbox-list.md), [Radio](radio.md), [ToggleButtons](toggle-buttons.md), [Toggle](toggle.md), [Checkbox](checkbox.md).

Dates and numbers: [DateTimePicker and DatePicker](date-time-picker.md), [DateRangePicker](date-range-picker.md), [TimePicker](time-picker.md), [ColorPicker](color-picker.md), [Slider](slider.md).

Files and content: [FileUpload](file-upload.md), [RichEditor](rich-editor.md), [MarkdownEditor](markdown-editor.md), [CodeEditor](code-editor.md).

Lists: [TagsInput](tags-input.md), [KeyValue](key-value.md), [Repeater](repeater.md), [Builder](builder.md).

## See also

- Explanation: [Typed declarations](../concepts/type-safety.md)
- How-to: [Compose sections, columns and tabs](../layouts/compose.md)
- How-to: [Ask for input in a modal](../actions/modals.md)
- Testing: [Test forms](../testing/forms.md)
