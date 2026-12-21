---
title: Form values and their lifecycle
description: Follow defaults, loaded values, live edits, transformations and validation through the resource save that writes them.
type: explanation
related:
  - forms/transforming-values
  - forms/validation
  - resources/lifecycle-hooks
  - concepts/writes
  - testing/forms
prerequisites:
  - concepts/type-safety
filament: Field lifecycle
---

A form value passes through several representations before it becomes a stored column. A price can show as formatted input, travel as decimal text and reach a `numeric.Decimal` field of the model. Where you convert it decides which value your validation rules check, and what the user sees after a failed save.

A resource's form binds fields to the model's columns, through pointers into the probe that its form function receives. An action's modal binds the same field builders to the fields of an input struct, through the action's `Definition.Schema`. Only a resource's write persists columns. An action's handler receives its input and decides what to do with it. A modal's input passes the stages below as a create's form does, from its defaults and the fields' access to cleaning, validation and typed mutation, and stops there: it checks no current password and runs none of the resource's write hooks. [Extra inputs](extra-inputs.md) pass the same field checks and reach the resource's hooks without becoming columns of the record.

## Initial and loaded values

The create page starts with the fields' defaults: a fixed `Default`, or what `DefaultFunc` returns for the request, such as a value worked out for the user on the context. A create whose request leaves out a writable field writes its default too. A default never supplies a field that the user may not change, that is disabled or that the page hides: those take no part in the write.

The edit page loads the values of the form's fields, projected from the record, as the resource's `MutateBeforeFill` changes them on a copy. A field that the form doesn't declare stays out of the page, and so does a password, which the page never fills.

Once the value is loaded, `AfterStateHydrated` changes it as a value of the column's type. It runs on the create page's defaults too. `FormatStateFunc` then turns the JSON value into what the edit and View pages show, and skips the create page's defaults. Repeated hooks run in the order you declare them. A typed hook takes the column's exact type, a pointer for a nullable column, and a hook of another type stops the boot.

An SKU can show in capitals while it stays stored as it was typed:

::include[../../../go/examples/shop/docs/forms/form-state/admin/products.go#forms/form-state/1]{meta='title="admin/products.go"'}

A display transform can change the value that a later save submits. When the page uses other units or shapes than storage, pair the transforms on the way in and out, as [Transform values on the way in and out](transforming-values.md) shows.

## Live editing state

The browser holds the unsaved values while the user edits. [Expressions](expressions.md) evaluate them to show, hide, require or disable fields, and a derived field follows its source until the user edits it. Neither sends a request.

A [live field](live-fields.md) sends the form's state to its `AfterStateUpdated` hook on the server, authorized as a save of the page is, and the page merges what the hook changed. `State.Get` returns a field's value in its column's type, with `false` when the state holds none that the column takes, such as the value of a field that the user may not see. A nullable column's empty value is a nil pointer with `true`, so a hook can tell a value that the user cleared from one it can't read. `State.Set` changes a value as if the user had typed it.

A hook can also change the choices and the states that the page shows, with `SetOptions`, `SetHidden`, `SetRequired` and `SetDisabled`. Those changes don't redefine what a save accepts. A required mark that a hook sets needs a rule that the save checks, and changed options still come from the field's source of options. Use an expression when a requirement that the server enforces depends on another value.

The page drops an answer that a later change overtook, and keeps what the user typed while a request ran. A submit sends the pending changes first, so validation sees the form's current state. [Drafts](drafts-and-autosave.md) keep the unsaved values in the browser's history, and autosave submits them through the resource's update.

## Submitted and validated input

The server authorizes the operation and works out which values take part. The fields' abilities, the pages they're hidden or disabled on, `ReadOnly` and expressions apply to a direct request too: a value of a hidden or disabled field never becomes writable because the client sends it, and a member that no field declares never reaches the model or the modal's input.

`StripCharacters` runs before trimming, and both before the `DehydrateStateFunc` hooks. Laravel Go's validator then binds each value into a value of its column's type and checks it with the field's rules, and the resource's `RulesFunc` adds its rules to the field's. A relationship's choice is checked against the records the user may choose, and a dependent choice against its parent's value. A failure writes nothing and returns each field's errors.

Conditional requirements add up. A field that an expression hides takes no part unless `DehydratedWhenHidden` keeps it, which overrides neither a policy's denial, nor disabling, nor a page that hides the field.

[Precognition](validation.md) validates without the write. It validates the fields that the request names, and a current password is checked on the submit alone, so a check as the user leaves a field never spends a guess. A precognitive run of an action validates its modal and runs nothing.

## Typed values and persistence

After validation, `MutateDehydratedStateFunc` changes the valid value, typed as the column is, rather than an arbitrary JSON value. `Hidden.FillOnCreateFunc` sets a value that the server owns, whatever the request sends.

The resource can then change the values that it writes in `MutateBeforeCreate` or `MutateBeforeSave`, through `FormData`, run its `BeforeCreate` or `BeforeSave` hook, and write the record. The links of a belongs-to-many field, the write events and the after hooks follow, each within its own transaction boundary. [Run code around a write](../../resources/lifecycle-hooks.md) gives each hook's place. A field's hook replaces none of those guarantees of the resource.

| Stage | Use it for |
|---|---|
| Default | The create page's starting values |
| Typed hydration | Converting a loaded value |
| JSON formatting | The shape the edit and View pages show |
| Live state | Unsaved interactions and what depends on them |
| Cleaning and JSON dehydration | The input that the rules validate |
| Typed mutation | A valid value prepared for the write |
| Resource write hooks | Changes over several values, the record or work of your application |

## Why it works this way

The browser needs immediate feedback, while the server owns acceptance and persistence. The same expressions run on both sides, so the user gets responsive fields and the server never trusts the client's view of what is visible. Field pointers bound when the panel registers, and hooks typed as their columns, turn a field over the wrong column or a hook of the wrong type into a boot error before any request runs.

Filament's hydration and dehydration hooks give the lifecycle familiar names. Halogen separates the submitted JSON from the validated typed value, so each hook states which of the two it handles: `DehydrateStateFunc` and `FormatStateFunc` take an `any`, while `AfterStateHydrated` and `MutateDehydratedStateFunc` take the column's type. The resource's hooks stay the place for work over the whole write, rather than a field's formatter.

## See also

- How-to: [Validate input](validation.md)
- How-to: [React to input on the server](live-fields.md)
- How-to: [Run code around a write](../../resources/lifecycle-hooks.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test forms](../testing/forms.md)
