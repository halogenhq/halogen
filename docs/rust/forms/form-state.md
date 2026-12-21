---
title: Form values and their lifecycle
description: Follow defaults, loaded values, live edits, transformations and validation through the resource save that writes them.
type: explanation
related:
  - forms/transforming-values
  - forms/validation
  - forms/extra-inputs
  - resources/lifecycle-hooks
  - concepts/writes
prerequisites:
  - concepts/type-safety
filament: Field lifecycle
---

A parcel can weigh 1,500 grams in storage and show 1.5 kilograms on a form. Where you convert the weight determines which number the rules check. That choice also determines what the user sees after a failed save.

Follow a value through a resource form to decide where to put each conversion. [Extra inputs](extra-inputs.md) go through the same field checks. They reach resource hooks without becoming model assignments.

## Initial and loaded values

Create starts with defaults. A fixed default or a `default_with` callback over the user can supply an omitted writable value on submit, too. URL prefill gives the user an editable starting point. Access restrictions still apply.

Edit starts with the record values the user may see. A password stays out of that data. Use `mutate_before_fill` to prepare several values together or to initialize an extra input.

A field's `after_state_hydrated` callback receives a typed value. On the product form, the callback below uppercases the SKU as Halogen fills the text input.

::include[../../../rust/examples/shop/docs/forms/src/form_state.rs#forms/form-state/1]{meta='title="src/admin/resources/products.rs"'}

Typed hydration also applies to Create defaults. On Edit and View, `format_state_with` runs next and works with JSON. It skips Create defaults. Multiple callbacks at one stage run in declaration order.

Filling an input can affect a later save. If the form shows kilograms, convert them back to grams on submit. [Transform values on the way in and out](transforming-values.md) shows both callbacks.

## Live editing state

The browser keeps the values the user is editing. [Expressions](expressions.md) read them as the user types. A slug derived from a name follows the name until the user edits the slug. Both work without a request.

A [live field](live-fields.md) sends the form state to a server hook. The hook can read and change typed values through `FormState::get` and `set`. A missing or undecodable field returns `None`. An empty nullable field returns `Some(None)`, so a hook can tell when the user cleared it.

The browser merges the returned changes, discards stale responses and keeps edits made during the request. It flushes pending live changes before submit. A hook can change the choices or required mark the user sees. The field declaration still determines what a save accepts.

[Drafts](drafts-and-autosave.md) remember edits in browser history. Autosave submits them through the resource's update path.

## Submitted and validated input

The server authorizes the operation and checks each field against the user's abilities and the operation. It evaluates expressions again. Disabled and read-only values stay out of the write even when a request supplies them.

A field hidden by an expression normally drops out too. `dehydrated_when_hidden` keeps its value for validation and writing. It can't override a denied ability or an operation restriction. Inside a list, each item's expressions and error paths refer to that item.

For text, Halogen removes the specified characters and trims the result before running `dehydrate_state_with` on JSON. It checks the transformed input against the column type and the field and resource rules. A relationship key must be available to the user. A dependent choice must fit its parents.

A failed check returns field errors and stops the write. [Precognition](validation.md) can run checks for named fields before submit. Current-password verification waits for submission.

## Typed values and persistence

After validation, `mutate_dehydrated_state_with` receives the decoded field value. A nullable column needs a callback over the full `Option<T>`. An incompatible type stops form construction.

Halogen separates extra inputs for hooks and supplies server assignments such as `Hidden::fill_on_create`. The resource can change typed write data in `mutate_before_create` or `mutate_before_save`. Its before hook runs before the model setters or the resource's replacement write.

Use the stage that has the information your change needs.

| To do this | Use |
|---|---|
| Start a Create form with an editable value | A default or URL prefill |
| Change a loaded typed value | `after_state_hydrated` |
| Format Edit and View data | `format_state_with` |
| React to unsaved edits | An expression or live hook |
| Change what validation checks | Text cleaning or `dehydrate_state_with` |
| Prepare one validated value for storage | `mutate_dehydrated_state_with` |
| Change several values together | A resource write hook |

## Why it works this way

A browser can give immediate feedback, but a submission can arrive without ever opening the form. Evaluating the same expressions on the server keeps the write consistent with the controls.

Halogen uses Filament's terms hydration and dehydration for filling fields and collecting input. Separating JSON callbacks from typed callbacks lets you handle malformed input before validation and use decoded values afterward. A resource hook can then work with the whole record.

## See also

- How-to: [Transform values on the way in and out](transforming-values.md)
- How-to: [Validate input](validation.md)
- How-to: [Run code around a write](../../resources/lifecycle-hooks.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test forms](../testing/forms.md)
