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

Put an email link beside a customer or send the team to a filtered list. Choose a [placement](placing-actions.md) based on whether the URL needs a record.

## Add a URL action

Build two `UrlAction<Customer>` values. `email` uses the customer's email address. `new_order` asks `OrderResource` for a creation URL with the customer and shipping country filled in.

::include[../../../rust/examples/shop/docs/actions/src/url_actions.rs#actions/url-actions/1]{meta='title="src/admin/resources/customers.rs"'}

The `record_actions` function puts **Email** on the row and the order link in the menu. The label supplies the kebab-case ID. Following the link opens the destination without running an action handler. The order form still authorizes and validates the save.

## Choose where it opens

| Method | Effect |
|---|---|
| `url_with` | Compute the destination from the record. Return `None` to hide it. |
| `visible_with` | Show the link only for records matching a predicate. |
| `visible_for` | Check an ability for the signed-in user. |
| `open_url_in_new_tab` | Leave the current page open in its tab. |

Use a relative path or an `http`, `https`, `mailto` or `tel` URL. An unsafe scheme hides the action. Build links from trusted routes and validated values.

## Place it

Pass a link to `add_url` in a row, group or Edit or View header. To place it right beside a value, give the entry a `suffix_url_action`.

::include[../../../rust/examples/shop/docs/actions/src/url_actions.rs#actions/url-actions/2]{meta='title="src/admin/resources/customers.rs"'}

Here `entry()` returns a `TextEntry<Customer, String>` with the email link after the address. Use the shared trigger options to set size, icon or tooltip. An icon-only link keeps its accessible label.

## Show it only to users who may follow it

`visible_for` accepts an ability that takes the user alone. In `add_product`, pass `ProductPolicy::create` to restrict the link and use the category to prefill the form.

::include[../../../rust/examples/shop/docs/actions/src/url_actions.rs#actions/url-actions/3]{meta='title="src/admin/resources/categories.rs"'}

Only admins see **Add product** in Shop. The destination checks `create` again. Use the panel's user type for the ability. A mismatch fails boot on resource actions and returns `500` in an entry or global search result.

```text
the URL action `add-product`'s `visible_for` checks a `app::models::customer::Customer`, but its resource's user is a `app::models::user::User`
```

## Open a list from its header

For a header without a target record, use `ResourceUrlAction<ProductResource>`. Its URL callback receives the user. `ListUrl` sets the draft filter and `count_badge_with` counts the drafts in the user's scoped query.

::include[../../../rust/examples/shop/docs/actions/src/url_actions.rs#actions/url-actions/5]{meta='title="src/admin/resources/products.rs"'}

`index_header_actions` adds **Drafts** with `add_resource_url`. The count loads after the page, so a slow one doesn't hold up the list. **Drafts** keeps room for it and can be followed at once. It loads again with the tabs' counts as a product is saved from the list, and as the list polls or updates live. Admins see the link at zero drafts too, without a badge, since the callback returns `None`. With a fixed `count_badge`, that one shows instead.

A resource link also works on record page headers. It has no run endpoint, so a run request returns `404`. Omitting the URL fails boot.

```text
the URL action `drafts` has no URL: give it one with `.url_with(|user| ..)`
```

Resource and page actions can [count for the user](reference.md#triggers) too.

## See also

- How-to: [Link to resource pages and action modals](../../resources/labels-and-urls.md#linking)
- Reference: [Action definitions and results](reference.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test actions](../testing/actions.md)
