---
title: Search and sort loaded records in the browser
description: Query a bounded set of loaded model records locally while retaining server filters, tabs and access rules.
type: how-to
related:
  - tables/search
  - tables/pagination
  - tables/custom-data
  - testing/tables
prerequisites:
  - tables
filament: Client-side tables
---

Search and sort a small set of model records without sending a request for each local query change.

Before you start, declare a model-backed resource table. Choose this mode when the collection is bounded and staff benefit from querying the loaded values immediately.

## Load records for local queries

Call `Table::client_side()` in the resource’s `table` method. This category table loads its records together, including their product counts.

```rust,standalone_crate {title="src/admin/resources/categories.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, CategoryPolicy};

#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    record_title_attribute = Category::name
)]
impl CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((TextInput::new(Category::name).required(),))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table
            .columns((
                TextColumn::new(Category::name).sortable().searchable(),
                TextColumn::count(Category::products).label("Products").sortable(),
            ))
            .client_side()
    }
}
# fn main() {}
```

The server applies authorization, resource scope, filters and the active tab before sending rows. Changing a filter or tab requests another server result. Global search, column search and header sorts then operate on loaded values without a request, retaining their state in the URL.

The code that searches and sorts in the browser loads in a chunk of its own. The list shows its loading placeholder until that chunk arrives, then draws the table once, already searched and sorted by the URL’s query. A link to `?search=ha` therefore never shows the unsearched records, and a row selected on the first paint stays selected.

## Match the displayed values

Browser text comparisons ignore case and accents, as the server’s search folds them with `unaccent`: an input of `ha noi` matches **Hà Nội**, `zoe` matches **Zoë**, and `da nang` matches **Đà Nẵng**. Other values compare directly, including ISO 8601 dates. Search treats the complete input as one substring; it does not split terms, so `noi ha` matches nothing in **Hà Nội**.

Show every model column that the browser needs to search. It cannot query a server attribute absent from its returned columns. [Search a table](search.md) describes server matching when you need database text rules or indexed search.

## Keep the collection bounded

The mode uses `without_pagination()` and sends at most `MAX_CLIENT_SIDE_RECORDS`, 1,000 records per batch. `max_selectable_records` may lower that bound. If more records match, previous and next controls fetch further batches; local search and sort cover the active batch.

A bounded batch does not make the complete database searchable in the browser. Choose server search when staff need to find records across a larger collection.

## Resolve rejected declarations

Boot rejects groups, custom search methods, custom or mapped sort targets, searches over unshown columns and a selection cap above 1,000. Non-Contains search modes also fail boot. Cursor and infinite pagination cannot combine with the unpaginated mode.

For example, a browser grouping declaration reports:

```text
CategoryResource can't group its records in the browser: remove `groups(..)` or `client_side()`
```

Remove the incompatible declaration or use a server table. A TableSource solves a different task: presenting rows from another data service.

## Verify access and queries

Use the resource’s ordinary list tests to check the loaded records and policy scope. Browser checks should cover local query changes and transitions between server batches. [Test tables](../testing/tables.md) describes list assertions.

## See also

- How-to: [Build a table over another data source](custom-data.md)
- How-to: [Paginate and count](pagination.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test in a browser](../testing/browser-tests.md)
