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

Show users where a record page sits and give them links back to its list. Start with [resource labels and URLs](../resources/labels-and-urls.md), which supply the trail's names.

## Read the generated trail

| Page | Default trail |
|---|---|
| List | No trail |
| Create | Orders, Create |
| Edit | Orders, record title, Edit |
| View | Orders, record title, View |

The record's title names its crumb: what the resource's `record_title` gives the record, or else its `record_title_attribute`, or its route key. An Edit page's record crumb links to View when the user may view the record. The last crumb's words come from `resources.pages.*.breadcrumb` in the catalog.

A cluster prepends its breadcrumb. A nested resource prepends its parent list and record. Record pages start with their resource list and record. Generated links follow the request's tenant and panel.

## Change the wording

Set the cluster's `breadcrumb` argument to name its leading crumb. The resource's labels name the list crumb, and [its record titles](../resources/labels-and-urls.md#name-individual-records) the record crumb. A resource's [`page_heading`](../resources/labels-and-urls.md#word-the-page-headings) replaces the last crumb of one of its pages through `PageHeading::breadcrumb`, for the user and the record. Reword the Create, Edit and View crumbs of every resource with `Panel::translations` rather than wording a trail for each resource.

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

Headings and navigation remain. Error pages follow this setting too. Test both record and nested pages when changing labels, so that the links keep identifying the right parent.

## See also

- How-to: [Group resources in a cluster](clusters.md)
- Explanation: [Page kinds](../pages/index.md)
- Testing: [Browser tests](../testing/browser-tests.md)
