---
title: "Upload requests, tokens and values"
description: Multipart upload context, opaque session-bound tokens, saved file values and preview URLs.
type: reference
related:
  - shared/records
  - shared/flash-and-errors
  - shared/routes
---

A file upload returns an opaque token. The form submits that token where it would otherwise submit a stored file path.

## Upload request

Send multipart data to `POST {panel}/uploads` with `file` and the context fields below. The request uses the panel session and CSRF protection.

| Field | Required | Meaning |
|---|---|---|
| `field` | Yes | Declared field path, including repeater or builder paths |
| `resource` | For a resource form | Resource slug |
| `page` | For a schema page | Page slug |
| `action` | For an action form | Action ID |
| `record` | When editing or acting on a record | Record route key as text |

A product's manual upload can be sent with a session-aware HTTP client. This shell example assumes a cookie jar containing the session and its CSRF token in `SHOP_CSRF_TOKEN`:

```shell
curl 'https://shop.example.com/admin/uploads'   --cookie shop-cookies.txt   --header "X-CSRF-TOKEN: $SHOP_CSRF_TOKEN"   --header 'Accept: application/json'   --form 'resource=products'   --form 'field=manual'   --form 'file=@manual.pdf'
```

Only `field` is required by the structural `UploadRequest` definition. The handler also checks the form or action context and its authorization. A field path identifies a declared field rather than an arbitrary storage destination.

## Token response

```json
{ "token": "opaque-upload-token" }
```

The token binds to its upload purpose, field path and session. Keep it opaque. Moving a token between fields, records, users or purposes doesn't grant access to the file.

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

The declared field supplies file types, size limits, file-count limits, transformations and storage options. The server enforces the field's rules and upload authorization; browser restrictions are feedback. Upload quota checks and request limits can refuse the request before a form saves. A successful upload doesn't imply that the later record write passes authorization or validation.

Render JSON `422` messages through the upload control. Handle `403` and throttling without discarding unrelated form values. See [File uploads](../rust/forms/file-upload.md) for declarations and storage choices.

## Existing files

Edit and View props carry `fileUrls` by field and stored path. Use those URLs for previews, including expiring signed private-file URLs. Submit the stored path, not the preview URL. A renderer can refresh expired preview data without changing the saved record.

## See also

- Explanation: [Declarations and renderers](../rust/concepts/schema-and-renderers.md)
- How-to: [Implement a renderer](write-a-renderer.md)
- Testing: [Frontend conformance](frontend-conformance.md)
