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

Halogen tries the resource's `RecordTitleFunc` first, then its `RecordTitleAttribute` column, then the route key. On Edit, the record title links to View if the user may open it.

A cluster adds its own crumb at the start. A nested resource adds the parent list and parent record. Record pages start with the resource list and the record. Links stay in the panel and tenant that served the page.

## Change the wording

Set the cluster's `Breadcrumb` to change its leading text, as `halogen.NewCluster("Store").Breadcrumb("Store settings")`. For a list, change the resource labels. For an order, set the [record title](../resources/labels-and-urls.md#name-individual-records).

To change the last crumb for one page, set the `Breadcrumb` of the `schema.PageHeading` that the resource's [`PageHeadingFunc` or `RecordHeadingFunc`](../resources/labels-and-urls.md#word-the-page-headings) returns. Both take the user, and `RecordHeadingFunc` the record of an Edit or View page. For a panel-wide change, override the `resources.pages.*.breadcrumb` keys with the panel's [`Translations`](languages.md#reword-english-messages).

## Choose placement

The top bar holds the trail. If you use top navigation or remove the bar, the trail moves above the content. Long trails truncate. Below 640 pixels, users see one back link to the first linked crumb, such as **Back to Orders**.

## Remove trails from the panel

Call `WithoutBreadcrumbs` on the panel.

::include[../../../go/examples/shop/docs/panels/breadcrumbs/admin/panel.go#panels/breadcrumbs/1]{meta='title="admin/panel.go"'}

This removes trails on error pages too. Page headings and navigation stay visible. Check a nested record as well as a top-level record when testing your labels.

## See also

- How-to: [Group resources in a cluster](clusters.md)
- Explanation: [Page kinds](../pages/index.md)
- Testing: [Test in a browser](../testing/browser-tests.md)
