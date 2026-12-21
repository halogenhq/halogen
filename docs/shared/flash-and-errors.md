---
title: "Flash data, validation and errors"
description: Redirect flash, ordered notifications, validation paths, conflict data and JSON error responses.
type: reference
related:
  - shared/pages
  - shared/records
  - integrations/http-api
  - shared/catalog
---

A write reports its result through redirect flash or a JSON response. The flash goes to the page that the write leads to, and a [request that only reads the session](renderer-contract.md#requests), such as a poll, leaves it there. The page's validation errors and the API's problem details are separate representations.

The session holds the flash until the page reads it, and browsers keep a session that lives in a cookie only up to 4 KB. Run a panel on a [server-side session driver](../rust/deployment/deployment.md#set-the-production-environment), since a conflict's values are as long as the record's.

## Flash keys

`Flash` is a closed object with optional keys. A missing key means the request flashed no value for it; these keys aren't nullable.

| Key | Value |
|---|---|
| `toasts` | Ordered array of notifications |
| `conflict` | Current visible values as `theirs`, and their `version` |
| `iconNodes` | Drawings of the icons that the toasts name |
| `openUrl` | URL an action opens in another tab |
| `option` | Related option created or relabelled by a select's option form |
| `recoveryCodes` | Codes displayed once after setup or regeneration |

```json
{
  "toasts": [
    { "title": "Saved.", "status": "success" },
    { "title": "Stock alert queued.", "status": "info" }
  ]
}
```

Use the array's order. There is no singular `toast` key. A notification requires `title` and `status`; status is `success`, `warning`, `danger` or `info`. Optional properties provide body text or sanitized `bodyHtml`, actions, icon and colors. The [drawings](icons.md#drawings) of the icons that they name sit beside them, as the flash's `iconNodes`. Duration is a nonnegative safe integer in milliseconds or `"persistent"` until dismissal. Never interpret plain `body` as HTML.

## Validation errors

A page's `errors` maps each field path to its first message. A nested item uses a dotted path such as `items.0.quantity`. JSON and Precognition validation responses instead carry the first message and all messages for each field:

```json
{
  "message": "The quantity must be at least 1.",
  "errors": {
    "items.0.quantity": ["The quantity must be at least 1."]
  }
}
```

Every error list in a `ValidationErrorResponse` contains at least one string. Render the error beside the control and connect it through the control's description. Failed validation preserves entered values.

## Precognition

A validating request sends `Precognition: true`. `Precognition-Validate-Only` names the fields to validate by their paths, separated by commas: `title`, or `items.0.quantity` for a field of an item. A name covers what is under it, so `items` validates every item. Responses carry `Precognition: true`; successful validation returns `204` with `Precognition-Success: true`. Refused requests can still answer `401` or `403`, and invalid input answers `422` with the validation body above. Validation success doesn't mean a write occurred.

## Conflicts

A stale browser save writes nothing. Its `conflict` flash supplies `theirs` and `version` so the renderer can compare the user's draft with authorized current values. Retrying must use the version from that response.

## Bulk runs

A bulk action's run flashes one toast, whatever the size of the selection. Its title counts the records that the run wrote and those that it left. Its body groups those it left by outcome and reason: each of the first three reasons names up to three records and counts the rest, and the records of any other reason group by outcome alone.

A client that needs what became of each record runs the action through the [HTTP API](../integrations/http-api.md#actions), which answers with one outcome per selected record.

## Request errors

A general JSON error is a closed `{"message":"…"}` object. A `401` says that nobody is logged in, as once the [session has ended](renderer-contract.md#requests). A write and a request that the page sends by itself get it, Inertia's among them. Its message isn't worded for the user. A CSRF mismatch is `403` with `X-CSRF-Error: token-mismatch`. An Inertia visit receives a `303` back to its page with the translated `errors.expired` toast instead.

A failed page visit renders `Halogen/Error` with `error.status` and `error.message`. Network feedback and panel error-notification preferences determine transient feedback. Don't translate an authorization denial into an apparent successful save.

The bearer [HTTP API](../integrations/http-api.md#errors) uses problem details, including version precondition statuses. Its envelope isn't a browser `ValidationErrorResponse`.

## See also

- Explanation: [Declarations and renderers](../rust/concepts/schema-and-renderers.md)
- How-to: [Implement a renderer](write-a-renderer.md)
- Testing: [Frontend conformance](frontend-conformance.md)
