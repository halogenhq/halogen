---
title: "Customize failed-request feedback"
description: Keep failed writes on their forms and customize the feedback for failed requests and visits.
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

Give users a useful failure message while preserving their form input. Start with the [request lifecycle](../concepts/request-lifecycle.md) so page visits, writes and JSON requests remain distinct.

## Choose feedback for a failed status

Set a status-specific toast with `Panel::error_notification`:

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

The panel handles failed writes and failures before a handler runs, including `405`, `413` and `503`. Field validation keeps its `422` errors beside the fields. Configuring it as a toast fails boot:

```text
`error_notification(422 Unprocessable Entity, ..)` words no toast: a toast tells of a failed request, other than `422`, whose fields show their errors
```

A policy denial or `abort_with` message intended for the user takes precedence over generic wording. Production server errors show a generic save failure. Debug mode includes the error and source location.

## Preserve input after a failure

Validation failures retain input and mark fields. Other failed saves show danger toasts. An expired Inertia form remains open with **The page expired, so nothing was saved. Try again.** JSON and Precognition keep the framework's `403` and `X-CSRF-Error: token-mismatch` header.

A general `403` override doesn't replace the CSRF-expiration message. Network recovery and remembered input are covered by [drafts and autosave](../forms/drafts-and-autosave.md).

## Customize failed visits

An admitted user sees an error within the panel shell. A missing or out-of-scope record returns `404`; a policy refusal returns `403`; an expired generated download returns `410`. The page offers a back link when history allows it and a home link.

Guests and users denied entry receive a standalone error page. Override fallback messages through the catalog:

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

A denial's own message still takes precedence. [The catalog](../../shared/catalog.md) names the error keys.

## Delegate error handling

`without_error_notifications()` lets failed writes render error pages and pre-handler failures open Inertia's error dialog. CSRF retains its framework response. Choose it when your frontend implements the corresponding feedback.

Breadcrumb appearance and wording are configured independently in [Configure breadcrumbs](breadcrumbs.md).


## See also

- How-to: [Translate a panel](languages.md)
- How-to: [Send toasts](../notifications/toasts.md)
- Testing: [Test forms](../testing/forms.md)
