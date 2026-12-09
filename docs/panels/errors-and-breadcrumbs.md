---
title: Error pages and breadcrumbs
description: Show useful error pages and save failures, customize their messages, and orient users with breadcrumbs.
type: how-to
related:
  - notifications/toasts
  - forms/drafts-and-autosave
  - panels/languages
  - resources/labels-and-urls
  - panels/clusters
prerequisites:
  - panels
filament: Error notifications
---

Explain failed visits and saves while keeping users oriented in the panel.

Before you start: read [Panels](index.md) for the surrounding layout.

## Know what a failed page shows

A user admitted to the panel sees errors within its layout, retaining navigation and a route-based breadcrumb trail:

| Status | Situation | Message |
|---|---|---|
| `404` | Missing record or one outside the user's [query scope](../resources/scoping.md) | "This page doesn't exist, or what it showed was removed." |
| `403` | Policy denial | The policy message, or the catalog's fallback |
| `410` | Expired download | What expired and how to generate it again |

**Go back** appears when browser history permits it. **Go to dashboard** leads to the panel home. A user without a tenant can also receive the waiting message described in [Multi-tenancy](tenancy.md).

Guests and users denied panel access receive a standalone error page. Guests get a **Log in** link.

## Keep the form when a save fails

Validation failures leave input in place and show errors beside fields. Other failures produce danger toasts. Panel error handling also covers pre-handler responses such as `405`, `413` and `503`, which would otherwise open Inertia's error dialog.

Client errors retain their user-facing messages, including policy denials and `laravel::abort_with(409, "…")`. Server failures use a generic save message in production. With `APP_DEBUG` enabled, the toast includes the error and its source location.

An expired session leaves an Inertia form intact with "The page expired, so nothing was saved. Try again.". JSON and Precognition requests keep the framework's `403` and `X-CSRF-Error: token-mismatch` header. [Keep drafts and autosave](../forms/drafts-and-autosave.md) covers recovery from network failures.

## Word a status's toast

Use `error_notification` to set a title and body for an error status:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;
use laravel::http::StatusCode;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .error_notification(
            StatusCode::PAYLOAD_TOO_LARGE,
            "Too large to save",
            "Each product photo must be under 8 MB. Resize it and try again.",
        )
}
# fn main() {}
```

Non-error statuses and `422` fail boot. Validation errors belong to fields:

```text
`error_notification(422 Unprocessable Entity, ..)` words no toast: a toast tells of a failed request, other than `422`, whose fields show their errors
```

CSRF expiration retains its own wording even if you configure a general `403` toast.

## Turn the error toasts off

`without_error_notifications()` lets failed saves render error pages and pre-handler failures open Inertia's error dialog. CSRF failures retain the framework response. Use this option when your frontend supplies error handling, such as in a [custom page](custom-pages.md).

## Reword the error pages

Override `errors.*` catalog entries through `translations`:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# use halogen::Panel;
# use halogen_react::React;
# use crate::models::User;
# use crate::policies::AdminPolicy;
# pub fn panel() -> Panel<User> {
Panel::new(AdminPolicy::view_panel)
    .renderer::<React>()
    .translations(
        "en",
        r#"{
            "errors.descriptions.forbidden": "Ask an admin for access to this page."
        }"#,
    )
# }
# fn main() {}
```

This fallback description appears only when a denial supplies no message of its own. [Translate a panel](languages.md) explains catalogs, and [Translation keys](../reference/translation-keys.md) lists their entries.

## Follow the breadcrumbs

Breadcrumbs end at the current page. They appear in the top bar unless top navigation occupies it or the bar is absent; then they sit above content. [Organize the navigation](navigation.md) covers these layouts.

| Resource page | Trail |
|---|---|
| List | None; a single crumb would repeat the heading |
| Create | Orders, Create |
| Edit | Orders, 10263, Edit |
| View | Orders, 10263, View |

Resource labels and `record_title_attribute` supply the resource and record text; see [Set labels, URLs and navigation](../resources/labels-and-urls.md). Create, edit and View labels use the catalog's `resources.pages.*.breadcrumb` keys. On edit, the record crumb links to View when authorized.

[Clusters](clusters.md) prepend their configured breadcrumb. [Nested resources](../resources/nested-resources.md) prepend the parent list and record; [record pages](../resources/record-pages.md) start with their resource list and record. Links follow the request's tenant.

Long trails truncate with an ellipsis. Below 640 px, a single back link points to the first linked crumb, such as **Back to Orders**.

## Turn the breadcrumbs off

Remove trails throughout the panel with `without_breadcrumbs()`:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# use halogen::Panel;
# use halogen_react::React;
# use crate::models::User;
# use crate::policies::AdminPolicy;
# pub fn panel() -> Panel<User> {
Panel::new(AdminPolicy::view_panel)
    .renderer::<React>()
    .without_breadcrumbs()
# }
# fn main() {}
```

Users retain page headings and navigation. Error pages also omit their trails.

## See also

- How-to: [Toasts](../notifications/toasts.md)
- How-to: [Keep drafts and autosave](../forms/drafts-and-autosave.md)
- Reference: [Translation keys](../reference/translation-keys.md)
