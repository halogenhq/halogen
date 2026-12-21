---
title: Setter grammar
description: Read a builder method by the kind of argument it accepts.
type: reference
related:
  - forms/field-basics
  - forms/expressions
  - forms/layout
---

The ending of a setter tells you what to pass. Look for the same pattern on fields, columns and layouts.

| Option | Rust | Go | Does |
|---|---|---|---|
| Value | `label` | `Label` | Takes a fixed value. |
| Flag | `required` | `Required` | Turns a feature on without an argument. |
| Opt out | `without_trim` | `WithoutTrim` | Turns a default off. |
| Operation | `required_on` | `RequiredOn` | Applies to an operation such as Edit. |
| Expression | `visible_when` | `VisibleWhen` | Tests form values in the browser and on the server. |
| Callback | `default_with` | `DefaultFunc` | Computes a value on the server. |
| Ability | `visible_for` | `VisibleFor` | Checks a policy ability. |
| Container size | `visible_from` | `VisibleFrom` | Shows a table column from a given container width upward. |

## Choose a condition

Use an operation when a value is required only on Create. Use an [expression](expressions.md) when another field decides. When access depends on the signed-in user, choose an [ability](../rust/forms/field-authorization.md).

Each builder offers the forms that make sense for that option. For example, [Select](select.md) can take fixed choices or load choices from other fields.

## Recognize a hook

Lifecycle hooks name the moment they run. For example, :rust[`after_state_updated`]:go[`AfterStateUpdated`] runs after the user changes a field. The prefixes :rust[`on_`, `before_` and `after_`]:go[`On`, `Before` and `After`] distinguish hooks from callbacks that supply a value.

Laravel [validation rules](validation.md#validation-rules) keep their own names. In :rust[`required_with`]:go[`RequiredWith`], the argument identifies another field.
