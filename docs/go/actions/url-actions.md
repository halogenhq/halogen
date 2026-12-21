---
title: Link out with an action
description: Place record links in rows, headers and entries, open a list from its header with a count, and control who sees each link.
type: how-to
related:
  - resources/labels-and-urls
  - actions/placing-actions
  - actions/reference
  - testing/actions
prerequisites:
  - actions
filament: Action
---

Put an email link beside a customer, or send the team to a filtered list. Choose a [placement](placing-actions.md) by whether the URL needs a record.

## Add a URL action

Construct an `action.NewURLAction[M]` with its label, and give it its record's URL with `URLFunc`, a function of the request's context and the record:

::include[../../../go/examples/shop/docs/actions/url-actions/admin/customers.go#actions/url-actions/1]{meta='title="admin/customers.go"'}

The label supplies the action's kebab-case name. A URL action has no handler and no endpoint: the page it opens authorizes its own requests. **New order** uses the orders resource's prefill URL, so the order it creates still saves through the ordinary form. Pass the resource value that the panel registers, as [Link to pages and actions](../../resources/labels-and-urls.md#linking) explains.

## Choose where it opens

| Setter | Effect |
|---|---|
| `URLFunc` | Computes the URL. `""` hides the action, and an error fails the page. |
| `VisibleFunc` | Hides the action when the record's predicate is false. |
| `VisibleFor` | Hides the action from the users whom a policy's ability denies. |
| `OpenURLInNewTab` | Opens the URL in a separate tab. |

A relative path and an `http`, `https`, `mailto` or `tel` URL are accepted, and an unsafe scheme hides the action. Build destinations from trusted routes and validated values, and never turn arbitrary stored text into a privileged URL.

## Place it

A URL action goes in `RecordActions` and in the Edit and View headers, `EditHeaderActions` and `ViewHeaderActions`. A group takes URL actions beside server actions. An entry appends a link to its value with `SuffixURLAction`:

::include[../../../go/examples/shop/docs/actions/url-actions/admin/entries.go#actions/url-actions/2]{meta='title="admin/customers.go"'}

The shared trigger setters of [Action definitions and results](reference.md#triggers) set the icon, label, size and tooltip. An icon-only trigger keeps its label as its accessible name.

## Show it only to users who may follow it

`VisibleFor` takes a policy's ability without a record, and hides the link from each user it denies. A link to the product form suits the team members who may create products:

::include[../../../go/examples/shop/docs/actions/url-actions/admin/categories.go#actions/url-actions/3]{meta='title="admin/categories.go"'}

Shop's staff read products but don't create them, so an admin sees **Add product** and the staff don't. The check shapes what the page shows, and the product form still checks `Create` when it's visited. An ability over another user type than the panel's fails the boot.

A URL action without `URLFunc` stops the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's categories resource: its record action 1: the add-product action has no URL: set it with URLFunc
```

## Open a list from its header

An `action.NewResourceURLAction` is a link on no record, for a list's or a create page's header. Its `URLFunc` receives the context and the user, and `widgets.NewListURL` builds a link to a list with its tab or filters set. `CountBadgeFunc` reads the trigger's badge for the user:

::include[../../../go/examples/shop/docs/actions/url-actions/admin/products.go#actions/url-actions/5]{meta='title="admin/products.go"'}

An admin sees **Drafts** with the number of products still being written up, and opens the list filtered to them.

- The count runs on the resource's `ScopedQuery`, so it holds only the records that the user reaches.
- It loads after the page, so a slow count doesn't hold up the list, and **Drafts** keeps room for it meanwhile.
- It loads again with the tabs' counts as a product is saved from the list, and as the list polls or updates live.
- A `nil` badge shows none, or the fixed one that the trigger's `CountBadge` sets.

`IndexHeaderActions` and `CreateHeaderActions` take the link beside the resource's own actions. It has no endpoint, so a request to run it answers `404`. A link without a URL stops the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its list's header action 1: the drafts action has no URL: set it with URLFunc
```

A resource action and a page action count for the user the same way, with `CountBadgeFunc` on their definitions.

## See also

- How-to: [Link to pages and actions](../../resources/labels-and-urls.md#linking)
- Reference: [Action definitions and results](reference.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test actions](../testing/actions.md)
