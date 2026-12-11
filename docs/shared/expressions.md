---
title: "Expressions and field-state evaluation"
description: Expression operators, comparison semantics and the settling rules used by browser and server field evaluators.
type: reference
related:
  - shared/schema
  - shared/javascript-core
  - shared/flash-and-errors
---

Expressions describe conditions over form values as JSON. Browser feedback and server submission checks evaluate the same operations and conformance vectors.

## Operators

| `op` | Other required properties | Holds when |
|---|---|---|
| `isTrue` | `field` | Value is the boolean `true` |
| `eq` | `field`, `value` | Values compare equal |
| `isIn` | `field`, `values` | Value, or any list item, equals a candidate |
| `filled` | `field` | Value isn't null, whitespace-only text, an empty list or an empty object |
| `gt`, `gte`, `lt`, `lte` | `field`, `than` | Numeric or date/time comparison holds |
| `contains` | `field`, string `value` | Text contains the case-sensitive substring |
| `startsWith` | `field`, string `value` | Text starts with the case-sensitive prefix |
| `countGt` | `field`, nonnegative integer `count` | List has more items than count |
| `and`, `or` | `exprs` | All or at least one nested expression holds |
| `not` | `expr` | Nested expression doesn't hold |

```json
{
  "op": "and",
  "exprs": [
    { "op": "isTrue", "field": "featured" },
    { "op": "gt", "field": "stock", "than": { "value": 0 } }
  ]
}
```

Every operator object is closed. `than` is exactly one of `{"value": ...}` and `{"field":"another_field"}`. It cannot contain both. A missing field reads as `null`.

## Equality and membership

A number equals text writing that number in plain decimal. For example, `3` equals `"3"` and `"3.0"`. Text with an exponent, a plus sign or surrounding whitespace doesn't qualify. Booleans don't coerce to numbers or strings.

Lists compare recursively in order. Objects compare their keys and recursively equal values without depending on key order. `isIn` checks candidates using these same rules. An empty candidate list never matches, even when the field is missing.

`filled` treats `false` and `0` as filled. It uses Unicode White_Space rather than JavaScript's `trim` behavior: U+0085 is whitespace, while U+FEFF isn't.

## Ordered comparison

Numbers and plain decimal strings compare numerically. Dates use `YYYY-MM-DD`, or a date followed by `THH:MM`, optional seconds, an optional one-to-nine-digit fractional second and optional `Z`. A date alone compares as midnight. Comparison follows the digits; the declared field type keeps wall times and instants distinct.

Null, incompatible types and unrecognized formats fail ordered comparisons. There is no fallback to arbitrary string ordering. `contains` and `startsWith` likewise fail on non-text values; `countGt` fails on non-list values.

An empty `and` is true. An empty `or` is false. A renderer must preserve those identities when composing conditions.

## Field states

`visibleWhen`, `hiddenWhen`, `disabledWhen` and `requiredWhen` determine dynamic state. Visibility is false when `visibleWhen` fails or `hiddenWhen` holds. A disabled field submits nothing. A hidden field submits nothing unless `dehydratedWhenHidden` retains its value.

Excluding a value can affect another field, so resolution repeats until exclusions settle. Required state applies to the resulting shown fields, rather than requiring values the form excludes. A later field can hide an earlier field; declaration order must not change the settled result.

A condition that hides its own filled value can alternate forever. After one round per field and one extra round, the resolver reports the fields whose state still changed. The browser disables those fields and excludes them from submission. Server checks reject unsettled state rather than accepting the last intermediate result.

## Conformance

`conformance/vectors/expr-cases.json` covers truth, equality, membership, whitespace, dates, counts and composition. `field-state-cases.json` covers exclusion propagation, required state and unsettled cycles. Use core's `evaluate`, `fieldState` and `resolveFields` rather than translating expressions into JavaScript source. Expressions are data, never executable code.

## See also

- Explanation: [Declarations and renderers](../rust/concepts/schema-and-renderers.md)
- How-to: [Implement a renderer](write-a-renderer.md)
- Testing: [Frontend conformance](frontend-conformance.md)
