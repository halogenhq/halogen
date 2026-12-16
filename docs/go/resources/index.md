---
title: Resources
description: Give a model a searchable list, forms and a read-only page, with a policy that controls what each user can do.
type: explanation
related:
  - getting-started/quickstart
  - resources/create-page
  - resources/view-page
  - testing/forms
prerequisites:
  - concepts/schema-and-renderers
filament: Resource
---

A resource gives your team a place to find and change records. In Shop, the team can look up a customer by name, compare order counts and correct an email address without leaving the panel.

Start with a model and the operations its policy allows. Choose full pages when an edit needs room for several sections. For a short form that users open repeatedly, `Simple()` puts Create and Edit in modals on the list.

## Record workflow

`panels.NewResource[models.Customer]()` names the record. [`panels`](../getting-started/installation.md#define-panel-entry), which the panel's package declares, holds the type of the signed-in user. The form edits contact details. The table also shows how many orders each customer placed.

::include[../../../go/examples/shop/docs/resources/index/admin/customers.go#resources/index/2]{meta='title="admin/customers.go"'}

Add `Customers()` to the panel's `Resources` call. Open `/admin/customers`, search for a name and select **Edit**. The URL identifies the customer by ID. The heading uses the name you chose with `RecordTitleAttribute`. Other models can use a different route key, such as a product's slug or an order's number.

Create and Edit use the same `Form`. View displays that form read-only unless you supply an `Infolist`. The list uses `Table`. By default each page sends the attributes its components need along with the record's identifying data.

## Why it works this way

Like a Filament resource, one declaration connects the list and the forms. Here each builder receives a probe, a value of the model whose field addresses identify columns and relationships. Go checks the pointer types. At registration Halogen checks that the pointers belong to that probe and reports configuration errors together.

The [renderer](../concepts/schema-and-renderers.md) can draw each resource from the same schema. On the server, the resource's query limits which records the user can reach. The policy decides which operations they may perform, and the server validates submitted fields before writing them.

## Guides

- [Generate and register a resource](create-a-resource.md), or [build the product resource](../getting-started/quickstart.md) step by step.
- Configure the [List](list-page.md), [Create](create-page.md), [Edit](edit-page.md) and [View](view-page.md) pages.
- [Authorize operations](authorization.md) and [scope queries](scoping.md) for each user.
- [Choose labels, paths and navigation](labels-and-urls.md).
- [Edit in list modals](simple-resources.md) when the form is short.
- Show related records in [record pages](record-pages.md) or [nested resources](nested-resources.md).
- [Configure global search](global-search.md) and [add widgets](widgets.md) to summarize the records in scope.
- [Handle concurrent edits](stale-saves.md) and [restore or permanently delete records](soft-deletes.md).
- [Connect a record store](record-stores.md) for records outside the database.
- [Link to actions and pages](linking.md) and [log changes](activity-log.md).

## Reference

Look up [form field options](../forms/field-basics.md) and [text columns](../tables/text-column.md) for the declarations above. Use the [resource API](https://pkg.go.dev/halogenhq.dev/halogen#Resource) to find the setters on `Resource[M, U]`, and [resource tests](../testing/resources.md) to check what each user can see and save.

## See also

- [Explanation of types and boot checks](../concepts/type-safety.md)
- [How to control panel access](../users-and-access/panel-access.md)
- [Testing guide for forms](../testing/forms.md)
