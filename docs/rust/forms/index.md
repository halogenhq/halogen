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

Choose the type that receives the user's answers. For a [resource](../../resources/index.md), bind fields to the model columns you want to write. For an action modal, schema page or dashboard filter, derive `halogen::Input` on a struct and use its members as keys.

```mermaid
flowchart LR
    Columns[Typed columns] --> Form[Fields and layouts]
    Form --> Page[Form on the page]
    Page --> Check[Server validation and authorization]
    Check --> Write[Model write]
```

The browser draws the form and keeps track of edits. On submit, Halogen checks the user's access and validates the values it can write. The server calls model setters only after those checks pass.

## Declare a resource form

`CustomerResource` uses `CustomerPolicy` for access and `Customer::name` for the record title. Its `form` takes and returns a `Form<Customer>`. Its `table` lists customers by searchable name.

::include[../../../rust/examples/shop/docs/forms/src/index.rs#forms/index/2]{meta='title="src/admin/resources/customers.rs" preview="A customer’s edit form with Name, Email, Phone and Country inputs holding Ethan Carter’s details, the required ones marked with an asterisk."'}

Create and Edit share the four inputs. Name, email and country are required. The email must be unique, and the optional phone number can take up to 32 characters. View uses the form in read-only mode unless you define an infolist.

The column type limits which controls and options you can use. For example, a checkbox takes a boolean. Read [Form values and their lifecycle](form-state.md) to see when Halogen fills fields and checks submissions.

## Guides

- [Validate input](validation.md) and customize errors.
- [Show, hide and disable fields](expressions.md) as values change.
- [Make options follow other fields](dependent-options.md) or [react to input on the server](live-fields.md).
- [Control who sees and changes a field](../../users-and-access/authorization.md#field-authorization) with policy abilities.
- [Transform values on the way in and out](transforming-values.md).
- [Add inputs the record doesn't store](extra-inputs.md) for resource hooks.
- [Keep drafts and autosave](drafts-and-autosave.md) on long forms.
- [Select parents and related records from a tree](tree-selects.md).

## Reference

[Field basics](field-basics.md) covers the options fields share. Look up constraints in [Validation rules](validation-rules.md) and buttons in [Form actions](form-actions.md).

- Enter text with [TextInput](text-input.md), [Textarea](textarea.md) or [OneTimeCodeInput](one-time-code-input.md). Use [Hidden](hidden.md) for values without a visible control.
- Offer choices with [Select](select.md), [relationship selects](relationship-select.md), [MorphToSelect](morph-to-select.md), [CheckboxList](checkbox-list.md), [Radio](radio.md) or [ToggleButtons](toggle-buttons.md). Use [Toggle](toggle.md) or [Checkbox](checkbox.md) for a flag.
- Pick dates and times with [DateTimePicker and DatePicker](date-time-picker.md), [DateRangePicker](date-range-picker.md) or [TimePicker](time-picker.md).
- Choose a colour with [ColorPicker](color-picker.md) or set a numeric value with [Slider](slider.md).
- Collect files with [FileUpload](file-upload.md). Edit content with [RichEditor](rich-editor.md), [MarkdownEditor](markdown-editor.md) or [CodeEditor](code-editor.md).
- Store collections with [TagsInput](tags-input.md), [KeyValue](key-value.md), [Repeater](repeater.md) or [Builder](builder.md).

## See also

- Explanation: [Typed declarations](../concepts/type-safety.md)
- How-to: [Compose sections, columns and tabs](../layouts/compose.md)
- How-to: [Ask for input in a modal](../actions/modals.md)
- Testing: [Test forms](../testing/forms.md)
