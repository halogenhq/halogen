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

A form value passes through several representations before it becomes a stored column. A price can appear as formatted input, travel as decimal text and reach a typed model setter. Choosing the right lifecycle stage keeps presentation separate from the value your validation rules check.

A resource form binds fields to model columns. An action or schema page binds them to an input struct. Both use typed field declarations, but only a resource write automatically persists model columns. Extra resource inputs reach hooks without becoming column assignments.

## Initial and loaded values

Create starts with field defaults, including user-dependent `default_with` values. URL prefill can supply editable starting values. A missing writable create value can use its default during submission too. Defaults do not supply a field excluded by access, disabling or operation restrictions.

Edit loads values projected from the record’s declared fields. An omitted field stays omitted, including passwords. Extra inputs have no stored column; initialize them in the resource’s `mutate_before_fill` hook when Edit needs a starting value.

After preparation, `after_state_hydrated` transforms a typed field value. It also runs on Create defaults. `format_state_with` then formats JSON for Edit and View; it does not run on Create defaults. Repeated hooks compose in declaration order. A typed hook must accept the full decoded type, including `Option` for nullable columns; a mismatch stops form construction.

For example, an SKU can display uppercase while retaining text storage:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;

fn main() {
    let _ = TextInput::new(Product::sku)
        .after_state_hydrated(|sku: String| sku.to_uppercase());
}
```

A display transform can affect the value a later save submits. Pair transformations deliberately when the interface uses different units or shapes from storage, rather than assuming formatting is a permanent storage rule.

## Live editing state

The browser holds unsaved values while the user edits. Expressions evaluate those values to show, hide, require or disable controls. Derived text follows source fields until the destination is edited manually. Neither operation requires a server request.

A live field sends state to an authorized server hook and merges its returned patch. `FormState::get` reads typed input and `set` changes it. An absent or undecodable field reads `None`; an empty nullable column reads `Some(None)`. The distinction matters when a hook must preserve an existing value instead of clearing it.

Live patches can also adjust displayed choices and field states. Those adjustments do not redefine the save’s constraints. A patched required mark needs a declared rule, and patched options remain subject to the configured option source. Use expressions when a server-enforced requirement depends on another value.

The browser discards obsolete live responses and preserves edits made while a request runs. Submission flushes pending live changes so validation sees the accepted form state. Draft recovery and autosave operate on this editing state; they still pass through the resource write.

## Submitted and validated input

The server authorizes the operation and resolves which values may participate. Field abilities, operation restrictions, read-only access and expressions apply even to a direct request. Hidden or disabled values cannot become writable merely because the client supplies them.

Character removal precedes trimming and JSON `dehydrate_state_with` hooks. Column-compatible decoding and the field’s validation then check the transformed input. Resource rules join field rules. Relationship choices are checked against allowed records, and dependent choices are checked against their parent values. Failure prevents persistence and returns field errors.

Conditional requirements accumulate. A field hidden by an expression is excluded unless `dehydrated_when_hidden` retains it; that option does not override policy denial, disabling or operation hiding. In list items, expression values and error paths belong to that item’s context.

Precognition performs authorized validation without the write. It validates named fields, and current-password verification stays on submit so blur checks cannot spend password guesses.

## Typed values and persistence

After validation, `mutate_dehydrated_state_with` transforms the typed value. It receives the field’s decoded input type rather than arbitrary JSON. Extra inputs are separated from model values and decoded for hooks. `Hidden::fill_on_create` supplies server-owned assignments independently of submitted input.

The resource can then change typed write data in `mutate_before_create` or `mutate_before_save`, run its before hook and persist through model setters or a replacement write. Related writes, write events and after hooks follow their own transaction boundaries. A field-level transform does not replace those resource-level guarantees.

| Stage | Use it for |
|---|---|
| Default and prefill | Initial editable Create values |
| Typed hydration | Loaded-value conversion |
| JSON formatting | Edit and View presentation shapes |
| Live state | Unsaved interactions and dependent behaviour |
| Cleaning and JSON dehydration | Input the rules should validate |
| Typed mutation | A validated value prepared for persistence or hooks |
| Resource write hooks | Changes involving several values, the record or application work |

## Why it works this way

The browser needs immediate feedback, while the server owns acceptance and persistence. Reusing expressions on both sides gives users responsive controls without trusting a client’s visibility decision. Typed columns and input structs make incompatible controls and hook arguments fail before a request runs.

Filament’s hydration and dehydration hooks provide familiar lifecycle names. Halogen distinguishes arbitrary submitted JSON from validated typed values, so each callback states which representation it handles. Resource hooks remain the place for work involving the whole write rather than overloading a field formatter.

## See also

- How-to: [Transform values on the way in and out](transforming-values.md)
- How-to: [Validate input](validation.md)
- How-to: [Run code around a write](../resources/lifecycle-hooks.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test forms](../testing/forms.md)
