---
title: Forms
description: Declare typed fields and layouts once for resource pages, modals and schema pages, with validation and writes enforced by the server.
type: concept
related:
  - forms/field-basics
  - forms/validation
  - forms/layout
  - core-concepts/writes
  - forms/text-input
prerequisites:
  - core-concepts
filament: Forms
---

A form is how a panel user creates and changes records: fields bound to your model's columns, arranged by layouts, checked and written by the server. You declare it once in Rust, and Halogen builds every page that shows it.

```mermaid
flowchart LR
    Columns[Typed columns] --> Form[Fields and layouts]
    Form --> Page[Form on the page]
    Page --> Check[Server validation and authorization]
    Check --> Write[Model write]
```

The fields bind to columns. The page gathers input, then the server checks it before the model writes it.

## A form in a resource

A resource's `form` function takes an empty `Form` of its model and returns it with its components:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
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

From this, the panel builds the customer's create and edit pages, and the View page shows the same fields read-only unless the resource gives it an [infolist](../infolists/index.md).

## Fields bound to typed columns

Every field names its column with a typed value, such as `Customer::email`, never with a string, and compiles only on the column types it can edit: `Toggle::new(Customer::name)` is a compile error whose note names the fields that take a `bool`. Options follow the type too, so `min_value` exists on a number and `email` on text.

The field decodes what the browser sends as its column's Rust type, so a value of the wrong type is an error on the field and never reaches the database. The model's setter writes it, so the model's own hooks and events run as for any other write.

## The server decides what's written

A field's rules join the server's validation, and each error shows under its field in the server's words. A field that a page hides or disables, or that a policy keeps from the user, submits nothing, and the server neither validates nor writes it. Conditions run twice: in the browser as the user types, with no request, and on the server when the form saves. At boot, the panel checks fields bound to required model columns. Each needs a create requirement, a default or a server-owned value.

## The same fields everywhere

The same fields, rules and layouts build every form of the panel: an [action's modal](../actions/modals.md), a [schema page](../panels/schema-pages.md) such as a settings page, and a [dashboard's filters](../dashboards-and-widgets/dashboards.md). There, a field binds to a key of a struct that derives `halogen::Input` instead of a model's column, and a resource's form takes such keys too, as [extra inputs](extra-inputs.md). Layouts follow the width of the container they sit in, so one form lays out alike on a page, in a modal and on a phone.

## Guides

- [Field basics](field-basics.md): labels, hints, defaults and the grid
- [Validate input](validation.md)
- [Show, hide and disable fields](conditions.md)
- [Make options follow other fields](dependent-options.md)
- [React to input on the server](live-fields.md)
- [Control who sees and changes a field](field-authorization.md)
- [Transform values on the way in and out](transforming-values.md)
- [Add inputs the record doesn't store](extra-inputs.md)
- [Keep drafts and autosave](drafts-and-autosave.md)
- [Lay out a form](layout.md)

## Reference

Fields: [`TextInput`](text-input.md), [`Textarea`](textarea.md), [`OneTimeCodeInput`](one-time-code-input.md), [`Select`](select.md), [relationship selects](relationship-select.md), [`CheckboxList`](checkbox-list.md), [`Radio`](radio.md), [`ToggleButtons`](toggle-buttons.md), [`Toggle`](toggle.md), [`Checkbox`](checkbox.md), [`DateTimePicker` and `DatePicker`](date-time-picker.md), [`DateRangePicker`](date-range-picker.md), [`TimePicker`](time-picker.md), [`ColorPicker`](color-picker.md), [`Slider`](slider.md), [`Hidden`](hidden.md), [`FileUpload`](file-upload.md), [`RichEditor`](rich-editor.md), [`MarkdownEditor`](markdown-editor.md), [`CodeEditor`](code-editor.md), [`TagsInput`](tags-input.md), [`KeyValue`](key-value.md), [`Repeater`](repeater.md), [`Builder`](builder.md).

Layout components: [`Section`, `Fieldset` and `Group`](section-and-fieldset.md), [`Grid`, `Flex` and container sizes](grid-and-flex.md), [`FusedGroup`](fused-group.md), [`Tabs`](tabs.md), [`Wizard`](wizard.md), [content among the fields](content.md), [form actions](form-actions.md).
