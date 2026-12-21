---
title: Schema
description: Read versioned definitions, derive wire IDs and evaluate field conditions consistently with the server.
type: reference
related:
  - shared/pages
  - shared/records
  - shared/renderer-contract
---

Load the [contract files](https://github.com/halogenhq/halogen/blob/main/contract/README.md) as JSON Schema 2020-12 documents under their filenames. Resolve `$ref` relative to the containing file. The files omit `$id`.

| In [schema.schema.json](https://github.com/halogenhq/halogen/blob/main/contract/v1/schema.schema.json) | Read |
|---|---|
| `Resource`, `Page` | Slug, presentation and the forms, infolists, tables, actions or widgets the page uses |
| `Component`, `Column`, `Filter` | The `component` tag selects a closed built-in definition or a registered extension |
| `OpenComponent`, `OpenColumn`, `OpenFilter` | Host props, checked against the component's own schema. Reserve built-in names. |

Props use camelCase. Omission can mean the default applies. A repeater allows reordering unless `withoutReordering` is true. A table needs `reorderable` to enable it. Use `firstDayOfWeek` from 0 (Sunday) through 6. Hour steps range from 1 to 23, minute and second steps from 1 to 59. Grid counts, numeric spans, `lineClamp` and one-time code lengths start at 1.

Check `required` separately from nullability. A guest must have `auth.user`, with value `null`.

## Identifiers

Start with the declared name without its namespace. Strip the corresponding `Page` or `Cluster` suffix. Split at characters other than letters and digits, before capitals following lowercase letters or digits, and before the last capital of an acronym followed by lowercase text.

Lowercase the words. Join them with hyphens for actions, widgets, pages and clusters. Pluralize the final word for resource slugs. `HTTPLog` becomes `http-logs`. Join with spaces for model labels and capitalize the plural words for navigation.

IDs must match `^[a-z0-9]+(-[a-z0-9]+)*$` and be unique in scope. Supply an explicit ID if derivation fails. Label-derived keys can retain Unicode and change with the label. Check the [naming cases](https://github.com/halogenhq/halogen/blob/main/conformance/vectors/names.json).

## Versioning

Resources and schema pages carry `"v": 1`. Match [package releases](support-policy.md) before 1.0. At the v1 freeze, optional additions remain compatible. Removing, renaming, requiring, narrowing or reinterpreting a property takes another schema version.

## Expressions [#expressions]

Read a missing field as `null` and translations in the first content locale.

```json
{"op":"gte","field":"stock","than":{"value":1}}
```

| Operator | Test |
|---|---|
| `isTrue`, `filled` | Boolean true, or a value other than null, blank text or an empty collection |
| `eq`, `isIn` | Compare `value` recursively or test each item against `values`. Compare numbers with decimal strings numerically. Two strings compare literally. |
| `gt`, `gte`, `lt`, `lte` | Compare numbers or decimal strings, or ISO dates and timestamps without offsets. `than` holds `value` or `field`. Incompatible pairs fail. |
| `contains`, `startsWith`, `countGt` | Case-sensitive substring, prefix or array length above `count` |
| `and`, `or`, `not` | All or any of `exprs`, or the inverse of `expr` |

`filled` counts false and zero as filled. Blank text follows Unicode White_Space. A decimal string accepts an optional minus, digits and an optional fractional part. Dates compare at midnight. Timestamps accept optional seconds, up to nine fractional digits and an optional trailing `Z`.

A failed `visibleWhen` or successful `hiddenWhen` hides the field. Evaluate `requiredWhen` and `disabledWhen` separately. Always exclude disabled fields. Exclude hidden fields unless `dehydratedWhenHidden` retains them. Repeat until stable. After one extra pass beyond the field count, disable and exclude [unsettled fields](https://github.com/halogenhq/halogen/blob/main/packages/core/src/expr.ts).
