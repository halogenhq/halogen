---
title: Error Messages
description: Find what a message means when your application doesn't compile or your panel doesn't start.
type: reference
related:
  - getting-started/how-it-works
  - testing/index
  - production/health-checks
  - reference/configuration
---

## Introduction

Halogen checks your panel before anyone opens it. If something can't work, your application doesn't compile or doesn't start, and a message tells you which part to change.

To find a message on this page, search for a few words of it. Leave out the names from your own code. The tables show only the fixed words, with `…` where a name goes.

### When each check runs

Suppose the form of an order lets your team choose a customer. Halogen checks this field at three moments:

- **When you compile.** The compiler knows the type of the column, so it refuses a switch for a text column.
- **When the application starts.** Halogen knows every resource of the panel, so it tells you if none manages the customers.
- **When a request arrives.** Only then is the user known, so Halogen checks which customers they may choose.

A mistake of the last kind has no message here. If a field is missing for one user, look at [who may see it](../users/authorization.md#field-authorization), and [test the form](../testing/resources.md#testing-permissions) as that user.

## Reading the report

If the panel can't start, you get every problem at once. Each line describes one problem and says where it is. Fix them, then start the application again.

A report starts with `the panel at` and the panel's path, then `can't boot`. For example, `share the slug` means that two resources have the same address, so rename one of them.

The installer writes a test that starts the panel. It shows you the same report before you deploy:

::include[../../rust/examples/shop/tests/panel_boots.rs#reference/boot-errors/2]{meta='title="tests/panel_boots.rs"'}

## Compile errors [#compile-errors]

The compiler catches a field that doesn't fit its column. Here, a switch needs a yes or no, but a product's name is text:

::include[../../rust/examples/shop/tests/compile_fail/reference/boot_errors/component_doesnt_fit_column.rs#reference/boot-errors/compile-errors-2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

```text
error[E0277]: a boolean component can't show a column of type `String`
```

Use `TextInput::new(Product::name)` for the name, or give the switch a column that holds a `bool`. The same is true for `Checkbox`, `Radio::boolean`, `ToggleButtons::boolean` and `IconColumn::boolean`.

| Message | What to do |
|---|---|
| `Draft: laravel::model::Model` … `is not satisfied` | Add `#[model]` to the type, or choose one that has it. |
| `lacks a method` … `authorizes with` | Add the missing method to the policy. It needs `view_any`, `create`, `update` and `delete`, and also `restore` and `force_delete` with soft deletes, and `reorder` for a table that your team can reorder. Without `view`, Halogen asks `update`. The note under the error shows [their arguments](../users/policies.md). |
| `isn't an action` | Implement `halogen::Action` for the type. |
| `type mismatch resolving` … `Model ==` | The action's `type Model` is another model than the resource's. Add it to a resource of its own model. |
| `type mismatch resolving` … `User ==` | The action's `type User` is another type than the panel's user. |
| `isn't a column of` | Use a column of the resource's own model. For a related record, use `TextColumn::relationship(Product::category, Category::name)`. |
| `a resource's slug is one path segment` | Remove the slash, as in `slug = "blog-posts"`. |

## The panel

### Address and name

| Message | What to do |
|---|---|
| `two panels` … `have the ID` | Give each panel an ID of its own. |
| `are both at` | Give one of the panels another path or domain. |
| `domain` … `isn't a host` | Write only the host, without `https://` or a path. |
| `both claim the panel's own path` | Give the home dashboard a slug, or remove the home URL. |

`comes right after` means that you called `id` too late. Call it directly after `Panel::new`, before you add anything else.

### Renderer and assets

| Message | What to do |
|---|---|
| `no renderer draws its pages` | Add a [renderer](../getting-started/installation.md#choosing-a-renderer) to the panel, such as `.renderer::<halogen_react::React>()`. |
| `isn't a plain name` | Give your own renderer an ID such as `solid`. |
| `renderer` … `was built for schema version` | Use the version of the renderer that belongs to your version of Halogen. |
| `version.json` … `isn't` | Build the renderer again, with the matching version of `@halogenhq/core`. |
| `bundle has no` … `app.css` | Embed everything the build wrote, with the styles and fonts. |
| `has no module to render the pages on the server with` | Turn on the `ssr` feature of your renderer's crate, such as `halogen-react`, or turn off `ssr`. |
| `but the panel's renderer is` | Build the module for the renderer you use, or write it with custom elements. |
| `whose ID isn't a plain name` | Give the renderer's ID, not the name of its package. |
| `asset module` … `lists schema version` | Build the module again, with the matching version of `@halogenhq/core`. |
| `none of the panel's asset modules lists` | Name the component in the module's `components` or `pages`. |
| `asset module` … `isn't in the public directory` | Build your frontend, and deploy the files with your application. |
| `theme` … `isn't in the public directory` | Build the theme, and deploy its CSS with your application. |
| `manifest.json` … `with no entry` | Build your components with `extensions.vite.config`, into a directory of their own. |
| `on an origin that the panel's Content Security Policy doesn't allow` | Serve the stylesheet yourself, or [allow its address](../production/security.md#allowing-another-address). |

### Menu and clusters

| Message | What to do |
|---|---|
| `top navigation shows in the topbar` | Keep the top bar, since the menu is in it. |
| `top_navigation` and `without_navigation` | Keep only one of the two. |
| `leave its user menu no place` | Keep the sidebar or the top bar. |
| `navigation item has no URL` | Give the link a `url`. |
| `navigation item names` … `panel doesn't register` | Add the page it leads to. |
| `two navigation items name` | Keep one link for each page. |
| `navigation item names` … `joins the cluster` | Link to the cluster, not to a page in it. |
| `none of the panel's resources and pages joins` | Add a page or a resource to the cluster. |
| `is its own parent` | Choose another parent. |
| `isn't a resource or a page` | Add the parent to the panel. |
| `in another group` | Put the item in the group of its parent. |
| `itself under another` | Choose a parent at the top level. A menu has only two levels. |
| `sub-navigation doesn't nest` | Remove the parent of a page that is in a cluster. |
| `parent of the navigation item` … `joins the cluster` | Choose a parent that isn't in a cluster. |
| `and the navigation group` | Set the group on the cluster, not on its pages. |
| `sub-navigation keeps its items' icons` | Remove the second icon. The menu of a cluster shows only one. |
| `cluster` … `has an empty label` | Give the cluster a title. |
| `clusters` … `share the slug` | Give each cluster an address of its own. |
| `nested under a parent's records and joins` | Put the parent resource in the cluster instead. |
| `home dashboard and joins the cluster` | Give the dashboard a slug, so that it isn't the home page. |
| `user menu item has no URL` | Give the item an address. |
| `user menu has the action` … `twice` | Add the action once. |

| Message | What to do |
|---|---|
| `leads to the Activity page` | Turn on the page with `activity_log_page` before you link to it. |
| `two navigation items lead to the Activity page` | Keep one of the links. |
| `whose resources' slugs start with` | Start the slug with the cluster's, or leave it out. |
| `shapes an item` … `cluster's sub-navigation` | Remove the parent or the second icon of a page in a cluster. |
| `navigation = false` … `leaves out` | Remove the other menu options, since the item is hidden. |
| `nested resource has none` | Remove the menu parent. A nested resource isn't in the menu. |

### Accounts and services

| Message | What to do |
|---|---|
| `import tells its user` | Add `database_notifications`, which says when the import is done. |
| `export is queued` | Add `database_notifications`, which brings the link to the file. |
| `discussions notify through` | Add `database_notifications`, which tells people about a message. |
| `discussions' mail sends` | Turn on discussions before their emails. |
| `multi-factor authentication but no profile` | Turn on the profile page, where users set up their second factor. |
| `two providers with the ID` | Give each second factor an ID of its own. |
| `social login has no providers` | Name a service, such as Google. |
| `social login offers the provider` … `twice` | Name each service once. |
| `social login and no login page` | Keep the login page, which has the buttons. |
| `can't poll more often` | Set an interval of at least one millisecond. |
| `Activity page lists` | Turn on the activity log before its page. |
| `retention prunes the panel's activity log` | Turn on the activity log before you choose how long to keep it. |
| `global search can't wait` | Choose a delay between 0 and 5 seconds. |
| `global search needs a key binding` | Give at least one shortcut, or turn off the search. |

### Files and languages

| Message | What to do |
|---|---|
| `disk` … `doesn't have` | Add the disk to your application, or choose one it has. |
| `a public disk` | Choose a private disk. If anyone may download the files, call `allow_public_files_disk`. |
| `locale` … `has no messages` | Add the language with `translations`. |
| `translations name messages` | Remove or correct the keys that Halogen doesn't have. |
| `isn't a time zone` | Use a name such as `Asia/Ho_Chi_Minh`. |
| `isn't a BCP 47 language tag` | Use a dash, as in `vi-VN`. |
| `ISO 4217` | Use the three letters of a currency, such as `EUR`. |

### Plugins

| Message | What to do |
|---|---|
| `plugin` … `was built for schema version` | Install the version of the plugin that belongs to your version of Halogen. |
| `plugins` … `share the ID` | Give your own plugin another ID. |
| `only the host may set` | Remove this call from the plugin. Only the application may make it. |
| `doesn't say which schema version` | Set the schema version of the plugin's module. |
| `plugin says its bundle was built` | Build the module again, and give the plugin the same version. |
| `none of the plugin's asset modules` | Name the component in one of the plugin's modules. |
| `config section` … `isn't set` | Derive `laravel::config::Section` for the settings, and register them. |

## Actions

| Message | What to do |
|---|---|
| `runs on a record, and the page has none` | Place it on a record, with `record_actions`, `edit_header_actions` or `view_header_actions`. |
| `runs on no record` | Place it above the list, or use `toolbar_actions` for selected records. |
| `acts as another user` | Turn on `impersonation` on the panel. |
| `can't run the form actions` | Move the action to a form that your team submits. |
| `both bind` | Give one of the two actions another shortcut. |
| `opens the command palette` | Choose another shortcut. The panel uses `mod+k`, `?` and `mod+s` itself. |
| `also presses the focused button` | Add another key to Enter, as in `KeyBinding::primary(Key::Enter)`. |
| `key bindings, which no shortcut runs` | Remove the shortcut. An action on selected records can't have one. |

## Resources

### Names and addresses

| Message | What to do |
|---|---|
| `isn't in kebab case` | Use small letters, digits and single dashes, as in `media-files`. |
| `share the slug` | Give one of the resources another slug. |
| `one of the panel's own paths` | Choose another slug. The panel uses this one, such as `uploads`. |
| `has an empty label` | Give it a text with `label`. |

### Pages that a resource leaves out

| Message | What to do |
|---|---|
| `which opens the page that` … `leaves out` | Remove the action from the list of buttons, or keep the page. |

### Related records

A field or a table that shows records of another model needs a resource for that model. The resource decides which of them a user may see. If one is missing, the message names the place that needs it:

| Message | Where to look |
|---|---|
| `resource's` … `relates to a model that the panel has no resource for` | The form of the resource |
| `page's` … `relates to a model` | The form of a page |
| `relation manager` … `manages records of a model` | A relation manager |
| `action` … `relates its` | The modal of an action |
| `table lists the records of a model` | The table of a page |

`record page` … `relates to a model` asks for the same on a page of one record.

These messages are about saving related records in the same form:

| Message | What to do |
|---|---|
| `creates a record through a form` … `can't save` | Use only fields that the related resource's own form has. |
| `writes its foreign key` … `too` | Keep the fields of the related record, or the field that chooses it. Don't use both. |
| `record in two layouts` | Put all fields of the related record in one place. |
| `one modal of a simple resource` | Give the resource separate Create and Edit pages. |
| `no` … `#[belongs_to]` … `relation` | Use the select on the column that holds the related key. |

### Nested resources

| Message | What to do |
|---|---|
| `one of its parent record's own routes` | Choose another slug. The parent uses this one, such as `create`. |
| `which is nested itself` | Choose a parent that isn't nested itself. |

## Pages and dashboards

| Message | What to do |
|---|---|
| `has no title` | Give the dashboard a `title`. Only the home dashboard has one of its own. |
| `COMPONENT` … `is empty` | Name the component that draws the page. |
| `in Halogen's own` … `namespace` | Choose a name for the component that doesn't start with `Halogen/`. |
| `unique` … `rule needs a table` | Name the table and column to check, with `unique_in`. |
| `record page` … `can't show` | Do the same for a page of one record. |
| `an action's input has no table` | Do the same for a field in a modal. |
| `under the name of its field` … `version` | Rename the field. The page uses this name to notice other people's changes. |
| `has no` … `submit` … `to save` | Add the function that saves the page, or remove the version. |
| `a page serves no option form` | Remove `create_option_form` and `edit_option_form`. A page can't open them. |
| `modal opens no option form` | Do the same for an action of a page, a dashboard or the user menu. |
| `takes the path of one of the record's own routes` | Choose another slug. The record uses this one, such as `actions`. |
| `sub-navigation lists` … `twice` | List each page once. |

| Message | What to do |
|---|---|
| `has an empty title` | Give the page a title. |
| `its related model is unknown` | Name the model of the related records, or list the choices yourself. |
| `a page serves no table to choose from` | Remove `table_select`, and let your team search instead. |
| `relation page` … `is_visible` | Show this manager under the form, since a page of its own can't be hidden for some records. |

### Widgets

| Message | What to do |
|---|---|
| `in both its header and its footer` | Place the widget once. |
| `but a dashboard shows each` | Remove `on`. It is only for the pages of a resource. |
| `but a page shows each` | Remove `on` here too. |
| `leaves out the widget` | Leave out only widgets that the panel adds. |
| `only the home dashboard shows` | Remove `without` from this dashboard, which doesn't have those widgets. |
| `filters can't have` … `unique` | Remove the rule. A filter saves nothing. |

| Message | What to do |
|---|---|
| `filters can't have` … `related model is unknown` | List the choices of the filter yourself. |
| `home dashboard shows each of the panel's widgets` | Remove `on` from a widget of the panel. |
| `share the name` | Give one of the widgets another name, as in `#[widget(name = "stock-overview")]`. |

One mistake has no message. If your panel has no home dashboard, it starts but shows none of the widgets you add with `widget`. Add a [dashboard](../widgets/dashboards.md) with an empty slug to show them.

## Tenants

| Message | What to do |
|---|---|
| `doesn't say whose its records are` | [Say who owns the records](../users/tenancy.md#ownership). Use `without_tenant_scope` only if every store shares them. |
| `panel has no tenants` | Set the tenant model on the panel. |
| `panel's tenants are` | Use the same tenant model on the resource and the panel. |
| `without tenants` | Set the tenant model on the panel before its other tenant options. |
| `form field` … `holds the record's tenant` | Remove the field. Halogen fills it in. |
| `searches the column` … `tenant` | Remove the column from the search. |
| `filters by the column` … `tenant` | Remove the filter. Users see one store at a time. |
| `isn't a` … `#[belongs_to]` … `relation` | Choose a relationship that leads to one owner. |
| `owned through` … `panel has no resource` | Add the resource of the owner to the panel. |
| `across every tenant` | Give the table a column for the store, or [check unique values](../users/tenancy.md#checking-unique-values) yourself. |
| `guest belongs to no tenant` | Turn off guest access. |
| `tenant slug attribute` | Choose a column of the tenant model. |
| `route prefix` … `one path segment` | Remove the slash, as in `stores`. |
| `isn't a host with one` … `label` | Write the domain as `{tenant}.example.com`. |
| `has no path to shape` | Remove the route prefix. With a domain, the store isn't in the path. |
| `tenant menu item has no URL` | Give the item an address. |
| `tenant menu has the action` … `twice` | Add the action once. |
| `no billing provider confirms` | Set `tenant_billing_provider`, which knows who has paid. |
| `billing provider bills` | Use a provider for your tenant model. |
| `billing route slug` … `one path segment` | Remove the slash, as in `billing`. |
| `billing page is at` | Choose another address with `tenant_billing_route_slug`. |

## Forms

| Message | What to do |
|---|---|
| `a create could leave out` | The database needs this column, but the form may not send it. Show the field on Create without a condition that hides or disables it. Then make it `required()` or `required_on(Operation::Create)`, or give it a `default`. For a value your team doesn't enter, use `Hidden::fill_on_create`. If the column may be empty, make it an `Option` or give it `#[default]` in the model. |
| `can't show` … `on the list page` | Write the column directly in `table()`, as in `Product::sku`, and not through a variable. |
| `can't save the form field` | Write the column directly in `form()` too. |
| `Rule::unique` … `can't look up its column's type` | Check this column yourself, with a rule of your own. |
| `filters can't run the` … `after_state_updated` | Remove the hook. A filter doesn't ask the server while the user types. |
| `has the form action` … `twice` | Place the action once. |
| `has an invalid regex` … `unclosed character class` | Close the bracket, as in `.regex("[A-Z]")`. |
| `keeps its files' names in` | Add a `Hidden` field for the column that you gave to `store_file_names_in`. |
| `rules` … `the form has no field for` | Add the field to the form, or remove its rule. |
| `can't show a field named` `version` | Rename the field. The form uses this name to [notice conflicts](../resources/editing-records.md#stale-saves). |
| `is collaborative, whose drafts the panel keeps` | Run `halogen:install --collaboration`, then add `collaboration_drafts` to the panel. |
| `the save button` … `sets nothing` | Give the [save button](../resources/drafts-and-publishing.md) a field with `set`. |
| `the save button` … `which the form has no field for` | Add the field to the form. If your team shouldn't see it, use `Hidden`. |
| `the save button` … `has the name of another` | Rename one of the two buttons. |
| `can't have the save buttons` | Remove them. Only the form of a resource or a relation manager saves a record. |

`read one another in a cycle` means that two fields wait for each other. For example, each is visible only when the other is filled. Remove one of the two [conditions](../forms/conditional-fields.md).

A slider's `set a min_value below its max_value` means that it has no room to move. Remember that it ends at 100 unless you change it.

## Infolists

| Message | What to do |
|---|---|
| `isn't one of` … `record actions` | Add the action to `record_actions` or `view_header_actions` as well. |
| `reads from no disk` | Call `disk` before you check that the files exist. |
| `two sparklines of` | Keep one line for each relationship and date. For another, load the numbers with `SparklineEntry::loaded` under a name of its own. |

## Tables

### Columns, filters and actions

| Message | What to do |
|---|---|
| `filter out twice` | Place the filter once. |
| `isn't among its table's filters` | Add the filter to the table before you arrange it. |
| `filter offers no option` | Give the select filter its options, or load them with `options_with`. |
| `isn't one of its tabs` | Give `default_tab` the name of a tab that exists. |
| `writes through the form's field` | Add a field for this column to the form, since an editable column uses its rules. |
| `no page may hold more` | Choose smaller pages, or raise `max_selectable_records`. |
| `relates several records` | Link or peek through a relationship that leads to one record. |
| `only one nested under a parent record` | Add a resource for that model that isn't nested. For a link, you may also write it yourself. |
| `two columns` … `keep one` | Show each column once. For the same value in another form, use a calculated column with a name of its own. |
| `can't poll more often than once a second` | Choose a longer interval for the list. |
| `can't peek at the related record` … `with an infolist` | Add an infolist to the resource of the related model. |
| `has no entry of` | Choose the entries of `peek_with` from the infolist of the related resource. |
| `chooses no entry` | Choose an entry, or use `peek` to show them all. |
| `chooses entries of` | Choose the entries on the model that the column relates to. |
| `counts no records` | Remove `count_limit`. This table doesn't count its records. |

| Message | What to do |
|---|---|
| `filter keeps every record` | Give the filter a `query_with`, or a `scope` if it's a `QueryFilter` without a form. |
| `sort orders nothing` | Give the named sort an `order_with`. |
| `query_with` … `but the panel's user is` | Accept the panel's user type in your function. |
| `can't filter through` | Write the relationship directly in `table()`, as in `Product::category`. |
| `can't search` … `write its column` | Write the column directly in `table()`, as in `Product::sku`. |
| `searches a search engine that it doesn't name` | Call `search_engine(Product::search)` instead of choosing the mode. |
| `column runs` … `on a click` | Add the action to `record_actions` as well. |
| `share one URL` … `differs` | Give the Delete button of the row and of each page [the same function](../resources/lifecycle-hooks.md#changing-one-action). The Edit page has one by default. |
| `offers` … `in its empty state` | Add the action to `index_header_actions` as well. |
| `polling_toggle()` … `toggles nothing` | Call `poll` as well. |
| `pages by no cursor` | Remove `without_pagination`. |
| `can't load its records after its page and scroll infinitely` | Keep one of the two. |
| `lists the trash` | Turn on `soft_deletes`, or remove the filter. |

### Searching and cursor pagination

Cursor pagination and infinite scroll have [rules of their own](../tables/sorting-and-pagination.md#keep-a-cursor-stable) for sorting and grouping:

| Message | What to do |
|---|---|
| `by relevance` | Use numbered pages, since a full-text search sorts by the best match. |
| `can't sort by a column that holds NULL` | Sort by a column that is never empty. |
| `can't sort through a closure` | Use numbered pages with an order of your own. |
| `can't sort by a total of related records` | Use numbered pages, or don't make the count or the sum sortable. |
| `can't group by` … `holds NULL` | Group by a column that is never empty. |
| `groups by their labels` | Remove the labels of the group. |
| `search vector in a full-text search alone` | Choose `SearchMode::FullText`, or remove the search vector. |
| `search_with` … `leaves its search mode unused` | Keep your own search or the mode. |

### Searching in the browser

A table that [searches and sorts in the browser](../tables/custom-data.md#client-side) can't use everything:

| Message | What to do |
|---|---|
| `sorts a column by its own values` | Sort by the value that the column shows. |
| `to the browser at once, at most 1000` | Lower the limit to 1,000 records. |
| `can't group its records in the browser` | Remove the groups. |
| `can't search through its` … `in the browser` | Remove your own search function. |
| `searches the values that its columns show` | Show the column that you want to search. |
| `searches in the browser` … `search mode unused` | Remove the search mode. |

### Rows from another source

A table with [data of its own](../tables/custom-data.md) may offer only what the source can do:

| Message | What to do |
|---|---|
| `sorts by` … `doesn't sort by` | Sort by this column in the source, or don't offer it. |
| `doesn't sort by the row's key` | Let the source sort by the key, so that no row appears on two pages. |
| `sorts, but not by the row's key` | Use the key as the last order, even on a single page. |
| `searches, which its source` | Search in the source, or remove the search box. |
| `doesn't apply` | Apply the filter in the source, or remove it. |
| `source table has no endpoint` | Don't let rows expand. |
| `tabs, which narrow a model's query` | Use a filter in place of the tabs. |
| `groups, which order a model's query` | Remove the groups. |
| `which writes the positions through a model's query` | Don't let your team reorder the rows. |

`cursor pagination, which reads a model's query after a cursor` means that this table needs numbered pages.

## Imports

| Message | What to do |
|---|---|
| `import has no columns` | Add the columns with `columns`. |
| `import writes` … `no field for it` | Add a field for the column to the form, since a row is saved through it. |
| `import has two` | Keep one column of each name. |
| `has a fallback` | Remove the fallback. Only a related record can have one. |
| `import only updates records` | Say how to find the record, with `resolve_record`. |
| `which it doesn't import` | Import the column that finds the record. |
| `dialog doesn't collect` | Ask for the value first, with `options`. |

