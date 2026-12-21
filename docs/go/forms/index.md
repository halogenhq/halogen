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

Choose the type that receives the user's answers. For a [resource](../resources/index.md), bind fields to the model's fields that you want to write. For an action modal, a schema page or a dashboard's filters, bind them to the fields of a struct of your own.

```mermaid
flowchart LR
    Fields[Typed fields] --> Form[Fields and layouts]
    Form --> Page[Form on the page]
    Page --> Check[Server validation and authorization]
    Check --> Write[Model write]
```

The browser draws the form and keeps track of edits. On submit, Halogen checks the user's access, resolves field access and expressions, and validates the values that the user may write. It writes only the columns that the form's fields write, and only after those checks pass. A control's look grants no write access.

## Declare a resource form

The resource's `Form` takes a function that receives a probe of the model, here a `*models.Customer`, and returns a `*form.Form` of fields and layouts. `Customers` uses Shop's customer policies and titles a record by its name. Its table lists customers by searchable name.

::include[../../../go/examples/shop/docs/forms/index/admin/customers.go#forms/index/2]{meta='title="admin/customers.go"'}

Create and Edit share the four inputs. Name, email and country are required. The email must be unique, and the optional phone number takes up to 32 characters. View shows the form read-only unless the resource defines an infolist.

Each constructor takes a pointer to a field of the probe and is generic over its type, so the compiler refuses a field of the wrong kind: `form.NewToggle` takes a `*bool`, and `form.NewTextInput` text or a number. What a setter asks of its field is checked when the panel registers, and the application refuses to start with every problem named. `MinValue` on the customer's name, a text field, fails the boot with `the name field is text, which MinValue, MaxValue and Step can't bound: use MinLength and MaxLength`. [Types, boot checks and request checks](../concepts/type-safety.md#what-the-boot-check-catches) lists what each layer catches.

An action's input is a struct of its own, and its `Definition.Schema` returns the modal's fields over a probe of that struct, as [Ask for input in a modal](../../actions/modals.md) shows. A schema page binds its form to its data struct, and a dashboard its filters to a struct of their own. Read [Form values and their lifecycle](form-state.md) to see when Halogen fills fields and checks submissions.

## Guides

- [Validate input](validation.md) and word field errors.
- [Show, hide and disable fields](expressions.md) as values change.
- [Make options follow other fields](dependent-options.md) or [react to input on the server](live-fields.md).
- [Control who sees and changes a field](../../users-and-access/authorization.md#field-authorization) with policy abilities.
- [Transform values on the way in and out](transforming-values.md).
- [Add inputs the record doesn't store](extra-inputs.md) for resource hooks.
- [Keep drafts and autosave](drafts-and-autosave.md) on long forms.
- [Select parents and related records from a tree](tree-selects.md).

## Reference

[Field basics](field-basics.md) covers the options that fields share. Look up constraints in [Validation rules](validation-rules.md) and buttons in [Form actions](form-actions.md).

- Enter text with [TextInput](text-input.md), [Textarea](textarea.md) or [OneTimeCodeInput](one-time-code-input.md). Use [Hidden](hidden.md) for values without a visible control.
- Offer choices with [Select](select.md), [relationship selects](relationship-select.md), [MorphToSelect](morph-to-select.md), [CheckboxList](checkbox-list.md), [Radio](radio.md) or [ToggleButtons](toggle-buttons.md). Use [Toggle](toggle.md) or [Checkbox](checkbox.md) for a flag.
- Pick dates and times with [DateTimePicker and DatePicker](date-time-picker.md), [DateRangePicker](date-range-picker.md) or [TimePicker](time-picker.md).
- Choose a color with [ColorPicker](color-picker.md) or set a number with [Slider](slider.md).
- Collect files with [FileUpload](file-upload.md). Edit content with [RichEditor](rich-editor.md), [MarkdownEditor](markdown-editor.md) or [CodeEditor](code-editor.md).
- Store collections with [TagsInput](tags-input.md), [KeyValue](key-value.md), [Repeater](repeater.md) or [Builder](builder.md).

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- How-to: [Compose sections, columns and tabs](../layouts/compose.md)
- How-to: [Ask for input in a modal](../../actions/modals.md)
- Testing: [Test forms](../testing/forms.md)
