---
title: Resources
description: Give a model a searchable list, forms and a read-only page, with a policy that controls what each user can do.
type: explanation
related:
  - resources/create-a-resource
  - users-and-access/authorization
  - resources/view-page
  - testing/resources
prerequisites:
  - concepts/schema-and-renderers
filament: Resource
---

A resource gives your team a place to find and change records. In Shop, the team looks up a customer by name, compares order counts and corrects an email address without leaving the panel.

Start with a model and the operations its policy allows. For data that lives outside the database, connect a [record store](record-stores.md). Choose full pages when an edit needs room for several sections. For a short form that users open repeatedly, `Simple()` puts Create and Edit in [modals on the list](simple-resources.md).

## Record workflow

`panels.NewResource[models.Customer]()` names the record. [`panels`](../getting-started/installation.md#define-panel-entry), which the panel's package declares with `halogen.For[models.User]()`, holds the type of the signed-in user. The form edits contact details, and the table shows how many orders each customer placed.

::include[../../../go/examples/shop/docs/resources/index/admin/customers.go#resources/index/2]{meta='title="admin/customers.go"'}

[Register the resource](create-a-resource.md) in the panel's `Resources` call to give it routes. Open `/admin/customers`, search for a name and select **Edit**. The URL identifies the customer by ID, and the heading shows the name that `RecordTitleAttribute` points to. Other models use another route key, such as a product's slug or an order's number.

Create and Edit share `Form`. View shows that form read-only unless you give the resource an [`Infolist`](../../infolists/index.md). The list uses `Table`. Each page sends the attributes that its components read, with the record's key and title.

## Why it works this way

As with a Filament resource, one declaration connects the list and the forms. Here each builder receives a probe, a value of the model whose field addresses name columns and relationships. Go checks each pointer's type. At registration Halogen checks that every pointer belongs to that probe, and `Register` returns every problem it finds, joined.

The [renderer](../concepts/schema-and-renderers.md) draws each resource from the same schema, so you write no client page per model. On the server, the resource's query limits which records a user can reach, the policy decides what they may do with them, and the server validates the submitted fields again before it writes them.

## Guides

- [Generate and register a resource](create-a-resource.md), or [build the product resource](../getting-started/quickstart.md) step by step.
- Configure the [List](list-page.md), [Create](create-page.md), [Edit](edit-page.md) and [View](view-page.md) pages.
- [Authorize operations](../../users-and-access/authorization.md) and [scope queries](../../users-and-access/authorization.md#scoping) for each user.
- [Choose labels, paths and navigation](labels-and-urls.md).
- [Edit in list modals](simple-resources.md) when the form is short.
- Show related records in [relation managers](relation-managers.md), [record pages](record-pages.md) or [nested resources](nested-resources.md).
- [Configure global search](global-search.md) and [add widgets](widgets.md) that summarize the records in scope.
- [Run hooks](lifecycle-hooks.md), [replace a write](replacing-writes.md) or [handle concurrent edits](stale-saves.md).
- [Restore or permanently delete records](soft-deletes.md).
- [Add a lens](lenses.md), another list with its own table, or [connect a record store](record-stores.md) for records outside the database.
- [Link to actions and pages](linking.md) and [log changes](activity-log.md).

## Reference

Look up [form field options](../../forms/field-basics.md) and [text columns](../tables/text-column.md) for the declarations above. The [resource API](https://pkg.go.dev/halogenhq.dev/halogen#Resource) lists the setters of `Resource[M, U]`, and [the resource boot errors](../reference/boot-resources.md) list the problems that stop a panel from booting. Use [resource tests](../testing/resources.md) to check what each user can see and save.

## See also

- How-to: [Build a page from fields, tables and widgets](../../panels/pages.md#schema-pages)
- Explanation: [What Go and the boot check catch](../concepts/type-safety.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
