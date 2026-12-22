---
title: Form and table boot errors
description: Match a field, query, table source or import diagnostic to the declaration that needs changing.
type: reference
related:
  - reference/boot-errors
  - reference/boot-resources
  - forms/validation
  - tables/search
  - resources/exports
---

Find the quoted part of the message after the resource name. Field paths such as `items.product_id` identify a field inside a list.

## Forms

:::rust
| Message | Cause and fix |
|---|---|
| `can't show` … `on the list page` | The macro missed the projection. Write `Product::sku` directly in `table()`. |
| `can't save the form field` | Write the column directly in `form()` so the macro can generate the write. |
| `Rule::unique` … `can't look up its column's type` | Use a supported column type or check uniqueness yourself. |
| `filters can't run the` … `after_state_updated` | Filters send no state. Move the hook to a submitting form. |
| `has the form action` … `twice` | Keep one trigger, such as the suffix. |
| `a create could leave out` | Keep the required column visible and enabled. Use `required()`, `required_on(Operation::Create)`, `default` or `Hidden::fill_on_create`. Model alternatives are `Option` and `#[default]`. |
| `has an invalid regex` … `unclosed character class` | Close the bracket in `.regex("[A-Z]")`. |
| `keeps its files' names in` | Add a `Hidden` field for the column in `store_file_names_in`. |
| `rules` … `the form has no field for` | Add the checked field or remove its rule. |
| `can't show a field named` `version` | Rename the field to preserve concurrency checks. `without_version_check` disables them. |
| `is collaborative, whose drafts the panel keeps` | Install drafts with `halogen:install --collaboration` and register `collaboration_drafts::<CollaborationDraft>()`. |
:::

:::go
| Message | Cause and fix |
|---|---|
| `its table` … `isn't a column of Product` | Use the table probe, as in `table.NewTextColumn(&p.SKU)`. |
| `its form` … `isn't a column of Product` | Use the form probe, as in `form.NewTextInput(&p.SKU)`. |
| `sku column is "SKU" in JSON` | Match the column with `json:"sku"`. |
| `items can't be unique` | JSON items have no table. Use `Distinct()` within the repeater. |
| `filters can't have the unique rule` | Remove the database rule from dashboard filters. |
| `UniqueWhere narrows a query of another model` | Take the resource's `*model.Builder[Product]`. |
| `read-only form can't run the AfterStateUpdated` | Give the schema page a `SubmitFunc`. |
| `filters can't run the AfterStateUpdated` | Move the live field to a form that sends state. |
| `form action twice` | Keep one trigger, such as the suffix. |
| `a create could leave out` | Keep the column editable on Create. Use `Required`, `RequiredOn(schema.OperationCreate)`, `Default` or a hidden field's `FillOnCreateFunc`. Model alternatives are a pointer and `db:",default"`. |
| `doesn't compile` … `missing closing ]` | Close the character class in `Regex("^[A-Z]+$")`. |
| `keeps its files' names in` | Add `form.NewHidden(&p.ManualName)` for the `StoreFileNamesIn` column. |
| `RulesFunc checks` … `no field of its form writes` | Add the checked field or remove the rule. |
| `has a field named version` | Rename it to preserve concurrency checks. `WithoutVersionCheck` disables them. |
| `editor is collaborative, and the panel keeps no drafts` | Run `halogen:install --collaboration` and register `CollaborationDrafts`. |
:::

When expressions `read one another in a cycle`, remove a self-reference or one dependency between [visibility and disabled conditions](../forms/expressions.md). Requiring a field doesn't change its value.

## Tables [#boot-tables]

:::rust
| Message | Cause and fix |
|---|---|
| `filter keeps every record` | Supply the missing `query_with`. |
| `sort orders nothing` | Give `Sort::named` its `query_with`. |
| `query_with` … `but the panel's user is` | Accept the panel's user type in the callback. |
| `can't filter through` | Write `Product::category` directly in `table()`. |
| `can't search` … `write its column` | Expose `Product::sku` directly to the macro. |
| `searches a search engine that it doesn't name` | Replace `search_mode(SearchMode::Engine)` with `search_engine(Product::search)` on a searchable model. |
| `column runs` … `on a click` | Register the action in `record_actions`. |
| `offers` … `in its empty state` | Add the action to `index_header_actions`. |
| `polling_toggle()` … `toggles nothing` | Set `poll` first. |
| `counts no records` | Remove `count_limit` or use numbered pages with counts. |
| `pages by no cursor` | Remove `without_pagination` before requesting cursor pages. |
| `can't load its records after its page and scroll infinitely` | Load the list immediately or disable infinite scrolling. |
| `lists the trash` | Enable `soft_deletes` or remove `TrashedFilter`. |
:::

:::go
| Message | Cause and fix |
|---|---|
| `filter applies a query that it has none of` | Supply `QueryFunc`. |
| `filter has no query` | Set the custom filter's `QueryFunc`. |
| `default sort` … `has no function` | Set the named sort's `QueryFunc`. |
| `a sort by a column orders by its column` | Move `QueryFunc` to `NewNamedSort`. |
| `sort orders a *model.Builder` | Use the listed model in the callback. |
| `function narrows` … `for the user type` | Accept the panel's user type. |
| `isn't a relationship of Product` | Pass the table probe's `&p.Category`. |
| `Product.Category isn't a relationship` | Tag the relation `model:"belongs_to"`. |
| `search` … `isn't a column of Product` | Pass the probe's `&p.SKU`. |
| `has no field that a search matches` | Tag a field `search:"text"`, `search:"prefix"` or `search:"fulltext"`. |
| `isn't searchable` | At first search, Laravel needs `models.Product{}` in `laravel.Options.Searchable`. |
| `isn't among its RecordActions` | Register the cell's action there. |
| `shows no related record that URLToRelated can link to` | Use `NewRelationshipTextColumn` or `URLFunc`. |
| `isn't one of its IndexHeaderActions` | Register the empty state's action there. |
| `two tabs named` | Give each a distinct name. |
| `PollingToggle toggles nothing` | Set `Poll` first. |
| `counts no records` | Remove `CountLimit` or `SimplePaginate`. |
| `without pagination cannot use CursorPaginate` | Choose one paging strategy. |
| `InfiniteScroll needs cursor pages loaded with the list` | Remove `LazyLoaded` and `SimplePaginate`. |
| `TrashedFilter needs SoftDeletes` | Enable soft deletes or remove the filter. |
| `restore needs SoftDeletes` | Enable soft deletes or remove restore and force delete. |
:::

### Links, peeks, filters and edits

| Message | Cause and fix |
|---|---|
| `relates several records` | Link or peek through a relationship to one record. |
| `only one nested under a parent record` | Register a standalone resource, build the link's URL yourself or remove :rust[`peek`]:go[`Peek`]. |
| `can't peek at the related record` … `with an infolist` | Add an infolist to the related resource. |
| `the infolist of the` … `has no entry of` | Choose the entries of :rust[`peek_with`]:go[`PeekFunc`] from that infolist. |
| `filter out twice` | Place the filter once. |
| `isn't among its table's filters` | Declare the filter before arranging it. |
| `isn't one of its tabs` | Set :rust[`default_tab`]:go[`DefaultTab`] to an existing tab. |
| `writes through the form's field` | Add a writable Edit field for the column. |
| `no page may hold more` | Lower the page size or raise :rust[`max_selectable_records`]:go[`MaxSelectableRecords`]. |

### Cursor pages and search

| Message | Cause and fix |
|---|---|
| `by relevance` | Use numbered pages for full-text results. |
| `search vector in a full-text search alone` | Select :rust[`SearchMode::FullText`]:go[`schema.SearchModeFullText`] or remove the vector. |
| :rust[`can't sort by a column that holds NULL`]:go[`column, which may hold NULL`] | Sort on a non-null column. |
| :rust[`groups by their labels`]:go[`group by labels`] | Remove group labels. |
| :rust[`can't group by` … `holds NULL`]:go[`group` … `needs a non-null column`] | Group by a non-null column. |
| :rust[`can't sort through a closure`]:go[`an order that no column holds`] | Page by number for custom sorts. |
| :rust[`can't sort by a count`]:go[`column, a count`] | Leave counts unsortable. |
| :rust[`search_with`]:go[`SearchFunc`] … `leaves its search mode unused` | Keep the callback or the mode. |

:::go
`the default sort by shipped_at may hold NULL` also rules out that default on cursor pages. Choose a non-null key.
:::

### Browser queries

| Message | Cause and fix |
|---|---|
| `sorts a column by its own values` | Remove indirect sorting. |
| `to the browser at once, at most 1000` | Cap selection at 1,000. |
| `can't group its records in the browser` | Remove groups. |
| `can't search through its` … `in the browser` | Move callback searches to the server. |
| `searches the values that its columns show` | Show the search column. |
| `searches in the browser` … `search mode unused` | Remove the search mode. |

:::go
`can't search a related record's column in the browser` requires server search too.
:::

### Table sources

| Message | Cause and fix |
|---|---|
| :rust[`sorts by` … `doesn't sort by`]:go[`source cannot sort by`] | Implement that sort or disable it. |
| :rust[`doesn't sort by the row's key`]:go[`source must sort by the row key`] | Support the key as a tie-breaker across pages. |
| :rust[`sorts, but not by the row's key`]:go[`to keep rows in order`] | Finish unpaginated sorts with the key too. |
| :rust[`searches, which its source`]:go[`source cannot search`] | Disable unsupported search. |
| :rust[`doesn't apply`]:go[`source cannot apply filter`] | Implement the filter or remove it. |
| `source table has no endpoint` | Remove row expansion. |
| `tabs, which narrow a model's query` | Move restrictions into the source. |

:::go
`a table source takes numbered pages` rules out cursor pagination.
:::

### Imports

| Message | Cause and fix |
|---|---|
| `import has no columns` | Supply columns with :rust[`columns`]:go[`imports.New`]. |
| `import writes` … `no field for it` | Add the form field. |
| `import has two` | Keep one column per name. |
| `has a fallback` | Reserve fallbacks for relationships. |
| `import only updates records` | Set :rust[`resolve_record`]:go[`ResolveRecord`]. |
| `which it doesn't import` | Include the resolver's column. |
| :rust[`dialog doesn't collect`]:go[`dialog doesn't ask for`] | Declare the fill callback's input with :rust[`options`]:go[`Options`]. |

:::go
`import fills` … `no field for it` means the fill target also needs a form field.
:::
