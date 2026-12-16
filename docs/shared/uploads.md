---
title: "Upload requests, tokens and values"
description: Upload targets in the query string, opaque session-bound tokens, saved file values and preview URLs.
type: reference
related:
  - shared/records
  - shared/flash-and-errors
  - shared/routes
---

A file upload returns an opaque token. The form submits that token where it would otherwise submit a stored file path.

## Upload request

Send the file to `POST {panel}/uploads` as a multipart form with one field, `file`. The query string names the `field` that takes it and the fields of its [target](#what-an-upload-is-for). The request uses the panel session and CSRF protection.

`field` is the field's declared path. A field in a repeater item is named as `speakers.headshot`, and one in a builder's block with the block's type between, as `sections.sponsor.logo`.

A product's manual can be sent with a session-aware HTTP client. This example assumes a cookie jar containing the session and its CSRF token in `SHOP_CSRF_TOKEN`:

```shell
curl 'https://shop.example.com/admin/uploads?resource=products&field=manual' \
  --cookie shop-cookies.txt \
  --header "X-CSRF-TOKEN: $SHOP_CSRF_TOKEN" \
  --header 'Accept: application/json' \
  --form 'file=@manual.pdf'
```

## What an upload is for

The contract's `UploadTarget` names the form or the modal that the file belongs to. It takes `resource` or `page`, never both.

| The file belongs to | Parameters |
|---|---|
| A resource's create form | `resource` |
| A record's edit form | `resource`, `record` |
| A resource action's modal | `resource`, `action` |
| A record action's modal | `resource`, `record`, `action` |
| A schema page's form | `page` |
| A schema page's header action's modal | `page`, `action` |
| A record page's form | `page`, its path on the record, as `products/12/shelf` |

`resource` and `page` are paths under the panel, `record` is a route key as text and `action` an action's name. A footer action's modal names the action after the one it opens from, as `publish.schedule-post`. The home dashboard's `page` is empty. `UploadRequest` is the target with its `field`.

The server checks the target as it checks the form or the action, before it reads the body: the user must be allowed to open it and to change the field. A refusal is a `403`, and a missing record, page or field a `404`, so a user who may not change the field never sends the file.

## Token response

```json
{ "token": "opaque-upload-token" }
```

The token binds to the upload's target, the field's path and the session. Keep it opaque. Moving a token between fields, records, users or targets doesn't grant access to the file.

## Submitted values

`FileFieldValue` is a path or token string, an array of strings for multiple files, or `null` for none.

```json
{
  "manual": "opaque-upload-token",
  "images": ["products/headphones-front.webp", "another-upload-token"]
}
```

Those are record attributes illustrating the allowed value forms. A single-file field and a multiple-file field still apply their own schema and validation. An omitted input differs from explicitly clearing a nullable field.

## Limits and refusals

The declared field supplies file types, size limits, file-count limits, transformations and storage options. The server enforces the field's rules and upload authorization; browser restrictions are feedback. The throttle and the target's authorization refuse a request before its body is read, and the request's size limit as it arrives. The quota and the field's rules refuse it once the file has arrived. A successful upload doesn't imply that the later record write passes authorization or validation.

A file that breaks the field's rules is a `422` with its messages under `errors.file`. Show the first one in the upload control, which core's `uploadError` returns. Handle `403` and throttling without discarding unrelated form values. See [File uploads](../rust/forms/file-upload.md) for declarations and storage choices.

## Existing files

Edit and View props carry `fileUrls` by field and stored path. Use those URLs for previews, including expiring signed private-file URLs. Submit the stored path, not the preview URL. A `downloadable` field's files also have `downloadUrls`, signed links that download each file under its original name, which the field's download control opens; a file without one offers no download. A renderer can refresh expired preview and download URLs without changing the saved record.

## See also

- Reference: [Upload functions](javascript-core.md#feature-entries)
- Reference: [HTTP routes](routes.md)
- How-to: [Implement a renderer](write-a-renderer.md)
- Testing: [Frontend conformance](frontend-conformance.md)
