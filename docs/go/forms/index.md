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

Forms collect the values your panel users create or edit. Bind fields to a model's fields for record data, and to a struct's fields for the values an action or a page receives. Declare compatible fields, compose their layout and put constraints beside the input they validate.

```mermaid
flowchart LR
    Fields[Typed fields] --> Form[Fields and layouts]
    Form --> Page[Form on the page]
    Page --> Check[Server validation and authorization]
    Check --> Write[Model write]
```

The server authorizes each submission, resolves field access and expressions, validates the participating values and writes only the columns that the form's fields write. A control's appearance does not grant write access.

## Declare a resource form

The resource's `Form` takes a function that receives a probe of the model, here a `*models.Customer`, and returns a `*form.Form` of fields and layouts. Create and Edit share the declaration; View shows read-only values unless the resource defines an infolist.

::include[../../../go/examples/shop/docs/forms/index/admin/customers.go#forms/index/2]{meta='title="admin/customers.go"'}

Each constructor takes a pointer to a field of the probe and is generic over its type, so the compiler refuses a field of the wrong kind: `form.NewToggle` takes a `bool`, and `form.NewTextInput` text or a number. What a setter asks of its field is checked when the panel registers, and the application refuses to start with every problem named. `MinValue` on the customer's name, a text field, fails the boot with `the name field is text, which MinValue, MaxValue and Step can't bound: use MinLength and MaxLength`. [Types, boot checks and request checks](../concepts/type-safety.md#what-the-boot-check-catches) lists what each layer catches. Read [Form values and their lifecycle](form-state.md) before choosing defaults or transformation hooks.

An action's input is a struct of its own, and its `Definition.Schema` returns the modal's fields over a probe of that struct; [Write an action](../actions/write-an-action.md) declares an action with its input type. A schema page binds its form to its data struct, and a dashboard its filters to a struct of their own. Layouts adapt to their container, including modal and narrow-screen forms.

## Guides

- [Validate input](validation.md) and word field errors.
- [Show, hide and disable fields](expressions.md) with shared expressions.
- [Transform values on the way in and out](transforming-values.md).

## Reference

Start with [Field basics](field-basics.md) and [Form actions](form-actions.md).

Text: [TextInput](text-input.md).

Choices: [CheckboxList](checkbox-list.md), [Toggle](toggle.md).

Dates and numbers: [DateRangePicker](date-range-picker.md), [Slider](slider.md).

Files and content: [FileUpload](file-upload.md), [MarkdownEditor](markdown-editor.md), [CodeEditor](code-editor.md).

Lists: [TagsInput](tags-input.md), [KeyValue](key-value.md).

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Reference: [Grid, Flex and container sizes](../layouts/grid-and-flex.md)
- How-to: [Write an action](../actions/write-an-action.md)
