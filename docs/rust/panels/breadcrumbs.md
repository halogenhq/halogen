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

Every page below a resource's list shows the way back to it. On an order's Edit page, the trail reads **Orders**, the order's title, then **Edit**. Each name comes from the [resource's labels and the record's title](../resources/labels-and-urls.md), so a trail needs no declaration of its own.

## Read the generated trail

| Orders page | Default trail |
|---|---|
| List | None |
| Create | Orders → Create |
| Edit | Orders → record title → Edit |
| View | Orders → record title → View |

The record's title is what the `record_title` hook returns, or else the value of the `record_title_attribute` column, or else the route key. On the Edit page, the title links to the View page when the resource has one. **Orders** links to the list, and the last crumb, the page itself, links nowhere.

Other pages extend the trail at its start:

- A resource or page in a [cluster](clusters.md) starts with the cluster's crumb.
- A [nested resource](../resources/nested-resources.md) starts with the parent's list and the parent record.
- A [record page](../resources/record-pages.md) starts with the resource's list and the record.
- A [lens](../resources/lenses.md) adds the resource's list before its own name.

Every link stays in the panel and the tenant that served the page.

## Change the wording

To change a cluster's crumb, set `breadcrumb` in its `#[cluster(..)]` attribute. It defaults to the cluster's title. To change **Orders**, change the resource's labels. To change the order's crumb, set the [record title](../resources/labels-and-urls.md#name-individual-records), which the headings and global search use too.

To change the last crumb of one resource's pages, set the `breadcrumb` field of the `PageHeading` that the resource's [`page_heading` or `record_heading`](../resources/labels-and-urls.md#word-the-page-headings) hook returns. `page_heading` covers the list and Create pages. `record_heading` covers Edit and View, and takes the record that the page loaded. Both take the user.

To change **Create**, **Edit** and **View** in every resource, give the `resources.pages.create.breadcrumb`, `resources.pages.edit.breadcrumb` and `resources.pages.view.breadcrumb` keys new messages with [`Panel::translations`](languages.md#reword-english-messages).

## Choose placement

The top bar holds the trail. With top navigation, or without the top bar, the trail moves above the page's heading. A crumb that doesn't fit is truncated.

Below 640 pixels, one link replaces the trail. It names the nearest linked crumb before the page, with an arrow, and screen readers announce it as **Back to Orders**. On an order's Edit page, that crumb is the order's title when it links to the View page, and **Orders** otherwise.

## Remove trails from the panel

Chain `Panel::without_breadcrumbs` after choosing the renderer.

::include[../../../rust/examples/shop/docs/panels/src/breadcrumbs.rs#panels/breadcrumbs/1]{meta='title="src/admin/mod.rs"'}

Error pages lose their trail too. Page headings and the navigation stay. The narrow back link goes with the trail, so check how users return from a nested record on a phone.

## See also

- **How-to** [Group resources in a cluster](clusters.md)
- **Explanation** [Page kinds](../pages/index.md)
- **How-to** [Set content widths and navigation layout](layout.md)
- **Testing** [Browser tests](../testing/browser-tests.md)
