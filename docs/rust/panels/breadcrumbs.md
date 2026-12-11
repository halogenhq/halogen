---
title: "Configure breadcrumbs"
description: Orient users with resource, record and cluster breadcrumbs, or remove trails across a panel.
type: how-to
related:
  - resources/labels-and-urls
  - panels/clusters
  - panels/layout
  - testing/browser-tests
prerequisites:
  - panels
filament: Breadcrumbs
---

Show users where a record page sits and provide links back to its list. Start with [resource labels and URLs](../resources/labels-and-urls.md), which supply the trail's names.

## Read the generated trail

| Page | Default trail |
|---|---|
| List | No trail |
| Create | Orders, Create |
| Edit | Orders, record title, Edit |
| View | Orders, record title, View |

`record_title_attribute` supplies the record label. An Edit page's record crumb links to View when authorized. Resource page headings can customize the final crumb; the page labels otherwise come from `resources.pages.*.breadcrumb` in the catalog.

A cluster prepends its breadcrumb. A nested resource prepends its parent list and record. Record pages start with their resource list and record. Generated links follow the request's tenant and panel.

## Change the wording

Set the cluster's `breadcrumb` argument to name its leading crumb. Use resource labels for the list crumb and [page headings](../resources/labels-and-urls.md) for the final crumb. Reword common Create, Edit and View labels with `Panel::translations` rather than hardcoding a trail for each resource.

## Choose placement

Trails appear in the top bar unless top navigation occupies it or the bar is absent. In those layouts, they appear above content. Long trails truncate. Below 640 pixels the trail becomes one back link to its first linked crumb, such as **Back to Orders**.

## Remove trails from the panel

Call `without_breadcrumbs()` on the panel:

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

Headings and navigation remain. Error pages follow this setting too. Test both record and nested pages when changing labels so the links continue to identify the right parent.


## See also

- How-to: [Group resources in a cluster](clusters.md)
- Explanation: [Page kinds](../pages/index.md)
- Testing: [Browser tests](../testing/browser-tests.md)
