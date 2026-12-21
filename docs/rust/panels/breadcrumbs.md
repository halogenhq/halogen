---
title: Configure breadcrumbs
description: Choose the labels and return links users see on resource pages, or hide breadcrumbs throughout a panel.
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

For order 10263 in Shop, `/admin/orders/10263/edit` shows **Orders → 10263 → Edit**. Select **Orders** to return to the list. If you can view the order, select **10263** to open it.

Halogen builds this trail from the [resource declaration](../../resources/definition.md). To change one part, start with the label that supplies it.

## Read the generated trail

| Shop page  | Trail                 | Where the links lead                                                          |
| ---------- | --------------------- | ----------------------------------------------------------------------------- |
| Order list | None                  | The heading already names the list.                                           |
| Create     | Orders → Create       | **Orders** opens the list.                                                    |
| Edit       | Orders → 10263 → Edit | **Orders** opens the list. The number links to View when the user has access. |
| View       | Orders → 10263 → View | Only **Orders** links to another page.                                        |

The last crumb names the current page. It never links to itself. The panel keeps links within the active tenant.

Look one level up for the rest of a longer trail.

- A [cluster](clusters.md) puts its name before the member's trail.
- A [nested resource](../../resources/relation-managers.md#nested-resources) shows the parent list and parent record before the child list.
- A [record page](../../resources/record-pages.md) follows the list and record title.
- A [lens](../../resources/lenses.md) follows the list it belongs to.

## Change the wording

For **Orders**, set the resource's `navigation_label`. It also names the navigation item. For **10263**, Shop sets `record_title_attribute = Order::number`. If you implement `record_title`, its result takes precedence. Without a title attribute or a custom title, Halogen uses the route key. See [Name individual records](../../resources/labels-and-urls.md#name-individual-records).

For a cluster, set `breadcrumb` in `#[cluster(..)]`. It defaults to the cluster title.

To rename the current page in the trail alone, set `breadcrumb` on the `halogen::schema::PageHeading` returned by the [heading hook](../../resources/labels-and-urls.md#name-individual-records). For example, return `Some("Pack order".into())` in that field for Edit. Leave the other fields at their defaults to keep the existing heading and browser title.

| On `ResourceHooks` | Page arguments                                               | Other arguments                 |
| ------------------ | ------------------------------------------------------------ | ------------------------------- |
| `page_heading`     | `RecordLessPage::Index` or `RecordLessPage::Create`          | User and resource configuration |
| `record_heading`   | `Operation::Edit` or `Operation::View` and the loaded record | User and resource configuration |

Both hooks are async. Pass the configuration as `&()` for an unconfigured model resource. For a [record store](../../resources/record-stores.md), the hooks on `StoreHooks` take the user without the configuration.

To change a default across resources, use [`Panel::translations`](languages.md#reword-english-messages) with `resources.pages.create.breadcrumb`, `resources.pages.edit.breadcrumb` or `resources.pages.view.breadcrumb`.

## Choose placement

The trail sits in the top bar. If you use [top navigation](layout.md) or hide the top bar, it sits above the page heading. Long labels truncate to fit.

Below 640 pixels, the renderer shows one back link to the nearest linked ancestor. On Edit, that gives **Back to 10263** when the number links to View and **Back to Orders** otherwise. On View it gives **Back to Orders**.

The back link skips a cluster that opens its first member. If no other ancestor has a link, the renderer omits the button.

## Remove trails from the panel

Call `Panel::without_breadcrumbs` to hide both the trail and the narrow back link.

::include[../../../rust/examples/shop/docs/panels/src/breadcrumbs.rs#panels/breadcrumbs/1]{meta='title="src/admin/mod.rs"'}

Page headings and navigation remain available. Try returning from a nested record on a phone to check that users can still reach the parent.

## See also

- **How-to** [Organize the navigation](navigation.md)
- **How-to** [Group pages in a cluster](clusters.md)
- **Reference** [Panel configuration](configuration.md)
- **Testing** [Check navigation in a browser](../testing/browser-tests.md)
