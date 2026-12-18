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

On an order's Edit page, users can follow **Orders** back to the list. The [resource's labels and record titles](../resources/labels-and-urls.md) supply the names along the way.

## Read the generated trail

| Orders page | Default trail |
|---|---|
| List | None |
| Create | Orders → Create |
| Edit | Orders → record title → Edit |
| View | Orders → record title → View |

Halogen tries `record_title` first, then `record_title_attribute`, then the route key. On Edit, the record title links to View if the user may open it.

A cluster adds its own crumb at the start. A nested resource adds the parent list and parent record. Record pages start with the resource list and the record. Links stay in the panel and tenant that served the page.

## Change the wording

Set `breadcrumb` on the cluster to change its leading text. For a list, change the resource labels. For an order, set the [record title](../resources/labels-and-urls.md#name-individual-records).

To change the last crumb for one page, set `PageHeading::breadcrumb` in the resource's [`page_heading` or `record_heading`](../resources/labels-and-urls.md#word-the-page-headings). Both take the user, and `record_heading` the record of the Edit or View page. For a panel-wide change, override the `resources.pages.*.breadcrumb` keys with [`Panel::translations`](languages.md).

## Choose placement

The top bar holds the trail. If you use top navigation or remove the bar, the trail moves above the content. Long trails truncate. Below 640 pixels, users see one back link to the first linked crumb, such as **Back to Orders**.

## Remove trails from the panel

Chain `Panel::without_breadcrumbs` after selecting the renderer in the panel declaration.

::include[../../../rust/examples/shop/docs/panels/src/breadcrumbs.rs#panels/breadcrumbs/1]{meta='title="src/admin/mod.rs"'}

This removes trails on error pages too. Page headings and navigation stay visible. Check a nested record as well as a top-level record when testing your labels.

## See also

- **How-to** [Group resources in a cluster](clusters.md)
- **Explanation** [Page kinds](../pages/index.md)
- **Testing** [Browser tests](../testing/browser-tests.md)
