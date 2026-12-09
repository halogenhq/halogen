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

Explain page and save failures to Shop's staff, and keep their place visible with breadcrumbs.

Before you start: read [Panels](index.md) for the layout that error pages and breadcrumbs sit in.

## Know what a failed page shows

A user whom the panel admits sees a failed page inside the panel's layout, with the navigation still there:

| Status | When | What the page says |
|---|---|---|
| `404` | A record that doesn't exist, or one outside the user's [query scope](../resources/scoping.md) | "This page doesn't exist, or what it showed was removed." |
| `403` | A page that the policy refuses | The policy's own message, such as "Only an admin changes the catalog." for a member of the staff on a product's edit page |
| `410` | A download that has expired, such as an old export | What expired, and that running the export again makes another |

The breadcrumbs lead to the navigation item that the URL falls under, so a missing order still shows **Orders** in the trail. Below the message, **Go back** appears when the browser has history. **Go to dashboard** leads to the panel's home page. In a panel with [tenants](tenancy.md), a member who belongs to no tenant yet meets this page too, with the message that they wait for one.

Anyone else, such as a visitor who isn't logged in or a user whom the panel's access rule refuses, gets a standalone error page with the status, its title and its message, which offers a guest **Log in**.

## Keep the form when a save fails

A failed save stays on its form. Validation errors appear beside their fields; other failures show a danger toast. So does a request that the server refuses before the panel sees it, which Inertia would otherwise show in a dialog of its own:

- a method that the route doesn't accept (`405`);
- a body over the server's limit (`413`);
- a timeout or a server in maintenance (`503`).

An error that carries a message for the user keeps its message: a policy's refusal, or `laravel::abort_with(409, "..")` from your own hook. A server error's toast says only that the save failed. With `APP_DEBUG` on, it adds the error's message and the file, line and column it came from, as `src/admin/resources/orders.rs:120:9`, so you find the cause without opening a log. A production toast never carries it, since the message may name a table, a query or a value.

An Inertia form whose session expired also stays put when the CSRF check refuses it. Its toast reads "The page expired, so nothing was saved. Try again." JSON and Precognition requests retain the framework's `403` and `X-CSRF-Error: token-mismatch` header. Network failures also keep what the user typed (see [Keep drafts and autosave](../forms/drafts-and-autosave.md)).

## Word a status's toast

`error_notification` words the toast of a status in your own terms, in place of Halogen's, as Filament's `registerErrorNotification` does. Shop's product photos are large, so a save over the server's body limit tells the team what to do about it:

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

`error_notification` takes the status, the toast's title and its body. The panel fails to boot when the status isn't an error, or is `422`, whose fields show their own errors:

```text
`error_notification(422 Unprocessable Entity, ..)` words no toast: a toast tells of a failed request, other than `422`, whose fields show their errors
```

An expired page's toast keeps Halogen's wording whatever `error_notification(StatusCode::FORBIDDEN, ..)` says, since a status's wording of `403` speaks of a denial.

## Turn the error toasts off

`without_error_notifications()` lets each failure render as it would without the panel's toasts:

- a failed save renders the error page;
- an expired page answers the framework's `403` with its `X-CSRF-Error: token-mismatch` header;
- a request that the server refused before the panel saw it opens Inertia's error dialog.

Turn them off when your own frontend code handles these failures, such as a [custom page](custom-pages.md) that reports them its own way.

## Reword the error pages

The error pages' titles, messages and buttons are messages of Halogen's catalog, under `errors.*`, which `translations` rewords key by key. Shop's team asks an admin when a page is refused:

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

A `403` that carries the policy's message still shows that message, and the description shows where the refusal has none. [Translate a panel](languages.md) covers the catalog, and [Translation keys](../reference/translation-keys.md) lists every key.

## Follow the breadcrumbs

The breadcrumbs are a trail that ends at the current page. They sit in the bar above each page. They head the page's content instead when the bar holds the navigation, or when the panel has no bar (see [Organize the navigation](navigation.md)).

A resource's pages build their trail from the resource's labels and the record's title:

| Page | Breadcrumbs |
|---|---|
| The orders' list | None, since a lone crumb would only repeat the heading |
| The create page | Orders, Create |
| An order's edit page | Orders, 10263, Edit |
| An order's View page | Orders, 10263, View |

- On an edit page, the record's crumb leads to its View page when the user may view it.
- The pages of a [cluster's](clusters.md) members start the trail with the cluster's crumb, which the cluster's `breadcrumb` sets, or else its title.
- A [nested resource](../resources/nested-resources.md) starts it with its parent's list and record, and a [record page](../resources/record-pages.md) with the resource's list and the record.
- Every crumb's link follows the request's [tenant](tenancy.md).

The words come from the panel's catalog: `resources.pages.create.breadcrumb`, `resources.pages.edit.breadcrumb` and `resources.pages.view.breadcrumb`, which `translations` rewords. The record's crumb is its `record_title_attribute`, here the order's number (see [Set labels, URLs and navigation](../resources/labels-and-urls.md)).

A trail too long for its row is truncated with an ellipsis. Below `sm` (640 px), the breadcrumbs give way to one link back to the first crumb that leads somewhere, such as **Back to Orders**.

## Turn the breadcrumbs off

`without_breadcrumbs()` removes the breadcrumbs from every page, as Filament's `breadcrumbs(false)`:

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

The page's heading and the navigation remain the way back. The error pages lose their trail too.

## See also

- How-to: [Toasts](../notifications/toasts.md)
- How-to: [Keep drafts and autosave](../forms/drafts-and-autosave.md)
- How-to: [Translate a panel](languages.md)
- Reference: [Translation keys](../reference/translation-keys.md)
