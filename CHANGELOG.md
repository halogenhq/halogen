# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.10.1] - 2027-01-01

### Security

- **Laravel PHP:** For Excel files, install OpenSpout 5.21, which reads a [crafted number format](https://github.com/openspout/openspout/security/advisories/GHSA-2fvc-2hc6-3v92) without taking minutes.

### Fixed

- In PHP, saving a form no longer sets the time of a date and time column to midnight when a picker shows its date alone.
- A chart that spans the end of a leap year loads in every time zone in Go. Halogen needs Go 1.27.5, which corrects its time zones.
- A page without an infolist shows the same day as the form for a picker without its time, in every time zone.
- A number cell of a table reads what is typed in the page's language, and the server refuses text that isn't a number, which emptied the cell before.
- The panel doesn't send a new record again by itself after the server's answer was lost, and says to check whether it was saved.
- A save waits for a live field whose request failed, instead of storing the values that its answer would have changed.
- An import goes on when the database refuses a row or a hook fails, and gives that row back in the file of failed rows.
- The file of an import's failed rows goes back in as it is: a value such as `=1+1` comes back without its protecting quote, and a private column and the old reasons are left out.
- An import fails a row that several records match, by the column that finds its record or by the title of a related one, instead of taking the first.
- In PHP, a key and value field saves pairs that hold a number, a boolean or null, which it refused, and shows pairs that hold a list or an object without letting anyone change them.
- Two quick changes of a list both count, such as a filter and a search, where the second one dropped the first on a slow connection.
- A key and value field says on a row that its key is missing or repeats another one's, since that row isn't saved.
- A file goes to the item that it was chosen for when the items of a repeater move or go while it uploads, and a wizard's step shows its uploads again when the user returns to it.
- The panel starts behind Cloudflare's Rocket Loader ([#1546](https://github.com/halogenhq/halogen/issues/1546)).
- A record on a card in a chat shows the same day as its form for a picker without its time, in every time zone.

[0.10.1]: https://github.com/halogenhq/halogen/compare/v0.10.0...v0.10.1

## [0.10.0] - 2026-12-31

Upgrade to 0.10 in [Rust](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade/0-10), [Go](https://halogenhq.dev/go/docs/0.x/prologue/upgrade/0-10) and [PHP](https://halogenhq.dev/php/docs/0.x/prologue/upgrade/0-10). It runs on Laravel 0.7 in Rust and Go, as 0.9 does, and on Laravel 13.49 or later in PHP.

### Files from the HTTP API

A script downloads a file that a record holds from the [HTTP API](https://halogenhq.dev/rust/docs/0.x/ai-and-api/http-api#downloading-files), as in `GET /products/linen-shirt/files/manual`, on a private disk too. The token, the policy and the fields that its user sees decide, as they do when it reads the record. The OpenAPI document names the fields of each resource.

### Security

- **Laravel PHP:** Excel files need OpenSpout 5.20.2 or later. Older versions run out of memory on a [crafted workbook](https://github.com/openspout/openspout/security/advisories/GHSA-pq3h-25qj-3r5g).
- **Laravel Go:** Halogen requires version 1.48.0 of the OpenTelemetry trace exporters, which Laravel brings. It fixes [GHSA-49pp-h3pg-v763](https://github.com/advisories/GHSA-49pp-h3pg-v763), [GHSA-fjhj-hvgg-j937](https://github.com/advisories/GHSA-fjhj-hvgg-j937) and [GHSA-g3pw-h497-xqr9](https://github.com/advisories/GHSA-g3pw-h497-xqr9).

### Added

- 31 icons of Lucide 1.96.0, such as `duck`, `tag-cog` and `user-clock`.

### Changed

- The first run of a schema snapshot writes the file and passes. It fails where `CI` is set, so commit the file.
- `make:halogen-resource` writes a smoke test and no snapshot test.
- `halogen:doctor` asks for the index of a relationship's key once the table is large, as it does for a sort.
- A table with `reorderable` or `tree` needs no `default_sort` and no `without_pagination`. It lists its records by the column of the order, on one page.
- A default page size joins the sizes that a table offers, and so does the size of a table widget.
- A table may promote any number of filters, and the panel takes the first four suggestions of the assistant.
- An option that has nothing to act on, such as `polling_toggle` without `poll` or the icons of options without cards, keeps no panel from starting.
- **Laravel PHP:** The test helpers open a page without `opis/json-schema`. Install it to check the props of your own components against their schemas.
- **Laravel PHP:** `halogen:doctor` says what PHPStan lacks only in an application with a `phpstan.neon`, and `--strict` doesn't count it.
- **Laravel Rust and Laravel PHP:** The panel's check at boot refuses a list that sorts or groups by a column of a related model of another database, and a global search in one. It names the column.
- **Laravel Rust:** The API refuses a write with a field that the resource doesn't take, with `422` and the field's name.
- **Laravel Go:** An item that isn't a key fails under the select's own name, as `tags`, instead of `tags.0`.
- **Laravel Rust:** The commands write the tests of a panel as one program, `tests/admin/`, instead of a program for each file, which keeps `target/` smaller. [Existing tests](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade/0-10#tests-of-one-panel-in-one-program) work as they are.
- In every language, a panel refuses to start when a table or the global search looks in a JSON column of a related record that its translation driver doesn't translate. Rust refused a searchable column alone, and PHP a column that the table shows.
- **Laravel PHP:** Halogen runs on Laravel 13.49 or a later 13 release, which closes two ways around the validation of a file ([#62714](https://github.com/laravel/framework/pull/62714), [#63011](https://github.com/laravel/framework/pull/63011)).
- A private file of a related record shows to a user whom that record's own policy lets view it, in an infolist, a repeater and a layout.
- The HTTP API gives the address of a file in place of its path: the public URL, or for a private file an address of the API that takes the same token. In PHP, a private file was left out. An update takes the addresses back in a list of items. [Upgrade guide](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade/0-10#reading-files-by-their-address)
- A panel refuses to start when a text entry shows a related record's HTML with a private disk for its images. Show a column of the record itself.
- A panel refuses to start when an entry shows Markdown or HTML in a list's item, a related record's layout, an action's modal, a filter's form or a dashboard's filters. Move the entry out, or show its text.

### Removed

- The count of access tokens without a panel in `halogen:doctor`, and `AccessTokenStore::count_without_panel` in Rust. A panel still refuses such a token.
- Public Rust functions that nothing used: `Export::is_always_queued`, `Field::rules_on`, `ErasedRecord::reborrow`, `TableQuery::parse_in` and `KeyBinding::is_single_key`.
- **Laravel PHP:** `FakeAssistant::assertLimited`, which compared the most tokens that a step may write.

### Fixed

- A badge of the sidebar, of an action, of a relation manager or of a list's tabs whose query fails is left out and its error reported. The page and the other badges still load.
- A proposal of the assistant shows an amount of money, a date and a time as the form does, instead of the stored value. So does the name of a repeater's item, in the form and in the history.
- A toast of a refusal that gives no reason says "No access" in the user's language.
- A relationship's filter with its own query keeps no record for a key that it doesn't offer.
- A read-only list refuses an export, an import and a run of its actions with `403`.
- The options of a select that no page lets the user change are refused with `403`.
- **Laravel Rust and Laravel Go:** A refused save of the form that a select opens goes back to the page with a toast, instead of the error page.
- **Laravel PHP:** Detach and Dissociate go back to the page with a toast when the record is gone.
- **Laravel Go:** Associate and Dissociate go back to the page with a toast when the user may not change the field that links the records.
- **Laravel Rust and Laravel Go:** `describe-resources` names a field once, even if the form declares it for each page.
- **Laravel PHP:** A date filter of a dashboard and a date on a custom page hold their day, such as `2026-10-01`, instead of a moment in UTC.
- **Laravel PHP:** A read-only list names no action for its empty state.
- The assistant's **New conversation** button stays in the keyboard's reach while an answer comes.
- The Undo of an action that the assistant ran always goes once its time has passed.
- **Laravel Rust:** The options that a live field sets on a select show their icons.
- In Svelte, a discussion that opens beside the page keeps the focus in its message box.
- A record whose title is a translated column is named in the language that the page shows, or in the fallback. An edit form named it "[object Object]", and a select that picks it showed the stored JSON or its key. Selects, groups by a related record and the global search sort and search such a title as a list does with a translated column.
- **Laravel PHP:** An edit form names its record by the values that it sends.
- A record page whose form leaves out the title names the record by its key. Its heading was empty.
- The name beside a colleague's cursor in the rich editor is readable in dark mode, whatever its color.
- A column or an entry that shows a translated column of a related record shows the language of the page or the fallback, in place of the stored JSON, and the list sorts and searches by that text. A partition by such a column in PHP names its groups the same way.
- A record's activity stays in place while the dialog that restores earlier values loads. In React, the first press on Restore hid the whole list for a moment.
- A column over several related records leaves out those without a value, as an entry does, in place of a blank among the others.
- In Rust, a text field that gets a number says that it must be a string, as in Go and PHP, rather than that it is invalid.
- A list or an infolist whose translated columns all belong to related records has the language switcher, an export writes those columns in the language of the list, and a list of related texts leaves out the records without one. In Rust, the boot refuses a cursor-paginated table that sorts by a translated column, and a search of a related JSON column that the driver doesn't translate.
- **Laravel PHP:** The API's document names a list's `locale` parameter once. A list with a translated column had it twice, which OpenAPI doesn't allow.
- The focus ring shows whole on the last item of a scrolled sidebar and on a map's credit.
- The sidebar marks the dashboard's item at an address that ends with a slash.
- The searches of a checkbox list, of an icon picker and of the tenants' menu don't show the browser's own clear button.
- A repeater's table with an extra item action fits its form on a desktop.
- The account page stops asking for a second factor once one is on.
- The button that shows an activity's changes is named by the record rather than its raw ID.
- A screen reader hears what the JSON of an assistant's step is, in place of a label that ARIA doesn't allow.
- A page that Safari opens while the dashboard still loads stays, in place of giving way to the dashboard.
- The HTTP API and the MCP server read a record whose infolist shows a private file in a PHP panel `withoutUi()`.
- **Laravel PHP:** An update that sent a list back as the HTTP API, MCP or the assistant read it deleted the private files within its items. Related records keep their files, a JSON list that would lose one answers with a `422`, and `[]` removes a file.
- A record's card in an AI client shows the HTML of an entry as its page does, for a resource that keeps fields from AI too.
- A text entry renders its Markdown or HTML after it loads and translates the text, and a text entry or column of several related records renders the text of each.
- An infolist that shows a column twice shows it as the entry with Markdown or HTML renders it.
- A cell with Markdown or HTML waits for the server when an action shows its change right away.
- An entry with Markdown or HTML shows the text as it is in a list's item, an action's modal, a custom block's form and a filter's form, which hold their own values.
- A field keeps its stored text on a form that also shows it as an entry with Markdown or HTML, and the entry shows the text.

[0.10.0]: https://github.com/halogenhq/halogen/compare/v0.9.0...v0.10.0

## [0.9.1] - 2026-12-31

### Security

- **Laravel Go:** Halogen requires version 1.48.0 of the OpenTelemetry trace exporters, which Laravel brings. It fixes [GHSA-49pp-h3pg-v763](https://github.com/advisories/GHSA-49pp-h3pg-v763), [GHSA-fjhj-hvgg-j937](https://github.com/advisories/GHSA-fjhj-hvgg-j937) and [GHSA-g3pw-h497-xqr9](https://github.com/advisories/GHSA-g3pw-h497-xqr9).

### Fixed

- In PHP, an update that sent a list back as the HTTP API, MCP or the assistant read it deleted the private files within its items. Related records keep their files, a JSON list that would lose one answers with a `422`, and `[]` removes a file.
- A record's card in an AI client shows the HTML of an entry as its page does, for a resource that keeps fields from AI too.
- A text entry renders its Markdown or HTML after it loads and translates the text, and a text entry or column of several related records renders the text of each.
- An infolist that shows a column twice shows it as the entry with Markdown or HTML renders it.
- A cell with Markdown or HTML waits for the server when an action shows its change right away.
- An entry with Markdown or HTML shows the text as it is in a list's item, an action's modal, a custom block's form and a filter's form, which hold their own values.
- A field keeps its stored text on a form that also shows it as an entry with Markdown or HTML, and the entry shows the text.

[0.9.1]: https://github.com/halogenhq/halogen/compare/v0.9.0...v0.9.1

## [0.9.0] - 2026-12-29

Upgrade to 0.9 in [Rust](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade/0-9), [Go](https://halogenhq.dev/go/docs/0.x/prologue/upgrade/0-9) and [PHP](https://halogenhq.dev/php/docs/0.x/prologue/upgrade/0-9). It runs on Laravel 0.7 in Rust and Go, and on Laravel 13.47 or later in PHP, as 0.8 does.

### A page for your feature flags

The Feature flags plugin lists every flag that your code defines, with whom it is on and off for. Turn one on or off for a person, for a team or for the whole application, change all its stored values at once, or forget them. It works on Pennant in PHP, and on the framework's own flags in Rust and Go. See [Feature flags](https://halogenhq.dev/plugins/feature-flags).

### Places on a map

The Maps plugin puts a place on a map in a form, on a record's page, in a list and in a filter. A click or the keyboard fills two number inputs, which work without the map too. The maps come from OpenStreetMap unless you name another tile server. See [Maps](https://halogenhq.dev/plugins/maps).

### Security

- **Tenancy:** A list that tenants share shows the related records of the current tenant. In Rust and Go it showed those of every tenant ([GHSA-496x-c8v9-pg96](https://github.com/halogenhq/halogen/security/advisories/GHSA-496x-c8v9-pg96)).
- **Actions:** A current password field in an action's modal is checked in Rust and Go, as on a page and in a record's form. A queued action and a download's link keep no current password from the modal. A panel whose export or import asks for one in its options doesn't start. After the upgrade, delete the failed jobs of actions with such a field ([GHSA-rrmr-fjhx-c9jq](https://github.com/halogenhq/halogen/security/advisories/GHSA-rrmr-fjhx-c9jq)).
- **Actions:** A copy of a record leaves out the passwords in its items in Rust and Go ([GHSA-2crc-4m65-88x9](https://github.com/halogenhq/halogen/security/advisories/GHSA-2crc-4m65-88x9)).

### Added

- A date filter and a query builder's date rule keep a range such as **Last 7 days** by its name, `filter[created_at]=last_7_days`, so a link, a saved view and the filter's `default` move with today in the user's time zone. The HTTP API and AI take the same 15 names.
- A stat can offer the quarter to date.
- A list names the filters of its link that it couldn't read, such as a rule on a column that no longer exists, in place of leaving them out in silence.
- **Accounts:** `without_password_login` leaves the password form out of the login page, which then takes a social login or a passkey alone.
- **Docs:** A page on company login shows how to log in with Okta, Microsoft Entra ID, Keycloak or Google Workspace, and give each group its role.
- **Themes:** The CSS hook `data-halogen-auth-page` puts a picture behind the login page and the other pages for guests.
- **PHP:** `SocialAccount::$raw` holds everything that a social login sent, such as the groups of the user.
- **Rust:** `in_tenant` runs code inside a tenant from a command or a scheduled task.
- **PHP:** The test kit runs the actions of pages, footers and forms, reads their modals, and stands in for a second factor, a confirmed password and an impersonation.
- A list sorts by a sum, an average, or the smallest or largest value of its related records, once the column is `sortable`. A record with nothing to total comes last, except in a sum, which is 0.
- A resource can put the closest records first in the command palette, using `rank_global_search_results`, `RankGlobalSearchResults` or `rankResults`: one that has exactly what the user typed, then one that starts with it, then the rest.
- A form may have buttons beside its own save that set some of its fields, such as **Publish**: `save_buttons` in Rust, `SaveButtons` in Go and `saveButtons` in PHP.
- The function of a live field may change the items of a repeater: `items_mut` in Rust, `Items` in Go and `eachItem` or `eachItemIn` in PHP.
- A group of the command palette with more matches than it shows ends with a link to all of them in the list, when the list searches the same columns.
- The rich editor lets your team write the alternative text of an image.
- The command palette finds the saved views of every list, the user's own and those that the team shares.
- **Rust:** `require_password_confirmation` asks the user to confirm that it's them before the code that follows.
- **Accounts:** A profile lists the devices that the user is logged in on, and a button logs out every device but the one they are on. `without_devices` leaves the section out.
- A page prints without the sidebar, the top bar and the buttons, a dark panel prints light, and a list prints every column whole. Compile your own stylesheet again to get it.
- **Actions:** A copy of a record can take the items of its repeaters: name them in `copied_items` in Rust, `CopiedItems` in Go or `copiedItems` in PHP. If the user may not create them, the message after the copy says what stayed behind.
- **Tree:** A table shows each record under its parent, using `tree`, and your team drags a record into order, to another level or under another parent, with a mouse, a finger or the keyboard. `max_depth` limits the levels.
- **Rust:** `halogen::user` returns the user of the panel's request where a function receives none, such as a select's search, and `scoped_query` on the panel starts a query from the records of a model that a user reaches.
- An action on a selection, and an action in the header of a list, a page or a dashboard, may answer with a file, as an action on a record does. `downloads` turns it on.
- A download may answer with a toast in place of its file, such as when there is nothing to put in it.
- **Accounts:** `idle_timeout` logs out a user who does nothing for the time that you choose, and warns them a minute before. Work in any tab keeps the login, and a poll does not.
- The Media library plugin's field may offer the files of every record: `existing_media` in Rust, `ExistingMedia` in Go and `existingMedia` in PHP. Whoever may open the Media page chooses among them, and a save copies the file to the record.
- **Rust and Go:** A custom field's props may come with each request, such as what the user may do in it: `props_with` in Rust and `PropsFunc` in Go.
- **Rust and PHP:** An option that a related value finds on the server may have an image, and a line of text under its label. In PHP, `CurrentPanel::allows` asks the policy of a model as the panel does.
- Each user may arrange a dashboard: move, widen, remove and add its widgets, by mouse, touch or keyboard. Turn it on with `dashboard_layouts` in Rust, `DashboardLayouts` in Go and `dashboardLayouts` in PHP, after `halogen:install --dashboard-layouts`.
- **Rust and Go:** A custom column or entry shows what a function returns for a record, using `CustomColumn::computed` and `CustomEntry::computed`, or `table.NewComputedCustomColumn` and `entries.NewComputedCustomEntry`. PHP has both.
- **Go:** `PropsFunc` on a custom layout, column, entry or filter computes the data of its component for each request, as on a custom field.
- **Rust:** `halogen::plugin_now` returns the plugin of the open panel where the code can't wait, such as the data of a component as it serializes.
- **MCP:** an AI client that supports MCP Apps shows a panel's table, figures or record as a card in the chat, by the tool `show-screen`. A setter of the panel's MCP server turns it off.
- **Discussions:** Users ask the assistant in a record's discussion, by mentioning it or with the button in the composer. It reads the discussion and the fields that you name with `discussionFields` in PHP, `DiscussionFields` in Go and `discussion_fields` in Rust, and everyone who can open the record sees its answer. Rust and Go panels with discussions need [three columns](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade/0-9#adding-the-answers-to-the-discussions).
- A tags input may keep its tags in a table of their own and search them as the user types: `TagsInput::related` in Rust and PHP, and `form.NewRelatedTagsInput` in Go.
- A tags input may take only the tags that it suggests: `without_new_tags` in Rust, `WithoutNewTags` in Go and `withoutNewTags` in PHP. `new_tags_for`, `NewTagsFor` and `newTagsFor` let those with an ability add others. The input says so while the user types, and the server checks each tag.
- An image column and an image entry show images that live outside the record, such as the files of the Media library plugin, with `ImageColumn::related`, `NewRelatedImageColumn` and `ImageColumn::loaded`. See the [image column](https://halogenhq.dev/rust/docs/0.x/tables/image-column#related).
- A record's history tells what someone attached or detached in a relation manager, by the related records' titles.
- **Tables:** While a table or a tree is being reordered, the menu of each row moves it without a drag.
- **Laravel Rust:** `make:halogen-relation-manager` takes `--panel` for a panel beside the admin panel.
- **Doctor:** `halogen:doctor` reports `APP_DEBUG`, a cache that keeps nothing and, in Rust and Go, a mailer that sends nothing and an `APP_URL` without `https`. In Go, it also reports another minor of Laravel than Halogen runs on.
- **Laravel PHP:** The panel's test and `halogen:doctor` name a foreign key that points at another table than the panel's users.
- In PHP, `make:halogen-resource` takes `--record-title-attribute`, `--view`, `--simple` and `--all`, and writes the relation managers and a test.
- In PHP, `make:halogen-relation-manager` adds the manager to the resource of its owner.
- **Docs:** A page on enums shows how to give each value a label, a color, an icon and a description, and lists the fields, columns and charts that read them.
- `npm run types:halogen` writes the TypeScript of your components' props from their JSON Schema. `make:halogen-component` and `make:halogen-page` add the script.
- `make:halogen-theme` adds the scripts `build:halogen-theme` and `watch:halogen-theme` to `package.json`.
- **Rust:** `RecordUpdated::fixture()`, on every event of the panel, builds the event that the test of a listener needs.
- **Money:** a money input edits an amount that its column keeps in cents with `minor_units`. The browser converts it by the digits that ISO 4217 gives the currency, so rules, hooks, the API and MCP tools keep the whole number, and a message says a limit as the amount.
- Each group of a checkbox list has a "Select all" of its own, where the list has one.
- **Rust:** A test creates a record in a relation manager from any JSON with `store_raw`, as it updates one with `update_raw`.
- **Panels:** the error page and the toast of a failed save show the ID that the server's log has of the request, for a status from `500` on. In PHP, the panel gives each request the ID, keeps an `X-Request-Id` that arrives and logs it as `request_id`.
- **Charts:** `url_with` on a `Trend` or a `Partition`, and `urls` on a `Dataset`, link each value in "Show the data" to the list of the records behind it, for those who may open that list.
- **Table widgets:** "Open the list" leads to the resource's list with the tab, the search, the sort and the filters that the widget shows.
- **PHP:** `UserRecords` lists, reads, creates, updates and deletes the records of a resource as one user, and runs its actions, in a command, a job or a webhook.
- **Coding agents:** each package holds the docs of its version as Markdown files in `docs`, with a `README.md` that lists the pages. The skill points an agent at them, and `halogen:mcp` searches the same files.
- **Installer:** it ends with the command that installs the skill for a coding agent, in an application that keeps other skills in `.agents/skills`.
- **Forms:** An item of a repeater or a builder reads the form around it in its conditions and in the options of its selects, with `outer_field` in Rust, `outerField` in PHP and a pointer of that form in Go.
- **PHP:** `halogen:lang es` adds Halogen's messages to `lang/es.json` for you to translate, as the command does in Rust and Go.
- **PHP:** `withoutIcons()` leaves the icons of an enum out of one badge, board, select, card or toggle button that reads it with `enum()`.
- **Relationship select:** `create_option_form` and `edit_option_form` also work in an item of a repeater or a builder, in the form of a relation manager, and in the modals of the actions of a resource and of its relation managers. The select that opened the window chooses the record.
- **Forms:** A form with translatable fields shows two content languages side by side, so that a translator reads one while they write the other. The button is beside the **Content language** switcher.
- `runPalette` and `runPages` of `@halogenhq/conformance` check a renderer's command palette and what its pages have around their content. `scenePage` also gives the page's `component`.
- `runAccounts` of `@halogenhq/conformance` checks how a renderer's users log in, confirm who they are, let a client in and keep their account. A scene with a `component` draws any page of the panel.
- **PHP:** `php artisan about` shows the version of Halogen, the panels with their renderer, and whether they are cached.
- `runList` and `runTable` of `@halogenhq/conformance` also check a list without records, the last query that the browser remembers, the summaries of a group and the images on a card.
- **Testing:** An HTTP case gives the `url` and the `query` of a redirect apart, keeps a parameter of the query with `$capture`, and sends it in a later step's `form`.

### Changed

- A stat's month and year to date start at midnight in the user's time zone, as the days of a list do, so their figures can change.
- **This month** and **This year** in a date filter cover the whole month and year.
- In Rust, `Within::from` and `Within::to`, which an `Aggregates` of your own reads, are a `Moment` that says how the column holds its dates.
- **Go:** A social login that the application registers gets the callback URL of its panel, if its keys are in `<NAME>_CLIENT_ID` and `<NAME>_CLIENT_SECRET`.
- **Accounts:** An error page shows the brand of the panel to a guest too.
- In PHP, the `afterStateUpdated` function of a field inside an item of a repeater or a builder has the fields of that item alone.
- **Accounts:** `request_email_change` in Rust and `accounts.RequestEmailChange` in Go ask for the current password or a recent confirmation themselves.
- In Rust and Go, a deleted record's files, the uploads that a save took and the stale files of `halogen:prune` go in one request for each 1,000 files of an S3 disk.
- **Actions:** A copy of a record in Rust and Go brings the records that a field chooses among many, such as tags, as it does in PHP. To leave them out, name the relationship in the excluded attributes.
- **AI and API:** A panel in Rust and Go refuses to start if a resource opens the action that copies a record to AI or the HTTP API, as in PHP. Open `create` instead.
- A pending download's input is encrypted in the cache.
- **Rust:** `search` and `labels` of `RelatedValue` return `RelatedOption`s. See the [upgrade guide](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade/0-9#returning-the-options-that-your-value-finds).
- **Discussions:** The message that a user posts scrolls into view.
- **Panel:** A Tailwind class that you put on a button, a toggle, a tab, a list of options or an input group wins over the panel's own focus, color and height.
- The Tags plugin's field is a tags input. Its value is the list of the tags' names, and `new_tags_for`, `NewTagsFor` and `newTagsFor` on the field take the place of `creates_tags_for`, `CreatesTagsFor` and `createsTagsFor`. See the [upgrade guide](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade/0-9#updating-your-tags-fields).
- A form's buttons stand under the form without a card, and while the form runs past the window they hold to its end in one plain bar, with the form's status beside them.
- A background run, such as a bulk action, an import, an export or a backup, has one toast that shows its progress and then how it went, in place of a bar that pushed the page down. The bell's panel lists the runs that are still going, each with its Cancel.
- The `queuedRuns` prop gives a run that ended its `notification`, which replaces `isFinished` and `retryUrl`, and leaves `progress` out where nothing measures it.
- The Backups page gives the sizes in the same units, and says in plainer words how old the last backup is and what **Back up now** does.
- The Media library plugin shows a record's files with the panel's image column and image entry, in place of `MediaThumbnails`. See the [upgrade guide](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade/0-9#showing-the-images-of-your-media).
- An image column over a list of images shows a dash for an empty list, as any other column does.
- **Media library:** a save takes at most 500 existing files in one field.
- **Media library:** cropping an image opens a dialog, as the image editor of a file upload does, in place of a panel under the files.
- In PHP, a write of the items of a relationship asks the policy to `create` them once, and not for each item.
- In PHP, a page reads no batch for a queued run that ended.
- In PHP, a sort by an average, a maximum or a minimum computes it once on PostgreSQL and SQLite.
- A move in a list writes the positions in one statement, and the activity log has one entry, for the record that moved. See the [upgrade guide](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade/0-9#checking-the-history-of-a-reorder).
- In Go, a page reads the queued runs of its user without a lock.
- **Media library:** the upload field looks like the panel's own file upload, with the files above the upload area, and says how many files the collection takes.
- **Forms:** Repeaters, builders and the files, tags and pairs that reorder show buttons that move an item, beside its handle. `reorderable_with_buttons` is gone, and `without_reordering_buttons` leaves them out.
- **Panels:** The error of a field, a filter, a column or a relation manager whose model has no resource in the panel names the model and the command that writes the resource.
- **Rust and PHP:** `create_record` and `save_record`, PHP's `createRecord` and `saveRecord`, receive the form's extra input, and so do the functions of a button's `create_with` and `save_with`, PHP's `createUsing` and `saveUsing`. Add the argument to yours.
- **Laravel PHP:** A job of an export ends before the `retry_after` of its connection, and the panel refuses an exporter whose `timeout()` is longer.
- **Laravel Rust:** `QueuedActions` and `ExportJobs` name the last job of a run as `Finish`, which `queued_run_finish` and `queued_export_finish` return to a test.
- **Rust:** `default_with` takes an async function that returns a `Result`, so a default may ask the database.
- **Rust:** `PanelColumn::toggled_hidden_by_default` is `toggleable_hidden_by_default`, as on every column.
- **PHP:** `Stat::thresholds([50 => Color::Warning])` takes the place of `threshold(50, Color::Warning)`.
- **Accounts:** While `APP_DEBUG` is on, the login page says when the password is right and the panel's access rule refuses the user.
- **Readiness route:** It answers every probe. A server checks at most every ten seconds, and answers `503` when the database is down.
- **Laravel PHP:** On Anthropic, the assistant caches the conversation, so a long one costs less. It needs `laravel/ai` 1.7.
- **Breaking:** In Go, `make:halogen-resource`, `make:halogen-relation-manager` and `make:halogen-exporter` always read the model and its table, and refuse `--generate`.
- **Breaking:** In PHP, `make:halogen-exporter` exports the columns of the list and refuses `--generate`, as in Rust and Go.
- The commands that create a component, a page or a stylesheet add its build to the application's `npm run build`. A deployment needs no second command.
- The days, weeks, months and years of a trend and a sparkline start at midnight in the user's time zone, as a stat's month does. A chart per month and a stat beside it count the same records.
- **Rust:** `TrendValue::start` is a `ZonedDateTime`, and `Aggregates::trend` takes `Buckets`.
- **Rust:** The structs and enums that an application reads are `#[non_exhaustive]`, so a release may add to them. Those that it builds, such as `NewActivity`, `SourcePage` and `ListQuery`, have a constructor and setters. See the [upgrade guide](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade/0-9#building-halogens-types).
- **Rust, Go:** A release adds no required method to a store that an application may write, such as `ActivityLogStore`. It has a default in Rust and is an interface of its own in Go.
- **Rust:** The traits of `halogen::testing` are implemented for the types of Laravel alone.
- The search of a checkbox list reads the descriptions and the headings too, and ignores accents.
- The Permissions plugin names what an ability is about where its heading doesn't, as "Create posts", and writes its headings in sentence case.
- **JavaScript packages:** `readNumber` and `numberInputText` of `@halogenhq/core/number-input` take the field in place of its currency, and follow its mask.
- **HTTP API, MCP and assistant:** In Rust and Go, an image or a file on a private disk reads as the path that its column holds, in a list and in a record. The panel's own pages keep their links.
- **Saved screens:** A screen's table lies on a card with its heading, and **Open the list** stands at the end of the heading. The parts stand as close as the widgets of a dashboard.
- The exports of `@halogenhq/core` that only a renderer runs are marked `@internal` and may change in any release. The page [JavaScript Packages](https://halogenhq.dev/docs/0.x/shared/javascript-packages#internal) lists what a component or a plugin may rely on.
- The first visit to a dashboard, a list or a saved screen shows the title of the page before the panel's script runs. On a slow phone that is more than 1.5 seconds sooner.
- **Coding agents:** `search-docs` puts the pages for authors of renderers and the upgrade guides below the other pages that answer the same words. It also finds a name such as `WebSocket` or `TextInput` by its lowercase spelling.
- **Files:** The links to private files end on a multiple of five minutes, 30 to 35 minutes ahead. A list that sorts, filters or polls keeps its images in place of loading them again. In Rust and Go this holds for a local disk, since a bucket's link carries the time it was signed.
- **PHP:** `submit()` and `redirectUrl()` of a `FormPage`, and `mount()`, `heading()` and `submit()` of a record page, name your own data class and model, and `submit()` may return nothing. The panel checks them as it starts.
- **PHP:** A test that runs an action by its class, on a resource, a relation manager or a page that doesn't place it, says where to add it. It failed with a bare `404`.
- **Rust:** A setter that takes an exact length of time, such as `poll`, `search_debounce` or `timeout`, takes `impl Into<ExactDuration>`. Spans and `Duration`s pass as before.

### Removed

- The `halogen-chip` class, and `halogen-input` on a group. See the [upgrade guide](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade/0-9#replacing-the-chips-of-your-elements).
- 55 exports of `@halogenhq/core` that no renderer used, such as `requestStream` and `withRecordPatch`. The [upgrade guide](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade/0-9#checking-your-imports-from-core) lists them.
- The `resourceLabel` of an entry of the activity log. No renderer read it, and the Activity page keeps it in `record_kind`.

### Fixed

- **Go:** A resource without split search terms finds its records in the command palette of a panel that searches for the whole phrase.
- In a modal with **Create and add another**, the Enter key presses **Create**.
- A long heading that may wrap takes several lines in a column that the user can sort by too.
- **Accounts:** A user without a password can change their email address: the profile leaves out the current password and asks them to confirm that it's them.
- In Go, `halogen:prune` deletes the other stale files when one can't be deleted, and counts those that it deleted.
- In Laravel PHP, the test kit finds the actions inside a group.
- **Accounts:** A save that needs a confirmation opens the confirm page in Rust and Go, in place of a toast.
- The Health plugin shows how each past run ended by its name and in its color in PHP.
- **Actions:** An action that asks for confirmation shows why the server refused it. The dialog stayed open and said nothing when a copy failed validation, such as one with a code that another record has.
- A password change in one panel leaves the users of a panel with another user type logged in.
- A password reset by email in one panel leaves the users of a panel with another user type logged in.
- In Rust, an action that downloads in a relation manager gave no file. The panel refuses to start with one.
- In Go and PHP, an action that downloads works in the footer of another action's modal.
- In PHP, the toast of an action on a selection gives its reasons in the order of the selection.
- **Rust and Go:** The windows of `table_select` (`TableSelect` in Go) and of the Attach action show the columns that load their values for a page of records at once, such as the thumbnails of the Media library plugin.
- **Go and PHP:** A client-side table opened by a link with a search holds every record, so clearing the search shows the others.
- **Rust:** The API, an AI client, a screen and a table inside another page get the records that they search a client-side table for.
- The bar under the selected tab of a list and of the Markdown editor lies on the line below it.
- A list of cards aligns its total and **Show details** with the cards' edges and text, and a card beside a taller one keeps its content at the top.
- **Rust:** A component of your own or of a plugin whose `new` takes several columns saves all of them. It saved the first alone.
- A focused sub-navigation item shows its whole focus ring, and its words start on the page's edge.
- Buttons without a box, such as a filter section's heading, **Show the data** and **View in the activity log**, start or end their words on the line of the card around them, and small icons and a table's switches stand at the middle of their text.
- A table in the assistant's answer has its rows right under its heading.
- **Forms:** A disabled password field shows its value as clearly as any other disabled field.
- A record in the assistant's answer or on a saved screen says which record it is.
- The bands under the top bar start where the page and the top bar do, and a banner's icon stands on the line of its text.
- A toast with a color hides the page behind it, whose text showed through its own.
- A tags input opens no empty box under it when no suggestion matches what the user types.
- A page no longer freezes while a toast changes its height.
- The counts in the menu follow a background run once it ends, where the Backups page kept its count until the next visit.
- A list whose only column that loads after the page is a sparkline column shows its lines.
- A row with an image is as tall as one whose image is missing.
- **Media library:** a file that was refused has a red border, and the names and the buttons change under the pointer.
- In Laravel PHP, a record's history shows a file that a save changed, such as a post's cover.
- The keyboard focus stays in a discussion as its editor, its question before a delete or a message goes, and a screen reader hears that a message was deleted.
- The keyboard focus stays in a file field as a file comes or goes.
- A list takes the keyboard focus once its last filter is removed, or its search is cleared.
- The Activity page counts its entries as "11 entries".
- A click on the current tab of a page that has tabs gives its heading the keyboard focus and tells a screen reader its title.
- A file under a kilobyte gives its size as "651 bytes".
- The header of a long table no longer covers the control that Shift+Tab goes back to.
- Pinning a column in the Display menu keeps the keyboard focus on its button in Vue and Svelte.
- The arrow keys follow the rows and columns of a grid of files as you reorder it in React.
- The buttons that move a file, a chip, a row or an item keep the keyboard focus, at either end of the list too.
- The first icon of a collapsed sidebar keeps its full shade when the sidebar was scrolled before it closed.
- In Laravel Go, a conversation read again shows what each message shared, by its title and with its link.
- **OAuth:** The page that connects an app says why it refused the app, such as details that it could not read at the app's host. If the host cannot be reached, the page answers `503` and the log has the reason.
- **Infolists:** An inline label sits above its value on a narrow page, as the label of a field does.
- The profile's form is one card with its Save in the footer, and its titles stand beside the card as the other sections' do.
- The passkeys of a profile are rows that line up with the buttons above them.
- The profile's note that two-factor authentication is required reads as two sentences.
- **Generators:** `make:halogen-resource` and `make:halogen-relation-manager` leave a panel that boots. A select, a filter or a relation manager of a model without a resource is left out, and the command that writes the resource is printed.
- **Laravel PHP:** `make:halogen-widget` writes a class that loads when its name is one that Halogen has, such as `StatsOverview`, `Chart` or `Trend`.
- **Laravel PHP:** `halogen:install` and `halogen:doctor` ask for `vendor/halogen/halogen/extension.neon` when an application's own PHPStan settings don't load it.
- **Laravel PHP, Laravel Go:** A generated form leaves out `two_factor_confirmed_at`.
- Hex colours, times, file sizes, counters, phone numbers, codes and a value in another script read in their own order in a right-to-left panel.
- At twice the text size on a phone, the buttons of a list's toolbar wrap instead of overlapping.
- A screen reader hears a message that is sent or saved, a tag that is added and the first row of a selection.
- An upload's browse button carries the field's label in its name.
- The image editor shows its corners in full at the image's edge, and gives the focus back to the field when it closes.
- In forced colours, the focus, the selected tab, the highlighted item of a menu, a switch, a radio button, a popup's edge and a chart's legend show.
- With the Svelte renderer, a profile or a settings page with two sections of one heading opens.
- **Queues:** An export and the end of a queued action survive a worker that stops halfway. The queue tries each job again, and the user always gets the file or a message, once.
- **Laravel PHP:** The tables of the saved views, the assistant and the discussions take the key and the table of the panel's own guard, so a panel for `admins` or for users with UUIDs keeps their rows.
- The upgrade guides have you make their migrations with `make:migration`, so they run after the one that creates the table. With the names that the 0.8 guide gave, `migrate` could fail on an empty database. The [guide](https://halogenhq.dev/php/docs/0.x/prologue/upgrade/0-8#adding-the-title-to-the-activity-log) says what to do if you used one.
- **Laravel PHP:** `halogen:prune` goes on when one of its parts fails, such as a disk that is down, and exits with a failure at the end.
- **Laravel PHP:** `halogen:install` publishes the migrations of a feature once, however often it runs.
- **Laravel Rust, Laravel Go:** The migrations of `halogen:install` point at the table that the user model names.
- **Screens and table widgets:** A table shows a column that it names, even if the list hides that column by default.
- **Assistant and MCP:** An unknown column in a screen is refused with the columns that the list has, and `describe-resources` lists them with their labels.
- In PHP, the policy that `make:halogen-resource` writes takes the user of the panel's guard, whoever may manage the records.
- A component may import an npm library that calls `require` or reads `process.env.NODE_ENV`, such as Recharts. The `vite.halogen.config.ts` that `make:halogen-component` writes makes them run in the browser.
- The scripts that `make:halogen-component` writes run in an application that uses Vite+, and the `npm install` line leaves out what `package.json` has.
- **Tables:** Enter and Escape leave a cell and a list's search alone while an input method composes, such as one for Japanese. In Safari, so do the tags input and the assistant's message.
- In PHP, the test of a panel names a resource whose model has no primary key, or one of several columns, instead of failing with a type error.
- In Firefox, a select column shows the whole value of each row instead of cutting off its end.
- In PHP, the test kit reaches a record whose key has a character such as `?`, `#` or `%`.
- In PHP, a record whose key is 0 can be saved when its form has a unique field.
- A length of time in a column or an entry, and the page where an AI client asks for access, also work in the oldest browsers that a panel supports, such as Chrome 111.
- **Money:** a View page without an infolist shows the value of a money input as an amount of its currency.
- **Money, PHP:** `money()` on an input of an integer column takes whole numbers alone, where the model would cut a fraction off.
- **Rust:** A relation manager that names its `foreign_key` or `morph_to` compiles without warnings, whatever its actions are.
- **Login:** A login that Laravel Go refuses with an error on its field counts as a failed login, and sends `LoginFailed`.
- In PHP, a panel in debug mode starts with a `defaultUsing()` that queries a resource, such as through `scopedQuery()`. The check at boot runs no default.
- **Activity:** Only an entry with changes to show has an arrow. An entry of a bulk action reads "Approved with 2 other records" beside its own record, where it said "Approved on 3 records".
- **Select:** Where some options have a picture, the others keep its place empty, so every name starts on one line.
- **PHP:** A panel starts in an application whose `config/session.php` or `config/auth.php` reads a number from `.env` without a cast to `int`, as Laravel 11's first skeleton does.
- **PHP:** An image, an entry or a file field that is `openable()` asks its disk once for each file, in place of three times.
- **Svelte:** A click on a column's header draws that header alone. It drew every cell of the page again, so a page of 100 rows answered late.
- **Forms:** **Accept** and **Dismiss** work on what the assistant suggests for a translatable field.
- **Forms:** A form action that sets a translatable field in the browser writes the language that shows, and keeps the others.
- **Forms:** A required translatable field has its asterisk in the languages that need a value alone.
- **Tenancy:** In Rust and Go, the form that a select creates and edits its options in needs the subscription that the related resource needs, as the options themselves do.
- **Rust:** A `OneTimeCodeInput` answers a code sent as a JSON number that it must be a string, as Laravel Go and PHP do.
- **Tables:** The title of a calendar view names the same months as its grid in Persian and Pashto.
- **Go:** A panic while a page reads the files of its records fails that request, and no longer stops the server.
- **Forms:** `same` and `different` compare two number fields by value, whether a decimal arrives as a number or as text. In Go and PHP, a text field with 5 differs from a number field with 5, as it does in Rust.

[0.9.0]: https://github.com/halogenhq/halogen/compare/v0.8.0...v0.9.0

## [0.8.0] - 2026-12-27

Upgrade to 0.8 in [PHP](https://halogenhq.dev/php/docs/0.x/prologue/upgrade/0-8), [Rust](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade/0-8) and [Go](https://halogenhq.dev/go/docs/0.x/prologue/upgrade/0-8). It runs on Laravel 0.7 in Rust and Go, and on Laravel 13.47 or later in PHP.

### AI reads what you open

The assistant and the MCP server see no resource until you open it to them, and you choose if they may write. One line opens the whole panel, to keep it as it was in 0.7. The assistant also lists your earlier conversations, which you can open, rename and delete. See [Resource Access](https://halogenhq.dev/php/docs/0.x/ai-and-api/resource-access).

### A history that names the item

When someone changes a list in a record, such as the agenda of a meetup, the activity log says which item changed, which came and which went. It shows only the fields that the reader's form has. See [Activity Log](https://halogenhq.dev/php/docs/0.x/resources/activity-log).

### Totals that follow the form

A function on a repeater reads its items while someone fills in the form, with `items` in Rust and PHP and `Items` in Go, and sets a field such as an order's total. See [Conditional Fields](https://halogenhq.dev/php/docs/0.x/forms/conditional-fields#adding-up-a-repeater).

### Options as cards

A radio and a checkbox list can draw their options as cards with `cards()`, each with its icon and its description. Set the icons with `icons()`, or take them from your enum. See [Radio](https://halogenhq.dev/php/docs/0.x/forms/radio#drawing-the-options-as-cards).

### Files in related lists

The form of a relation manager takes files, in a `FileUpload` or an editor's attachments. See [Managing Relationships](https://halogenhq.dev/php/docs/0.x/resources/managing-relationships).

### Added

- In Go, each problem that keeps a panel from starting begins with the file and the line that declares the part, such as `admin/products.go:33`.
- In Go, a panel refuses to start with a value that the enum doesn't have, such as `HiddenOn("edti")`, and suggests the nearest one.
- In Go, `halogen:install`, `make:halogen-panel` and `make:halogen-resource` add what they write to `bootstrap/app.go`, `migrations.go` and `panel.go`. If a file has another layout, they print the line to add.
- Your own components can read and change the other fields of their form with `useFormContext`, and a custom element gets the form as its `form` property. `usePanel` and `useAuth` give them the panel and the user.
- In Rust, `enum_labels`, `enum_colors` and `enum_icons` read the labels, colors and icons of a column's enum: `TextColumn::new(Order::status).badge().enum_labels().enum_colors()`. `TextColumn`, `IconColumn`, `TextEntry` and `IconEntry` take all three, and `ToggleButtons` takes the last two beside `enum_options`.
- In Rust, a widget builds its description from the context in `description`, as `heading` does, so the text can follow the user's language.
- In Rust, the compiler says in a sentence what a type is missing: a store that doesn't derive its trait, an enum without colors, a tenant, a theme, a widget's content and more. For one component without a list, it says to write `[component]`.
- PHP: while `APP_DEBUG` is on, a resource's page stops at a misspelled column and names the one that you probably meant. The panel's test and `halogen:doctor` suggest it too.
- The docs show how to set up your editor, use Spatie's roles and permissions, load related records once and keep a starter kit's pages. In PHP, they also show an accessor in a column.
- PHP: `discover(app_path('Admin'))` adds every resource, page and dashboard of a directory to the panel. The installer writes it into the panel of a fresh install, and `halogen:cache` stores what it finds. `resources` and `pages` work as before.
- PHP: `make:halogen-resource` asks who may manage the records of a model without a policy. Nobody is still the default. The other answer writes a policy that lets in everyone who may open the panel.
- PHP: `halogen:install` offers to install Larastan and writes the settings that PHPStan needs to check your columns. On your own machine, `halogen:doctor` says what is missing.
- In PHP, `halogen:doctor` reports a panel that calls `withoutHistoryEncryption`.
- The language switcher of a form shows which languages a field requires.
- A file upload with a lowest number of files says so before you submit.
- The page that asks whether an app may connect links to the app's site, if the site is at the address that the page shows.
- `@halogenhq/core/assistant` exports `createConversationList`, and `createConversation` takes `onGone`.
- Give each value of a text column an icon with `icons` (`Icons` in Go), or an enum's own with `enum_icons` in Rust and `EnumIcons` in Go. It shows in the value's badge, or before the text.
- PHP: `TextColumn::enum()`, `TextEntry::enum()`, `IconColumn::enum()` and `IconEntry::enum()` take the labels, colors and icons that your enum gives its cases. `make:halogen-resource` writes `TextColumn::enum()` for a column that is cast to an enum.
- In Rust, `halogen:doctor` lists the pages, dashboards and handlers without an `OWNER`.
- PHP: a `PostResource` manages `App\Models\Post` without a `$model`. A resource whose name leads to no model says so.
- PHP: `#[Navigation(icon: Icon::Package, group: 'Catalog', sort: 1)]` and `#[Slug('stock')]` set the place of a resource, a page or a cluster. A method still wins, for what depends on the user or the request.
- PHP: a group of the sidebar may be the case of an enum, labelled by its name or by `HasLabel`.
- `without_read_only` in Rust, `WithoutReadOnly` in Go and `isReadOnly` in PHP let a relation manager create, edit and delete from the owner's View page.
- `money_with` in Rust, `MoneyFunc` in Go and `moneyUsing` in PHP show an amount in the currency of its record, in a table, an infolist and an export.
- `halogen:install` ends with the commands that are left, in order, and the address of your panel.
- In Go and PHP, `halogen:install` asks which renderer draws the panel. `--renderer` takes `react`, `vue` or `svelte`, or the full name as before.
- `make:halogen-user` prints the address where the user signs in. Without a users table, it asks you to run the migrations before any other question.
- In Rust and Go, `make:halogen-dashboard` writes a dashboard and adds it to your panel. With `--home` it is the panel's first page.
- `make:halogen-widget --model` may be repeated, as in `--model Order --model Customer`, to count each model side by side. A count is for the users who may list the records.
- In Rust, `halogen::panel_url_for(&user)` returns the address of the first panel that lets the user in.
- The activity log names the record that each entry is about, and the search finds that name. It stays readable after the record is deleted. The Activity page also hides logins until you ask for them. Run [one migration](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade/0-8#adding-the-title-to-the-activity-log) before you deploy.
- An action that requires a password confirmation asks for it in a dialog over the page, with every way that the confirm page offers, and then runs once with what the user had typed, attached and selected. A new access token and the deletion of the account ask the same way. The confirm page answers JSON requests: its `GET` with its props, a right answer with `201`, and `GET confirm-password/status` says whether the user confirmed lately.
- A table widget leaves out its search with `without_search`, `WithoutSearch` or `withoutSearch`.
- While `APP_DEBUG` is on, the error page of a resource names the policy method to check.
- A panel without a resource or a page of its own shows how to add the first one: the command that writes it, the command that writes a dashboard, and the file that decides who can log in.
- In debug mode, the home of a panel without a dashboard names each resource that is hidden from you, with the policy method to check.
- The migration in the 0.8 upgrade guide that gives saved screens a `tab` or a `lens` can be undone, if you go back to 0.7.
- In Rust, `make:halogen-resource` and `make:halogen-dashboard` take `--panel`, which writes into the panel that it names, as in `--panel Wholesale`.
- Lists, view pages and exports show the largest or smallest value of related records, such as the date of a customer's last order: `TextColumn::max` and `min` in Rust and PHP, and `table.NewMaxTextColumn` and `NewMinTextColumn` in Go.
- Custom elements can draw several values in one field with two classes of the panel: `halogen-input` on a group around the input, and `halogen-chip` on each value
- A plugin can show the record that its own row belongs to, with its title and a link that only a user who may open it gets: `halogen::record_links` in Rust, `halogen.RecordLinks` in Go and `RecordLinks` in PHP
- `halogen:doctor` names a panel with an assistant or an MCP server whose resources are all closed to AI.
- In Rust, `make:halogen-widget` takes `--panel`, as the other generators do, and writes the widget for that panel.
- In Rust and Go, the resource generator lists the name of a related record, as PHP's does. A checkbox whose column is true by default starts checked.
- An open page of the panel reloads after a change to your code while `laravel dev` or `composer run dev` runs. In PHP, [add `app` to the paths that Vite watches](https://halogenhq.dev/php/docs/0.x/getting-started/installation#seeing-your-changes).
- `minor_units` (`MinorUnits` in Go, `minorUnits` in PHP) on a text column or entry reads an amount stored in the smallest unit of its currency: `500` is $5.00 in dollars and ¥500 in yen, on the page and in an export.
- The assistant's tools and the MCP server give the `url` of each record that they name, and a save answers with `saved` and the record's `version`.

### Changed

- A resource without a slug takes the plural of Laravel's string helpers, so `Feedback` is at `feedback` and `Medium` at `media`. The upgrade guide lists the names that change and how to keep an address.
- **Rust and Go:** A user who turned on two-factor authentication in the application is asked for it when they log in to the panel.
- Go: the log names each account event. `Panel account event` is replaced by a message for each, such as `Panel email changed`. Failed password confirmations, reverted email changes and started impersonations are warnings. Change the log filters and alerts that look for the old message.
- In Go, `make:halogen-resource` writes the form and the table as functions of their own, such as `productForm` and `productTable`.
- **Operations, in Rust:** The Failed jobs page has a Retry button, for one job or a selection. It replaces the `queue:retry` command to copy, and `FailedJob` has no `retry` field.
- In Rust, an `Action`, a `BulkAction` and a `BulkCollectionAction` name their model and user with `type Model` and `type User` instead of a resource, so `impl Action<OrderResource> for Ship` becomes `impl Action for Ship`. Any resource over the same model and user can add the action, and one whose definition changes nothing leaves `definition` out. A `FooterAction` has no `type Resource`. See the [0.8 upgrade guide](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade/0-8).
- In Rust, `scope` takes a function over the query alone, so a scope of your model fits as it is, as in `Tab::new("trending").scope(Post::trending)`. Tabs, lenses, query filters, relationship selects and filters, mentions and the modals of a relation manager have it beside `query_with`, which also passes the user. `TableWidget` and `CalendarWidget` have `scope` in place of `query_with`, and a named sort has `order_with`.
- In Rust, `make:halogen-resource` and `make:halogen-relation-manager` always read the model and its table and fill in the fields, the columns and the filters, and the resource always comes with its test. The `--generate` option is gone from every command. `make:halogen-exporter` exports the columns of the table.
- **Breaking:** In Rust and Go, a delete, a restore and a delete for good each leave one entry in the activity log, and not two. The entries of a reorder say "Reordered" and share a batch. Read about [the names of the events](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade/0-8#reading-the-activity-log).
- **Breaking:** In PHP, a save of the edit page that leaves out a required field is refused with that field's error. The API, AI apps, an editable cell and a section that saves alone still take only the fields that change.
- PHP: if a form, a table or an infolist gets a relation, a string or a column of the wrong kind, the panel's check names it and says what to write. A resource without a `$model` says so by its class.
- The minor before the latest gets security fixes for 30 days after the latest came out.
- PHP: a field takes Laravel's rules as one list, with `rules([...])` in place of `rule(...)`. `tagRules` takes a list too.
- PHP: an action's `handle` names your own model and input, as in `handle(Order $order, ShipInput $input)`, and leaves out what it doesn't use. An action needs no `$model`. The panel's check names a `handle` that can't take what a run gives.
- A relation manager shows your own actions and its export on the owner's View page, each under its own permission. The built-in actions that write stay on the Edit page. [Check your actions](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade/0-8#checking-the-actions-on-a-view-page) before you upgrade.
- PHP: with `APP_ENV=local`, `halogen:doctor --strict` fails while PHPStan can't check a resource's columns, and `--json` lists why in `analysis`.
- PHP: the classes of the wire in `Halogen\Schema` are `@internal`, so a field's `TextInput` isn't mistaken for the builder in `Halogen\Form`. The enums, `Expr` and the values that you make, such as `NavigationBadge`, stay public.
- A relative time, such as "3 days ago", becomes the day once it is more than 30 days away, such as "Nov 11", with the year when it isn't this one. Two comments of the same day read "last month" and "2 months ago".
- Go: a query that needs neither the request nor the user goes to `Scope`, as in `table.NewTab("published").Scope(models.Published)`. Resources, lenses, tabs, query filters, relationship selects and filters and relation dialogs have it beside `QueryFunc`, and table and calendar widgets have it in place of their `QueryFunc`.
- Go: a `QueryFunc`, a table's `SearchFunc` and `ModifyGlobalSearchQueryFunc` return an `error` last, and the request fails with it. `ModifyGlobalSearchQueryFunc` takes the request's context first.
- Go: a named sort takes its function through `OrderFunc`, in place of `QueryFunc`.
- Go: every `URLFunc`, `RecordURLFunc` and `GlobalSearchResultURLFunc` takes the request's context first and returns an `error` last.
- Go: the `DisabledOptionsFunc` of a select, a radio, toggle buttons and a select column takes the request's context and runs for each request, so it can depend on the user. A boolean select shows its disabled options too.
- Go: a column of a related record is a field pointer through the relationship, as in `table.NewTextColumn(&p.Category.Name)`. Text entries, groups, searches, exports, imports, peeks and the global search take it too. `NewRelationshipGroup`, `imports.NewRelationshipColumn` and `GlobalSearchRelationship` are gone.
- Go: a column of a relationship to several records is a function, as in `table.NewRelationshipTextColumn(&p.Tags, func(t *models.Tag) *string { return &t.Name })`. Sums, averages, sparklines, related searches, belongs-to-many fields, morph types, mentions and the columns that a select searches take it too, in place of a name.
- Go: a relationship select, filter, tree or board takes its title as a pointer, as in `Relationship(&p.Category, &p.Category.Name)`.
- Go: a pointer through a record that the probe doesn't hold, such as `&p.Author.Team.Name`, is a problem with its file and line when the panel starts, in place of a panic.
- **Breaking:** `Icon` draws only the icons that the server or an icon module gives. A component that picked a Lucide icon by its name must import it from its framework's Lucide package. The bundles have 18,255 files fewer.
- **Breaking:** The page props leave out what no renderer reads: a table's `searchMode` and `withoutSavedViews`, and the panel's `defaultThemeMode`. The methods that set them work as before.
- **Breaking:** The data that a render hook above the page's content loads in a function comes with the page, as the shared prop `pageHookProps`, so nothing moves when it arrives. The hooks are `contentBefore`, `pageHeaderHeadingBefore`, `pageHeaderHeadingAfter` and `formStart`. A function of any hook runs only on the pages that show the component.
- **Breaking:** Every component and custom element of a host receives its data from the server as `props`. It replaces `component.props`, `column.props`, `filter.props` and the `data` of a widget.
- **Breaking:** The component of a custom field receives `controlId` and `describedBy` in place of `id` and `ariaDescribedBy`, the names that a custom element has for them.
- **Breaking:** A list in the HTTP API and the AI tools takes a `tab` or a `lens` in place of `read`, and both at once answer with a 422. The upgrade guide has a migration for the saved screens.
- **Breaking:** `describe-resources` lists the names of `tabs` and `lenses` apart, in place of `reads`.
- **Breaking:** In PHP, a `Select` that finds its options with `optionsUsing()` or `searchResultsUsing()` refuses `icons()`, as in Rust and Go. Icons belong to fixed options.
- In PHP, a request calls the `form()`, `table()`, `infolist()`, `export()` and `import()` of a resource fewer times, so an edit page, a list and a save take less of the server.
- Go: a widget's `Description` takes the request's context and the widget's, as its `Heading` does, so it can follow the user's language. The panel doesn't start while a widget has a `Description() string`.
- In Rust and Go, `make:halogen-resource` asks who may manage the records, and its policy refuses everyone unless you choose everyone in the panel. The generated tests are skipped until you write the policy.
- In Rust, the custom page that `make:halogen-page` writes has an `OWNER`, so `authorize_with` may answer its `authorize`.
- The Backup plugin in Rust and Go gives each archive another address. A link that someone kept no longer opens it.
- `make:halogen-dashboard --home` also writes a widget with the counts of your first resources, so that the page isn't empty. It refuses when the panel has another home.
- In Rust, `halogen:install` writes no empty dashboard. The panel opens on Halogen's own home until you write one.
- A generated chart or overview without a model starts with "No data yet" in place of invented figures, and a generated table lists five records under a heading, the latest if it can sort by their creation.
- **Breaking:** A right answer to `POST confirm-password` that asks for JSON gets a `201` in place of a redirect, and `POST confirm-password/codes` a `202`. A form still gets the redirect.
- The main button of an error page leads to a page that works: the list, the dashboard, or the first page of the menu. It never leads back to the page that failed.
- A resource with no record yet shows one New button in its empty list, and no search, filters or Display.
- The profile titles a form without sections "Your details", names both of its save buttons "Save changes", and links to its sections from three on.
- The browser's tab shows the initials of the panel's name, unless the panel sets an icon of its own.
- The home of a panel without a dashboard lists the records you opened last, then a card for each page of the menu under its group, with **New** where you may create a record.
- `make:halogen-resource` puts a resource whose records are named by a text column in the global search. It searches that column. To leave it out, remove `globally_searchable_attributes` in Rust, `GloballySearchableAttributes` in Go or `globalSearch()` in PHP.
- The health checks ask for an index on a column that a list sorts by once its table reaches 100,000 rows. They still ask for one on a foreign key at any size.
- A record's View page is as wide as its Edit page, so the title stays in place between the two. On a page with related records, the card with the facts fills the row.
- A list's search box says "Search by Name", where it said "Search Name".
- A record's main action, such as Publish, is the last button on both its View and its Edit page, and the "..." menu comes right before it.
- On a phone, a record's card has no empty line: its action stands beside the menu, its picture lines up with its title, and a value's description follows it on the same line.
- On a phone, the actions of a related list, such as Export, fold into its toolbar rather than take a row of their own.
- A list or a related table without records shows its empty state alone, without a search, filters or Display. Its tabs, its saved views and the filter for deleted records stay.
- The Media library's page names the record that each file belongs to, by its title and with a link, writes sizes as in 9.8 kB, and hides Conversions until you show the column
- The Tags plugin's field looks like the panel's own fields of several values, with the hint "New tag"
- A row of a list and its checkbox take their colours at once when you select them, without a fade
- The official plugins, such as Tags, have Halogen's version and changelog, and their issues are in Halogen's repository. The release of a plugin after 0.3 has Halogen's number, so move both together. The names of the packages stay the same.
- A search result, a cell's link to its related record, the owner's link on the media page and the record's link on the assistant's card open the page that the record's own list opens for the user: the Edit page, or the View page for a record that they may only view.
- **Breaking:** A resource opens nothing to the assistant and to MCP clients until its `ai` says so. To keep a panel open, call `open_to_ai` in `resources_with` (`OpenToAI` in `ResourcesFunc` in Go, `openToAi` in `resourcesUsing` in PHP). See the [upgrade guide](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade/0-8#opening-your-resources-to-ai).
- **Breaking:** A plugin's resource stays closed to AI until the application opens it, with all that the plugin's `ai` offers.
- The pages of a resource that isn't open to AI share nothing with the assistant: no record, list, selection or form.
- A list of the HTTP API answers with a `422` for a query parameter that it doesn't know. It ignored one before and could answer with more records than the script asked for.
- While a record is in the trash, its nested resources and its record pages answer `404`, also through the API and to AI apps. The record's own page still opens, so that your team can restore it.
- In Rust, a repeater of related records leaves out those in the trash, and moves a record that you remove there if its resource has `soft_deletes`.
- In Rust and Go, the fields of a related record in a form are left out while that record is in the trash, and saving the form creates no other in its place.
- In a panel with tenants, a count, a total or a trend in a list of records that several tenants share, such as the staff of two magazines, covers the related records of the current tenant alone. A sort by a count follows the same rule.
- In PHP, the tools of `halogen:mcp` that read your panels see each change to your code. You don't have to start the server again.
- A column that counts, adds up or averages related records lines its numbers up at the end, as a column of prices does. Set an alignment to move them.
- What the assistant sends to the model before each question is about 40% shorter, and it names only the tools that the user may use.
- In the HTTP API, `per_page` sets the size of a page from 1 to 50 as you send it, and a filter value that the list can't read answers with a `422` in Rust and Go too.
- **Rust and Go:** Halogen requires Laravel Rust 0.7 and Laravel Go 0.7.

### Removed

- In Rust, the `contract-checks` feature. The test kit always checks each answer against the contract, and an application and its tests share one build of `halogen`. Remove the feature from your dev-dependencies: the [upgrade guide](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade/0-8#updating-the-packages) has the step.

### Fixed

- **Rust and Go:** A login that Laravel's own limit refuses gets its message under the login field, as one that the panel's limit refuses does.
- While you drag a card on a board, the column under it has its whole outline, and its cards stay visible in dark mode.
- In Safari, a stat's label that links keeps to one line when it fits.
- A page that is only a form is as wide as the form and centered, so its title and buttons share the form's edges. Selects fill their column in a two-column form.
- A table that reaches 100,000 rows fails no release through `halogen:doctor --strict`. What its size makes slow is advice, which `--json` lists as the `growth` of a resource, and a list with `count_limit` or an indexed search gets none.
- A toolbar's button hides at once when it moves into the "More" menu and does not lie over the menu's button for a moment.
- A field that `make:halogen-component` creates looks like the panel's own fields, with their focus and error styles and their size on a phone. With `--element`, the input uses the `halogen-input` class, which you can also give to an input of your own element.
- The readiness route counts no rows, so its answer takes the same time however large the tables are.
- A page's description starts under its title on a page without actions.
- A save shows to whoever made it on a database with read replicas: for two seconds after a write, the panel reads the session's pages from the primary, through Laravel's `PreventStaleDatabaseReads`.
- On a touch screen, the chips of a list's filters, with their remove buttons, take a tap of 44 px.
- PHP: planning a queued export of many records takes little memory, since it queues the parts while it reads the keys. A plan that runs again adds no part twice.
- On a View page made from a form, a text field shows its value as an entry does: level with its neighbors, and with no stop for the keyboard.
- No CDN or browser keeps the answer for a script that a server doesn't have, such as one of another release.
- The command palette loads with the page, so the first letters that you type after the shortcut reach the search, on a slow device too.
- Go: the assistant reports a database error that keeps it from marking a run as alive.
- A field shows its label, its help and its error at once, and stays in place while the code of its control loads. The calendar keeps the height of its weeks, and the filters of a dashboard load with the page.
- A wizard keeps its Next and Save buttons at the bottom of the window on a phone, with the main one first.
- The line under the open tab has the color of the theme's ring on every page, as it has above a list.
- A lone action in the header of a page shows as a button on a phone rather than behind the More menu, as long as it fits.
- A form that is one card holds its buttons in the footer of the card, on a custom page and on a resource that keeps them at the end of the form.
- The chart beside the counts of a list starts folded in a window that has no room for the two side by side, so the first records are in view. The panel remembers the choice of the user.
- An error of your own component or page reaches the browser's `error` event in production, so an error tracker such as Sentry reports it. The notice in its place names the component.
- A tab that stays open over a release says that the panel was updated and offers to reload, instead of showing parts that never load. A form with unsaved changes stays, and an open modal no longer closes when a poll finds the release.
- An import reads the same CSV file the same way in every language. It refuses a file with text after a closing quote, which Rust took as part of the value. A line break in a quoted value is one newline, and a quote inside an unquoted heading no longer hides the separator.
- The docs, with those that `halogen:mcp` searches, give the method names of your own language alone.
- The PHP docs name the gate that `halogen:install` writes, `open-admin`.
- You can paste the first sample of each page of the docs into your application. It has its imports, unless it adds a line to code you have. No sample imports a class of our example store.
- In PHP the sidebar puts a cluster and a page after the resources, in the order that the panel or a plugin added them, as in Rust and Go. A cluster came where its first resource was.
- In a window narrower than 1280 px, wide buttons that you place in the top bar scroll in the room that is left. The search, the notifications and the user menu stay in view.
- In PHP the panel's abilities list who may open the assistant, share its screens and see its widgets.
- On a phone, a page keeps its layout as its parts load: the filters of a list, the discussion of a record, and the text of a rich editor that the user can only read.
- The Media library plugin translates the label that you give it with `navigationLabel()` in PHP.
- On a phone, the label of a list's tab shows whole. The tabs scroll sideways.
- The error of a field goes as soon as the user changes the field, rather than at the next save. A field with live validation keeps its error until the server has checked the new value.
- Under Octane, the activity log keeps the logins and the logouts of a PHP panel, the application's log names them, and open pages follow the writes of others.
- In the rich editor, the toolbar of a table taller than the window stays in view, over the rows that the cursor isn't in. It covered the line above the table, or the top bar.
- With the Svelte renderer, a page that you leave from a form's field logs no `derived_inert` warning in the browser's console.
- An empty list with only its default filters on says that it holds none, such as "No Activity". It used to say that nothing matched, over a button to clear the filters that changed nothing.
- An entry opened on the Activity page draws the icons of its fields, such as those of toggle buttons.
- The confirmation of a repeater's or a builder's item, the confirmation of a form action and the image editor open outside the page's form. A form inside another form is invalid HTML.
- Ctrl+B or Cmd+B in a text editor makes the text bold and leaves the sidebar as it is. It also collapsed the sidebar.
- The tooltip of a navigation badge hangs on an element that may have a name. It named a plain `span`, which ARIA doesn't allow.
- In Rust and Go, a component that you place on the pages of a nested resource shows there. In Go, one on the pages of a resource in a cluster gets its data too.
- In Go, the Activity page lists the entries of a record in the trash, to users who may view that record.
- In PHP, a form with one upload field for the create page and another for the edit page takes files on both pages.
- In PHP, an AI app that sends a `selection` with an action on no record gets an error that says to leave it out.
- In Rust and Go, an API call that names records for an action on no record gets a `422` at `/selection`. It got a `404`, as for an action that does not exist.
- In PHP, `halogen:install` adds a feature to a panel that you have without asking which renderer draws it, and prints the line to add to the panel. With `--ai` it asks for Laravel Sanctum, which the access tokens need.
- In PHP, a save that is both out of date and invalid shows what the other person changed first, and the errors with the next save. In Go, a page with a version does so too.
- A filter with a form shows its own words above a relation manager's table, such as "From $50". It showed its label alone.
- In Rust and Go, a filter that searches related records finds them in a relation manager. In PHP, it finds them on the View page too, for a user who may not edit the record.
- In Rust and Go, the activity log names a nested resource and a resource in a cluster by the whole slug, as in `orders/order-items`. Each has its own entries on the Activity page, and leaving one out of the log works for it alone. Read about [the old entries](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade/0-8#renaming-old-entries).
- In PHP, the ability that you give `createsTagsFor` is among the abilities of the panel, so a role can hold it.
- When a form has one field for the create page and another for the edit page on the same column, each page searches the options, the table and the mentions of its own field.
- The HTML of a rich text field is always well nested.
- In Rust and Go, a nested resource can keep a trash: soft deletes, the trash filter, restore and permanent delete work under its parent.
- The limits on logins, registrations and password resets take every spelling of a login as one.
- In Go, a table widget shows the records of a resource on a custom data source.
- The rows of a table widget and of a relation manager lead where the table's record URL says, and without one a row opens its record.
- The title of the home dashboard, or its navigation label, names its item in the menu and in the command palette.
- The preview of a record is headed by the record's title, also in Go and while it loads.
- A table has no toolbar when its Display button would only offer the orders that its headings give.
- A code entry takes the width of its column and scrolls its long lines, with its copy button at the end.
- The Filters button leaves a wide toolbar that already shows every filter.
- A record's card shows every badge column: the first with a value as its badge, and the others among its facts.
- In Go, a nil ability, `Scope` or `QueryFunc` stops the panel from booting, with the setter that it was given to.
- In PHP, a panel under Octane leaves much less memory behind after each request.
- What someone types while a save runs stays in the form, as an unsaved change. The save put the text that it had sent back over it.
- The browser's Back button returns to the same row of a list that shows more than 20 rows. It stopped further up.
- In Rust and Go, an action that runs outside a transaction reads its record without locking it. A database user that may only read can run it.
- The dialog of an action focuses its button each time it opens, so Enter confirms it. After the first time in React and Svelte, the focus stayed on the heading.
- An action whose dialog didn't load opens it at the next click. It did nothing until someone pressed "Try again" at the end of the page.
- A password typed in an item of a repeater, a builder or a related record is sent once when the user goes on typing in that item during a save. An item with a password in a JSON column saves again after that, without "Item 1 of the Logins field is invalid."
- With autosave on, a save that was refused is sent again only after the next change. The pending autosave sent the same values a second time.
- The browser's Back button returns to where the user was on a page when the next one took a moment to come. It led to the top.
- In the Vue renderer, the focus moves to the heading of a page that took a moment to come. It fell back to the start of the page.
- When a form has one select for the create page and another for the edit page on the same column, each page labels the choices as its own select does. In Rust and Go, each select also opens its own modals alone.
- In a panel with tenants, the Activity page reads the tenant's entries only.
- In PHP, the Activity page finds the people of its filter without reading the whole log.
- In PHP, the command palette searches a table in trigram mode through its trigram indexes.
- In PHP, a page far into a long list counts the related records of its own rows only.
- In PHP, a full-text or trigram search that also looks in a related record reads the index of each table.
- A relationship select, and a filter over a relationship, search through the trigram indexes of the related table when it is in trigram mode.
- In PHP, `halogen:doctor` prints an index that the database can read for a default order over a column that may be empty.
- In Go, the `QueryFunc` of a tab, a filter or a relationship select, and the `SearchFunc` of a table, don't run for a guest, who gets no records from them. Give what everyone may see to `Scope`.
- In Rust, a relationship select with `query_with` shows a guest no label for the chosen record. Give what everyone may see to `scope`.
- In Go, `make:halogen-action` writes the policy that its code calls when you have none. The code didn't compile before. `make:halogen-resource` writes its policy in the `policies` package too.
- The custom element that the generators write for a widget shows its title instead of its data.
- A page reads its icons' drawings from the panel alone, so a column of your model may have any name, such as `content` or `iconNodes`.
- In Go, the rows of a page's table over a custom data source lead where the table's record URL says.
- In Rust, a table widget over a data source that sums up only its page shows those summaries.
- "Send a new code" on the confirm page and on the login's second step sends a code again. Its request left out the provider, and the server refused it.
- The error of wrong login details goes away once the user changes the password.
- An empty recovery code shows its error under its own field, at the login's second step and on the confirm page.
- When a select creates an option in a modal, the modal labels the choices that its form starts with, in Rust and Go. The create page in Rust also labels a default that is the same for every user.
- When a form has one select for the create page and another for the edit page on the same column, a save in Rust checks the choice against the select of its own page. In Go, the items of a list do too. In PHP, an action's modal and a filter's form search the options of the select that they show.
- In a table on one of the assistant's screens, the filters of a lens name and search their options.
- In Rust, a table that the assistant puts on a screen may show any column that its list shows, as in Go and PHP
- The widgets of a row match: their headings are of one size, their content starts level, and an empty chart's message is in the middle of its card.
- An error page keeps the sidebar and the top bar for a user whose menu is empty, as in a panel without a resource.
- Recent records belong to one panel. The list in your browser starts empty after the upgrade.
- The command palette offers **Create** for a simple resource only to a user who may open its list, where the record is created.
- In PHP, Laravel's error page works in the panel while `APP_DEBUG` is on. In the `local` environment, the panel only reports what its content security policy would refuse.
- In PHP, the sidebar and the headings follow `pluralModelLabel()`, and the plural follows `modelLabel()`, as in Rust and Go.
- In PHP, `beforeReorder()` and `afterReorder()` belong to a resource alone, and a panel refuses a resource that declares one where its table isn't `reorderable()`. A relation manager never ran them.
- In PHP, a nested resource whose `hasCreatePage()` is `false` creates no record on its parent's page either, as in Rust and Go.
- In PHP, a failing assertion of the test kit shows the exception behind the answer, such as in `assertSaved()`, `assertNotified()` and `widgetData()`.
- In PHP, `make:halogen-resource` and `make:halogen-relation-manager` write `nullable()` on the field of an optional relation, so the form saves without one.
- In Go, the generators name each file so that every build takes it. An action called `PayArm` went to `pay_arm.go`, which only an ARM build reads.
- A long label of a page's main button ends in an ellipsis, where it ran out of the bar on a phone and over the title on a tablet.
- In PHP on MySQL, the activity log names a list of blocks or items as changed only where the save changed it.
- In Safari, leaving a page while one of your own components or modules still loads no longer shows it as failed or logs an error.
- In PHP, `halogen:doctor` names a policy's missing method as its class spells it, such as `PostPolicy::viewAny`.
- On a record's View page, the labels and values of files and of fields with buttons are as dark as the others.
- A record's history says which items a save changed, added, removed or moved, and which related records it linked, with their titles. An item shows the fields that the reader's form has.
- In Rust, a create page that the policy refuses answers with the policy's own status and message, so `Access::deny_as_not_found` is a `404`.
- The focus stays in a list whose first record arrives while the New button of its empty state has it.
- The title and the space under it keep their place when a page replaces its first paint
- The page of a nested resource shares its record, list, selection and form with the assistant.
- In PHP, the docs' samples show their `use` lines, on the site and in the development server that AI tools read.
- A list that refreshes by itself keeps no empty row above it when its toolbar has nothing to show.
- PHP: a nested resource without an edit page offers no **Edit** in the list on its parent's page.
- In Rust and Go, a page that mounts nothing shows the labels of the records and options that its fields start with, rather than their keys.
- The page of a record that fails to open leads to the record's list when its URL names the record by a word, whether or not the reader may create one.
- On a phone, a row that opens to show more puts its details under the card's text, as wide as it. A short text could stand beside the card, one letter to a line.
- A View page marks nothing as required, such as the columns of a repeater's table, since it takes no input.
- An infolist shows a callout, a text, an icon, an image, a list and an empty state among its entries. Their conditions read the record, and what they hide leaves no empty card.
- The global search finds a record without a View or Edit page when the resource gives it a URL of its own.
- In Go, the form of a nested resource takes files.
- In PHP, a repeater of a join table's rows shows a row whose related record a scope hides, such as one in the trash, and a save unlinks it only once its item is removed.
- **View** in a relation manager shows the infolist of the related record's resource, as the record's View page does.
- A field that updates others as you type runs its update even when you change another such field right after it. The updates run one after the other, each with what the one before it set.
- A repeater's table fits a form that is a little narrower. A column without a width is at least 12rem wide, not 14rem, so the buttons at the end of a row stay in view.
- A file that another record still holds stays when a save replaces it.
- In Rust, a page saves without the file field that it hides, though the column of the files' names takes no null.
- In Rust, a hand-written relation manager over a nested resource lists its owner's records instead of none. On another model's page, it lists those whose parent the user can reach.
- The answer of a live field holds the fields that the user may see, those of a list's items among them.
- When a call of the assistant or of an MCP client fails, the error names what it may send instead, such as the filters of the list or the resource that has the action.
- The assistant and MCP clients can count a list that loads more as you scroll, and get as many records as `per_page` asks for.
- `halogen:doctor` says "1 problem found." for a single problem.
- In Go, a relation manager over a nested resource keeps to the records whose parent the user reaches, as the nested resource's own pages do.
- A password field shows the value that an action or a live field sets, such as a token that it generates.
- In PHP, a panel opens while a table that a select's `options()` come from is still empty.

[0.8.0]: https://github.com/halogenhq/halogen/compare/v0.7.0...v0.8.0

## [0.7.0] - 2026-12-26

Upgrade to 0.7 in [Rust](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade/0-7) and [Go](https://halogenhq.dev/go/docs/0.x/prologue/upgrade/0-7). It runs on Laravel 0.5 in both, and on Laravel 13.47 or later in PHP.

### Laravel PHP

You can build your panel in Laravel PHP. Run `composer require halogen/halogen` in an application on Laravel 13.47 or later and PHP 8.4 or later. You get the same panel as in Rust and Go, and PHPStan checks the columns that you name. See [Installation](https://halogenhq.dev/php/docs/0.x/getting-started/installation).

### Look at a file without leaving the page

A `FileEntry` lists a record's files on its View page, with their name, type and size. Click an image, a PDF, a sound or a video to open it over the page. You can zoom an image, go to the next file with the arrow keys, download a file or open it in a tab.

Use `openable` on an `ImageEntry`, an `ImageColumn` or a `FileUpload` to open its files the same way (`entries.NewFileEntry` and `Openable` in Go). HTML, SVG and XML files only download. See [File Entry](https://halogenhq.dev/rust/docs/0.x/infolists/file-entry).

### Phone numbers

A `PhoneInput` (`form.NewPhoneInput` in Go) takes a phone number of any country and saves it in one format, E.164. Users choose the country from a list, or paste a number and the input finds it. The server checks each number.

Set the country to start with using `default_country` (`DefaultCountry` in Go, `defaultCountry` in PHP), and the countries to accept using `only` (`Only`). On a text column or a text entry, `phone` (`Phone`) shows a number that you click to call. In Rust, the field needs the `phone` feature, which is on by default. See [Phone Input](https://halogenhq.dev/rust/docs/0.x/forms/phone-input).

### Vue

Your panel can use Vue instead of React. Install the crate `halogen-vue`, the Go package `halogenhq.dev/halogen/vue` or, in PHP, choose `Halogen\Vue\Vue` as the renderer. It draws the same pages, with server rendering too. The generators write Vue components, and you build them with the npm package `@halogenhq/vue`. See [choosing a renderer](https://halogenhq.dev/rust/docs/0.x/getting-started/installation#choosing-a-renderer).

### Svelte

Your panel can use Svelte instead of React. Install the crate `halogen-svelte`, the Go package `halogenhq.dev/halogen/svelte` or, in PHP, choose `Halogen\Svelte\Svelte` as the renderer. It draws the same pages, with server rendering too. The generators write Svelte components, and you build them with the npm package `@halogenhq/svelte`. See [choosing a renderer](https://halogenhq.dev/rust/docs/0.x/getting-started/installation#choosing-a-renderer).

### Security

- Rust: Halogen requires `ammonia` 4.2.7, which fixes RUSTSEC-2026-0716. The rich editor's own elements were not affected.

### Added

- `EmptyState` in `@halogenhq/react` takes `size="compact"` for a small area, and `end` for content after its actions.
- Before all the records that match are deleted permanently, the panel asks you to type how many there are.
- Click a calendar's heading to pick any month and year. An empty date input shows the format that it expects.
- The command palette also finds your profile, the appearance, the language, your tenants and Log out.
- You can hide the widgets above a list with a button. Your browser remembers the choice. Charts there are shorter, so the list starts higher.
- If you delete a repeater item, a block or a key-value row by mistake, a toast lets you put it back. When you add an item, you can type in its first field right away.
- On a phone, or with the sidebar hidden, the top bar shows the page's name once you scroll past its heading.
- The buttons of the editors' toolbars show their name and keyboard shortcut when you point at them. The buttons of a repeater's items and of the icon picker show their name.
- Press `/` to search a list and Escape to clear the search. The search box has a clear button too.
- Click the label of an active filter to change that filter. **Add filter** sits after the last label.
- Go: `form.NewCheckbox` accepts a `*bool` field too, for a column whose default the database sets.
- Give a filter that your team uses all day a button of its own beside the search with `promoted` (`Promoted` in Go). A table takes up to three, and each applies at once.
- The activity log also records changes to an account: a new password, email address, passkey or recovery codes, two-factor authentication turned on or off, acting as another user, and access tokens and connected apps. Each entry has the user and the IP address, and never a secret.
- Listen for `PasswordChanged` and `RecoveryCodesRegenerated` to know when a user changes their password on the profile or replaces their recovery codes.
- `EmailChangeRequested`, `ImpersonationStopped` and the events of access tokens and connected apps hold the IP address. `AccessTokenRevoked` also holds the token's name, and the events of connected apps the app's name (`ip` and `name` in Rust, `IP` and `Name` in Go).
- You can move a card on a board from its menu, with **Move to**.
- If a filter hides the card that you just moved on a board, the board tells you.
- You can use a board from the keyboard: the arrow keys move between cards, Enter opens one, and Space or X selects it. The shortcuts of a card's actions work on it too.
- Rust and Go: a relationship select in a [filter's form](https://halogenhq.dev/rust/docs/0.x/tables/filters#schema) searches the server as you type, as it does in a record's form.
- Go: if you write a renderer of your own, `RendererBundle.Serve` serves its files, compressed and with the right cache headers.
- Show a person's initials before their name with `avatar` (`Avatar` in Go) on a text column or a text entry. A person has the same color everywhere in the panel, and `avatarClass` in `@halogenhq/core` gives your own components that color.
- Show a square of color before the value of a select column with `color_with` (`ColorFunc` in Go, `colorUsing` in PHP).
- Your components can use more of `@halogenhq/react`: the parts of `Empty`, `Item` and `Progress`, as well as `Spinner`, `CardFooter` and `AlertAction`. `StatusBadge` takes `solid` for a filled badge.
- Checkboxes, radio buttons and switches that are off have a stronger edge, which you can color with the `--control` token. The edges of fields are softer. If your system asks for more contrast, every edge is strong.
- Go: `RepeatableEntry.ResponsiveColumns` sets how many columns an item has at each size, as in Rust.
- A section of a View page that holds one list shows how many items it has beside its heading.
- Draw a calendar's records in another color than your primary one with `color` on the calendar (`Color` in Go).
- Give each value of a text entry an icon with `icons` (`Icons` or `EnumIcons` in Go). Hide the label of a date range picker with `hidden_label` (`HiddenLabel` in Go, `hiddenLabel` in PHP).
- If you write a renderer of your own, `@halogenhq/core` has more of the work done: `./rich-editor`, `./rich-editor-collaboration`, `./chart-shape` and `./form-layout` are new entries, and `./table`, `./calendar` and `./chart` lay out what a list, a calendar and a chart draw.
- `make:halogen-plugin`, `make:halogen-theme` and `make:halogen-icon-set` also write a `CONTRIBUTING.md`, with the steps to test and release the package, and a `SECURITY.md`. If you copied the templates with `halogen:stubs`, run it again with `--force`, then repeat your own changes to them.

### Changed

- When a grouped list sums up one column, the total is in the group's heading instead of a row below its records.
- An empty tab says which tab it is, such as "No posts in Drafts".
- A list that fits on one page reads "4 venues" instead of "1 to 4 of 4".
- A sidebar item, a tab or a column's sort shows as chosen as soon as you click it, before the page loads.
- On a phone, the command palette fills the screen and has a close button. On a larger screen, it's wider.
- If you leave a form with unsaved changes, the panel's own dialog asks whether to discard them, instead of the browser's.
- A select that you edit in a table, and the range of a stat, look like text until you point at them or focus them. On a touch screen, they always show their box.
- An empty select reads "Choose an option", unless you give it a placeholder.
- A field's character count is on the same line as its helper text.
- A file field shows its limits on one line, such as "Up to 4 MB · 16:9 · at least 1200 px wide".
- An error toast stays until the user closes it. If one should leave by itself, set its duration. The same error twice shows one toast.
- After you ask for a password reset, the page tells you to check your email and lets you send the link again. It was a toast that left after five seconds.
- The card on the login pages stays in place from step to step. It only grows downward.
- The login page says "Log in with a passkey" instead of "Sign in with a passkey", and shows a failed passkey under its button. The message `auth.login.description` is gone.
- The error page of a record takes you back to its list, such as Posts, instead of the dashboard.
- With three recovery codes or fewer left, your profile warns you to make new ones.
- Each form on the profile is in a card of its own, with links to every section at the top.
- A notification in the bell's drawer shows its actions as links in one row, beside small buttons to mark it as read and remove it. **Clear all** is in a menu.
- Every button that confirms a deletion, a discard or the end of an app's access is solid red.
- A screen reader says which record each row, checkbox and menu of a list belongs to.
- The sidebar, assistant and notification buttons in the top bar show their name and shortcut when you point at them.
- If a record has tabs that lead to its View and Edit pages, the default View and Edit buttons leave the header. A button that your resource declares itself stays.
- The gray outline of a loading page only shows after 200 ms, so a fast page doesn't flash.
- The toast after a delete, a restore or an undone change names the record, such as "Comment deleted" above the comment's title. If you reworded `resources.deleted`, `resources.restored` or `resources.force_deleted`, use the same names under `resources.notifications`.
- The activity log says what someone did: "Restored" for a built-in action and "Ran Approve" for one of yours. Give yours words of its own with `past_label` (`PastLabel` in Go, `pastLabel` in PHP).
- The titles of dialogs, cards and sections have one size and weight, and the text of a small button is 14 px.
- In dark mode, buttons have the same thin edge as in light mode, so you can tell them from the fields beside them.
- A field that you can't change has a thin edge and no fill. A dashed edge always means a place to drop files.
- In a select that keeps an order, you can reorder what you chose by dragging, with the keyboard or with arrow buttons.
- On a View page, a short entry such as a text, an icon, an image or a progress bar takes one column instead of the whole row. Long texts, lists, code, repeated records and your own entries still take the row. Open each View page once, and give an entry the whole row again with `column_span_full` (`ColumnSpanFull` in Go, `columnSpanFull` in PHP).
- On a screen between 1024 and 1280 px wide, the sidebar shrinks to its icons while the assistant or a discussion is open.
- A wizard in a modal has its Cancel, Back and Next buttons at the foot of the modal.
- A group that you collapse still shows its totals, in its heading.
- In a table, a long text wraps at a readable width. The long name of a related record is cut, and shows whole when you point at it.
- A line or area chart draws the current day, week or month as a dashed line, and its tooltip says "so far".
- When a page from the navigation loads slowly, its title shows right away.
- A tree select marks the chosen record with a check mark, and shows where the keyboard is.
- In a narrow space, a calendar opens as a list of events. If you or your user chose a view, it opens in that one.
- On a phone, a record's card leaves out empty values and shows its badge at the start of its last line.
- With a mouse, a board's card shows its handle and checkbox when you point at it.
- On a dashboard with filters, Reset only shows once a filter is set, and Apply stands out less.
- A resource that you generate has a checkbox for a boolean column instead of a switch. Your existing resources don't change.
- The drop zone of a file upload looks like a field, and lights up when you point at it.
- A form shows beside its buttons whether it's saving, whether your changes are saved, and how many fields have an error. Click the number to go to the next one. Wizards and your own pages with a form show it too.
- If you reworded `resources.form.autosaving` or `resources.form.autosave_failed`, use `resources.form.saving` and `resources.form.not_saved`. Translate `resources.form.unreachable` too, which shows when the server can't be reached.
- Empty places in forms and discussions look like the ones in the rest of the panel.
- A form is at most 48 rem wide, and a select without a search 20 rem. A form with a column at the side, or a section of repeaters or editors alone, still fills the page. To let another form fill it, set `max_width` (`MaxWidth` in Go, `maxWidth` in PHP) to the full width.
- You can always click Apply under a list's filters. If you changed nothing, it closes them.
- A date filter names its two ends From and To, and marks the range that you chose with a check.
- Filters beside a list stay in view as you scroll, with Apply below them.
- **Display** has one list of a table's columns. Drag one to move it, or search when there are ten or more. The table changes at once.
- The sort menu says what the default order is, such as "Default (Stage, then Published at)".
- Saved views have a menu of their own, **Views**, at the end of a list's tabs or beside **Display**. It names the view that you're in and says when you changed the list since.
- You switch between a list, its board and its calendar from the toolbar. The **View** button is called **Display**.
- The switches for a list's layout and density, a form's languages and an image's shape look the same.
- When you select records, a bar over the table's header holds what you can do with them. It stays in view as you scroll, and Escape clears the selection. If you reworded `table.selection.select_all`, write `:count` for `:records`.
- A list with few records has no page size select. The sort icon of a column shows only when you point at it or focus it, unless the list is sorted by it.
- An image column shows a gray tile instead of a dash for a record without an image.
- The panel doesn't start if a resource's Delete buttons have different `delete_with` functions (`DeleteFunc` in Go). All of them used to run the row's. The Edit page has a Delete button by default, so [give it the same function](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade/0-7#checking-your-delete-buttons).
- Rust: if you build an `AssertionRequest` yourself, add the app's name as `client_name`.
- A board's cards are shorter. Their actions are in one menu, and dates have no time.
- The Filters button is beside the search.
- If you filter a board by its columns, the other columns are hidden.
- On a phone, the name of the environment, such as Staging, is in the sidebar.
- A password reset ends the user's access tokens and connected apps in every panel with the same user type, and tells them so. Changing the password on the profile keeps them. If a script must keep working, create its token as a user made for that script.
- Rust and Go: the panel doesn't start if a filter's form has a `unique` rule, a file upload, a hook that runs on a change, or an option with a form or a table of its own. No filter can use them, so remove them.
- The panel's texts are shorter, in English and in Vietnamese. Buttons say **Add existing** and **Remove** for linked records, **Duplicate** instead of Replicate, and **Delete permanently** instead of Force delete. If you reword or translate messages, or your tests look for them, see [the messages that changed](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade/0-7#renaming-the-messages-you-changed).
- In `@halogenhq/react`, write `size="default"` for `size="md"` on `Toolbar`. `loginLabel`, `watchSlowVisits` and `AutosaveStatus` changed too: see [updating your components](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade/0-7#updating-your-components).
- The panel's HTML has changed. If your CSS selects the panel's own classes or a `data-slot` attribute, use the [CSS hooks](https://halogenhq.dev/rust/docs/0.x/customization/design-tokens#css-hooks) instead. They are the same as before.
- The page sits in a frame beside a darker sidebar. Charts, stats and your own widgets sit in the same card as a page's sections, with a chart's filter and toggle in its header.
- A list is one card with its tabs, toolbar, rows and pages. If its tabs have badges and a chart stands above it, the counts show beside the chart.
- A row's action that has a label stays beside the row's menu at every width. If the table is too narrow, its columns scroll under the actions.
- On a phone, the actions of a list are in a bar at the bottom of the screen. On other pages, they move there once you scroll past the heading. A row above the cards selects the whole page.
- A form's buttons stay at the bottom of the window as you scroll, with the number of errors. On a phone, the page's other actions are there too.
- On a record's page, related lists sit below the main column, so the side column stays beside them.
- A record's discussion is as wide as the assistant, and opens from the bottom of the screen on a phone.
- In a page's header, actions are neutral whatever color you gave them. `danger` stays red.
- The chosen option of toggle buttons is filled with its color.
- A board's columns share one card, and so do the figures of a stats overview. A chart's legend is beside its heading.
- A calendar shows the whole title of an event, and its agenda groups events by day. On a phone, dots mark the days with events. Tap a day to open it.
- When a dangerous action asks you to confirm, the focus starts on Cancel. On a phone, the question opens from the bottom of the screen. It has an icon only if the action sets one.
- You can resize the assistant, which starts at 400 px wide. Its answers list records by title and badge.
- A record that opens in a modal uses its form's `max_width` (`MaxWidth` in Go, `maxWidth` in PHP), unless the action sets a width of its own.
- Each filter of a dashboard shows its label inside its control.
- A section with several date and time inputs names their time zone once, after the last one. On a phone, joined toggle buttons fill the width of their field.
- The link in a verification email opens a page of the panel, so it works in every language. In Go, you can remove the `verification.verify` route from your application. In Rust, `auth.discover("halogen")` in `with_auth` can take the place of your own verification page, which keeps working if you leave it.
- A page's title uses all the room beside its actions before it wraps.
- On a touch screen, you can tap anywhere on the row of a checkbox or a radio button.
- A script that runs a bulk action through the HTTP API must [send a `selection`](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade/0-7#sending-a-selection-to-a-bulk-action). Without one, the answer is a `422`. It was a `200`, although nothing ran. An empty selection still answers with a `200`.
- If you read the page props yourself, `headerActions` and an infolist's actions hold only the actions that the user sees. A table has an `importer` or `exporter` only if the user may use it and the list has a button for it.

### Removed

- A confirmation without a description shows only its heading. The message `actions.modal.confirmation` is gone: set `modal_description` (`ModalDescription` in Go, `modalDescription` in PHP) on an action that needs a sentence.
- Remove `column_manager_layout` and `column_manager_columns` (`ColumnManagerLayout` and `ColumnManagerColumns` in Go). A table's columns are always in one list under **Display**.
- The panel uses the token names of shadcn/ui, and Halogen's own names are gone. In your CSS, write `--destructive` for `--danger`, `--muted` for `--inset` and `--row-hover`, `--control` for `--border-strong`, `--header-height` for `--topbar-height`, and `--spacing` for heights, gaps and paddings. Remove the names that end in `-hover` or `-subtle`. A theme in a package must set its contract version to 3. The [upgrade guide](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade/0-7#replacing-the-tokens) lists every token.
- The Tailwind classes that Halogen added, such as `bg-inset`, `p-page`, `text-small` and `section-card`, are gone. In your components, write Tailwind's own, such as `bg-muted`, `p-6` or `text-xs`, or use a component of `@halogenhq/react`, such as `Section`. The [upgrade guide](https://halogenhq.dev/rust/docs/0.x/prologue/upgrade/0-7#replacing-the-classes) lists them.
- Go: `BindGroup` is gone from `*navigation.Group`. Remove a call to it.

### Fixed

- The search box of a list that searches more than two columns reads "Search", since their names were cut off.
- The sidebar scrolls to the current page's item when it's out of view.
- The command palette finds pages that are nested under another item of the navigation.
- A long record title leaves room for the other breadcrumbs. On a phone, only the back arrow stays if the title doesn't fit.
- A form with several languages makes clear which one you're writing in.
- On a phone, the arrow of a collapsible section with actions stays in the corner.
- The fields of a form no longer show through the bar with its buttons.
- If the connection drops while you edit a value in a list or run an action, the panel says that nothing was saved.
- A section or a tab of a View page uses the number of columns that you set on it.
- A form that you can only read shows times as lists do, puts a space before a unit such as "min", and shows one dash for an empty group of fields.
- A select with a search says when it finds nothing, when it's loading and when its options can't be loaded.
- When you type in a select that already has a value, you search instead of adding to the old text.
- The first column of a table with checkboxes no longer gets too narrow when it has a summary.
- The headings of a table show every column that the list is sorted by, with a number when there are several.
- The dialog that creates or edits a select's option puts you in the first field to fill.
- The list of a select is as wide as the select, and its options line up.
- The buttons of the import and export dialogs stay in view when there are many columns.
- A button keeps its width while it waits for the server.
- Buttons in the top bar, in dialogs and in dark mode show when you point at them and while their menu is open.
- A short dialog no longer has a line above and below its text.
- A link or a tab that you reach with the keyboard shows one outline instead of two.
- The lines between a table's rows also show under columns that stay in place as you scroll.
- The list of keyboard shortcuts includes the sidebar's, and no longer says that a page has none when its rows have some.
- A record that opens in a modal opens at once, and its fields fill in when they arrive.
- A list that loads more records as you scroll has no extra gap under its toolbar.
- The table of a chart's data scrolls inside the chart, so opening it no longer stretches the widgets beside it.
- The names of the command palette's groups line up with its rows.
- Three stats fit in one row on a narrow page. A stat left alone in the last row fills it.
- In high contrast mode, you can see which view of the calendar is open.
- The command palette no longer says that nothing matches when it has found pages or actions.
- An empty text input with a copy button no longer looks disabled.
- The sidebar fades at its edge when there's more to scroll to. On a phone, the tenant switcher is as wide as the menu.
- On a phone, the fields of a repeater's table are stacked under their labels instead of cut off.
- On a phone, a list keeps the Filters button beside its search. The rest of the toolbar opens from an icon.
- If a save finds a mistake in a closed tab, the form opens that tab and takes you to the field.
- When a save fails, the reason shows beside the form's buttons, with **Try again**. The form no longer says that you're offline when only the server can't be reached.
- A select, radio buttons, toggle buttons, an icon picker or a date picker for a column that can't be empty is marked as required. If you leave it empty, the message says so instead of calling the value invalid.
- A list of options says when nothing matches your search. On a phone, its search is one field.
- When you add or remove a rule in the query builder, the focus goes to the new rule or to the next one.
- In a list with tabs, a filter that takes several values no longer shows all of its options as checked.
- A filter that searches the server shows the name of the option that you chose, instead of its key, before you apply it.
- On a phone, you can scroll to all of a list's tabs.
- If a list loses a filter, an option, a tab or a search while you have every matching record selected, a bulk action runs on none of them. It ran on more records than you saw. The HTTP API, the MCP server and the assistant say which filter is gone.
- Rust and Go: you can duplicate a record that has files or attached images. The copy starts without them. It failed with a `422`.
- Rust and Go: a widget with `cache` (`Cache` in Go) keeps separate data for each page and time zone.
- Rust and Go: a stat shows every digit of a very large whole number.
- Rust: a notification with an action fails to send if the action's URL is neither relative nor `http` or `https`, as in Go and PHP.
- A form's action that asks for your password opens the page to confirm it, instead of an error toast.
- The release workflow of a new theme from `make:halogen-theme` publishes without npm's cache. In a theme that you already have, set `package-manager-cache: false` on the `setup-node` step of `.github/workflows/release.yml`.
- When you undo what the assistant did, the conversation says so and the assistant knows about it. **Undo** goes away once you've used it, or after ten minutes.
- An AI app that runs an action without choosing a record gets the error `empty` instead of `not_found`. If it chooses the wrong kind of target, the error says what the action runs on.
- A bulk action, a detach or a dissociate accepts a record's key only as Halogen writes it: `7`, not `07` or `+7`. In Go, the same record could run twice. If you select every match but leave out more records than one run may take, the run is refused. In Rust, some of the records that you left out were still included.
- Dropping a card on a board no longer opens its record, and dragging one in Safari no longer selects text.
- On a phone, you can drag a card to any column of a board. The board scrolls when you reach its edge.
- A screen reader hears the right number of cards in a board's column, and only the keys that work there.
- Escape clears the selection on a board, a calendar and a list of cards.
- On a phone, a page of a record, such as a post's comments, shows the record's name above its heading.
- On a touch screen, the buttons of the top bar and the links on a card are larger, at least 44 px.
- You can click anywhere on a record's card to open it, not only on its text.
- Rust: the headings and descriptions of `FiltersSection` and the heading of a `ColumnGroup` are in the language of each user. They were in the language that the panel started in.
- Rust: a resource over a store without a View page shows its private files on the edit page to everyone who may view the record.
- On a phone, the filters' heading, Close and Apply stay in view while you scroll through the filters.
- A date filter in a narrow column no longer cuts off its dates.
- The command palette fits on a phone held sideways.
- A number field fits a long placeholder.
- Press Enter on a table's row to open its record.
- Rust: a shared draft that holds an image can still be saved after a save that couldn't update the draft. Every later save was refused.
- Rust and Go: a field of your own in a filter's form gets its value in the type that it declares, such as a number, instead of as text.
- The rich editor keeps every image that you attach. Each one used to replace the one before.
- The keyboard goes to the step that you open in a wizard and to the filter that you add. It returns to the button that you came from when you close New token or Add passkey. A discussion stays open when you post in it.
- A long key or value in a key-value entry wraps, a long choice in a select ends in an ellipsis, and the selected tab stays fully visible.
- The error page says when the page has expired, and which tenant has no subscription, instead of "Something went wrong".
- A table that fits no longer scrolls sideways, and text no longer shows through the columns that stay in place on a colored row. The names of groups and summaries line up with the cells.
- What you add with a render hook keeps a space from what stands beside it, everywhere in the panel.
- In a form, a select's prefix and suffix are inside its box, the end of a date range is marked when it has an error, and the texts of a file field stay readable beside an error.
- When the rich editor is narrow, the buttons of its toolbar that don't fit are in a menu.
- A long name wraps or is cut inside a confirmation, a select's chip and an actions menu instead of running over the edge.
- "Return to your account" works while the page that you leave is still loading.
- The page no longer jumps when the figures of a stats overview load.
- Your own wide buttons no longer squeeze a page's title or hide the top bar's buttons on a phone. Beside a title they wrap, and in the top bar they scroll.
- With server rendering, a page no longer loses parts that it already shows if you change something before it has fully loaded.
- A screen reader reads the name of a built-in action in a cell, such as Edit, in the panel's language.
- Go: an error page outside a tenant shows no navigation.
- Rust: Delete in a relation manager doesn't ask you to confirm if the record can be restored. The toast has Undo.
- Rust: an action with `authorization_tooltip` or `authorization_notification` also says why it's refused in a relation manager.
- Rust and Go: if you leave a page while it loads, the next one no longer waits 10 seconds or says that the panel is busy.
- On a 320 px screen, the link back keeps its title in the top bar. The assistant's button leaves the bar there. Open the assistant from the command palette.
- On Safari, a page that you leave no longer says for a moment that a part didn't load, even when that part starts loading after you left.
- Rust and Go: a login, a password confirmation, an emailed code, an upload or a queued action that the user interrupts no longer blocks the next one. A queued action that runs one at a time could stay blocked for a day.
- Go: An impersonation ends in every panel once the admin may no longer open the panel where they started it.
- In a row of stats, the lines stand all beside their figures or all under them. One long figure no longer moves only its own.
- As you scroll a wide table sideways, no sliver of a column shows past the pinned actions.
- A form may have one rich editor or upload for the create page and another for the edit page, both writing the same column.
- The sidebar marks one item as current: on the page that your own item links to, that item instead of the resource's.
- After a save, text that another user writes in a collaborative field starts no autosave, which could make their own save a conflict.

[0.7.0]: https://github.com/halogenhq/halogen/compare/v0.6.3...v0.7.0

## [0.6.3] - 2026-12-24

### Fixed

- The registration page keeps the login page's space between its button and the link below it. What a render hook adds beside the form of the password reset pages keeps it too.
- Stopping an impersonation or logging out while the page still connects asks for none of the previous user's realtime channels.
- Safari shows no "This part didn't load" on a page that you leave while it still loads.
- Nothing covers or cuts what it sits beside in a color's copy button, the rich editor's table toolbar, long provider names on the login and confirmation pages, an app's name on the consent page and the set-up page of multi-factor authentication. An upload's error leaves its good files alone, a fused group's rings leave out its helper texts, a table whose columns are all pinned has no shadow at its end, a collapsible section in the rich editor has one marker, and a repeatable entry's records stand apart. What a render hook adds by the page's heading and sub-navigation keeps off its neighbors, and at the body's end it leaves the page its width.

[0.6.3]: https://github.com/halogenhq/halogen/compare/v0.6.2...v0.6.3

## [0.6.2] - 2026-12-24

Upgrade from 0.6.1 in [Rust and Go](https://github.com/halogenhq/halogen/blob/v0.8.0/docs/prologue/upgrade/0-6.md#moving-from-061-to-062-from-0-6-1). There is no migration.

### Security

- A password field in the items of a `Repeater` or a `Builder` over a JSON column stays out of the edit and View pages, the HTTP API, `get-record` and the answer to a save that another one overtook, as a password field of the form itself does. Each item has a `_key` in its place. A save that sends the key with a blank password keeps the stored one, which it removed. A script that sends such a list back must send the keys: [Passwords in the items of a list](https://github.com/halogenhq/halogen/blob/v0.8.0/docs/prologue/upgrade/0-6.md#passwords-in-the-items-of-a-list).
- The `visible_for` and `editable_for` (`VisibleFor`, `EditableFor`) of a field in a query filter's form hold on the list. It offered every user the field and filtered by its value. This affects filters whose form has a field with one of them.

[0.6.2]: https://github.com/halogenhq/halogen/compare/v0.6.1...v0.6.2

## [0.6.1] - 2026-12-24

Upgrade from 0.6.0 in [Rust and Go](https://github.com/halogenhq/halogen/blob/v0.8.0/docs/prologue/upgrade/0-6.md#moving-from-060-to-061-from-0-6-0). There is no migration.

### Security

- A password field in a repeater's or a builder's item is masked wherever a write's changes are told: its events, the activity log with its pages and restores, and the assistant's card. A list in a JSON column reads `[redacted]` as a whole once an item takes a password, and related records do once a password of theirs changed. So does a password field over a column that the model serializes. Entries that an earlier release stored show masked too, but the table still holds their values: [Passwords in an older log](https://github.com/halogenhq/halogen/blob/v0.8.0/docs/prologue/upgrade/0-6.md#passwords-in-an-older-log).
- Go: the value of a password field's column stays out of the edit and View pages, the HTTP API, `get-record` and the answer to a save that another one overtook, as in Rust. A blank field still keeps the stored value.
- A private image in a row's expansion and in an action's modal shows only to a user whom the policy lets `view` the record, as in an image column. It covers an `ImageEntry` and the images of a `TextEntry` with `file_attachments_disk` (`FileAttachmentsDisk`), inside a `RepeatableEntry` too.
- Go: on the edit page, a `TextEntry` with `FileAttachmentsDisk` shows its private images only to a user whom `View` allows.
- Go: a list that the HTTP API, the MCP server or the assistant reads answers `null` for a private image of a record that the user may not `View`, as in Rust. It answered the image's path.
- The Activity page shows a record's entries only to a user whom both `view` and `view_activity` (`ViewActivity`) of its policy allow. It asked `view` alone.
- Under a tenant, the Activity page shows an entry of no record and no tenant, such as a login or a password reset, only if its user may access the tenant. It showed those of every user of the panel. The entries of a user who left the tenant or whose account is deleted don't show either.
- Under a tenant, the Activity page's filter by user offers only the users who may access the tenant. It offered every user with an entry in the panel. The filter searches the users by name, and a user that it doesn't offer matches no entry.
- A panel that trusts an identity provider only takes the provider's grants for the panel at `APP_URL`'s scheme, host and port, with the panel's domain in place of the host if it has one. It took those for whichever of the application's hosts the request named. This affects panels that set `HALOGEN_MCP_IDP_ISSUER`, whose `APP_URL` must be the panel's public address.
- The outcome of a bulk action that runs through the HTTP API or an AI client has a record's title only if the user may view that record. It had the title of every record on their list. In Rust, a run on the queue also named the records to a token without the `read` scope. This affects resources that open a bulk action to the API or to AI and whose policy lets a user list a record but not view it.
- When a user's new consent to an app adds a tenant and leaves out a scope that the app had, the tokens it had before stop working, and a refresh never keeps a scope that the consent lacks. This affects panels with tenants and an OAuth server.
- The consent page of an app that registered itself shows the host that the user is sent back to. It showed that of the first address that the app registered. This affects panels that turn on dynamic client registration.
- The docs say how long an identity provider's grant lasts: a token keeps its scopes until it ends, within the hour, even if the provider allows less since. **Revoke** on the profile page stops it at once. This affects panels that set `HALOGEN_MCP_IDP_ISSUER`.
- When several panels keep their OAuth connections in the same tables, each one lists, disconnects and refreshes only its own. They shared them. In Rust, an `OauthStore` written by hand must implement `revoke_consent_at` and `revoke_tokens_at` for this. Without them, a disconnect still ends the app's access at every panel.
- Go: the assistant's card for deleting a record names the record only if the user may view it. Otherwise, it shows the record's key.
- Some AI apps must connect once more. This affects a panel with a tenant domain and no domain of its own, if `APP_URL` has a path, capitals in its host or its scheme's default port.
- Without a subscription, a tenant is offered no record of a resource that needs one, wherever a select or a filter of another resource offers it. Filters, select columns, boards, actions' forms and relation managers offered it. This affects panels with tenant billing where only some resources need a subscription.

### Fixed

- A connected client that registered itself shows every host that it may send the user to, instead of the first one.

[0.6.1]: https://github.com/halogenhq/halogen/compare/v0.6.0...v0.6.1

## [0.6.0] - 2026-12-23

Upgrade to 0.6 in [Rust and Go](https://github.com/halogenhq/halogen/blob/v0.8.0/docs/prologue/upgrade/0-6.md). It runs on Laravel 0.5.

### Progress bars

A bar fills toward a maximum in a table's `ProgressColumn`, in a View page's or a form's `ProgressEntry` and on a stat with `target` (`table.NewProgressColumn`, `entries.NewProgressEntry` and `Target` in Go). Its value is a number column or the count or sum of related records, its maximum another column, a fixed number or a function of the record, and `thresholds` or `lower_is_better` color it by its share. A user from whom the panel keeps the maximum's column sees the value alone. [Progress column](https://halogenhq.dev/rust/docs/0.x/tables/progress-column).

### Relation managers over every relation that lists records

A relation manager works over a has-many-through, a morph-many, a morph-to-many or a morphed-by-many relation, in Rust and Go. A morph-many manager associates through its `morph_to`, a morph-to-many one attaches with its join row's form, and a has-many-through one lists, views and runs actions. `make:halogen-relation-manager` and `make:halogen-resource --generate` write them. [Relation managers](https://halogenhq.dev/rust/docs/0.x/resources/managing-relationships).

### Files leave with their record

A delete for good deletes the record's uploaded files once it commits: those of its file fields, of their repeaters' and builders' items and of its rich text and Markdown attachments. A soft delete, its undo and a rolled back delete keep them, and so does a file that another row of the panel's resources holds. Set `without_deleting_files_with_record()` (`WithoutDeletingFilesWithRecord()`) on a field whose files something else uses, and take out an `after_delete` that deleted them. [Files of a deleted record](https://halogenhq.dev/rust/docs/0.x/forms/file-upload#keep-or-remove-stored-files).

### Security

- `ReplicateAction` asks the policy for `view` on the record as well as `create`, and a copy leaves out the related values whose fields the user may not see or change
- Rust: the modals of a relation manager's Edit and View follow the action's `visible_with` and `disabled_with` on each record, as its other actions do.
- Rust: a cell links to the URL of `url_with` only when the URL is relative or an `http`, `https`, `mailto` or `tel` one, as in Go and as an entry does. The row's own link takes any other.
- Go: a collaborative draft nests at most 100 levels, as in Rust. A deeper update answers a `422`.
- Associate, Dissociate and their bulk runs in a relation manager refuse a record whose form is locked, with the lock's reason.

### Added

- A user deletes their own account from the profile, in Rust and Go: `account_deletion()` and `account_deletion_for(ability)` (`AccountDeletion` and `AccountDeletionFor` in Go) ask for a recent confirmation, hand the user's records over in the deletion's transaction through `HasAccountDeletion` (`OnAccountDeletion` in Go), dispatch `AccountDeleted`, log the user out and lead to the login page. A policy's denial shows its reason in the section.
- A passkey signs its user in from the login page, in Rust and Go: `passkey_login()` (`PasskeyLogin` in Go) adds **Sign in with a passkey** and the browser's passkey autofill in the login field, under the login's timebox and its network's limit of failed logins. The sign-in passes the second factor, since the passkey proves the device and its fingerprint, face or PIN. The profile asks the device to keep each passkey it adds, and `/.well-known/passkey-endpoints` points password managers at the profile. The contract's `AuthLoginProps` takes `passkeyLoginUrl`. The Forge's staff sign in with their passkeys. [Sign in with a passkey](https://halogenhq.dev/rust/docs/0.x/users/multi-factor-authentication#sign-in-with-a-passkey).
- `environment_indicator()` (`EnvironmentIndicator()`) shows the environment's name, such as "Staging", in the top bar and on the guest pages, and nothing in production, and `environment_indicator_with` (`EnvironmentIndicatorFunc`) picks each environment's label and color.
- A compared stat's `ranges` (`Ranges`) lets the user pick the last days, the month so far or the year so far, and its comparison follows the pick.
- A file that the disk keeps when its record is deleted dispatches `FilesNotDeleted` and shows in the activity log.
- The panel's translations word the events that the application writes in the activity log, under `activity.event.<event>`.
- Go: `Panel.Records` opens a resource's reads, writes and actions to the application's own code and to plugins, and `panels.Panel(ctx, id)` finds a panel outside its requests.
- Go: `make:halogen-resource --generate` writes the fields, columns and filters that Rust's writes, and `make:halogen-relation-manager` takes `--generate`, short `-G`.
- Restore an earlier value from a record's timeline, in Rust and Go: `restorable` on `#[halogen::resource]` (`Restorable()` in Go) offers **Restore** on an entry that kept old values, for the whole change or one field. The preview reads the record as it stands in the stale save's merge dialog, and the restore runs through the resource's update, with its policy, field access, validation, hooks and version check. A secret, a file, a relationship, a value that the entry didn't keep and a field that the reader can't write are refused, each under its field. The restore's own entry, `values_restored`, names the entry it restored from. The contract's `ActivityEntry` takes `restoreUrl` and `restoredFrom`, `ActivityChange` takes `restorable`, and `ActivityRestorePreview` and `ActivityRestoreWrite` describe the restore's routes. The activity log's table takes a `restored_from` column and its store a `find` ([upgrade](https://github.com/halogenhq/halogen/blob/v0.8.0/docs/prologue/upgrade/0-6.md#adding-a-column-to-the-activity-log)). The Forge's editors restore a post's headline and teaser, and its admins a colleague's details. [Restore an earlier value](https://halogenhq.dev/rust/docs/0.x/resources/activity-log#restoring-an-earlier-value).
- A select of time zones, countries, currencies or languages, in Rust and Go: `Select::time_zone(User::timezone)`, `country`, `currency` and `language` in Rust, and `form.NewTimeZoneSelect(&u.Timezone)`, `NewCountrySelect`, `NewCurrencySelect` and `NewLanguageSelect` in Go. Each writes the standard's code, checks it on the server and shows its name in the viewer's language, a time zone with its offset. `only` offers some codes and `preferred` puts some first. `country_name` (`CountryName` in Go) and its like show a code's name in a `TextColumn` or a `TextEntry`.
- **Previous record** and **Next record** on the Edit and View pages, on `K` and `J`, lead through the list that the page was opened from, in Rust and Go: its tab, search, filters, sort and group, or its lens, under the same scope and policy, with the record's place in it. The record's link carries the list in `list`, and a save keeps it. `without_record_navigation` (`WithoutRecordNavigation`) turns it off for a resource. The Forge's moderators work the pending comments with it. [Move through the list](https://halogenhq.dev/rust/docs/0.x/resources/viewing-records).
- A list shows its records on a board, in Rust and Go: `Table::board(Board::new(Post::stage))` (`table.NewBoard(&p.Stage)` in Go) adds a column for each value of an enum or for each related record, and a card dragged to another column, by the pointer or the keyboard, writes the value. `can_move_with` (`CanMoveFunc`) refuses a move with a reason. [Board](https://halogenhq.dev/rust/docs/0.x/tables/board).
- A list shows its records on a calendar, by month, week, day or as an agenda, in Rust and Go: `Table::calendar(Calendar::new(Meetup::starts_at).end(Meetup::ends_at))` (`table.NewCalendar(&m.StartsAt).End(&m.EndsAt)` in Go). A record dragged or resized, by the pointer or the keyboard, saves its times, and a selected slot opens Create with them. `CalendarWidget` puts one on a dashboard. [Calendar](https://halogenhq.dev/rust/docs/0.x/tables/calendar).
- A sparkline of related records over time in a list and on a View page, in Rust and Go: `SparklineColumn::trend(Customer::orders, Order::placed_at).per(Interval::Month).last(12)` and `SparklineEntry` (`table.NewSparklineColumn(&c.Orders, "placed_at")` and `entries.NewSparklineEntry`) read every record's values in one query, and `loaded` (`NewLoadedSparklineColumn`) takes them from elsewhere.
- A peek at a related record, a card that hovering, focusing or pressing a relationship's value opens, in Rust and Go: `TextColumn::relationship(Comment::post, Post::title).peek()` and `TextEntry`'s `peek` (`Peek`) draw the infolist of the related resource under its policy, and `peek_with` (`PeekFunc`) chooses its entries.
- An icon picker, in Rust and Go: `IconPicker::new(Category::icon)` (`form.NewIconPicker(&c.Icon)`) finds an icon by name among the panel's icon sets and Lucide, or those of `only` (`Only`), and stores its name, which `IconColumn` and `IconEntry` draw without a mapping. A name that nothing draws is a `422`.
- In Go, the development server's `describe-resource` gives `jsonSchemas`, the JSON Schemas of what a resource takes to create and update a record, filter the list and run each action, as in Rust.
- Go: a `numeric.Decimal` column takes a sum, an average and a range, and a number constraint of a query builder.
- A component or a page that throws, or whose code doesn't load, shows a notice with **Try again** in its place, and the rest of the panel goes on.
- Rust: `add_export_with` and `add_import_with` give the Export and Import buttons and their dialogs words and an icon of their own.
- `LoginFailed` and its line in the log say why a login was refused: wrong credentials, a user whom the panel denies, or the login page's own check. A refused login with a passkey dispatches it too, and one over its limit dispatches `Lockout`. The login page still says the same to everyone.
- `SecondFactorChanged` follows a user who turns a second factor on or off, or adds or removes a passkey, and `SecondFactorFailed` a wrong answer to the login's second step. Both name the user, the factor and the address, and are written to the log.
- In Go, `EnumLabels`, `EnumColors` and `EnumIcons` give each constant of an enum type its label, color and icon from its own methods: text and icon columns and entries, toggle buttons, a select's icons, a board and a group. `make:halogen-resource` writes them.
- A table's group may start folded: `Group::collapsed` in Rust and `Collapsed` in Go open the list on the groups' titles alone.
- In Go, `ValidationMessage` replaces the message of every text rule: `form.RuleKindAlphaDash`, `form.RuleKindStartsWith`, `form.RuleKindUUID` and the rest.
- `make:halogen-user` takes the columns that a panel's access rule may read: an enum such as `--role`, which it asks for, and a boolean such as `--is-admin`. It keeps no user whom every panel turns away, unless `--force` is given. In Rust, run `halogen:install` again after deleting `src/console/make_halogen_user.rs` to get it, and call `halogen::can_open_a_panel` from a command of your own.
- In Go, `halogen:down` puts every panel in maintenance mode, with `--retry`, `--refresh`, `--secret` and `--with-secret`, and `halogen:up` brings them back. The readiness route, the HTTP API and the MCP server answer `503` meanwhile.
- A label, heading or button that the application words in English shows its translation from Laravel's `lang` files, and a panel's language may take Halogen's own messages from the same file.
- `halogen:lang <locale>` adds Halogen's messages to the application's `lang/<locale>.json`, to translate.
- `halogen:doctor` lists the texts that a language of the panel leaves in English.
- Rust: `TagsInput::default` and `default_with` start the create page with tags
- Rust: `icons`, `colors` and `labels` of an icon entry, a text entry and a text column map the items of a list column
- Rust: a model's resource takes `without_create_page`, `without_edit_page` and `without_view_page`, as a store's does
- Go: a relationship select loads more records as the list scrolls to its end
- Rust: a record page's `submit_label` changes the text of its save button
- Go: `RecordPage.URL` returns the address of a record's page
- Rust: `Panel::without_split_global_search_terms` searches every resource for the whole phrase
- In Go, a built-in action shows on some records alone, as in Rust: `VisibleFunc` on `NewEditAction`, `NewViewAction`, `NewDeleteAction`, `NewReplicateAction`, `NewRestoreAction`, `NewForceDeleteAction`, `NewDetachAction`, `NewDissociateAction`, their bulk actions and `accounts.NewImpersonateAction`. A run on a hidden record is refused.
- A typed URL for a record's relation page: `CustomerResource::relation_url::<OrdersRelationManager>(&customer.id)` and `relation_url_in` in Rust, `RelationURL` and `RelationURLIn` in Go.
- A policy may declare `replicate` (Go: `Replicate`) to limit which records are copied, beside `view` and `create`

### Changed

- **Breaking:** Rust: a resource without pages refuses `ApiAccess::input` at boot, as in Go, and names its input with `input = ..` on `#[halogen::resource]`.
- Rust: a resource may declare its `table` without a `form`, as in Go, and its Create and Edit pages have no fields.
- A select, a radio, toggle buttons or a checkbox list that starts with a value that none of its fixed options holds, or that it disables, fails the boot, in Rust and Go, since no create could save it: add the option, or start with another.
- **Breaking:** `J` and `K` open the next and the previous record on the Edit and View pages, so an action of their header that binds either alone fails the boot, in Rust and Go. Give the action another key, or set `without_record_navigation` (`WithoutRecordNavigation`) on the resource.
- The docs explain every method that an application calls, in plain sentences, with a sample in Rust and Go and a live demo of what it changes on screen. They have a menu of their own subjects, with a page for each field and column. Old addresses have moved.
- In Rust, the rows of a relation manager without `record_actions` have a menu of Edit and Delete, as the rows of a resource do.
- In Go, the rows of a record store have a menu of the actions that the store supports, and Delete runs on selected rows, without `ToolbarActions`.
- The panel asks before an unsaved form is left, and before a modal with a changed form closes. `without_unsaved_changes_alerts()` (`WithoutUnsavedChangesAlerts()` in Go) turns it off and replaces `unsaved_changes_alerts()` (`UnsavedChangesAlerts()`). The contract's `Panel` takes `withoutUnsavedChangesAlerts` in place of `unsavedChangesAlerts`. [Warning before leaving a form](https://halogenhq.dev/rust/docs/0.x/forms/drafts-and-autosave#warning-before-leaving-a-form).
- In Rust, the toast of an `undoable` action offers the run's own `undo`, as in Go.
- An AI client gets the error `refused` with its reason for a record whose form is locked, or that a hook or an action refuses with a `409`. `stale` is left for a record that changed. The HTTP API answers such a delete or action with that `409` in Rust, where it was a `412`.
- In Go, a relation page's address has the relation's name with dashes, such as `/admin/meetups/6/agenda-items`, as in Rust.
- In Go, `form.Labeled` moves to `i18n.Labeled`, beside `schema.Colored` and `schema.Iconed`.
- In Go, creating or revoking an access token in your own code dispatches its event, and `AccessTokens.Revoke` takes who revokes it before the token's user, as in Rust.
- The panel fails to start for a slider whose ends leave it no room, a table with two columns of one name, a list that polls more often than once a second, two sparklines of one relationship and date, an entry's action that the resource doesn't run, a check for missing files without a disk, and a shorter create form without a required column. Rust and Go check all of them.
- In Go, a form refuses an entry that shows related records, as it does for their summaries. Put it in the infolist.
- A panel's request sets the framework's locale, so `lang::get!` (`lang.Get` in Go), a mail and a job that an action dispatches follow the panel's language rather than `APP_LOCALE`.
- A form setter called again follows one rule in both languages: a single value such as `max_length` or `MinDate` replaces the first, on the page and on the server, and a list such as `swatches` or `suggestions` adds to it
- A select has one message of its own, `empty_message` (`EmptyMessage` in Go), shown when there is no option to choose or a search finds none. It replaces `no_options_message` and `no_search_results_message`. `loading_message`, `searching_message` and `search_prompt` are gone: `placeholder` invites the user to type, and the panel's translations hold the rest.
- Rust: a relation manager's own `header_actions` shows only what it lists: add `add_export()` and `add_import()`
- A long form in a modal scrolls between its heading and its buttons, which stay in view.
- The script that renders pages on the server, some 2.4 MB, is in the binary only when the application asks for it: with the `ssr` feature of `halogen-react`, or by passing `ssr.Module()` of `halogenhq.dev/halogen/react/ssr` to `SSR` in Go.
- A record that a bulk action fails on with a client error, such as a `409`, shows the error's message as its reason, as the whole run already did in Rust.
- A notification that no `preferred_locale_with` words is in the language that the user's own `Receives::preferred_locale` gives.
- The installer's question about starring the repository defaults to No, in Rust and Go.
- Halogen's own emails are in the language of whoever reads them, which `preferred_locale_with` or `PreferredLocaleFunc` picks. Their texts are messages of Halogen's, so you may change or translate them.
- A user who can't create records is offered the `write`, `delete` and `actions` scopes, for an access token and on the OAuth consent page, when the policy lets them update, delete or run an opened action on one of the 100 latest records they reach. They were offered `read` alone.
- Rust: a panel whose relation manager shows `ReplicateAction` in its rows fails to boot, as in Go
- **Breaking:** Go: `accounts.EmailChangeLink`, the mail that confirms a changed address, is `accounts.EmailChangeVerification`, as in Rust.
- **Breaking:** Rust: `halogen::auth` is `halogen::accounts`, as in Go, and `ProviderActions` is `MultiFactorAuthenticationProviderActions`.
- Halogen runs on Laravel 0.5 in both languages, and needs `laravel-rust` 0.5.0 or `go.laravel.com` v0.5.0.
- **Breaking:** Rust: `HasPasskeys` written by hand takes `find_for_passkey_login`, which finds the user of a passkey, and `passkey_user_type`, the name of the user's table. The derive writes both. A device keeps a passkey for each type of user of an application, and the passkeys that 0.5 registered keep working.

### Removed

- The typed catalogs: `#[derive(Catalog)]`, `Panel::catalog` and `Panel::catalog_translations` (`i18n.NewCatalog`, `Catalog` and `CatalogTranslations` in Go). An application and a plugin translate their own texts in Laravel's `lang/<locale>.json` files, by the English text.
- `without_dark_mode`, `force_dark_mode` and `without_max_items_for_processing` (`WithoutDarkMode`, `ForceDarkMode` and `WithoutMaxItemsForProcessing` in Go). Set `default_theme_mode` with `without_theme_switcher`, and a higher `max_items_for_processing`.
- `hours_step`, `seconds_step`, `default_focused_date` and `without_closing_on_date_selection` of the date pickers (`HoursStep`, `SecondsStep`, `DefaultFocusedDate` and `WithoutClosingOnDateSelection`), and `without_option_label_wrapping` of a select (`WithoutOptionLabelWrapping`).
- `without_item_label_truncation`, `without_block_label_truncation`, `without_block_numbers`, `block_picker_columns`, `block_picker_width` and `add_action_alignment` of the repeater and the builder, and the same setters in Go.
- `sticky_modal_header`, `sticky_modal_footer`, `modal_alignment`, `slide_over_position` and `dropdown_width` of actions and groups, `open_record_url_in_new_tab` of a table, and the same setters in Go.
- `login_route_slug`, `registration_route_slug`, `request_password_reset_route_slug` and `reset_password_route_slug` (`LoginRouteSlug`, `RegistrationRouteSlug`, `RequestPasswordResetRouteSlug` and `ResetPasswordRouteSlug`). The account pages are at `/login`, `/register`, `/forgot-password` and `/reset-password` under the panel.
- **Breaking:** Go: the methods and constants of `ai`, `i18n`, `navigation` and `richcontent` that only the panel called are private. The upgrade guide lists each.
- **Breaking:** Rust: the readers of fields, columns, actions and relation managers, and the constants, that only the panel used are private. The upgrade guide lists each.

### Fixed

- A page's widgets that draw nothing, such as a stats overview without figures, leave no gap.
- Go: the HTTP API sends no `ETag` for a resource `WithoutVersionCheck`, as in Rust.
- Go: the panel boots with what `--generate` writes over a bool, a column with a database default, or an `OrderItem` beside an `Order` with `Items`.
- Go: the `halogen.*` spans cover an export, a reorder, the global search and an imported row's check, query and write, as in Rust.
- Rust: `--generate` writes a text input and a column for a `Decimal`, as in Go.
- In Go, a create checks the value of a `Default` or a `DefaultFunc` against its field's rules, as in Rust. It wrote the value unchecked where the request left the field out.
- In Go, a `Select` on a list column chooses several with or without `Multiple`, as toggle buttons do and as in Rust. Without it, the select sent one value, which every save refused.
- In Go, the JSON Schema of a list or a map in a column that isn't a pointer takes no `null`, in `describe-resources` and the API's document, as in Rust.
- A select, a radio or toggle buttons save no blank text, in Rust and Go. A text of spaces, which Laravel's rules skip, is a `422`, and an empty text chooses nothing, which is `null`. In Go, such a field of a column that isn't a pointer refuses a save with nothing chosen, as Rust does, where it wrote the column's empty value: give "" an option of its own where the column takes it.
- A list's active filters keep their row while they load, so the records under them don't move
- In Rust, a third emailed login code in a minute is a `429` with `Retry-After` and the "Too many attempts" toast, as in Go. It redirected back with a warning. In Go, the password confirmation shows that toast too.
- A select without a search shows its message when it has no options, where it opened an empty list.
- In Rust, the email field of the page that sets a new password has the `email` type, as in Go.
- Go: a list opened without `page` or `per_page` in its address no longer adds `page=1&per_page=10` to its links.
- Go: a choice over a column of numbers starts on its default option, since the default is sent as the option's text.
- A built-in action shows the label, the icon, the heading and the description that the resource gives it, and a view in a modal takes the action's width and slide-over.
- A delete that a foreign key refuses says that other records still use the record, in place of a server error: from a row, a selection, a relation manager, a store and a queued action. The HTTP API answers `409` with the reason, and an AI client gets the error `refused`.
- In Rust, a queued action that handles its selection in one call notifies with its own message when it left records out. It replaced the message with a count.
- In Rust, a relation manager with `is_visible` can have a page of its own, which its owners without the manager don't have.
- In Go, a limit of zero is a limit: `MaxItems(0)` takes no item, and `MaxItemsForProcessing(0)` refuses any. Zero removed the limit.
- In Go, a form action's `AuthorizationMessage` explains a denial that has no message.
- In Rust, the patterns of `alpha`, `alpha_num`, `alpha_dash`, `uuid` and `hex_color` are anchored at both ends, as in Go.
- The assistant drops the spaces at a message's ends before it counts its characters, in Go as in Rust, and in Rust the model reads 40 earlier messages rather than 39.
- In Rust, a login, registration or password reset page of your own whose form leaves out a field that the panel reads, such as the password, fails at boot. Nobody could use the page.
- In Go, `PasswordConfirmation` refuses less than a second at boot, as in Rust. Zero sent the user to confirm again after every confirmation.
- Go: a resource without a View page has no View button on its edit page, and refuses `ViewAction` at boot
- Rust: a store resource without a View or an edit page keeps its editable columns and private thumbnails
- Rust: a relation manager's form finds a select's search results and an icon picker's icons
- Go: a join row's fields are laid out in the columns that `JoinRowForm` sets
- A field with a `derive_from` template follows its sources from a blank create form, whatever text the template has of its own
- A user who loses the right to share assistant screens can stop sharing the ones they shared
- The icon picker fits a narrow screen, and a stored icon that no longer exists shows the placeholder
- Fields and cells: a textarea keeps its `cols`, a toggle its `off_color` in dark mode, a text input cell fills the width of its column, a shortened list its space before "and 2 more", an image with only a height its proportions, a table repeater its `alignment`, a notification button its `color` and the items of an icon entry their placeholder. The rich editor's table toolbar leaves the main one uncovered
- On a phone: pagination with extreme links keeps Next, AI access keeps its buttons, a slide-over keeps Cancel, ordered files and key-value rows keep room for their names, cells and images stay in their card, and long chart labels are shortened instead of cut
- A board shows the whole title of its cards
- `check_current_password` answers a wrong password in the language of the request.
- In Rust, a run in a relation manager offers its own `undo`, and so does one that the assistant makes, as in Go
- In Rust, a bulk action takes the records in the order they were selected, as in Go
- `assert_resource_smoke` and `AssertResourceSmoke` work for a resource that leaves out its create, edit or View page
- Go: `RecordPage.URL` finds the resource that lists the page when two resources of a model have a record page with the same slug
- The View page shows a rich editor's custom blocks, which it left out: name each on the entry with `TextEntry::custom_block` (`CustomBlock` in Go). Without an infolist, the page shows each block as the editor previews it.
- Rust: a finished import, or one that stopped, leaves the user's running tasks by itself when the panel broadcasts. It stayed there at 100% until the next visit.
- **Replicate** has its word in the panel's catalog, so a Vietnamese panel shows it as **Nhân bản**. It read in English in every language.
- Rust: a page's table over a `TableSource` refuses to boot with tabs, groups, reordering or cursor pagination, which its source can't serve. The table dropped them without a word.
- Rust: a `SelectFilter` of a column that has no options refuses to boot, as in Go. It showed an empty menu.
- Go: an action's `Content` refuses to boot with a count, a sum or a sparkline of related records, as in Rust. The modal showed an empty value.
- An action that offers its own undo succeeds when its run takes the record out of reach, rather than answering `404`
- Every skeleton stands still for a user who asked for less motion.
- The notification of a mention or a reply is in the language of the person who reads it, and not of the one who wrote the message.
- `Ctrl+B` opens and closes the sidebar on a tablet, where it opens over the page.
- Go: the HTTP API names the member of a write's body that the input doesn't take, with its pointer, as in Rust.
- The docs show how to check the key of a related record in the input of a [resource without pages](https://halogenhq.dev/rust/docs/0.x/ai-and-api/http-api#serve-a-resource-without-pages).
- Go: `make:halogen-user` checks the email and the password with the rules of your application, as in Rust, and says when the email is taken.

[0.6.0]: https://github.com/halogenhq/halogen/compare/v0.5.1...v0.6.0

## [0.5.1] - 2026-12-22

### Upgrading

- Impersonations that run during the upgrade end: in Rust at the next request, in Go when the admin stops them. Impersonation links signed by 0.5.0 answer `403`.
- **Allow** on the OAuth consent page asks for a recent password confirmation. A test that approves a client needs `with_password_confirmed` (`WithPasswordConfirmed`).
- In a panel with several user types, each user passes the second factor and confirms the password once more, and reloads the pages that they have open. A queued run that began before the upgrade loses its progress and its cancel button, and still finishes.
- In a Go panel with several user types, a notification store keeps the messages of the first type alone. The bell is off for a second type that shares it. That type's exports under the row cap download at once, and larger ones are refused.
- Two panels at one path on two hosts start with no saved views, drafts, discussions or activity. The old rows stay in the tables.
- The HTTP API answers a write by a token without `read` with an empty `201` or `204`, and `402` for a tenant without its subscription.
- The `panel.path` prop of a panel at its host's root is `""`.
- In Go, an `Updating` hook sees a `db.Expr` for the version column, and a proposal's preview with related values runs the model's hooks in a transaction that rolls back.

### Security

- A second factor, a password confirmation and a recent login count for the user type that passed them alone. Two users of different types with one key shared them within a session.
- With several user types, the private channel names the type, as `halogen-user.{type}.{key}`. Users of two types with one key received each other's notifications.
- Each request of an impersonation checks the original user again, and the link works only for the admin who asked for it. In Rust, `can_impersonate` is asked on each request too.
- An OAuth consent needs a recent password confirmation and is refused while impersonating.
- Password confirmations are limited to 20 in ten minutes for each user, across networks. The limit counted each network alone.
- In Rust, a user's shared props wait until they pass the second factor.
- A bulk run asks `view_any` (`ViewAny`) first.
- Associate and Dissociate need write access to the foreign key.
- In a relation manager's form, `unique` checks within the tenant.
- The HTTP API, the MCP server and the assistant ask for a tenant's subscription, as the panel does.
- A write by a token without `read` answers without the record.
- The assistant and the MCP server show the owner, the join values and an action's extra inputs before a write, and an approval covers only the records and the versions that it named.
- What a user shares of a form with the assistant leaves out the secrets in its items.
- Two panels at one path on different hosts keep their saved views, drafts, discussions and activity apart.
- In Rust, a draft update nested more than 100 levels deep answers `422`. It stopped the process.
- In Rust, an infolist leaves out the URL of an entry whose field the user can't see.
- In Go, a form's entries leave out the values of hidden fields, a list the description of a hidden column, and a computed column's own search the columns that the user can't see.
- In Go, the options and the uploads of a related item's field answer to that field's ability.
- In Go, a column group's label stays with its own request.
- In Go, `ScopedQuery` under a tenant fails for a resource that no panel has booted. It returned the records of every tenant.
- In Go, a dashboard's widget over a nested resource counts only the records of the parents that the user reaches.
- In Go, a workbook with styled cells in a far column takes no more memory than its content.
- In Go, a panic in a global search or in an assistant's read ends that request alone.

### Fixed

- A form keeps what the user typed while a save ran, and matches the keys and the files of the items that a save created to the right items.
- The query builder compares an integer column with the exact number. A fraction dropped the whole filter in Rust and answered `500` in Go.
- An import finds a record by its exact integer key, and none by an empty key. In Go, text cells stay as the file writes them.
- A bulk run that stops, fails or passes its timeout reports each record that it wrote.
- An undo that an error rolled back can run again within its ten minutes, and its toast comes back only then.
- A panel at its host's root links to its own pages, its manifest and its MCP discovery.
- The least and the greatest value of a widget leave out an empty part, and in Rust its change does too.
- A number input steps from a value that arrives as text.
- The readiness route answers `503` only when a table or a column is missing or the files disk can't be written to. Advice, such as a missing index on a table that passed 100,000 rows, took every instance out of the load balancer.
- The OpenAPI document names the panel's own address, and documents the `402`.
- In Rust, the two links of an email change opened at once run one after the other.
- In Go, a save counts the version from the row's, and an export reports the number of rows that its file holds.
- In Go, a Yes or No `Radio` or `ToggleButtons` refuses the answer that `DisabledOptionsFunc` disables, as the other choices do.

[0.5.1]: https://github.com/halogenhq/halogen/compare/v0.5.0...v0.5.1

## [0.5.0] - 2026-12-21

Upgrade to 0.5 in [Rust](https://github.com/halogenhq/halogen/blob/v0.8.0/docs/prologue/upgrade/0-5.md) and, from a development build, in [Go](https://github.com/halogenhq/halogen/blob/v0.8.0/docs/prologue/upgrade/0-5.md).

### The assistant

A chat beside every page answers from the records that each user may read. It calls the panel's tools as that user, under each resource's AI access and policies, and every create, update, delete or action waits on a card until the user approves it. It answers with screens of tables, figures and charts, which users save, share and pin to the sidebar. It runs on Anthropic, OpenAI or any Chat Completions endpoint, within per-user rate limits and daily token budgets. [Add the in-panel assistant](https://halogenhq.dev/rust/docs/0.x/ai-and-api/assistant).

### Halogen for Laravel Go

The module `halogenhq.dev/halogen` has its first release, tagged `go/v0.5.0` on the commit of `v0.5.0`, and requires `go.laravel.com` v0.4.0. It shares the product design, the wire contract and the conformance cases with the crates, and expresses them in Go's idiom: builders over field pointers, `ctx` first in callbacks, and problems that `Register` returns. [Install Halogen for Go](https://halogenhq.dev/go/docs/0.x/getting-started/installation).

### AI access

One declaration says what AI may do with a resource: `fn ai` with `AiAccess` in Rust and `Resource.AI` with `ai.Access` in Go, in place of `fn mcp` and `Resource.MCP`. It rules the assistant and the MCP server alike, opens reads unless it says otherwise, and never widens a user's policies. The OAuth server issues tokens for the MCP server and the HTTP API, each token works at one server of one panel, and a grant can be limited to some tenants. [Choose what each resource opens to AI](https://halogenhq.dev/rust/docs/0.x/ai-and-api/resource-access).

### Plugins in every language

`make:halogen-plugin`, `make:halogen-theme` and `make:halogen-icon-set` write one repository for every language: the crate in `rust/`, the module in `go/`, the frontend once in `ui/`, and one `vX.Y.Z` tag that releases them all. A plugin can keep values in rows of its own, add a filter to every list, file its resources with `Placement` and ship its catalog in English alone. Icon sets are a package type of their own. [Build a plugin](https://halogenhq.dev/rust/docs/0.x/plugins/build-a-plugin).

### Content in every language

A text input, textarea or Markdown editor marked `translatable()` (`Translatable`) keeps a value for each content locale, behind a **Content language** switcher on forms, modals, lists and View pages, and exports, imports and the activity log keep each locale apart. The panel's own words follow the request's locale: core ships Vietnamese beside English, and labels, options, enums, notifications and validation messages read from catalogs, with CLDR plural rules. [Translatable fields](https://halogenhq.dev/rust/docs/0.x/forms/translatable-fields).

### Named abilities

Every check that names its ability, such as a record page's `policy`, an action's `authorize` or a `visible_for` ability, goes through the grant hook and is listed among the panel's abilities as `Owner::method`, so a roles plugin can grant exactly what the panel checks. `halogen::ability!` (`ability.New`) names a plain function: an unnamed one still runs, but no role can grant it. [List the abilities that the panel checks](https://halogenhq.dev/rust/docs/0.x/users/authorization#list-the-abilities-that-the-panel-checks).

### Security

- A personal access token works only on the panel that issued it, and a 0.4 token answers `401` until the upgrade gives it a panel. Another panel's MCP server and HTTP API accepted it when the panels shared a token table.
- Go: the panel's browser writes check CSRF when the application's web stack has no CSRF check. Removing the check from the web stack removed it from the panel.
- Rust: `describe-resources` names only the related resources that the caller may describe and the actions that it may run, and no title column that its access keeps out. A token over the posts alone could read the slugs of the sections and the tags, and a read-only one the names of every action.
- Rust: `#[derive(Input)]` keeps a nested `Secret` `writeOnly` in the input's JSON Schema. A store that finds secrets by the schema, such as the Settings plugin's, could keep it unencrypted.
- The HTTP API and the MCP server leave out of a record the entries that `visible_with` (`VisibleFunc`) hides, fields over relationships the user may not read and a lens row's fields. A representation or a `without_fields` resource sent them to every reader.
- Go: a relationship select or filter labels only the records that it offers the user. A list filter, a dashboard and an edit page named any record by its key.
- Go: saves, editable cells, record actions, bulk runs and deletes read the record again with its row locked and check access on it. Two runs at once could both pass the checks.
- Rate limits on logins, password resets, sign-ups, the HTTP API, the MCP server, OAuth and other public routes count an IPv6 `/64` as one client. A host with a `/64` got a limit for each address.
- Only their policy answers the second factor's `required_for` and a table's `read_only_for` (`RequiredFor`, `ReadOnlyFor`). A grant hook could lift them for a role.
- Under tenants, the MCP server runs calls only at a tenant's URL, and the panel's own URL answers `403`. A call there skipped grant hooks that answer per tenant, such as the Permissions plugin's.
- Rust: a form layout's `visible_for` keeps the values and `url_with` links of the entries in it from the users whom it denies, in a repeater's or a builder's items and in an action's modal too. The pages hid such entries but sent both to every user who could open the record, and so did the HTTP API and the MCP server on a resource without an infolist.
- Go: an image column of a schema page's source table sends an image's URL in place of its path, and nothing of an image on a private disk, since no policy says who may view a row. It sent every image's path to everyone who opened the page.
- A save conflict holds the values as the edit page shows them after `mutate_before_fill` (`MutateBeforeFill`), and a merged save writes back what the hook converted. It held the record's own values, so a masked value reached the user's browser and a price shown in another unit was saved as shown.
- Through an access with `without_fields` (`WithoutFields`), the HTTP API's record and the MCP server's `get-record` leave out a field that `mutate_before_fill` (`MutateBeforeFill`) changes, on a resource without an infolist. They answered the client the record's own value, which the hook may mask.
- The cursors of a list with `cursor_paginate` or `infinite_scroll` (`CursorPaginate`, `InfiniteScroll`) are sealed with the application's key for the list that gave them, and one from before the upgrade opens the first page. A cursor held the values that the list sorts by, which it may mask or never show, and a user who wrote cursors of their own could find them.
- A record's version that hashes the edit page's fields is keyed with the application's key, and a form left open through the upgrade asks its user to merge once. A user who knew the rest of the record could check guesses at a field that the form hid from them.
- Rust: a save without a version reads its record again inside its transaction, with the row locked, and checks the policy there. A user could save a record that another request had taken out of their reach in between.
- Rust: the MCP server's `create-record` and `update-record` answer no title that comes from a field that the access keeps out, and unlinking related records through the HTTP API or the MCP server answers no title of theirs. A client read titles that its access kept from it.
- Go: the JSON Schema that `describe-resources` gives of a repeater's items and a builder's blocks leaves out a field that `VisibleFor` hides from the user. It described the field to everyone who could describe the resource.
- An OAuth client whose user limits it to some resources on the consent page gets no grant when none of them is still open to the user as the answer arrives. It got the scopes that it asked for over every resource that the user reaches.
- The panel's token endpoint fetches a client's metadata document for an identity provider's grant only in a panel with an identity provider. Without one, anyone could have the server fetch a URL of their choice.

### Added

- `halogen:install --assistant` writes the models, or Go's stores, and the migrations of the assistant's conversations and saved screens, and `Panel::assistant` (`Assistant`) turns it on for the users whom `visible_for` allows.
- An approved write runs once, as its card froze it and at the version that the card found; a tool's application error reaches neither the user nor the model.
- A policy's refusal of an assistant call or of a shared record is `AuthorizationDenied` with the assistant's origin, and a shared list reaches the model as its table's state, never its address.
- The application's key encrypts the assistant's conversations and saved screens, which stay apart between panels, and a later run empties an earlier answer's tool results.
- A shared screen changes only for an owner whom `share_screens_for` (`ShareScreensFor`) still allows, and `widget` and `widget_with` (`Widgets`) offer the panel's widgets to screens.
- `provider` and `provider_with` (`Provider`, `ProviderFunc`) take Halogen's `Anthropic`, `OpenAi` and `OpenAiCompatible` clients or a `TextProvider` of your own, and `AI_PROVIDER` picks one from the environment.
- A provider's errors and URLs show no key and no gateway's credentials, and `is_failoverable` (`IsFailoverable`) tells a provider of your own when to hand a step to another.
- `rate_limit`, `daily_token_budget` and `max_steps` (`RateLimit`, `DailyTokenBudget`, `MaxSteps`) change the defaults of 10 messages a minute, 1,000,000 tokens a day and 10 steps a run.
- A step cut short counts a token for each byte that it sent and wrote against the daily budget.
- The assistant says how long it waits while its provider asks it to retry, and when the model returns no answer or the request is too large.
- Go: `assistant.EnvironmentProvider` gives a `ProviderFunc` the provider that `AI_PROVIDER` names.
- Rust: `TestPanel::resolve_screen` checks a screen for a user without a conversation or a provider.
- `AiAccess::relation_manager` (`ai.Access.RelationManager`) lets the assistant and MCP clients attach, associate, detach and dissociate a relation manager's records.
- `AiAccess::action_with` (`ai.Access.ActionWith`) gives an action its own AI tool, with a description and an input that converts into the modal's.
- Go: `MCP(mcp.New())` serves the panel's MCP server at `{panel}/mcp`, `Destructive` has a client ask its user before a run, and `halogentest.NewMCP` calls it in tests.
- An AI client that can only open URLs has its user confirm bulk actions, actions on no record, page actions and deletes in the panel.
- `delete-record` takes an optional `version`, and answers `stale` without deleting when the record changed since.
- A personal access token or an OAuth client can be limited to some of the user's tenants, from New token, the consent page or `Grant::only_tenants` (`Grant.OnlyTenants`).
- `halogen:doctor` counts the access tokens that no panel accepts, and `AccessTokenStore::count_without_panel` (`AccessTokens.CountWithoutPanel`) counts them in code.
- [A resource without pages](https://halogenhq.dev/rust/docs/0.x/ai-and-api/http-api#serve-a-resource-without-pages) serves its records through the HTTP API and the MCP server, as its `representation`, and writes its whole `input` (`Representation`, `Input`).
- Rust: `AnyPanel::records` lets application code and plugins list, read, create, update, delete and run actions on a resource's records through its policy and hooks, and `halogen::panel` gives the request's panel.
- Rust: `UserRecords::check_create` and `check_update` answer what a create or an update would, without writing.
- [Lenses](https://halogenhq.dev/rust/docs/0.x/resources/lenses) give a resource other lists of its records, each with its own table, query and URL: `lenses` and `Lens` (`Resource.Lenses`, `NewLens`).
- A relation manager can list a resource nested under its owner, with that resource's table, actions and policy: `RelationManagers::resource` (`halogen.NewResourceRelationManager`).
- A relation manager's `join_row_form` (`JoinRowForm`) edits the join row beside the related record in its modals, under the record's version.
- A group or a fieldset edits one belongs-to or has-one record in the form's own save, under the related resource's policy: `Group::belongs_to` and `Fieldset::has_one` (`Relationship`).
- `MorphToSelect` picks a polymorphic relation's type and record, each searched within its own resource, also inside repeaters and builder blocks, and a type can open its resource's option modals.
- A repeater edits a belongs-to-many relation's links with each join row's values: `Repeater::belongs_to_many` (`form.NewBelongsToManyRepeater`).
- A belongs-to-many select writes fixed values into each join row that it adds or keeps: `pivot_data` (`PivotData`).
- A `KeyValue` over a list of pairs keeps the user's order, moved by drag, keyboard or `reorderable_with_buttons()` (`ReorderableWithButtons`), and `KeyValueEntry` shows it in that order.
- A reorderable table and a has-many repeater can keep their order in a nullable integer column.
- `Secret` (`form.Secret`) holds text that a form takes and never shows back, such as an API key, masked in pages, schemas, the activity log and debug output.
- A plugin's field can keep its value in rows of its own, such as media or tags, through `RelatedValue` with `CustomField::related`, `TextColumn::related` and `TextEntry::related` (`form.RelatedValue` and the `NewRelated…` builders).
- A related value can take uploads, show its own column or entry component, check its whole value, roll back outside writes, copy itself on replicate and read an import's cell.
- A related value says what of its value moves the record's version, so that a signed URL that expires doesn't fail the next save.
- A custom field that offers options finds them through its `options` prop, `@halogenhq/core`'s `FieldOptions`.
- A checkbox list over a related value offers options for each record, such as a role's abilities grouped and disabled where the editor lacks them: `CheckboxList::related` (`form.NewRelatedCheckboxList`).
- A checkbox list groups its options under headings: `CheckboxList::option_groups` (`OptionGroups`).
- `ReplicateAction` can leave a plugin's related value, such as a media collection's files, out of its copy.
- A filter that a plugin adds to every list, `add_filter` with `PanelFilter` (`AddFilter`), keeps the records that the plugin's own tables select.
- `Placement` files a plugin's resources and pages in the application's cluster or sidebar group.
- A plugin can read the request's tenant without naming its model, `halogen::tenancy::id()` (`tenancy.ID`), and Rust's `key_as::<K>()` reads its key.
- A plugin can read the name that the panel shows for a user, `halogen::user_name` (`halogen.UserNameOf`), and whether a workflow run is an import, `halogen::import::is_run` (`imports.IsRun`).
- A plugin's catalog needs `en` alone and falls back to it, and `Panel::catalog_translations` (`Panel.CatalogTranslations`) gives it the application's messages for a locale.
- Rust: a plugin's resource can take the application's model as a type parameter, `#[halogen::resource(model = T)]`, and write through `create_record` and `save_record`.
- A resource over a record store can be generic over the user, take `configuration`, `simple` and widgets, and Rust's `StoreHooks` cover a model resource's hooks that read no table.
- `RecordStore::exists` (`StoreExister`) tells a deleted record from a hidden one, so the Activity page shows a deleted record's history.
- Go: an action over a record store's records can be `Undoable`.
- A schema page can load and save through a store: `#[halogen::page(store = S)]` (`Page.Store`).
- `Page::version` (`Page.VersionFunc`) checks a schema page's save against the one before it and merges the two in the form.
- [Icon sets](https://halogenhq.dev/rust/docs/0.x/panels/appearance#icon-sets), added with `Panel::icon_set` (`Panel.IconSet`), bring custom SVG icons that show in the first paint, and `make:halogen-icon-set` writes one's repository.
- `assert_icon_set_conforms` (`halogentest.AssertIconSetConforms`) checks an icon set's rules, and `halogen:doctor` lists a panel's icon sets.
- A generated theme's `compatibility.yml` runs the plugin directory's theme check.
- The test kit gives a plugin database notifications for its queued actions, `FixtureNotification` (`halogentest.FixtureNotifications`), and Rust's `FixtureUser` derives `Deserialize`.
- A list's and a page's header actions can be `queued`, with their own `queue`, a `timeout` of up to a day and `without_overlapping` for one run at a time.
- A page reloads what it shows once a queued run that it followed ends.
- An export's or an import's dialog can ask for typed options, which its columns and the import read: `options` (`Options`) with the `*_with_options` callbacks.
- `without_database_transactions` (`WithoutDatabaseTransactions`) runs an action outside the panel's transaction, for one that calls a service.
- An action can report changes beyond its record's columns, such as roles given in another table, which the activity log shows: `action::changed` (`action.Changed`).
- The activity log records each schema page save, each run of an action on no record and how an import ended, through `PageSaved`, `ResourceActionRan`, `PageActionRan`, `PanelActionRan` and `ImportEnded`.
- `without_activity_log` (`WithoutActivityLog`) leaves a schema page out of the activity log.
- A page's address opens any action that it shows: `?action=` with the record, the records or none, and the versions that the run sends.
- A select filter over a query searches its choices with a function as the user types: `SelectFilter::query` (`table.NewQuerySelectFilter`).
- A select filter can read its choices on the server for each visit: `options_with` (`OptionsFunc`).
- `TextEntry::loaded` (`entries.NewLoadedTextEntry`) shows values that another service holds on the View page and in the API.
- Go: `table.NewLoadedTextColumn` shows a column whose values one call loads for the page.
- `PanelColumn::placeholder` (`Placeholder`) fills an added column's empty cells.
- On a phone, a record's card leads with an image column, which `ImageColumn::card_image` (`CardImage`) picks.
- A text column and a text entry show a time of day with `time()` (`Time`), written as the reader's locale writes it.
- A stat's value and description can be a moment, a size or a duration, written in the reader's locale and time zone.
- A partition over a boolean or a column with options has a group for each value: `Partition::of` (`widgets.NewValuesPartition`).
- A list grouped by day sums up each day in the request's time zone, a table widget sums up its records, and cards show their summaries.
- An `IconColumn` counts its records, and with `Count::icons` (`Icons`) the records of each icon.
- A client-side table sums up its columns in the browser, and a table over a `TableSource` sums up the rows that the source returns.
- `CustomSummary` (`table.NewCustomSummary`) gives a column a summary of its own over a typed aggregate.
- A date range takes a label for each end: `start_label` and `end_label` (`StartLabel`, `EndLabel`).
- `content_locale`, `fallback_locale` and `translation_driver` (`ContentLocale`, `FallbackLocale`, `TranslationDriver`) set a panel's content locales and the plugin that stores translations, and `FakeTranslations` stands in for tests.
- A translatable field validates each locale and takes `required_locales` (`RequiredLocales`), and a translatable column sorts and searches in the page's locale.
- `UntranslatedFilter` (`table.NewUntranslatedFilter`) lists the records with no value in a locale.
- Core ships Vietnamese beside English, so a panel selects `vi` without a catalog of its own and overrides single messages.
- Headings, text and Markdown, image alts, option labels, groups and descriptions, list items, tooltips and client action labels take a catalog's label, read in the request's locale.
- A field without a label takes its name from `validation.attributes.<column>` in the panel's translations, as Laravel does, and its validation messages name it the same way (`i18n.AttributeLabel` in Go).
- Validation messages, of a form's fields and of the panel's own forms, read in the request's locale from core's `validation.*` keys.
- A notification reads in its recipient's locale, from `preferred_locale_with` (`PreferredLocaleFunc`), and `queue_to_database` (`QueueToDatabase`) sends it to several users, each in their own.
- `Label::count` and `Label::with` (`LabelCount`, `LabelWith`) word counted messages by the locale's CLDR plural rules, as `Catalog::message_count` (`Catalog.MessageCount`) does in code.
- A custom component's props can carry catalog labels, which it receives in the request's locale.
- Go: an enum's `Label` method, an action's `LabelFunc`, `ModalHeadingFunc` and `ModalDescriptionFunc`, and `table.ValueLabel` can return a catalog's label.
- A listed ability can guard the panel itself, `AbilitySubject::Panel` (`AbilitySubjectPanel`), and carries its label in the reader's locale.
- A catalog's boot check covers every locale that the catalog holds, so a `vi.json` that lacks a key fails the boot.
- Rust: a guest can read the View page of a resource without an infolist, as its form read-only.
- Go: a wizard step's `AfterValidation` runs in action modals and in schema page forms.
- Go: `halogen:doctor` asks for an index on a `morph_to` relationship's type and key.
- Rust: 19 more `halogen::schema` structs implement `Default`, such as `SavedView` and `Grid`.
- The test kits name related values, related records and lenses, choose export and import options, limit a token to tenants, find a page's queued run, and script the assistant's waits and refusals.
- The contract adds the fields that these features send, such as `Resource.lens`, `Select.searchResults`, `CustomColumn.lazy`, `Stat.valueFormat` and `OauthAuthorizeProps.server`.
- HTTP cases capture a header or a text with `$capture` and send it in a later step's path or body.
- `@halogenhq/core` adds the `realtime`, `action-run` and `database-notifications` modules, which run presence, live records, action modals and the notifications' drawer for a renderer.
- `@halogenhq/core/table` adds `createListSession`, `createSelection` and `createAllSummaries`, and `@halogenhq/core/filters` adds `createFilterLabels`, for a renderer's lists.
- `runList` and `runActions` of `@halogenhq/conformance` check what a renderer's lists ask the server for and how its actions run.
- The [Go configuration reference](https://halogenhq.dev/go/docs/0.x/reference/configuration) lists the assistant's settings, and the [coding agents guide](https://halogenhq.dev/go/docs/0.x/getting-started/ai-coding-agents) inspects a local panel with `halogen:mcp`.
- The catalog tutorial, the plugin guide and the production checklists cover a shared options enum, the generated provider and Vite build, and the checks beyond `halogen:doctor`.

### Changed

- **Breaking:** a resource declares its AI access in `fn ai` with `halogen::ai::AiAccess` (`Resource.AI` with `ai.Access`), in place of `fn mcp` and `McpAccess`, and `halogen::mcp` is `halogen::ai`.
- **Breaking:** the token table has a `panel` column, and the token stores' create, list, revoke and authenticate calls take the panel.
- **Breaking:** an OAuth consent belongs to one server, through a `resource` column on `halogen_oauth_consents`.
- **Breaking:** Rust: `Panel::oauth` and `Panel::dynamic_client_registration` turn on the OAuth server for the MCP server and the HTTP API, in place of `Mcp::oauth`.
- **Breaking:** `AiClientItem` in the contract lists a connected client's grants per server in `servers`, in place of `grant` and `issuer`.
- **Breaking:** the catalog's `mcp.confirmation.*` keys are `ai.proposals.*`.
- **Breaking:** `Origin::Assistant` (`Origin.Conversation`) holds the conversation in which the user approved the write.
- **Breaking:** Rust: `Credential::Oauth` takes the client's registered `name`, which a write through the HTTP API records in `Origin::Api`.
- **Breaking:** `halogen::testing`'s MCP client reads a task with `task`, in place of `get_task`.
- **Breaking:** no resource or page takes the slug `assistant` or `screens`, and an action's key binding can't take `mod+j` or `mod+b`.
- **Breaking:** Rust: no record page takes the slug `create` or `action-downloads`.
- **Breaking:** Go: a panel with a home dashboard refuses a resource or page at `actions` or `fields`, and tenant and Activity paths refuse their slugs.
- **Breaking:** Rust: a schema page's `version` needs a `submit`, and its form can't hold a field named `version`.
- **Breaking:** Rust: `PolicyAbility` names its ability with `owner`, `method` and `name`, and a schema page's access is `Page::ability()`.
- **Breaking:** Go: `Panel.Abilities` takes the request's context, `PanelAbility` says what it guards with `Subject`, `Slug` and `Label`, `RequiredFor` takes an ability, and `halogen.Policy` takes `Owner`.
- **Breaking:** a write's event comes after the resource's after hook, so a listener sees what the hook did and a refused write leaves no log entry.
- **Breaking:** a record page's save dispatches `RecordUpdated` with its changed fields, in place of `PageSaved`.
- **Breaking:** Rust: a resource's public face is its `identity()`, and the accessors and traits that only generated code calls leave the API.
- **Breaking:** Rust: `view_record` and `edit_record` return `Seen<PageReader>`, the record without what its page hides from the user, in place of `FormRecord`.
- **Breaking:** Rust: a resource over a record store writes through the model resource's engine, and its record events carry the form's changes.
- **Breaking:** Rust: `AnyPanel` isn't `Clone`, and `PageComponent` is `#[non_exhaustive]`.
- **Breaking:** Rust: `ExposedAction` has `fields`, and `ExposedSchema`, `ExposedField`, `ExposedAction` and `ActionTarget` move to `halogen::records`.
- **Breaking:** Rust: an action's run takes its Precognition check in a `RunInput`, and the actions' `throttle` methods aren't public.
- **Breaking:** Rust: `#[derive(halogen::DatabaseNotificationStore)]` writes the queued actions' job, so a run that 0.4 queued doesn't run on 0.5.
- **Breaking:** Rust: a resource registered twice builds each registration's table with `configured_table`, and `index_header_actions` takes the registration's configuration.
- **Breaking:** Rust: `record_heading` words the Edit and View pages and takes the page's `Operation` and its record.
- **Breaking:** Rust: `KeyValue` takes its column's type, `KeyValue<M, V>`, and `TextMap` has an `ORDERED` constant.
- **Breaking:** Rust: `EnterpriseIdentityStore` lives in `halogen::store` alone.
- **Breaking:** Rust: an enum's `HasLabel::label` returns a `Label`, and `HasDescription::description` an `Option<Label>`, so enum labels and descriptions read in the request's locale.
- **Breaking:** Rust: labels, options, tooltips and merge tags take an `impl Into<Label>`, and a custom block declares `fn label() -> Label` in place of `const LABEL`.
- **Breaking:** Rust: `exists_in_where`'s scope is an `Fn + Send + Sync + 'static` closure, run for each request.
- **Breaking:** Rust: the `Props` of custom fields, columns, entries, filters and layouts are `Send + Sync + 'static`.
- **Breaking:** `time()` and `time_style()` (`Time`, `TimeStyle`) need a column with a time of day.
- **Breaking:** Rust: a `TernaryFilter`'s `query_with` takes a `bool` and runs only once the user chooses, and a column filter refuses it.
- **Breaking:** Rust: a default page size outside the table's sizes, and two tabs of one name, fail the boot.
- **Breaking:** Rust: `edit_option_form` doesn't compile on a `Select::belongs_to_many`.
- **Breaking:** a select, a radio, a checkbox list or toggle buttons without a source of options fail the boot.
- **Breaking:** a cluster's member with a navigation group of its own fails the boot.
- **Breaking:** a checkbox list's `disabled_options_with` (`DisabledOptionsFunc`) takes the request, so each request computes its disabled options.
- **Breaking:** the translation driver reads and writes the record, so a translations package runs the model's mutators, accessors and events.
- **Breaking:** a theme declares version 2 of the theme contract, which adds `data-halogen-chart-labels` for chart labels.
- **Breaking:** Go: queries, record titles, computed values, user names, widget headings, tenant labels, tooltips, option labels, page headings and export formatters take the request's `ctx` first.
- **Breaking:** Go: `action.Notification`'s `Toast` takes the request's context, so action toasts read in the user's language.
- **Breaking:** Go: `form.Option` returns a `form.SelectOption`, and `table.ValueLabel` an `i18n.ValueLabel`, so option and value labels can come from a catalog.
- **Breaking:** Go: an import reads Excel workbooks only with `WorkbookImports(xlsx.Reader{})`, so an application that reads none builds without excelize.
- **Breaking:** Go: the activity log is a store of entries, `halogen.ActivityLogStore`, with `halogen.Activity` and `halogen.StoredActivity` in place of `activitylog.Entry`.
- **Breaking:** Go: the module exports no name that only its own packages call, and the interfaces that the panel takes of its builders are sealed.
- **Breaking:** Go: navigation items take a panel's resource, page or cluster through typed interfaces, in place of `any`.
- **Breaking:** Go: `ai.TokenOptions` replaces `ai.NewAccessToken`, and `discussions.Message` replaces `discussions.NewMessage`.
- **Breaking:** Go: `halogentest/conformance` holds the HTTP case, parity and development server runners, and `halogentest.Validate` replaces `ValidatePage` and its kin.
- **Breaking:** Go: a repeatable entry's second `Schema` adds to the first, and a second `Table` replaces it.
- **Breaking:** `@halogenhq/core` exports `keepPageOnRefusal` in place of `refusedWriteToasts`, and `formatDate` from `@halogenhq/core/formatted-date`.
- **Breaking:** `@halogenhq/core` and `@halogenhq/core/table` drop the list, selection and realtime helpers that `createListSession`, `createSelection` and `createRealtime` run.
- **Breaking:** `createActionRun` takes an action's trigger after its endpoint, and `createActionModal` reads its record on `start()`.
- The HTTP API's OpenAPI document requires a resource's own input members on a `PATCH`, which an update decodes whole.
- Halogen 0.5 runs on Laravel 0.4, `laravel-rust = "0.4.0"` and `go.laravel.com` v0.4.0, as the [support policy](https://halogenhq.dev/rust/docs/0.x/prologue/support-policy) records.
- The React renderer draws charts with Chart.js on a canvas, with an accessible legend and data table, and its chart code shrinks from 119 kB to 64 kB.
- A generated plugin repository names its languages and calls the plugin directory's check at `@v2`, and `halogen:doctor --advisories` reads an advisory's `languages`.
- Generated crates use the MIT license, a committed `Cargo.lock`, cargo-machete and cargo-deny, and refuse to release a patched manifest; a generated Go module's lint runs `go mod tidy -diff`.
- Rust: `plugin_app` takes a panel of any user type, and a resource whose `model` isn't a `#[model]` fails to compile with "`Draft` isn't a model" first.
- URL and notification actions, export column prefixes and suffixes, and Go's stats, datasets and indicators take a catalog's label, and Halogen's own counted messages follow CLDR plural rules.
- A denial without a reason of its own shows the catalog's "You don't have access to this page" message on the error page and in toasts.
- A form action's run leaves an activity log entry, a schema page's `without_activity_log` leaves out its header actions too, and under tenants a recordless entry shows under its own tenant.
- The MCP server and the HTTP API count calls by user across tokens and clients.
- Go: a record or bulk action counts against its rate limit whatever its input, and a malformed panel or page action body answers `422` first.
- Go: the HTTP API asks no version for a bulk action on a resource `WithoutVersionCheck`.
- A link to an action without a modal, such as `?action=archive&record=12`, asks for confirmation.
- A queued action's job runs once, and one that returns no toast tells its user that it finished.
- Rust: option sources add up across calls, where a second call panicked, and a store resource's Create or Edit page needs a form field.
- Go: the sidebar orders pages as the panel registered them, and a list searches any relationship to one model, polymorphic and through ones included.
- A save reports every related value's errors together, and Go writes links, join rows and related values after the record's row.
- Rust: the breadcrumbs and sub-navigation link by path.
- Navigation badges follow one private channel of the panel, and a plugin's asset module loads only with the pages that use it.
- On a phone, a list's header widgets and a dashboard's filters wait behind a button, so the records start on the first screen.
- A View page is headed by its record's title, and a field that the user can't change shows its value behind a dashed edge.
- A boolean icon draws false as a gray cross unless `false_color` (`FalseColor`) says otherwise.
- A compared stat's sparkline takes its comparison's color, and dark mode draws a chart's first series in a light neutral.
- Lists: an empty list hides the columns' header and offers "Clear search and filters", an empty toolbar takes no room, and pagination reads "1 to 10 of 60".
- A widget alone in its row takes the whole row, a read-only select column shows its label, and a date filter labels From and Until above their inputs.
- File size limits read in kB or MB, the profile's cards sit beside their headings, and the notifications' empty state says what shows there.
- The dialog for two saves of one form reads "Someone else saved changes first", and the Activity page's search names the record's ID.
- A read-only request asks each ability without a record once per user and tenant, and an action over every matching record reads only their keys.
- Rust: a list sorted by a related column or by search relevance sorts keys first, taking MySQL from 5.7 s to 2.1 s at a million posts.
- Go: lists allocate 8 to 20% less, exports take about half the time, and a queued export streams its file to disk.

### Fixed

- The npm packages ship their license, and Rust's password reset errors read in the panel's language.
- The panel's abilities list a second factor provider's actions and a relation manager's export and import, which roles plugins denied to everyone.
- An action's modal filled by `fill_with` (`FillFunc`) leaves out its password fields, which it sent to the browser.
- A record page's save that another save overtook asks which value to keep, where it saved nothing.
- A cached widget keeps its data for each locale and, in Rust, for each panel.
- An import cancelled before its first rows deletes its files at once, and an undo puts back a field whose form value differs from its column.
- A list's search through a relationship finds nothing by a related record in the trash, and Go's relationship columns and exports leave those records out.
- On MySQL and MariaDB, a full-text search finds words that InnoDB's index leaves out, such as `go` and `1.92`.
- On PostgreSQL, a full-text search reads its keys once whatever the statistics, where an emptied table's search took past ten seconds and an export of 10,000 posts timed out.
- On PostgreSQL, a full-text search over a million posts runs in about half the time, by a word of the text or by an author's name.
- A search through a relationship other than a belongs-to reads the matching related records first, taking a search of a million posts on SQLite from about 300 ms to about 6 ms.
- Safari: a table's sticky header stays opaque, `POST {panel}/csp-reports` takes its single report, and parts that switch with the window follow it before the theme loads.
- The command palette matches pages and actions by the starts of their words and hints Escape as "Esc".
- The sidebar opens the current page's group and marks one item active when one path begins another.
- The rich editor keeps the typed line clear of its sticky toolbar, and a form's table of contents shows while its sections stack.
- A select cell's options open as wide as their labels, and its search opens empty.
- A select that depends on another field says which field to fill first.
- On a phone, the top bar's search is an icon, and a tab row opens with its selected tab in view.
- The tenant menu leads with the current tenant, and each end of a date range names its calendar button by its own field.
- Icon columns and entries draw at the contract's sizes and follow `alignment`, and a `CheckboxColumn` lines up with its heading.
- A list draws summary rows only while a summarizing column shows, and a record page holds its relation managers' place while they load.
- A part that loads once it shows reads the browser's last visibility change, where a phone's chart could wait for its data forever.
- The Columns manager returns focus to its button, and new recovery codes stay until the user confirms that they saved them.
- `isPanelUrl` answers false for an address that doesn't parse, where it threw.
- A generated crate passes its own CI, and Go's generated theme and page tests pass.
- Rust: a panel's request keeps its middleware off a debug build's stack, which an action that writes overflowed on 2 MiB threads.
- Rust: the MCP server serves record store resources without tenants, and AI clients run versioned actions on a resource `without_version_check`.
- Rust: the OpenAPI document reads in English and covers columns that `visible_for` shows to some users.
- Rust: the API and the MCP server refuse an action that answers with a file with `406` before it runs.
- Rust: a has-many repeater's records belong to the request's tenant, and a save that changes only a belongs-to-many field moves the record's version.
- Rust: an import row writes only its file's columns and the import's fills, and an import column can name a related value with `ImportColumn::related_value`.
- Rust: an action that `Panel::resources_with` adds dispatches its event, and `live_on_channel` keeps working after a plugin extends the resource.
- Rust: a queued `atomic` bulk action runs as one job in one transaction, and a queued action with a file field fails the boot.
- Rust: a record without a View page has no breadcrumb link, and a `TextColumn::loaded` column outside the list shows nothing.
- Rust: setters of repeatable entries and choice fields take either order, and store, filter and custom block forms get the form's boot checks.
- Rust: resources generic over their user take hooks that name no user, and the macros take types with several arguments.
- Rust: `halogen:doctor` accepts the index that `morphs` adds, and `Fieldset`'s `Default` keeps its border.
- Rust: a model resource's form boots with an `IconEntry`, a `ColorEntry`, a `KeyValueEntry`, a `CodeEntry` or a custom entry of a column that no field writes, where the boot asked to write that column in `form()`.
- Go: the HTTP API and the MCP server keep numbers past 2^53 - 1 whole, take fields as `describe-resources` gives them, and type moments and dates in JSON Schema.
- Go: action groups and form actions read their catalog labels in the request's locale, and a render hook's `i18n.Label` encodes as its message.
- Go: `tenancy.Key` and `tenancy.ID` report no tenant before the panel resolves one, the sidebar asks its policies under the page's tenant, and jobs keep large tenant keys whole.
- Go: a schema page or record page validates its save as a resource does, and toasts where its data can't be read.
- Go: a relation manager row's Delete runs its own `DeleteFunc`, and Replicate copies related values and keeps belongs-to-many links.
- Go: a bulk action's wizard step reads its fields, and an action that answers with a download takes its modal's uploads.
- Go: exports write Markdown and HTML sources, finish past 8 MiB of text, and ask to narrow the list above the row cap without database notifications.
- Go: a queued run that outlasts its timeout fails its remaining records, and `AfterReorder` gets the saved positions.
- Go: a resource `WithoutViewPage` serves its records' other pages and private files to whom `View` allows.
- Go: an entry's `VisibleFunc` reads the infolist's relationships, and selects, filters and discussions read text keys such as `uuid.UUID`.
- Go: select tables and table widgets show cells as the list does, embedded lists keep their page links, and a list's summaries don't run its search again.
- Go: a relationship column's own search box finds its records, where it answered `500`.
- Go: `halogen:prune` reports each failing part and prunes the rest, `halogen:install` runs a flag on an existing panel, and `APP_DEBUG` reloads after a build.
- Go: the edit page of a resource with `MutateBeforeFill` shows the record's title, which the hook's values dropped.

[0.5.0]: https://github.com/halogenhq/halogen/compare/v0.4.1...v0.5.0

## [0.4.1] - 2026-12-17

### Security

An answer can lose a field that it had in 0.4.0, its key included, for a user from whom some part of the panel hides it. A script or an AI client that counts on the key has to allow for its absence.

- In Rust, the `visible_for` and `visible_with` of an entry in a `RepeatableEntry`, and of a layout there, apply, and a hidden entry takes its table's column along. The View page, a row's expansion, an action's modal, the HTTP API and the MCP server sent such an entry to everyone who may view the record.
- In Rust, the HTTP API's record and the MCP server's `get-record` leave out the fields that the form hides from the user, on a resource without an infolist.
- In Rust, a resource's `representation` for the HTTP API leaves out a field that a table's column or an entry of a row's expansion hides from the user.
- In Rust, a `representation`, and a record read through an access with `without_fields`, leave out the fields of a list's items that a repeater, a builder or a `RepeatableEntry` hides from the user.
- In Rust, what one part of the panel hides from the user, the form, the table, a row's expansion or the View page, leaves a `representation` and a record's timeline though another part shows it. That is stricter than 0.4.0, which kept such a field.
- In Rust, a record read through an access with `without_fields` leaves out a column whose name an entry or a table's column computes, such as a masked value, for every user, and so do the items of a list whose `RepeatableEntry` computes a field's name. It sent the column's and the item's own.
- In Rust, the MCP server's `get-record` leaves out of `related` the record of a relationship field that the panel hides from the user.
- In Rust, a schema page's table over a source sanitizes the HTML and the Markdown of its `html()` and `markdown()` columns, as every other table does. It sent both as the source returned them, and the page drew them as HTML.
- In Rust, a schema page's table over a source sends a row's key and what the columns that the user may see need. It sent every field of the row to everyone who opens the page: those that no column shows, and that of a column with `visible_for`, which it hid from everyone. Such a column shows to the users whom it allows.
- In Rust, an image column of such a table shows no image of a private disk, whose path it sent.
- In Go, a resource's `Representation` for the HTTP API leaves out a field that only an entry's `VisibleFor` hides from the user, in the form, on the View page or in a row's expansion. It answered the field, where a field or a column's `VisibleFor` took it out.
- In Go, the HTTP API leaves out a field that `VisibleFor` hides from the user in the items of a repeater, a builder or a repeatable entry, from a `Representation` and from a record of a resource `WithoutFields`. It answered the items whole, where the panel's pages leave the field out.
- In Go, a record that the HTTP API reads from a resource `WithoutFields` leaves out a column that a computed entry of its name masks or that another part of the panel hides, in the items of a list too. It answered the column's own value.
- In Go, an action's modal starts without the item fields that `VisibleFor` hides from the user in a repeater.
- In Go, the activity timeline leaves out the old and new values of a name that the table, the form, the View page or a row's expansion hides from its reader. It went by the form's fields alone.

### Fixed

- In Rust, a schema page's table over a source, `PageTable::source`, shows its computed columns, what `icon_with`, `tooltip_with` and the like give its cells, and the images of a public disk. It left the first two empty, and sent an image's path where its URL goes.
- A Go panel without a home dashboard boots with a plugin that adds a widget, and shows none, as a Rust panel does.
- `runPluginElements` runs under Vitest from the published `@halogenhq/conformance`. Node refused the package's import of the `en` catalog, so a plugin's element cases failed before the first one.

[0.4.1]: https://github.com/halogenhq/halogen/compare/v0.4.0...v0.4.1

## [0.4.0] - 2026-12-17

[Upgrade to 0.4](https://github.com/halogenhq/halogen/blob/v0.8.0/docs/prologue/upgrade/0-4.md).

### Added

- `@halogenhq/core` exports `keepSame`, which keeps the identity of the values that a response brings unchanged.
- `@halogenhq/core` exports `yieldToWrites`, the options of a reload that a write cancels.
- `@halogenhq/core` exports `visitOptions`, Inertia's global visit options, which a renderer passes to `createInertiaApp`.
- `@halogenhq/core` exports `followSession`, which a renderer calls before its app, `holdUnsavedForm`, `endSession` and `isUnauthenticated`, for a session that ends under a form that isn't saved.
- `@halogenhq/react`'s `toast` takes an `id`, and replaces the toast that shows under it.
- `halogen::is_session_read_only`, and Go's `halogen.IsSessionReadOnly`, tell a panel's middleware that what the request writes to the session is lost.
- `@halogenhq/react` exports `useFormSelector(store, select)`, which draws a component again once what it selects of a form changes.
- `@halogenhq/core` exports `changeField` and `leaveField`, what a control runs as the user changes it and leaves it.
- A renderer's bundle can hold a Brotli copy beside a file, such as `app.js.br`, which a browser that accepts Brotli gets. The React renderer ships one for each script and stylesheet from 1 KiB.
- The first page prefetches the code of the panel's other pages.
- `Table::search_vector` in Rust and `Table.SearchVector` in Go match and rank a full-text search on PostgreSQL by a stored `tsvector` column that the application's migration adds.
- `halogen:doctor` names the index that the default order of a list of 100,000 rows or more lacks.
- `{renderer}` in the path of an HTTP case is the ID of the renderer that drew the case's last page.
- An HTTP case's `keepsOnceProps` sends the once props of its last page, and `"$absent"` stands for a key that isn't there.
- A response carries the drawing of each Lucide icon that it names, as `iconNodes` beside the names and `recordIconNodes` beside a page of records, so a page shows its icons in its first render and the painted shell shows the navigation's. The browser fetched a file for each icon, after Lucide's map of them all.
- `@halogenhq/core` exports `iconNode`, `keepIconNodes` and `keepPageIconNodes`, which read the drawings of a response.
- `@halogenhq/core` exports `loadCatalog`, which a renderer waits for before it draws a page, `registerCatalog`, which gives a test its messages, and `directionOf`.
- `@halogenhq/core` exports `rememberedQuery`, `rememberQuery`, `rememberedUrl` and `subscribeToRememberedQueries`, and `@halogenhq/core/table` `arrivalQuery` and `opensDefaultView`.
- The renderer's bundle holds `licenses.md`, the licenses of the packages that its scripts hold.
- `Panel::ssr` in Rust and `Panel.SSR` in Go render the panel's pages on the server where the application sets `INERTIA_SSR`, so that a page's first document holds its rows and fields. It takes a Node process beside the application, and it's off by default.
- `halogen:ssr` writes what that process runs to `bootstrap/ssr`, and `halogen:doctor` reports files of another build.
- A renderer's bundle can hold `ssr.js`, which renders its pages on Node. The React renderer ships one.
- `@halogenhq/core` exports `pageAddress` and `resolveUrl`, which read the page's address and resolve a URL against it in the browser and on a server.
- `halogentest.AssertNotification` checks a whole toast: its title, body, status, color and actions.
- `halogen:doctor` flags sessions that live in a cookie outside `local` and `testing`.
- A user whose import stopped tries it again from its notification or their queued runs, while its files are kept and no other import of theirs into the list runs. It resumes after the rows that it wrote, and `POST {panel}/{resource}/imports/retry/{import}` takes the place of `workflow:retry` for them.
- `QueuedRun` in the contract takes `retryUrl`, which resumes an import that failed.
- A return with a remember cookie is in the security trail: the panel dispatches `LoggedIn` for it, whose `remembered` in Rust and `Remembered` in Go tells it from a login with a password.
- The panel dispatches Laravel's own account events beside Halogen's, each once: `AttemptingLogin`, `LoginFailed`, `LoginThrottled` and `Registered`, where it doesn't go through Laravel's guard.
- `halogen:mcp`, a local MCP server that lets a coding agent read the docs of the installed version, each resource's declaration, the schema that a page sends to a user and the doctor's findings. It answers where `APP_ENV` is `local` or `testing`, and changes nothing. Start it with `cargo run --features halogen/dev-mcp -- halogen:mcp` in Rust, and with `go run -tags halogen_dev_mcp . halogen:mcp` in Go. No other build holds it.
- `halogen:install --agents` prints the command that starts that server, and Go's installer has the flag, which writes the agent skill.
- `halogen::testing::DevMcp` and `halogentest.NewDevMCP` call the server's tools in a test.
- `{ "$contains": [..] }` in an HTTP case's expected values matches a list that holds an item for each of its own.
- `{ "$capture": "token" }` in the JSON that an HTTP case expects keeps a text, which the headers of its later steps send as `{token}`.
- `downloadUrls`, beside `fileUrls` on the pages, the record view and the option forms, holds signed links that download the files of a `downloadable` field under their original names. The React renderer's download links follow them.
- `halogen:doctor --advisories` warns about each installed plugin version that the plugin directory's security advisories name, and `--json` gives them as each plugin's `advisories`. Go's `doctor.Plugin.Advisories` holds them.
- `make:halogen-plugin --crate`, and Go's `--module`, write a `compatibility` workflow that runs the plugin directory's check, and a README that says where to publish an advisory.
- `halogen::RendererId` names an asset module's renderer by its `ID`.
- `halogen:doctor` lists each panel's themes with the theme contract's version that they target, as `themes` in `--json` and in the `doctor` tool of `halogen:mcp`.
- The CI of a generated plugin or theme refuses a literal color in a stylesheet's rules, with stylelint.
- Go: the login and password reset pages of the application's own arrange and change the panel's fields, and answer every invalid field at once.
- Go: passkeys as a second factor. `accounts.NewPasskeyAuthentication` offers them, and `halogentest.NewFakeAuthenticator` adds one and answers with it in a test.
- Go's `i18n.Translator.Label` gives the label of a message, which each request reads in its locale.
- Go's `form.NewHasManyRepeater` edits the records of a has-many relationship as the items of a form. `OrderColumn` stores their order, and `AfterCreate`, `AfterSave`, `BeforeDelete` and `AfterDelete` run around each record's write.
- Go's `Resource.SaveRecordFunc` and `DeleteRecordFunc` replace the write of a save and a delete, as `CreateRecordFunc` does of a create.
- Go's `TextInput.Password` takes a column that the record's JSON leaves out with `json:"-"`, as a password's hash.
- Go's `FormWithExtra` adds fields that no column stores to a resource's or a relation manager's form, and `form.Extra` gives them to its hooks.
- Go: a relation manager shows the columns of a belongs-to-many relationship's join row with `table.NewJoinRowTextColumn` and `NewJoinRowIconColumn`, and its `JoinRowForm` asks for them as **Attach** links a record, or as the HTTP API's attach does with its `input`. `halogentest.RelationManager.AttachWith` sends them.
- Go's `Table.ModelLabel` and `PluralModelLabel` name a relation manager's records apart from the related resource's.
- Rust: a field's `after_state_updated` runs in an action's modal. `TestPanel::action_form_state`, `resource_action_form_state`, `bulk_action_form_state` and `page_action_form_state` test it, and `TestRelationManager` has the first and the third.
- Go: a field's `AfterStateUpdated` runs in an action's modal and in a relation manager's form. `halogentest.ActionFormState` and `RelationManager.FormState` test it, and `FormState.Set` takes the path of an item's field.
- The modal of any action takes a dependent, searched or relationship select of its own, on a page and in the user menu too. Each loads its options from `GET {action URL}/fields/{field}/options`, authorized as the run.
- Rust: `TestPanel::action_options`, `resource_action_options`, `bulk_action_options` and `page_action_options` read the options of a modal's select, and `TestRelationManager` has the first and the third.
- Go's `Select.CreateOptionFormWith` creates the related record through a form of its own, which the related resource saves under its policy, hooks and events.
- A relationship select opens its related resource's table to choose from, with `table_select::<PostResource>()` in Rust and `TableSelect()` in Go: the table's columns, search, filters, tabs, sort and pages, over the records that the select offers. A relation manager's **Attach** and **Associate** do with `pick_from_table()` and `PickFromTable()`.
- `TestPanel::select_table`, `TestRelationManager::linkable_table` and `select_table`, and `assert_select_table` read that table in a Rust test, and `halogentest.RelationManager.LinkableTable`, `SelectTable` and `ReadSelectTable` in a Go one.
- Go: `halogentest.AssertThemeConforms` holds a theme to the theme contract, the contrast rules and the default Content Security Policy, and `make:halogen-theme --module` writes the test that runs it.
- Go: personal access tokens, which a panel keeps with `AccessTokens(ai.NewAccessTokens("halogen_access_tokens"))`, each with scopes, resources and an expiry of 90 days at most.
- Go: an OAuth 2.1 authorization server for AI clients, which `OAuth(ai.NewOAuthServer("halogen_oauth"))` turns on: PKCE, Client ID Metadata Documents, dynamic registration, a consent page, rotating refresh tokens and an identity provider's grants from `HALOGEN_MCP_IDP_ISSUER`.
- Go: `form.NewAIAccess` places a user's tokens and AI clients on a page, and a policy's `RevokeAIAccess` lets an admin revoke a colleague's.
- Go: `halogen:install --ai` writes the stores and migrations of the tokens and the OAuth server, `halogen:prune` deletes what ended more than a day ago, and `halogen:doctor` reports a missing table.
- Go: `halogentest.CreateAccessToken` and `halogentest.ReadAIAccess`, and `AssertSecurityEvent` takes the events of package `ai`.
- Go: `halogentest.NewFakeIdentityProvider` signs ID-JAGs and gives its JWK set, and `halogentest.NewFakeExportFormat` records the files that an export writes with it.
- Go: the HTTP API, which `API(api.New())` serves at `{panel}/api` with personal access tokens, and a resource's `API` function opens: reads, writes over the edit page's version in `If-Match`, actions, queued runs, relation managers, its own representation and input, problem details and an OpenAPI 3.1 document. `WithoutFields` keeps out the named columns and every value that the resource's own functions compute.
- Go: `WithoutUI` serves a panel's API and MCP server alone, and `halogen:openapi` writes the API's document.
- Go: `halogentest.NewAPI` calls the API as a user's script, and `AssertProblem`, `AssertPreconditionRequired`, `AssertPreconditionFailed` and `AssertRunQueued` read its answers.
- `halogen:mcp`'s `list-resources` gives what the MCP server and the HTTP API open of each resource in Go too.
- Go: the write events, `ActionRan`, `BulkActionRan` and `AuthorizationDenied` carry an `Origin`: what the user acted through, its client's name and its access token's ID. `halogen.OriginOf(ctx)` reads it in a request and in the jobs that the request dispatched, and the activity log shows "Minh Nguyen via the API".
- Go's `entries.TextEntry` and `richcontent.Renderer` take `FileAttachmentsDisk` and `FileAttachmentsVisibility`, and show the images that a rich editor stored by their disk's URLs, signed on a private disk. `richcontent.ShowAttachments` does it for any HTML.
- The confirm page takes a recovery code, as the challenge does. A user with neither a password nor a second factor confirms with a recent login, and the page offers to log in again after that.
- `halogen::auth::record_login`, and Go's `accounts.RecordLogin`, record a login that the application's own login page did, for the confirmations that a login stands for.
- `@halogenhq/core` exports `isConfirmationRequired`, which tells the `423` of a missing confirmation from a lock's.
- A text column of a relationship to several records takes `list`, `bulleted`, `limit_list` and `expandable_limited_list`, which format the list of their values. Go's `table.NewRelationshipTextColumn` takes such a relationship, as `&p.Tags`.
- `TextColumn::url_to_related` in Rust and `URLToRelated` in Go link a relationship column's cells to the related record: its View page, or else its Edit page, as the related resource's policy allows.
- `StoreHooks` takes `mcp` and `api`, which open a resource over a record store to the MCP server and the HTTP API, and the boot checks what they open against the actions that the resource runs. Go's `StoreResource` takes `MCP` and `API`.
- Go: `Table.RecordURLFunc` links each row to the URL that a function over the record gives, and `Table.WithoutRecordURL` leaves the rows with no link, as Rust's `record_url_with` and `without_record_url` do.
- Go: `Select.IgnoreRecord` leaves the record being edited out of a relationship to its own model, such as a section's parent, and refuses its key on a write.
- Go: a `TextInputColumn` edits a `uuid.UUID` and a `netip.Addr`.
- Go: a `CustomColumn` takes `Tooltip`, `TooltipFunc`, `Description`, `DescriptionFunc`, `SearchableIndividually`, `WithoutGlobalSearch` and `WithoutSearchFolding`, as Rust's does.
- `Panel::action::<A>()` in Rust and `Panel.Actions` in Go add an action that no page and no menu shows, which the HTTP API and the MCP server open by its name, also in a panel without pages.
- The OpenAPI document describes a list's rows and a record by the types of the columns that they show, where it gave an open object.
- `contract/v1` describes the HTTP API's successful answers in `api.schema.json`. `halogen-schema` and Go's `schema` hold `RecordPage`, `ActionRunResult`, `PanelActionResult`, `AcceptedRun` and `RunStatus`, and both test kits check the answers against them.
- Go's `schema` package has a `schema.Icon` constant for each Lucide icon of the contract, such as `schema.IconEye`, which `go generate` writes from `icons.schema.json`.
- `@halogenhq/core/table` exports `rowTarget`, `isEditableColumn` and `isCustomColumn`.
- `halogen::reaches_nothing` keeps a resource's `query` from reaching any record, for a guest it doesn't admit.
- `halogen::schema::BuiltinFilter` types the built-in filters, and the contract's `Filter` is `BuiltinFilter | CustomFilter | OpenFilter`.
- `TableWidget::tab` and `ListUrl::tab` open a tab with `?tab=`; Go has `TableWidget.Tab`, and `ListURL.Tab` writes `tab=`.
- `@halogenhq/core/filters` has `FilterOf<C>` and `isBuiltinFilterName`, which takes a filter's component name.
- `Table::search_engine(Post::search)` searches a `#[model(searchable)]` model's search engine, behind the `search` feature.
- `halogen::store` exports every store trait: `DatabaseNotificationStore`, `ActivityLogStore`, `DiscussionStore`, `CollaborationDraftStore`, `SavedViewStore`, `AccessTokenStore`, `OauthStore` and `EnterpriseIdentityStore`, beside `RecordStore`.
- The contract's request bodies `BulkActionRun`, `BulkSelection`, `SavedViewWrite` and `DiscussionMessageWrite`, `UploadTarget` and `RecordView`, with their Rust and Go types.
- `@halogenhq/core` exports `requestJson`, `errorMessage` and `fieldErrors`. `errorMessage` is `undefined` for a `401`, whose message isn't worded for the user.
- `@halogenhq/react` exports `FilterButton`, `FilterChips`, `ActionButtonProps` and `SectionProps`.
- `@halogenhq/core`'s `rich-content` utility styles a rich editor's HTML and rendered Markdown, and `.color-{name}` binds a built-in color's `--tone` variables.
- `halogen::testing::FieldPath` names a field in a repeater's items (`FieldPath::item`), a builder's blocks (`FieldPath::block`) or a relationship select (`FieldPath::relationship`), and `EntryName` a relationship's or a computed entry (`EntryName::relationship`, `EntryName::computed`).
- `AssertableHalogenPage::submitted` reads what a resource page's form submits as it opens, with the record's version.
- `TestPanel::asset_version` reads the panel's Inertia asset version.
- `TestPanel::action_upload` uploads a file for a field of an action's modal, and `AssertsHalogenJson::assert_upload_invalid` asserts an upload's refusal.
- `TestPanel::dashboard_options` fetches a dashboard filter's options, and `AssertsPrecognition::assert_precognition_link_invalid` asserts a refused link of a relation manager.
- `halogen`'s `testing` feature: `halogen::testing::FakeIdentityProvider` signs ID-JAGs and serves its JWK set, and with `passkeys`, `FakeAuthenticator` answers the panel's passkey ceremonies at `APP_URL`'s relying party.
- `@halogenhq/core/date-time` and `@halogenhq/core/grid` hold the date, time and grid logic of the field controls, and core's `fields.css` has the `inline-label`, `editor-content` and `time-segments` utilities.
- `@halogenhq/core` exports `isPanelUrl`, `pathOf` and `initials`, and `@halogenhq/core/multi-factor-authentication` holds `isPasskeySupported`, `createPasskey`, `getPasskey` and `qrCode`.
- Go: `i18n.WordsOf` returns a builder's words as they read at boot, with the catalog's label that a request reads.
- `@halogenhq/core/form-session`'s `createFormSession` runs a form on Inertia's core router, its `http` client and Precognition, with `subscribe` and `getSnapshot` for any renderer. It starts on the `errors` that the page came with, keeps the draft under `draftKey` and autosaves after `autosave.delay`.

### Changed

- **Breaking:** the default theme is ink in light mode and chlorine, `#c9f31d`, in dark mode, on neutral surfaces. `Colors::primary("#3654d5")`, and Go's `Primary`, keep 0.3's blue.
- **Breaking:** the Rust edition runs on Laravel for Rust 0.4, which stores ULIDs in lowercase. On PostgreSQL and SQLite, migrate the IDs that 0.3 wrote before you start the panel, as [the upgrade guide](https://github.com/halogenhq/halogen/blob/v0.8.0/docs/prologue/upgrade/0-4.md#protecting-stored-data-stored-ulids) shows: a token, a saved view or a discussion keeps its uppercase ID until then, and nothing finds it.
- **Breaking:** `ResourceImports::prune_imported_rows` and `ManagesRelation::prune_imported_rows` take the IDs of the imports whose rows go, in place of a ULID that they started before.
- **Breaking:** Rust's `one_of` and `not_one_of` of a field take `laravel::validation::IntoRuleChoice`: text, or the variants of a `laravel::Enum`.
- **Breaking:** `halogen::testing` leaves `precognitive` and the assertion on a valid answer to Laravel, whose `assert_successful_precognition` takes the place of `assert_precognition_valid`.
- **Breaking:** the `translations` prop is gone. The panel serves each locale's messages as a module at `{panel}/lang/{locale}.js`, compressed once and immutable at its content hash, and `panel.catalogUrl` names it. Read a message with `useTranslator()` of `@halogenhq/react` or `translator(props)` of `@halogenhq/core`, which takes `panel` alone, in place of `props.translations`.
- **Breaking:** `lang` is one of the panel's own path segments, so no resource or page can take it as its slug.
- **Breaking:** Go's `i18n.Translator` has no `Version`.
- **Breaking:** the npm packages, and the Node process of server rendering, require Node 26.
- **Breaking:** Go requires Laravel for Go 0.4, which renames its relationship calls and takes a relationship's name last. `model.Attach` takes models, and `model.AttachTo` the name and the keys.
- **Breaking:** Go: live validation runs on Laravel's Precognition. An endpoint that `Panel.Routes` or `Panel.AuthenticatedRoutes` registers needs `.Precognitive()` for it, and a route without a form answers a Precognition request with a `400`.
- **Breaking:** Rust: `Form`, `Table`, `Infolist`, `ImportAction` and `ExportAction` hold their setters and their schema alone. What the panel reads of them, such as `Table::for_user` and `ExportAction::row_cap`, isn't public.
- **Breaking:** Rust: `Actions`, `ActionGroup`, `BulkActions` and `BulkActionGroup` hold their setters and their schema alone. What a request does with them, such as `Actions::find` and `Actions::states`, isn't public, nor are `BulkRun`, `Replica` and `DeleteAction::deleted`.
- **Breaking:** Rust: `RecordAction` and `BulkRecordAction` are over the panel's user rather than the resource, and take a record as an `ErasedRecord`. `ReplacedCreate`, `ReplacedSave` and `ReplacedDelete` are over the user alone.
- **Breaking:** Rust: a model that `CreateAction::create_with`, `EditAction::save_with` or `DeleteAction::delete_with` writes is `Sync`, as every `#[model]` without a `Cell` is.
- **Breaking:** Rust: `GlobalSearch` has no type parameter, and `ModelQuery` is `halogen::ModelQuery`.
- **Breaking:** Rust: the items of a `RepeatableEntry` and the data of a page with a form are `Send + Sync`.
- **Breaking:** Rust: a resource that `#[halogen::resource]` declares implements `Resource` alone, whose accessors reach what it can do: `PostResource::new().identity().slug()` in place of `ResourceIdentity::slug(&PostResource::new())`. `writes()`, `exports()`, `imports()`, `global_search()`, `tenancy()`, `activity_log()` and `discussions()` give an `Option`. The capability traits are sealed: Halogen's resources alone implement them.
- **Breaking:** Rust: `ChildWrites`, `ChildWrite`, `ChildPolicy`, `Children` and `kept_children_error` of `halogen::form`, which the resource macro's has-many writes used, aren't public.
- **Breaking:** Rust: an import's run records the ID of each batch that it queues, so finish the running imports before you deploy.
- **Breaking:** `@halogenhq/core`'s `trackRequests`, `isRequesting`, `subscribeToRequests` and `afterRequests` are `trackVisits`, `isVisiting`, `subscribeToVisits` and `afterVisits`, which follow the router's visits alone.
- **Breaking:** `@halogenhq/core`'s `retryingLockedSession` is gone: a `423` shows its toast without a second try.
- **Breaking:** `@halogenhq/react`'s `useIsRequesting` is `useIsWriting`.
- **Breaking:** `useFormStore` and `createFormSession` return a `FormStore` that is one object for the form's life, with `getField` for one field and `item` for one item of a list. What the form shows is a `FormSnapshot`: read `store.values`, `store.isDirty` and the rest with `useFormSelector`, or from `store.getSnapshot()` in a handler.
- **Breaking:** `@halogenhq/core` keeps `resolveForm`, `itemPatches`, `validatesOnBlur`, `followers`, `derivedValues`, `runTransform` and `copyNotification` to itself, since the form session runs them.
- **Breaking:** the badge that `count_badge_with` in Rust and `CountBadgeFunc` in Go read loads after the page, in the deferred prop `actionBadges` by the action's name, where `actionStates` held it and the page waited for it. The action's `countBadge` tells a renderer to keep room for it. On a list it loads again with the tabs' counts after a write, a poll and a live update.
- **Breaking:** one query counts the tabs with a badge, in place of one for each. `ResourceReads::tab_counts` takes the tabs, in place of `count`.
- **Breaking:** the list page's `summaries` is two props: `pageSummaries`, which comes with the records, and `allSummaries`, a deferred prop for which neither the records nor the tabs' counts wait. `IndexRecords::page_summaries` and `ResourceReads::summaries` take the place of `IndexRecords::summaries`.
- **Breaking:** the icons are Lucide 1.89.0's. `navigation-2` and `navigation-2-off` are `navigation-vertical` and `navigation-vertical-off`, `square-split-horizontal` is `square-axis-vertical`, and `square-split-vertical` is `square-axis-horizontal`, in the constants' names too. Sixteen icons are added, `grid-lines` and `search-sparkles` among them.
- **Breaking:** `ResourceSchema` in Rust answers before it builds: `table_answer` and `schema_answer` ask the policies, `table_schema_for` and `schema_for` build from the answer, `revision` hashes what the resource declares, and `offer_related` fills the relationship filters. They take the place of `index_schema`. `form_access`, `create_form_access` and `form_schema_for` take the place of `form_for` and `create_form_for`.
- **Breaking:** `ResourceIdentity` in Rust has `record_route_key_name` and `record_title_attribute`.
- **Breaking:** `FormRecord::infolist` is the `InfolistAccess` of the record, beside `FormRecord::lazy_sections`.
- **Breaking:** `Actions::to_schema_for` and `BulkActions::to_schema_for` take the `ActionsAccess` that `access(user)` returns. `schema_for(user)` does both. `GlobalSearch::table` borrows the table.
- **Breaking:** `FormRecord::model` in Rust is the record that the page read. `ManagesRelation::bind` borrows the owner's record, `ResourceActivityLog::activity_subject` takes the record in place of its key, and `ResourceDiscussions` has `discussion_of`.
- **Breaking:** a bulk action's run flashes its toast alone. `bulkOutcome` is gone from the flash and the contract, with `assert_outcome` and `bulk_outcome` of `halogen::testing` and `halogentest.AssertOutcome`: check the toast with `assert_notification` or `AssertNotification`. The HTTP API and the MCP server answer with each record's outcome as before.
- **Breaking:** `RecordOutcome` and `Outcome` are in the contract's `records.schema.json`, and `halogen::action::BulkOutcome::to_schema` returns the records' outcomes.
- **Breaking:** Rust: a plugin adds its crate's `ServiceProvider` in `Plugin::providers`, which takes the place of `Plugin::config` and `Plugin::services`.
- **Breaking:** a plugin that loosens the panel's security refuses to boot: `guest_access`, `allow_public_files_disk`, `without_history_encryption`, `without_session_lock` and `content_security_policy_report_only`, and Go's setters of the same names, are the host's to call.
- **Breaking:** Rust: `AssetModule::new` and `AssetModule::embedded` take their target as the first argument: a renderer such as `React`, `RendererId("react")` or `CustomElements`. A generated plugin names its renderer by ID, so an application on another renderer doesn't compile that renderer's crate.
- **Breaking:** Rust: `assert_plugin_conforms::<U, R>(plugin)` checks the plugin's value, and `assert_plugin_conforms_in` the plugin as the panel adds it.
- **Breaking:** Go: a plugin's `Boot` takes the application's `*laravel.Registrar` before the `PanelInfo`, so the value of each panel that lists the plugin checks the deployment's settings against its panel. The value of a panel that didn't install the plugin read none. A `Boot` method of another signature, which the panel can't call, fails the boot.
- **Breaking:** a rich editor's TipTap additions are its extensions. `RichEditorExtension` and `extension` take the place of `RichEditorPlugin` and `plugin` in Rust, `richcontent.Extension` and `Extension` that of `richcontent.Plugin` and `Plugin` in Go, and `extensions` that of `plugins` in the schema.
- **Breaking:** a theme declares the version of the theme contract that it targets, `const CONTRACT: u32` in Rust's `Theme` and the second argument of Go's `halogen.NewTheme`. The contract is the design tokens and the `data-halogen-*` hooks, frozen as version 1, and a panel refuses to boot with a theme for another version.
- **Breaking:** Rust: `assert_theme_conforms` refuses a token or a selector outside the theme's version of the contract.
- **Breaking:** every renderer shares `@tiptap/core` with its asset modules, as `runtime/tiptap-core.js` in its bundle, where only React's did.
- **Breaking:** Rust: two panels that keep their users' notifications in different models refuse to boot, where one panel's bell stayed empty.
- **Breaking:** Go: an application lists `console.New[models.User]()` and its panels, and nothing else. `console.New` takes the place of `console.Commands`, and a panel registers its renderer, its notifications and its discussions, which the application listed before it.
- **Breaking:** Go: `halogen.Renderer` is a `laravel.Package`, and `DatabaseNotificationStore` and `DiscussionStore` have no `IsRegistered`.
- **Breaking:** Go: a panel's package writes the type of its users once, in `var panels = halogen.For[models.User]()`. `NewResource`, `NewRelationManager`, `NewHasOneRelationManager`, `NewRecordPage`, `NewDashboard`, `NewSubNavigation`, `NewRenderHook` and `CurrentPanel` are methods of `panels`, as in `panels.NewResource[models.Product]()`. The generators write them.
- **Breaking:** Go's `navigation.Item`, `MenuItem` and `Builder`, `accounts.MultiFactorAuthentication` and `ImpersonateAction`, and `action.ResourceURLAction` have no type parameter. The panel refuses to boot when their functions take another type of user than its own, and an item that `NavigationFunc` builds fails its request.
- **Breaking:** Go's `navigation.Item`, `MenuItem` and `Builder` have their setters alone. What read them back is gone: `Label`, `GroupLabel`, `Target`, `Parent`, `IsVisible`, `HasBadge`, `Badge`, `Overlay`, `Problem` and `Resolve` of an item, `Action`, `Problem` and `Resolve` of a menu item, and the builder's `All`.
- **Breaking:** `RecordsChanged` names its records in `keys`, where it named one in `key`. A bulk action, an import, a reorder and an undo send one event for up to 100 records, where each record sent its own.
- **Breaking:** a password reset goes by email, whatever field the panel's users log in with. `RequestPasswordResetFields`, `ResetPasswordFields` and `PasswordResetRequested` have `email` in place of `login`, and so does the page `Halogen/Auth/ResetPassword`. Rust finds the user with `UserProvider::find_by_email`.
- **Breaking:** each panel names its own social callback, `{panel}/auth/{provider}/callback` on the request's host, so two panels can offer one provider. A panel reads no `*_REDIRECT_URI`.
- **Breaking:** Go's `halogen:doctor --json` names a policy's function `method`, as Rust's does, and each ability in snake_case, such as `view_any`. `doctor.Policy` has `Method` in place of `Function`.
- **Breaking:** a decimal average rounds a tie away from zero, as Laravel and the databases do: orders of `10.00` and `10.25` average `10.13`, where they averaged `10.12`.
- **Breaking:** a write's listener that fails once the record is saved is reported, and the write answers as saved, with its files.
- **Breaking:** Rust's `StoredFiles::settle` takes what the write answered, in place of `commit` and `discard`.
- **Breaking:** Go: `accounts.NewLogin`, `NewRequestPasswordReset` and `NewResetPassword` take the place of `halogen.NewAccountPage`. `Form` receives the panel's fields and returns the whole form, and `AuthenticateFunc` receives the request in place of its context.
- **Breaking:** Go: `Prepare` of an `accounts.MultiFactorAuthenticationProvider` returns an `accounts.Prepared` beside its error, and `passkey` is the ID of a built-in provider.
- **Breaking:** Go's `FileVisibility` is in `schema`, as `schema.FileVisibilityPublic` and `schema.FileVisibilityPrivate`, in place of `form.FileVisibility` and its constants.
- **Breaking:** Go: the panel refuses to boot with a theme that loads a file its module lacks, one of the public directory, or one of an origin that the panel's Content Security Policy doesn't allow.
- **Breaking:** a modal's relationship select offers the records of the related model's resource, narrowed by its own query, where it offered what the form's select of the same column did. The panel refuses to boot with one only when it has no resource of the model.
- **Breaking:** Rust: an action's run checks what a dependent or searched select chose against its options.
- **Breaking:** Rust: `ResourceActions::action_form` takes the place of `action_upload` and gives the modal's whole form. `run_record_less_action`, `action_modal` and `run_bulk_action` take no `related`, and `halogen::action::Relationships` is gone.
- **Breaking:** Go: an action's run and a schema page's submit check what a dependent or searched select chose against its options.
- **Breaking:** every change of a second factor requires a recent confirmation on the confirm page: an authenticator app, its recovery codes, emailed codes, a passkey and the actions of a provider of the application's own. Turning off an app or emailed codes and replacing the recovery codes take no code of their own, and a passkey was added and removed without any proof. The login stands for the confirmation only in the set-up that the panel requires.
- **Breaking:** the contract's `AuthConfirmPasswordProps` requires `hasPassword` and `hasRecovery`, and `MultiFactorAuthenticationState` the `confirmUrl` that its controls visit.
- **Breaking:** Go: `entries.NewComputedTextEntry` and `table.NewComputedTextColumn` take the type that their function returns, and the boot checks a text entry's and a text column's formatters against it, and a relationship's against its column, or a list of it for a relationship to several records, as against a field. A computed entry or column that returns `any` takes no formatter that needs a type, such as `Date` or `Bulleted`.
- **Breaking:** a text entry's and a text column's `limit`, `words` and `limit_list` panic on 0 in Rust, and Go's `Limit`, `Words` and `LimitList` fail the boot below 1, where they dropped the count.
- **Breaking:** a text entry's `file_attachments_disk` and `file_attachments_visibility`, and Go's `FileAttachmentsDisk` and `FileAttachmentsVisibility`, fail the boot without `html()` or `HTML`, which they did nothing without.
- **Breaking:** an upload names what it is for and its field in the query string of `POST {panel}/uploads`, and its multipart form holds the `file` alone. Core's `uploadFile` and both test kits send it so.
- **Breaking:** the contract's `AiAccessState` and `CreatedAccessToken` leave out `mcpUrl` in a panel that serves its HTTP API alone. It is an `Option<String>` in `halogen-schema` and a `*string` in Go's `schema`, and the token's dialog shows the MCP server's URL only in a panel that has one.
- **Breaking:** Go: the activity log's table needs a nullable JSON `origin` column, which `halogen:install --activity-log` writes. Add it to an existing table with `table.JSON("origin").Nullable()`.
- **Breaking:** an action that runs for the user on no record is a `PanelAction` in both editions. Rust's `UserMenuAction` takes that name, and Go's `action.UserMenu`, `NewUserMenuAction` and `UserMenuAction` are `action.Panel`, `NewPanelAction` and `PanelAction`.
- **Breaking:** a select's option form outside a resource's form, which never worked, stops the boot: in an action's modal, in a relation manager's form and among a dashboard's filters in both editions, and in Go in a page's form and in an item of a repeater or a builder too. Drop `create_option_form`, `create_option_form_with` and `edit_option_form`, or Go's `CreateOptionForm`, `CreateOptionFormWith` and `EditOptionForm`, from those selects.
- **Breaking:** resource, relation manager, store and page hooks are trait methods of `ResourceHooks`, `RelationManagerHooks`, `StoreHooks`, `Page` and `RecordPage`, so a misspelt hook or a wrong signature fails to compile.
- **Breaking:** each hook has one signature: a hook that does I/O is an `async fn`, the create and save hooks take the form's extra input before the user, and `query` takes the user as an `Option` and the resource's configuration.
- **Breaking:** `#[halogen::page]` goes on an `impl halogen::Page` or `impl halogen::RecordPage` block.
- **Breaking:** a schema page's `mount` returns its starting values in an `Option`, and its `table` an `Option<PageTable>`.
- **Breaking:** a resource's `record_heading` words its edit and View pages with their record, where `page_heading` words the list and the create page alone.
- **Breaking:** `Panel::oauth` names the OAuth server's tables.
- **Breaking:** `check_current_password` lives in `halogen::auth`.
- **Breaking:** `useFormStore` binds the form session and takes its options as one object: `useFormStore({ components, operation, record, endpoint, live, actions, draft })`. A form's `autosave` is the last autosave's status, where it was a function.
- **Breaking:** `FormStoreValues` is `FormValues`, the one type of a form's values.
- **Breaking:** `halogen::testing::HttpCases` runs each HTTP case as a test of its own from a target with `harness = false`, with the case's `env`, and `only`, `except`, `known_missing` and `acting_as_first` replace `case`, `HttpCase` and `assert_passes`.
- **Breaking:** Go's panels take resources as `halogen.PanelResource[U]`: `Panel.Resources`, `ResourcesFunc`, `RenderHook.Resources`, `SubNavigation.Resource` and `NavigationParentItem`. `NewStoreResource` returns a `*halogen.StoreResource[R, U]`, which has no model-only setters.
- **Breaking:** Go's `Resource` keeps its builder methods, URL helpers, `ScopedQuery`, `Under` and `Clone`; tests reach its boot and schema through `halogentest.AssertResourceBoots` and `halogentest.ResourceSchema`, which takes the application's context.
- **Breaking:** Go's `PanelInfo.Resources` holds `[]halogen.Labels`, and `ActivityPanel.Resources` holds `[]halogen.ActivityResource`, which `ActivityLog.Timeline` takes.
- **Breaking:** Go: a store resource's policy needs `ViewAny` and the abilities that its pages and Delete action call. An ability that it leaves out is one nobody has, which `Panel.Abilities` leaves out.
- **Breaking:** Go: a `TableSource` without a `Total` returns up to `query.Limit()` rows, and a page of exactly `PerPage` rows offers no next page.
- **Breaking:** `CustomPage` extends `PanelPage`: a custom page declares its user, slug, cluster, title and navigation in `impl PanelPage`, as a dashboard does.
- **Breaking:** every page's title and navigation label are `PanelPage::title()` and `navigation_label()`, which return a `Label`, and its navigation constants are `PanelPage`'s.
- **Breaking:** a cluster derives `halogen::Cluster` with `#[cluster(..)]`, and its title, navigation label and breadcrumb are `fn .. -> Label`.
- **Breaking:** table filters, tabs, searches and sorts take their queries as closures: `Tab::query_with`, `TernaryFilter::query_with`, `QueryFilter::query_with`, `CustomFilter::new(..).query_with`, `Table::search_with` and `Sort::named(..).query_with`.
- **Breaking:** a list's query carries its open tab as `tab` (`TableQuery::tab`, `query.tab` in `@halogenhq/core`), which `?tab=` alone sets, and a filter may be named `tab`.
- **Breaking:** `Stat::of(query)`, `Trend::of(query, date)` and `Partition::of(query, column)` end in the aggregate: `.count()`, `.sum(..)`, `.avg(..)`, `.min(..)` or `.max(..)`; Go's `widgets.NewStatAggregate(query)`, `NewTrend(query, date)` and `NewPartition(query, relation)` end in `Count`, `Sum`, `Avg`, `Min` or `Max`.
- **Breaking:** `@halogenhq/core`'s `Filter` is a discriminated union, and `@halogenhq/core/filters`' `isBuiltinFilter` takes a filter.
- **Breaking:** a `DateFilter` that takes times says so with `time`, its setter's name, where it said `hasTime`.
- **Breaking:** Go: `table.NewFormQueryFilter[I]` and `table.NewCustomFilter[I]` take a `QueryFunc` over their typed input.
- **Breaking:** Go: `halogenhq.dev/halogen/auth` is `halogenhq.dev/halogen/accounts`, and the panel's account setters are `Panel`'s own.
- **Breaking:** Go: `halogen.NewPanel` and `Panel.ActivityLogPage` take the ability's function, `func() auth.Ability[U]`, as `halogen.NewPanel("admin", policies.ViewPanel)`.
- **Breaking:** Go: `Panel.SocialLogin` takes only providers, and the user type finds its account through `accounts.HasSocialLogin`'s `FindForSocialLogin`.
- **Breaking:** Go: `TextColumn.Description`, `FileUpload.StoreFileNamesIn`, the fields' `DeriveFrom`, the form `Tab.BadgeCount`, `Table.DefaultSort`, the table `Tab.Filter` and `Tab.Constraint`, `Indicator.Removing`, `action.NewCopyClientAction` and `action.NewSetClientAction` take typed field pointers.
- **Breaking:** `PanelPage`'s and `Cluster`'s navigation group is `fn navigation_group() -> Option<Label>`, and `NavigationGroup::new`, `NavigationItem::group`, `PageOptions::navigation_group` and `ResourceNavigation::navigation_group` use a `Label`.
- **Breaking:** `EmailAuthentication::code_expiry(10.minutes())` sets how long a mailed code lasts, and Go's `CodeExpiry` takes a `time.Duration`.
- **Breaking:** `Panel::content_security_policy(directive, sources)` and Go's `ContentSecurityPolicy(directive, sources...)` add sources with no closure, beside `content_security_policy_report_to`, `_report_to_panel` and `_report_only` (Go's `ContentSecurityPolicyReportTo`, `ReportToPanel` and `ReportOnly`).
- **Breaking:** Go: `halogentest.ReadList` returns a `ListPage` with the chained assertions of a relation manager's table, and a record's key is any value that names it.
- **Breaking:** Go: `halogentest`'s `AssertRecordActionVisible`, `AssertRecordActionHidden`, `AssertRecordActionEnabled`, `AssertRecordActionDisabled` and `AssertRecordActionHasURL` read a record page's header and take no key.
- **Breaking:** the feature stores are derives written after `#[model(..)]`: `#[derive(halogen::DatabaseNotificationStore)]` with `#[database_notification(..)]`, and `ActivityLogStore` with `#[activity_log(..)]`, `DiscussionStore` with `#[discussion(..)]`, `CollaborationDraftStore`, `SavedViewStore` with `#[saved_view(..)]`, `AccessTokenStore` with `#[access_token(..)]` and `OauthStore` with `#[oauth(..)]`. Each takes `user = User` by default.
- **Breaking:** each store trait's `has_table` defaults to the model's table on the model's connection, and the panel's store setters take a `#[model]`.
- **Breaking:** an `Input`'s keys and a `Blocks` variant's tag follow serde's `rename`, `rename_all`, `flatten` and `skip`, and a flattened input's keys are the outer input's.
- **Breaking:** the View page asks the policy's `view` when it has one, and its `update` when it doesn't.
- **Breaking:** Halogen's `search` feature enables laravel-rust's `search`, and `search_mode(SearchMode::Engine)` without `search_engine` is a boot problem.
- **Breaking:** an action's modal, a row's expansion and a record's View in a modal are JSON endpoints under the record: `GET {resource}/{key}/action-modal`, `/{key}/expansion` and `/{key}/record-view`, and a relation manager's `/{related}/action-modal`. A record page or a nested resource can't take one of their names as its slug.
- **Breaking:** `ActionButton` takes `view`, `size` and `outlined` in place of `appearance`, and a button without a color is neutral.
- **Breaking:** `Section` is the panel's own: a named `group` whose toggle is a button at the header's end, named by the `title` that a `collapsible` section needs, with `icon`, `headingLevel`, `secondary`, `footer`, `open` and `onOpenChange`.
- **Breaking:** the test kit's field helpers take a column, an input's key or a `FieldPath`: `form_field`, `assert_form_field_*`, `options`, `option_form`, `create_option`, `edit_option_form`, `update_option`, `upload`, `edit_upload`, `page_options`, `page_upload`, `record_page_options`, `record_page_upload` and `TestRelationManager::options`. `form_field` and `assert_form_field_*` need a page typed by `resource::<R>()`, and `page_options` serves a schema page's fields, where a dashboard's filters take `dashboard_options`.
- **Breaking:** `assert_infolist_entry_exists`, `assert_infolist_entry_hidden` and `assert_infolist_entry_state` take a column, an input's key or an `EntryName`; `column_options` takes a column, and `LoggedActivity::change` and `changed` a column or a `FieldPath`; `assert_halogen_invalid` and `assert_precognition_invalid` take columns, as `[Comment::status]`.
- **Breaking:** `TestPanel::action_modal::<R, A>(key)` and `footer_action_modal::<R, A, F>(key, parent)` read the modal's endpoint without an asset version, and `AssertsHalogenJson::assert_action_modal` returns its `ActionModal`.
- **Breaking:** Go: `halogentest.ActionModal` and `FooterActionModal` take the resource's list path and read the modal's endpoint, whose JSON holds `fill` at its root.
- **Breaking:** `acting_as_past_challenge(&user)` on `TestRequest`, `TestFormState` and `TestFormAction` acts as the user past the multi-factor challenge.
- **Breaking:** the test kit's traits on the framework's fakes and requests are named as verb phrases: `AssertsHalogenBroadcasts`, `AssertsCollaboration`, `AssertsQueuedExports`, `AssertsQueuedActions`, `AssertsDatabaseNotifications`, `AssertsDiscussionNotifications`, `AssertsDiscussionBroadcasts`, `AssertsDiscussionMail`, `ReadsEmailChangeLinks`, `ReadsEmailAuthenticationCodes` and `MakesPrecognitiveRequests`.
- **Breaking:** `assert_activity_logged` and `assert_activity_not_logged` are `TestPanel`'s own methods.
- **Breaking:** `halogen::testing::prelude` holds the kit's traits and `FormData`; `TestPanel`, the other types and the `assert_*` functions are imported from `halogen::testing`, `Outcome` from `halogen::action` and `SortDirection` from `halogen::table`.
- **Breaking:** `@halogenhq/core`'s formatters take the value, then one options object: `formatNumber(value, { locale, ...format })`, `formatDate(value, { format, locale, timeZone })`, `formatBucket(label, { interval, locale, timeZone })` and `comparisonChange(comparison, { locale })`.
- The page lies on a darker chrome as a sheet beside the docked sidebar, whose current item is raised with a bar in the primary. `--sidebar` is a color of its own rather than `--inset`, `--radius` is `0.5rem`, and a page's title is 28 px.
- A link that stands alone is underlined, by the `link-underline` utility of core's preset.
- Halogen has a new logo, a panel with a lit corner.
- Rust: a panel's handlers see no `Precognition` header, which the panel reads after the host's middleware, and each route that validates live answers `Vary: Precognition`.
- Go: a queued action gets its input trimmed, with `null` for an empty text, as an immediate one does.
- Go: a user whom 0.3 remembered logs in once more, since Laravel drops a remember cookie without an expiry.
- Rust: the code behind forms, tables, infolists, writes, deletes, record and bulk actions, imports, a resource's capabilities and its relation managers is compiled once, in `halogen`, where an application compiled it again for each of its resources. An import's workflow runs its steps in `halogen`, under the names and the payload that it had.
- Rust: an import's run reads its batch every ten minutes, as Go's does, and goes on once the batch has finished, where a lost callback left it waiting.
- `halogen:prune` runs one at a time on servers that share a cache store, and passes over a file that another prune deleted. Go's scheduled pruning runs on one server each hour.
- A second click on **Export** within ten seconds queues no second export of the same records, columns and format.
- Each entry of the npm packages has one declaration file, checked with TypeScript 7. `@halogenhq/conformance`'s are at the root of `dist`.
- A form's draft is kept when typing pauses, before a visit and when the page becomes hidden, where each keystroke wrote it.
- A list renders a row, with the host's columns in it, when its record, its actions or its columns change, and not with every response.
- A list page draws its table once as it opens. The tabs' counts, the summaries of every record and a widget's data each draw what shows them, and the navigation's badges draw no widget, where each answer drew the page's charts again.
- The React renderer's bundle is cut by page, so a page's first load fetches a few chunks where it fetched over a hundred. A page's layout loads beside it, its controls, charts and tables as it resolves, and an action's dialog from pointer down or focus.
- `className` on a primitive of `@halogenhq/react` replaces the primitive's own class when it has one of the preset's names, as `h-control` does `h-8`.
- The renderer's files have a weak `ETag` and `Vary: Accept-Encoding`, and a conditional request gets a 304 in both editions.
- The panel serves the theme, the stylesheets and the asset modules that it loads from the public directory, compressed once and immutable at their content hash. A public asset module's `?id=` is the hash of its file.
- Go compresses the panel's documents and JSON with gzip.
- The browser keeps the navigation, the user menu and the creatable resources under a hash of their contents, which every instance of a deploy shares, until they change.
- The panel's links to a list or a dashboard carry the query that the browser remembers, so the page opens on it with one visit.
- Go decides who may use the panel once per request.
- A panel's requests that only read the session run side by side: the reloads that a page sends by itself, Precognition, reads that answer JSON, uploads, a discussion's messages and channel authorizations. The session lock holds for writes, page visits and the visits that the user starts on a page, such as a search.
- A request that only reads the session doesn't extend it, so a tab with a live list or the bell logs out `SESSION_LIFETIME` minutes after its user's last visit or write. Validation as the user types doesn't extend it either.
- A form that isn't saved keeps its page and its values when the session ends. A toast opens the login in another tab, after which the form saves.
- Once the session has ended, a write and a request that the page sends by itself get a `401` with `{"message":"Unauthenticated."}`, where an Inertia one led to the login page.
- A handler that writes the session in a request that only reads it fails the request under `APP_DEBUG` and in tests.
- A renderer sends `X-Halogen-Save-Session: true` with each write visit and each synchronous partial one, which core's `visitOptions` does.
- A step of an HTTP case sends the cookies that every step of its persona before it set.
- A letter typed in a form draws its field and the fields that depend on it, in a repeater's item, a builder's block, a modal and a filter too, where it drew the whole form.
- A table's rows share one tooltip, one popover for the reasons of their disabled actions, and one menu for each group of their actions, where each trigger had its own.
- A table registers the shortcut of a row action once, where each row did.
- A full-text search reads the index and each column or relationship beside it apart, as a union of keys, and ranks in both editions only what the index finds. Go reads a page's keys first, and then its records.
- What a full-text search finds outside its index follows in the table's default sort, where it followed by key alone.
- Go: a numbered list counts beside its first page's records, shows the `total` that a visit to another page carries instead of counting again, and reads the pages of its second half from the end.
- Go: a page past the last shows the last page.
- Go: a list whose records belong to a tenant through a parent looks up each record's parent, where SQLite listed every parent's key first.
- One query sums every group of a page, in place of one for each.
- A sort by a nullable column orders by the column alone where the engine's own order puts the missing values where the list wants them, so an index on the column serves it.
- A request asks the policies once what its user sees of a resource, and the list, its counts, its exports, its actions, the HTTP API and MCP read that answer. The browser keeps a resource's schema under a hash of the answer and of what the resource declares, and the panel builds the schema only for a browser that lacks it.
- A reload of the bell, or of other props that every page shares, resolves none of the list.
- The View page shares the list's schema when its record hides no entry of the infolist.
- A table widget's schema holds the form as the user may see it, where Rust sent every field that the resource declares.
- A list keeps only the columns that it shows of each record's JSON, and Rust encodes no other. A record's version is read from its column, where the whole record was hashed.
- A page asks the policy once about each record and ability, and a record's page reads its record once. The record's abilities, the states of its actions, its sub-navigation, its relation managers and its discussion each asked.
- Go: a list sorts and groups by a related column through a join, where the database ran a subquery for each record.
- The global search lists a resource's records by relevance in full text, and else from the last key to the first. It searches as the resource's list does.
- A record of a Rust store that isn't a JSON object fails the list, where its row was empty.
- Go: the panel's engine compiles once, where each package that names a panel or a resource compiled it again. `go build ./...` of Go Shop takes 250 s on a hosted runner, where it took 641 s.
- Go: two panels with different stores of one type refuse to boot, and the message names both.
- A list that refreshes itself reloads at most once every two seconds while changes arrive.
- The toast of a bulk run gives its first three reasons, and counts the records of the others. Go's names the records that the run left, as Rust's does.
- Go: starting or stopping an impersonation dispatches no `auth.LoggedIn`, since nobody logged in.
- A request for a reset link that the panel refuses dispatches no `PasswordResetLinkSent`.
- A create or save with file fields runs in a transaction whatever the panel sets. Its files end as the transaction does: a rollback deletes the copies, and a commit whose answer is lost keeps every file.
- A streamed export sorts its records in one query and reads each page by its keys.
- A save that syncs a belongs-to-many field reads its links once, and the activity page counts the records of its bulk runs in one query.
- Rust: a user's connected applications are read in one query.
- Go: the View page loads only the relations that its record lacks, so a relation that the resource's query loads stays as the query loaded it.
- Go: a panel's confirm-password page asks for the factor of a plugin or of the host's own, as Rust's does, where it asked for the password.
- Go: the account pages lay their forms out in one column unless the form sets its own, as Rust's do.
- Go: a change to a stylesheet that a theme imports changes the panel's Inertia version.
- The selection bar lies on the card's surface, with its bulk actions outlined beside the count, the destructive ones last, and a selected row is grey with a bar in the primary at its start, as a selected card has a border in the primary.
- Go: the boot error of a missing sum field asks for a `*numeric.Decimal` over a decimal column and a `*float64` over a float, where it always asked for `*int64`.
- Rust: an action of the user menu, the tenant menu or a second factor runs in the panel's transaction where `database_transactions` is on, as Go's does.
- Custom pages run their handlers and actions in the panel's transaction.
- The MCP server and the HTTP API count calls through one limiter, keyed by an OAuth client rather than its token.
- `@halogenhq/core` depends on `laravel-precognition`.
- A select filter's default is always text on the wire.
- Go: `TextColumn` and `TextEntry` share one formatter, so a text entry gets the column's boot checks, and `schema.TextColumn` and `schema.TextEntry` embed `schema.TextFormat` with the wire unchanged.
- Every setter of shown words takes a label: `impl Into<Label>` in Rust, `i18n.Words` in Go, whose catalog key is read in the request's locale. An empty state's heading and, in Go, a repeater's table column are labels too.
- A field's helper text, hint and text slot take a catalog's key beside words and Markdown: Rust's `form::Text` converts from any `Catalog` key, and Go's `form.NewTextSlot` takes an `i18n.Label`.
- Navigation groups match by their label: the catalog and its key for a catalog label, the words otherwise.
- `#[derive(HasLabel)]` converts the enum into a `Label`, so it names a group or any other label.
- Every Rust setter of a length of time takes `impl Into<laravel::time::ZonedDateTimeArithmetic>`, a `Span` or a `std::time::Duration`; a month counts from now.
- The macros read their arguments with darling: a misspelt argument is "Unknown field" with the closest name, a repeated one "Duplicate field", and a flag given a value "Unexpected type".
- `halogen-macros` builds on syn 3.
- `ResourceRecord` declares `$title` and `$cells`.
- `@halogenhq/react`'s `DialogContent` and `SheetContent` name their close button in the panel's language.
- Every schema color draws through the `--tone` variables, and `colorClass` returns the class that binds them.
- The kits find a field of a repeater's or a builder's items by its path, Rust's `FieldPath::item` and `FieldPath::block` and Go's `"speakers.name"`, and `submitted()` and `Submitted` send the items that the form starts with.
- The date and time fields and the date filter compose the registry's `InputGroup`, with the date picker's input as an `InputGroupInput`.
- `halogen:stubs` publishes every template of `halogen:install` and the generators, Halogen's 119 and the renderer's: the panel, the access rule, the `make:halogen-user` command, the models and migrations of the storage options, and the parts of a resource and of a plugin crate.
- A copy of `plugin.test.rs.stub` names the renderer's type with `{{ renderer_name }}`, and `{{ renderer }}` is its path.
- `make:halogen-relation-manager` adds the manager to the `relation_managers` method that the resource has.
- A generator without a panel to add to names the command that creates it, and prints the module and the call to add.
- `halogen::PanelUser` bounds the panel's and the test kit's generic methods, and every `Authenticatable + Serialize` type implements it.
- A record's version token, the asset version and the once keys are SHA-256 hashes, the same from one Rust release to the next.
- Go: CSV files are written and read with `encoding/csv`. An export quotes a cell that starts with white space, an import reads a `\r\n` inside a quoted cell as `\n`, and text after a closing quote makes the file unreadable.
- Go: `make:halogen-cluster` names its icon by its constant, `schema.IconLayoutGrid`.

### Removed

- `#[halogen::database_notification]`, `#[halogen::activity_log]`, `#[halogen::discussion]`, `#[halogen::collaboration_draft]`, `#[halogen::saved_view]`, `#[halogen::access_token]` and `#[halogen::oauth_store]`.
- The `view = true` argument of `#[halogen::resource]`.
- `halogen-macros`' `search` feature.
- The store traits' other paths: `halogen::DatabaseNotificationStore`, `halogen::DiscussionStore` and `halogen::SavedViewStore` as traits, `activity_log::ActivityLogStore`, `ai::AccessTokenStore`, `ai::oauth::OauthStore` and `collaboration::CollaborationDraftStore`.
- The pages' `transaction` methods, and the `record` argument of `#[halogen::page]`.
- `mergeConflict`, `mergeSaved`, `keepEdits`, `keepLater`, `withStateValue`, `movedPaths`, `stepPatch` and `mergePatches` leave `@halogenhq/core`'s entry; the form session runs them.
- Go's `AnyResource`, `Listing`, `OptionsQuery`, `NavigationPlace`, the `SoftDeletes` interface and the `Resource*` capability interfaces, and `Resource`'s runtime methods, such as `Boot`, `Find` and `Authorize`.
- `#[halogen::cluster]`, and `Cluster::TITLE`, `NAVIGATION_LABEL` and `BREADCRUMB`.
- `Dashboard::TITLE`, `Dashboard::NAVIGATION_LABEL` and the dashboard's navigation constants.
- `CustomPage`'s `User`, `SLUG`, `CLUSTER`, `title`, `navigation_label` and navigation constants, and `Page`'s `title`, `navigation_label` and navigation constants.
- The `#[filter]`, `#[tab]`, `#[ternary]`, `#[search]` and `#[sort]` marks, `Table::search_by` and `table::TAB`.
- `EmailAuthentication::code_expiry_minutes`, Go's `CodeExpiryMinutes`, `PanelPage::NAVIGATION_GROUP`, `Cluster::NAVIGATION_GROUP` and the public `csp::ContentSecurityPolicy` (Go's `halogen.ContentSecurityPolicy`).
- Go: `halogentest`'s package-level list assertions, such as `AssertCanSeeTableRecords` and `AssertBulkActionVisible`, and `RelationManagerTable`'s `AssertCanSeeRecords` and `AssertCanNotSeeRecords`; `ReadList` and `ReadRelationManager` share the assertions.
- `@halogenhq/core`'s `TAB` and `stringProp`, and `filter[tab]` as the open tab.
- Go's `QueryWithFunc`, `QueryFilter.Schema` and `table.TabKey`.
- Go's MFA engine methods, session helpers, `Request` and `IsPasswordConfirmed` leave the public API; `accounts.MultiFactorAuthentication` keeps `App`, `Email`, `Required`, `RequiredFor` and `Provider`, and `RequirePasswordConfirmation` stays.
- Go's `Panel` account machinery, such as `MountAccounts`, `AccountProblems`, `IsGuestRead`, `SocialProviders` and `RegistrationURL`.
- The `actionModal` page prop and the list's `expansion` prop.
- `@halogenhq/core`'s `CELL_STATES` and `proseClass`, and `actionUploadTarget` from `@halogenhq/core/upload`.
- `SavedViewBody` and `MessageInput`, for the contract's `SavedViewWrite` and `DiscussionMessageWrite`.
- `@halogenhq/react`'s `FilterTrigger`, `ActionAppearance`, `DataTable`, `EmbeddedTable`, `useAppearance`, `useBulkSelection`, `useFilterLabels`, `useFocusFirstError`, `useInitials`, `useQueryKey` and `useRouteFocus`.
- The `ghost` value of `data-halogen-button`.
- The preset's single-element pattern classes, such as `section-title`, `page-description` and `filter-count`.
- `PassesMultiFactorChallenges::with_multi_factor_challenge_passed`, and `TestFormState`'s and `TestFormAction`'s.
- `halogen::testing::ActivityLogAssertions`.

### Fixed

- Go: a panel's forms and its HTTP API take a JSON body of more than 1,000 fields, such as a repeater's items, where Laravel's limit on form fields answered 413. The body's 2 MiB limit stands.
- Go: an export reads its rows through the list's own query, as Rust's does. An export of the trash came out with no row, and a queued one wrote a record that its filters no longer kept.
- Go: an export refuses more selected records than the table's `MaxSelectableRecords` with a 422, as Rust's does.
- Go: a `TextInputColumn` over a `numeric.Decimal` sends its value as text with a decimal keyboard, as Rust's does, where it asked for a number input.
- Go: the boot checks the navigation icon of a resource, a page, a dashboard and a cluster against Lucide's names, as it checks a form's or a table's. A name that Lucide lacks drew no icon.
- Go: `CurrentPanel` in a job returns the panel whose request dispatched it, as Rust's `is_panel` reads it, where it returned nil.
- Go: the CI that `make:halogen-plugin --module` writes fails when the build leaves a file of `go/dist` that git doesn't track as built, which the module's zip would lack. It compared the tracked files alone, so a new chunk that nobody committed passed.
- Go: `halogen.PluginOf` in a job reads the plugin of the panel whose request dispatched it, as Rust's `plugin` does, where it read the first panel's.
- Rust: a Precognition request to a `DeleteAction` with `delete_with` stops before the write. It ran the write, so checking the delete deleted the record.
- Rust: an action that requires a version compares a selected row of a relation manager with the version that the row showed, where it compared the related resource's.
- Rust: a resource with a `Repeater::has_many` saves an editable cell, an undo and an update through the HTTP API or the MCP server, each of which always conflicted. The version that the API and the MCP server give covers the repeater's records, so a change to one is a change of the record.
- Go: `make:halogen-theme --module` writes a theme that `ThemePreset` takes.
- Go: a widget's `Context.Scope` on a nested resource's page keeps the records under the page's parent record, as the page's list does. It counted every parent's.
- Go: a write event shows a change of a column that the model's JSON leaves out, such as a password's hash, as `[redacted]` on both sides, and `null` where it is null. An update compared the masks alone, so it never reported such a change.
- Go: a create page, a create modal and a relation manager's form send the labels of the records that their relationship selects start on, from the URL's `fill` or a default, where the select showed the record's key. A record that the select doesn't offer the user gets none.
- Rust: a page's source table that expands its rows refuses to boot, since no endpoint of the page reads a row's expansion.
- Rust: a panel with an OAuth server refuses to boot when `HALOGEN_MCP_IDP_ISSUER` names no JWK set or `HALOGEN_MCP_IDP_ALGORITHMS` a shared-secret algorithm, as Go does. The token endpoint failed each identity assertion instead.
- Rust: `halogen:prune` finds a panel's old imports by their files, where it compared IDs as text: an import that still runs keeps the record of its rows, and so does another panel's.
- Rust: an import that ends deletes the record of its rows before its files, so a prune finds what a stop between the two leaves.
- Rust: `halogen:prune` keeps the discussion of a record whose key the messages hold in another case.
- An import that failed keeps its files when its batch finishes after the failure, so it can be tried again.
- Rust: open lists show the records that an import writes after `workflow:recover` or `workflow:retry` takes it up.
- Rust: a user's import into a list holds back only theirs under the same panel and tenant, where it held back those under every other.
- Keys of any length fit the columns of the queue, the workflows and the cache. With UUID keys, PostgreSQL and MySQL refused an import through a relation manager, and a change to a long email address couldn't be taken back.
- A user's queued runs say "Stopped" for an import that failed, where they said "Cancelled".
- A toast tells why the server refuses the run of a notification's action, which nothing on the page showed.
- Rust: on the `sync` queue, a queued export or action ends though the browser left its request, which stopped it halfway.
- A search, a filter or a tab that follows "select every matching record" leaves none of its rows selected.
- An action that opens after another shows none of what the first read of its record.
- A poll or a prefetch never takes the toast of a save.
- The sidebar marks the Dashboard, and a page whose item matches its exact path, while the address has a query. An `activePattern` without a query matches the path alone.
- A field with live validation in a repeater's item or a builder's block is validated with the save, where leaving it asked the server about the form's own field of the same name.
- The shortcut of a row action runs on the card that has the focus, where it ran on the last card of the list.
- Precognition of a field in a repeater's item or a builder's block, as a wizard inside the item sends for its step, gets that field's errors. Go answered that any value was valid, and Rust left out the errors of a list and of a relationship select in the item.
- Go: a grouped list keeps its groups together while a full-text search ranks it.
- Go: a panel's pages stay out of the application's own SSR server, which `INERTIA_SSR` sent them to.
- Go: `make:halogen-resource --generate` and `make:halogen-exporter --generate` leave out a password and the columns that the model keeps out of JSON. With them the panel of a new application didn't boot.
- Go: `halogen:install` says to run `go mod tidy`, without which the generated tests didn't compile.
- Go: a save of a record whose title a function words, and that has neither a version column nor `updated_at`, conflicts with another save alone, where every save conflicted.
- Go: the page that `make:halogen-page` writes to register a tenant adds its first member on Laravel for Go 0.4. A page that 0.3 wrote passes the user to `model.Attach`.
- A bulk action over many records answered `500`, or lost its toast, where the session lives in a cookie, though its writes stayed.
- The toast of a bulk run ended a reason that is a sentence with two periods.
- The limits of a login, a sign-up and a reset count the spellings of one login together: another case, accents, fullwidth letters and characters that don't show. `ána@example.com` had a limit of its own, though a database can match it to `ana@example.com`.
- A password confirmation counts against its limits before it's checked, where parallel requests got more tries than the limit allows.
- Rust: a request that waits too long for a lock keeps its page under a toast. A user who hadn't confirmed their password lately went to the confirmation page instead, and one who was confirming it lost the page to return to.
- Go: the panel's remember cookie lasts as long as `RememberFor` on the application's `auth.Session` says, where it always lasted 400 days.
- A toast, a bulk or queued run's reason and a failed import row tell an error's public message, as Laravel words it: what the error's author wrote for the user, without the context that a developer added for the log. So do Rust's HTTP API and MCP server.
- Rust: the HTTP API and the MCP server tell a server's failure as Laravel does, with its message under `APP_DEBUG` or when it was raised for the user. In production the API gives no `detail` and the MCP server `Server Error`, where it said `The tool failed.`
- Go: a queued run keeps `Not Found` for a record that a query didn't find, also under `APP_DEBUG`, since others read the outcome later.
- `halogen:doctor` writes an error of the database or a disk to the application's log, where its report printed the error's text.
- An attach that loses a race to another of the same record answers `422`, as for a record that is attached already, where it failed with the database's error.
- A replaced create of a record owned through a join table, whose `create_record` or `CreateRecordFunc` attaches the tenant itself, saves with one link.
- A queued export's file and an import's failures download through their disk, which answers a `Range` request.
- Go: a filter's form ignores a number that JSON can't hold, such as `NaN` in the address, where the list answered `500`.
- A popover of filters, of a list's columns or of its view that is taller than the window scrolls, where its Apply button was out of reach.
- A modal asks before it closes on a change made right before, which an Escape pressed in the same moment dropped.
- A click on a button of a list runs as its tooltip opens, where the tooltip could cover the button for a moment and take the click.
- A list with pinned columns logs no `ResizeObserver loop` error in Safari as it loads.
- A visit that changes the address alone, such as a sort in the browser or a modal that closes, holds when a reload's answer lands at the same time.
- Go: a logout from a page under a tenant logs the user out, where it answered `405`.
- Go: the sidebar stays collapsed after a reload in a panel that doesn't set its `Sidebar`.
- Go: an error page under a tenant loads the sidebar's badges and the render hooks' props, where the reload failed and the panel showed the server's error in a frame.
- The error page of a user without a home, in a panel that sets one, leads to the panel by its name, where the link named a dashboard that the panel doesn't have.
- Go: an error page under a tenant keeps the sidebar's tenant menu and its switcher, where the sidebar showed no tenant.
- Go: an address under the panel's path that has no page answers the panel's own 404 page, under its tenant, where it answered the application's.
- Go: an action that leads to the list that it ran on, as a delete does, keeps the list's search, filters, tab and page, where the list opened without them.
- Go: the global search finds a record once where a resource and its `Clone` both show it, under the first of the two.
- Go: the modal of an action that requires a password confirmation opens, and its run asks for the confirmation, where the modal failed to load.
- Rust: the 404 page of a tenant that the user can't open loads no navigation badges, where a badge that reads the tenant's key failed it with a `500`.
- Go: the page paints the tenant's row before the renderer's bundle runs, so the sidebar's items don't move as it starts.
- Go: the Activity page lists the writes of a resource over a record store, where an entry of one failed the page with a `500`.
- Go: the event of a store's save names the record by the key that it has after the save, where one that renamed a file named a file that was gone.
- Go: an edit page whose record holds more items than a repeater or a builder processes answers `413`, and so does a save with such a list inside an item.
- The Activity page links no entry to a resource that has no View page, where Rust's link led to a `404` and Go left the entry out.
- Go: a page sends each user a resource's infolist, its rows' expansion and an action's modal and content without the fields, entries and layouts that `VisibleFor` hides from them, and with the fields that `EditableFor` keeps from them read-only. A list, a relation manager and a table widget sent every entry of the infolist, and a modal every field and entry.
- Rust: `AnyPanel::allows` answers the `reorder` that `abilities` lists for a reorderable table, as Go's `Allows` does, where it answered `None`.
- Rust: an action's modal content leaves out the entries and layouts that `visible_for` hides from the user, where it sent each of them.
- Go: a View page with an infolist, and its record in a modal, keep the breadcrumb of the resource's cluster.
- Go: a record that allows none of its list's or relation manager's bulk actions can't be selected, where its row showed a checkbox.
- Go: a relationship select on a schema page loads its options from `GET {panel}/{page}/fields/{field}/options`, which answered `404`, and a schema page and a record page send the labels of what their selects hold, where the select showed the record's key.
- Go: the panel refuses to boot with a `Unique` in the form of a schema page or a record page, and with an `AfterStateUpdated` or a server form action in a record page's. None of them ran.
- Go: a boot problem of a record page names the page after its resource, as `its shelf record page`, where it repeated `halogen:`.
- Go: a dashboard's relationship filter shows its choice, and a list its private images, for a record whose key is 1,000,000 or more, which read as `1e+06`.
- Go: the panel refuses to boot with a select on a schema page, a record page or a dashboard, or in a list's items, whose `QueryFunc` takes another user type than the panel's, as it does in a resource's form.
- A list that searches its model's search engine matches as `Contains` does for a user who doesn't see a column of the engine's index, where what it found could tell the column's value. So do its exports and a run on every matching record.
- Go: a list's search leaves out the columns that only a computed column hidden from the user searches, where a match could tell their values.
- Rust: a group by a related record is withheld with the relation's foreign key, which the list sent as each group's key to a user who doesn't see that column.
- Rust: a list sends no column's `description` whose column is withheld from the user, as Go's does.
- A relationship filter, and a query builder's constraint on a relation, are withheld with the relation's foreign key, and the filter with the related column that titles its options too. Through them, a user who doesn't see the column could find each record's value.
- Go: a list sends a user the search mode that runs for them, where it named a full-text search that a hidden column turns off.
- Go: the panel refuses to boot with `SearchModeEngine` over a model that tags no field for its search, where the list's first search failed.
- Go: a save checks the choice of a dependent select in a repeater's item or a builder's block against the options of its own item, where any value passed.
- Go: the panel refuses to boot with a `Unique` in an action's modal, which checked nothing.
- Rust: a save keeps an unchanged choice in an item of a has-many repeater when the user may not edit the field that its options depend on, or when the options don't list it, where it refused the whole form.
- Rust: an OAuth client's metadata document lists one to ten redirect URIs, each HTTPS or HTTP on the loopback address, as a registration does. A document could name a `javascript:` URI, which the consent page then sent the user to in the panel's origin.
- Rust: the consent page sends the user back only to an HTTPS or loopback redirect URI, and shows only a client's HTTPS links.
- Rust: the token endpoint counts a client's budget once it knows the client, so a made-up `client_id` spends none and leaves no count in the cache.
- Rust: an identity assertion links an account by its `email` only when its `email_verified` is `true`.
- Rust: a client's consent offers and grants only the scopes that a personal access token of the user may cover, where it granted what the client asked.
- An import's start and an upload check the user's access and count the throttle before they read the body, so a refused user sends no file. They read the whole body first, up to 21 MiB for an import.
- Rust: the panel's routes that take no file refuse a multipart body over 2 MiB, where they took the application's upload limit. The host's `Panel::routes` and `authenticated_routes` keep it.
- Rust: the account page offers personal access tokens in a panel whose HTTP API needs them and that serves no MCP server, which had no way to create one in its pages.
- The OAuth consent page offers the resources that the MCP server opens to the user, as the client's token reaches that server alone. It offered every resource that the user lists.
- Rust: `tasks/get` reports each record's outcome once a queued action's run ends, where it gave the jobs' counts alone.
- Rust: a list of a resource with `ApiAccess::representation` reads its page's records in one query, where it read one record a row.
- Rust: a resource with `without_fields` gives the MCP server and the HTTP API no value that its own closures compute, which could read a kept-out column: computed columns and entries leave their results, a title comes from the `record_title_attribute` or the route key in place of `record_title`, in a list, a read, a confirmation and the global search, whose details go too, and a run's outcomes, queued or not, carry none.
- A resource that keeps a foreign key from the MCP server or the HTTP API keeps its relationship from them too: the related record, its columns, entries and aggregates, and the searches, filters, sorts and groups over them. With `user_id` kept out, a client still read and searched `user__name`.
- Rust: a resource with `without_fields` gives its clients the infolist's entries of the relationships that stay, which any kept-out field took out.
- Rust: a column whose description `without_fields` keeps out stays in a client's reads without the description, as Go's does, where the column left too.
- Rust: a resource over a record store under a tenant describes itself to the MCP server, which `describe-resources` skipped after a `404`.
- Rust: `describe-resources` of the MCP server leaves out a page's action that the user may not run.
- Rust: the MCP server and the HTTP API read a record of a store whose resource has `without_view_page`, as its policy lets them, where they answered `404`. Only the policy [hides a record](https://github.com/halogenhq/halogen/blob/v0.8.0/docs/prologue/upgrade/0-4.md#checking-who-can-open-records-store-reads).
- Go: a delete, a restore or a force delete that a hook refuses goes back with the hook's message in a toast, where it showed the error page.
- Go: a panel with `TenantRoutePrefix` and `PasswordReset` starts, where two of its routes matched the same requests. Its reset link is `{panel}/reset-password/{token}`, as it is for a panel with `TenantDomain`.
- The login page keeps what the user types while the panel's bundle starts: a password typed as the form took over was lost.
- A form with a collaborative rich editor opens clean over a draft that holds the saved value: a link, a list or an image at the end marked it as unsaved, and leaving the page asked first.
- A form's action bar draws its hairline and its tone only while the window's bottom holds it, in every browser, and across the whole page. `@halogenhq/core`'s `watchStuck` marks it, and its `sticky-action-bar-row` utility is part of `sticky-action-bar`.
- A modal's scrolling fields, a filter panel of a fixed height and a table's title show the whole focus ring of their controls.
- A numeric or end-aligned column shows its value, its description and its list's items on the same side, and a short description keeps to one line.
- A bulk run that sends `keys` beside `all`, or `except` without it, is refused: a `400` in the panel and a `422` on `selection` in the HTTP API.
- A `DateTimePicker` on an instant column refuses a value that isn't a date and time with its offset, under the field's label.
- A repeater's and a builder's fields read their labels in the request's locale, as does the error over a type of block's `max_items`.
- A relation manager that takes `AttachAction`, `DetachAction` or their kin from another function is a boot problem rather than an action that writes nothing.
- Go: a simple page of a table source or of the Activity page links its next and previous pages with the list's search, sort and filters.
- The generators edit a file whose strings or comments hold braces, parentheses or declarations, and a panel whose calls span lines or carry a comment.
- A cached widget's key no longer depends on the toolchain that built the application.
- The dates of access tokens, connected AI clients and passkeys follow the panel's formatting locale, not the browser's.
- The table of contents marks a section whose heading holds a line break.

[0.4.0]: https://github.com/halogenhq/halogen/compare/v0.3.0...v0.4.0

## [0.3.0] - 2026-12-15

[Upgrade to 0.3](https://github.com/halogenhq/halogen/blob/v0.5.0/docs/rust/upgrade/0-3.md).

### Added

- A wizard step's `after_validation` runs in an action's modal and a schema page's form, on the Precognition request of its **Next**.
- `unique_in` checks an action modal's and an auth page's field against the table it names, where `unique` alone has no table.
- `ResourceAdditions::add_record_header_action` puts a plugin's record action in the header of every resource's edit and View pages, under the resource's policy.
- `ResourceConfiguration` files a registration in a cluster or a navigation group with its icon and sort, and `PageOptions::cluster` files a page in a cluster, so a plugin's resource and page join the application's clusters; `TestPanel::in_cluster` reaches them.
- A resource's `page_heading` may take a `RecordLessPage`, which words the list and the create page alone and loads no record on the edit and View pages.
- `make:halogen-plugin --crate --migration` writes a plugin's migration, `build.rs` and its registration, with CI on SQLite, PostgreSQL, MySQL and MariaDB.
- `Panel::resources_with` lets a plugin extend the panel's resources. `Panel::abilities` lists their abilities and `authorize_with` lets the panel answer for them.
- Plugins can supply filters, layouts, widgets, global search providers and second factors. The user menu offers a language switcher.
- Live fields run inside repeater items and builder blocks, on schema pages with a submit and in relation manager forms. Pending changes follow an item when it moves.
- Relation managers validate Attach and Associate with Precognition, show join-row columns and scope imports and exports to the owner.
- A resource can have several registrations with their own slugs and labels. Its links follow the registration the request reached.
- Nested resources serve their lists, records, actions, imports and exports under the parent record.
- Record and schema pages serve their own option and upload routes.
- Relationship selects page through options and report the total. `create_option_form_with` sets the form that creates an option and `search_results_with` supplies server-side search results.
- Has-many repeaters can nest, with file uploads and typed hooks for the child records.
- `TextColumn::summarize` shows sums, averages, counts and ranges for a page, all matching records or each group, including in relation managers.
- `Table::reorderable` lets users move rows by dragging or with the keyboard. `Table::lazy_loaded` defers the list's first load.
- Editable columns take `disabled_with`. Record and bulk actions can show optimistic changes to rows.
- The login form works without JavaScript. `Panel::timebox` sets the time budget for the password check and reset-link request.
- `Panel::session_lock` and `session_lock_wait` set how long a request holds a session lock and how long another request waits for it.
- `halogen:down` takes `--secret`, `--retry` and `--refresh`. `halogen:up` brings the panel back online.
- `halogen:install --imports` writes the workflow and imported-row migrations. The generators read column lengths and unique indexes with `--generate`.
- `contract/v1` defines schema, page and shared props, records, paginators, flash, errors, queries, uploads, broadcasts, catalogs and icons in JSON Schema 2020-12.
- `conformance/contract` tests absent, null and value states through validation and round-trips in every language.
- `halogen_schema::contract` embeds the wire contract.
- `contract-checks` validates each page component's props, flash and JSON responses, reporting the test, page, JSON pointer and failing rule.
- `halogen:install` enables `contract-checks` in development dependencies, excluding the validator from release builds.
- `assert_halogen_partial_reload()` validates individual returned props; `assert_halogen()` validates full visits.
- `make:halogen-component`, `make:halogen-page --custom` and `make:halogen-plugin --element` generate adjacent `<name>.schema.json` files; `halogen:stubs` publishes 47 stubs instead of 46.
- `contract/README.md` defines language-neutral wire naming; `conformance/vectors/names.json` tests `halogen_schema::names` against it.
- `#[action(id = "..")]` and `#[widget(name = "..")]` declare explicit wire names.
- Action IDs, widget names and resource, page and cluster slugs reject non-kebab-case declarations at compilation.
- Derived names containing non-ASCII letters require explicit IDs at compilation.
- Boot checks reject invalid custom-page, dashboard, `page_with` and store-row slugs.
- `AssertsHalogenJson` adds contract-checked `assert_options`, `assert_option_form`, `assert_upload_token` and `assert_halogen_invalid` for JSON 422 responses.
- `TestPanel` adds `upload`, `edit_upload`, `undo` and `forget_undo` requests.
- `assert_custom_props` validates custom fields, columns, entries and render hooks' set-once `component` props against their schemas when `contract-checks` is enabled.
- `halogen:install` offers to star the repository interactively when authenticated `gh` finds it unstarred.
- `halogen:install` remembers refusals in `~/.halogen/declined-stars`; GitHub calls time out after five seconds and never fail installation.
- Nested resources take `globally_searchable_attributes`; results link under a parent the user may view (`ResourceGlobalSearch::search_nested`).
- `CustomPage::CLUSTER` and a dashboard's `PanelPage::CLUSTER` place a page in a cluster, with its breadcrumbs and sub-navigation; the home dashboard can't join one.
- `navigation_parent_item` and `navigation_active_icon` on resources and pages, and `NAVIGATION_PARENT_ITEM` and `NAVIGATION_ACTIVE_ICON` on custom pages and dashboards.
- Cluster members show their navigation badges in the sub-navigation (`subNavigationBadges`); `NavigationItem::cluster::<C>()` places a cluster's item.
- `CustomField`, `CustomColumn` and `CustomEntry` declare `type Value`; the component's `.schema.json` types it as `<Name>Value`, and the props take it as `V`.
- `halogen:down --with-secret` generates a 32-character bypass secret and prints its URL.
- A relation manager's `join_row_form` adds fields to `AttachAction`'s modal and writes them into each attached join row; `TestRelationManager::attach` posts them.
- `TestFormState::set_item` and `set_block_item` change a field in a repeater's item or a builder's block; `TestPanel::page_form_state` and `TestRelationManager::form_state` test a schema page's and a relation manager's live fields.
- `PrecognitiveRequests::precognitive` and `precognitive_only` send a test request as Precognition; `assert_precognition_valid` and `assert_precognition_invalid` check its answer.
- `queued_relation_manager_run` returns the jobs and callback of a relation manager's last queued action run.
- `assert_render_hook_props` validates a render hook's computed props against its `.schema.json` when `contract-checks` is enabled.
- `make:halogen-relation-manager --generate` and `make:halogen-resource --generate` read the related model's table for a manager's fields.
- `TextColumn::loaded` shows a lazy column whose values one async call reads for a page's records.
- `TextColumn` and `IconColumn` take `url_with` and `open_url_in_new_tab`, which link a cell to its row's URL in `$cells`, and the row's link moves to the next column where the title's cell links elsewhere.
- `SelectColumn::relationship` chooses a related record in a row, searched through `GET {panel}/{resource}/columns/{column}/options` and labelled by the row's `$cells`, clears only where a static select column would and refuses `disabled_options_with` at boot; `TestPanel::column_options` requests it.
- The MCP server answers `describe-resources`, `list-records`, `get-record`, `search-records`, `create-record`, `update-record`, `delete-record` and `run-action` over each resource that `fn mcp() -> McpAccess<Self>` opens, reads by default.
- MCP confirms deletes and destructive actions with the user through form or URL elicitation, follows queued actions as tasks, and serves each tenant at `{panel}/{tenant}/mcp`.
- `Mcp::rate_limit`, `Mcp::write_rate_limit` and `Mcp::action::<A>()` limit calls per credential and user and open a page's action.
- `Panel::api(Api::new())` serves `{panel}/api` with bearer tokens, `ETag` preconditions, RFC 9457 problems, queued runs and an OpenAPI 3.1 document; `halogen:openapi` writes it.
- `fn api() -> ApiAccess<Self>` opens a resource's reads, writes, actions and relation managers to the API, none by default, with `representation::<T>()` and `input::<I>()`.
- `Panel::without_ui()` boots a panel that serves only its API or MCP server.
- Write events carry `halogen::events::Origin`, and the activity log reads "via Claude" or "via the API".
- `TestPanel::mcp` and `TestPanel::api` call the MCP server and the API in tests.
- `ResourcePage` adds `record()` and `try_map()` and implements `Clone`, `Copy`, `Debug` and `PartialEq` for any record type. Equality compares the page variants alone.
- `@halogenhq/core` exports `isObject`, `sameJson` and `isBuiltinColumn`. Its `isBlankText`, `trim` and `trimEnd` follow the server's Unicode whitespace rules.
- `@halogenhq/conformance` and `@halogenhq/conformance/scene` export `CorpusScene`, `PreviewScene`, `sceneKind(scene)` and `isScene(scene, kind)` alongside the scene types.
- `runPluginElements` from `@halogenhq/conformance/plugin` checks a plugin's filter and layout, including the layout's slots in its open shadow root.
- Go's `schema` package adds typed props for registration, the activity log, errors, OAuth authorization and a resource's create page.

### Changed

- The panel and dev-time MCP servers use the official SDKs and fall under the 1.0 compatibility promise. The Rust server uses rmcp for tool routing and schema generation.
- A client-side table's search folds accents as the server's does, so "ha noi" finds "Hà Nội".
- A custom page's `authorize` is listed by `Panel::abilities` as `ReportsPage::authorize`, and `authorize_with` hooks answer for it.
- A cluster's and a record's sub-navigation badges reload as their records change in a panel that broadcasts, as the navigation's badges do.
- A member of a cluster that takes a navigation group fails the boot, since the cluster's item holds the group.
- A simple resource rejects `create_header_actions` and `edit_header_actions` at compile time. A field with `distinct()` outside a repeater or builder fails the boot.
- The panel reserves `confirm-password` for password confirmation and `api` for the HTTP API.
- Stats, trends and partitions keep decimal averages exact. Counts and aggregates over related records leave out trashed records.
- The Redirects plugin's `post_id` is a `foreign_id`, which the application's migration constrains, and its listener that forgot a deleted post's links is gone.
- `halogen_schema::names` derives resource labels, action IDs, widget names, page and cluster slugs and titles, and schema-page table labels.
- `halogen_schema::names` replaces framework `Str` helpers and type paths; `HttpLog` and `HTTPLog` both produce `http-log`, preserving IDs without capital runs.
- Tab, wizard-step, lazy-section, relation-group, URL-action, client-action and notification-action keys follow the same label naming rule.
- Label-derived keys split internal capitals and punctuation: `GitHub` becomes `git-hub`; `Editor's notes` becomes `editor-s-notes`.
- `#[derive(halogen::widgets::Widget)]` implements `WidgetName`; manually implemented `Row` types declare `NAME`.
- Duplicate action or bulk-action IDs panic at registration, naming both types and requesting distinct declarations.
- `halogen::ai::oauth` renames `OAuthClient`, `OAuthToken`, `OAuthError`, `OAuthStore` and `OAuthCredential` to `OauthClient`, `OauthToken`, `OauthError`, `OauthStore` and `OauthCredential`.
- `OAuthClientRow`, `OAuthTokenRow`, `halogen::ai::OAuth` and `Credential::OAuth` become `OauthClientRow`, `OauthTokenRow`, `Oauth` and `Credential::Oauth`.
- Schema and core types use `OauthAuthorizeProps` and `OauthClientInfo`; the page variant becomes `PageComponent::OauthAuthorize`.
- `halogen:install` generates `OauthClient`, `OauthConsent`, `OauthAuthorizationCode`, `OauthToken` and `OauthIdentity`, matching `oauth_store`; tables, JSON keys and `Halogen/OAuth/Authorize` stay unchanged.
- Import routes become `POST {panel}/{resource}/imports` and `GET {panel}/{resource}/imports/example`, beside `imports/{import}/failures`.
- Builder setters use `x(value)`, flag `x()`, `without_x()`, `x_on(Operation)`, `x_when(Expression)`, `x_with(closure)`, `x_for(ability)` and `x_from(ContainerSize)`, without boolean setters or aliases.
- Expression setters evaluate in browser and server; closure setters run on the server; lifecycle hooks use `on_`, `before_` and `after_`.
- `TextColumn` and `IconColumn` rename `tooltip_using`, `icon_using` and `color_using` to `_with`; `TextColumn::description_using` follows.
- `Panel` renames `locale_using`, `timezone_using`, `formatting_locale_using`, `home_url_using`, `navigation_using` and `render_hook_using` to `_with`.
- `NavigationItem::url_using`, `HookRegistration::props_using`, `FileUpload::file_name_using` and `ActionDefinition::mutate_record_data_using` become `_with` setters.
- `disable_option_when` becomes `disabled_options_with`; `rate_limited_notification` becomes `rate_limited_notification_with`.
- `ActionDefinition` adds `_with` to `optimistic`, `fill`, `visible` and `disabled`; `UrlAction` and entries do likewise for `url` and `visible`.
- `NavigationItem::badge` becomes `badge_with`; action presentation callbacks and field `default_with` keep their names.
- Relationship selects, `TreeSelect` and `Mentions` rename `modify_query` to `query_with`; `ManagerModal::options_scope` and `TableWidget::query` follow.
- `Select::options_from` becomes `options_with`; `option_label`, `option_description` and `option_image` gain `_with`.
- `format_state`, `dehydrate_state` and `mutate_dehydrated_state` gain `_with`.
- `Table::record_url`, `record_color`, `QueryFilter::indicators` and `RichContentRenderer::merge_tags` gain `_with`.
- `Panel::user_name`, `user_avatar`, `PageOptions::navigation_badge`, `ExportColumn::state`, `format` and `ImportColumn::cast` gain `_with`.
- Fields, layouts and entries rename `visible_to` to `visible_for`; fields rename `editable_by` to `editable_for`.
- Navigation items, menu items and render hooks rename ability-based `visible` to `visible_for`; columns' `visible_when` and widgets' `can_view` follow.
- `Table::read_only_when(ability)` becomes `read_only_for(ability)`.
- `Toggle::inline(false)` becomes `without_inline()`; `DateTimePicker::close_on_date_selection(false)` becomes `without_closing_on_date_selection()`.
- `Table::split_search_terms(false)` becomes `without_split_search_terms()`; `GlobalSearch::split_terms(bool)` becomes `split_search_terms()` and `without_split_search_terms()`.
- `with_polling_toggle` becomes `polling_toggle`; `Textarea::disable_grammarly` becomes `without_grammarly`; editors' `disable_toolbar_buttons` becomes `without_toolbar_buttons`; filters' `always_on` becomes `always_visible`.
- `Panel::boot_using` becomes `on_boot`; named searches use `Table::search_by` instead of `search_using`, and named sorts use `Sort::named` instead of `using`.
- `Slot::with_icon` becomes `prefix_icon`; `ActionDefinition::rate_limit` accepts `laravel::rate_limit::Limit` instead of attempts per minute.
- `TextEntry::state` becomes `computed`; `TableWidget::with_actions` becomes `record_actions`; `Trend::week_starts_on` becomes `first_day_of_week`.
- `halogen::form::Condition<M>` becomes `Expression<M>`; `TextCondition` becomes `TextOperand`, distinguishing field expressions from database conditions.
- Resources and relation managers rename `create_using`, `save_using` and `delete_using` to `create_record`, `save_record` and `delete_record`.
- `CreateAction::using`, `EditAction::using` and `DeleteAction::using` become `create_with`, `save_with` and `delete_with`.
- `CreateUsing`, `SaveUsing` and `DeleteUsing` become `ReplacedCreate`, `ReplacedSave` and `ReplacedDelete`.
- `RecordAction::save_using` and `delete_using` become `replaced_save` and `replaced_delete`; `HeaderAction::create_using` and `replaces_write` become `replaced_create` and `has_replaced_write`.
- `Table::visible_to` becomes `for_user`; `Entry::is_visible_to` becomes `is_visible_for`; `ResourceWrites::soft_deletes` becomes `has_soft_deletes`.
- `Filter::is_always_on` becomes `is_always_visible`; `ExportAction::may_queue` becomes `can_queue`; `SchemaError::ConditionCycle` becomes `ExpressionCycle`.
- `ImportAction::check` returns `CheckImportError`, implementing `Display` and `Error`, instead of `String`.
- `halogen::macro_support` is hidden from API docs; `BulkRun::handles_all` and `with_versions` become `is_all_records` and `versions`.
- Every public type implements `Debug`; `halogen` and `halogen_schema` enable `missing_debug_implementations` warnings.
- `contract/v1` defines the built-in component, column and filter names once each and shares `TextFormat` between `TextColumn` and `TextEntry`.
- Repeaters, builders and key-value fields use `withoutAdding` and `withoutDeleting` in place of `addable` and `deletable`, with the booleans reversed. Repeaters and builders use `withoutReordering` the same way.
- The schema also inverts the flags for `withoutClosingOnDateSelection`, `withoutEditingKeys`, `withoutEditingValues`, `withoutBlockNumbers`, `withoutBlockLabelTruncation` and `withoutItemLabelTruncation`.
- `disableGrammarly` becomes `withoutGrammarly` and `disableOptionsWhenSelectedInSiblingRepeaterItems` becomes `distinctSiblingOptions`.
- Action flags use `close`, `markAsRead`, `markAsUnread`, `recordModal` and `resourceAction`. Links use `openUrlInNewTab`.
- Export and import columns use `selected` and `requiredMapping`, schema pages use `submit` and tables use `lazyLoaded`.
- The contract limits weekdays to 0–6, hour steps to 1–23, minute and second steps to 1–59 and grid counts, numeric spans, line clamps and one-time code lengths to 1–255.
- Core generates `contract.gen.ts` from JSON Schema with json-schema-to-typescript, replacing ts-rs output.
- `Paginator`, `SimplePaginator` and `CursorPaginator` become concrete over `ResourceRecord`, and `JsonValue` becomes `unknown`.
- `Responsive<T>` becomes `ResponsiveCount`, `ResponsiveColumnSpan` and `ResponsiveOrder`; `CustomPageProps<P>` includes shared props.
- `Panel.navigation`, resource-page `resource` and simple-paginator `path`, `first_page_url` and `current_page_url` become optional; `Panel.tenant` and `Panel.homeUrl` accept null.
- Custom field, column, entry, widget, hook and page props use `<name>.schema.json`; `json2ts` generates `.schema.d.ts`, replacing `.gen` imports with `.schema`.
- `CustomWidget`, `HookComponent`, `CustomPage` and `PageHandler` remove TypeScript bounds from props, input and output.
- `RECORDS_CHANGED` and `RecordsChanged` move to core. Import `COLLABORATION_UPDATED` there for collaboration's `UPDATED` and leave caret events to `CollaborationProvider`.
- `@halogenhq/core` replaces `AnyComponent` with `Component` and moves `dateRange` from `./filters` to `./date-filter`.
- Core ships the declarations of `./discussions` and `./collaboration` as `dist/discussions.d.ts` and `dist/collaboration.d.ts`.
- `CHART_LABELS_HOOK` moves from `@halogenhq/core/chart` to `@halogenhq/core` alongside `CSS_HOOKS`, `HOOK_STATE` and `CssHook`.
- Core's `readJson` and `writeJson` take `'text'` for plain text in place of `readStorage` and `writeStorage`. `writeJson(key, layout)` replaces `writeLayout(key, layout)`.
- `draftKey` becomes `formDraftKey` in `@halogenhq/core` and `discussionDraftKey` in `@halogenhq/core/discussions`.
- `@halogenhq/conformance` derives `CorpusCase`, `Scene`, `Query`, `RoleQuery` and `Message` from `conformance/corpus/case.schema.json`.
- A renderer declares its pages' directory in `Renderer::PAGES` so the panel can preload the first page's chunks.
- Both editions read the renderer's schema version from its bundle's `version.json`. Rust drops `Renderer::SCHEMA` and Go's `Renderer.Bundle` returns a `RendererBundle`.
- The panel versions an asset module by its entry and Vite manifest and checks the manifest's chunks at boot. Without a manifest, only the entry is versioned.
- The generated Vite config builds the application's asset module at `/build/halogen-extensions/extensions.js`, with its own `manifest.json` beside it.
- Applications declare Inertia's `InertiaConfig` in `global.d.ts`. Renderers call `trackRequests()` and `followPage()` before `createInertiaApp` and in test setup.
- Nullable schema fields, page props, `Panel::home_url`, `Panel::tenant` and `OptionForm::record` use `Option<Option<T>>` to preserve absence separately from null.
- Core and the renderer use UI SDK 0.1.0-beta.25, matching punctuation shortcuts with Alt or Shift by key.
- Boot accepts Alt with comma, period or slash and Shift with comma or period; `KeyBinding` emits `alt+shift+/` even where Option types `¿`.
- `Resource<U>` exposes capability objects implemented by `#[halogen::resource]`: `ResourceIdentity`, `ResourceNavigation`, `ResourceSchema`, `ResourceReads`, `ResourceAuthorization` and `ResourceActions`.
- `ResourceWrites`, `ResourceExports`, `ResourceImports`, `ResourceGlobalSearch`, `ResourceTenancy`, `ResourceActivityLog` and `ResourceDiscussions` become optional capabilities; direct method calls import the capability trait.
- `ResourceIdentity` exposes model-agnostic names and model identity; `ResourceSchema::declared` replaces `schema`, and `ResourceGlobalSearch::search` replaces `global_search(user, search)`.
- `Resource::global_search`, `activity_log` and `discussions` return optional capabilities instead of `is_globally_searchable`, `has_activity_log` and `has_discussions`; stores without writes register none.
- `ModelResource::page_url` replaces `index_url` and `record_url`, and `halogen::store::page_url` replaces `current_url` and `record_url`. Store resources implement `ResourceIdentity::record_key`.
- `ResourcePage` replaces `HeadingPage` in `page_heading` and the `macro_support::RecordPage` enum in URLs and `ResourceAuthorization::owner`. A request for the owner of a list or create page returns `404`.
- Resource capabilities, `Exposure::represent` and `ai::can` take records through `ErasedRecord`, which also replaces `relation_manager::Owner`. A type mismatch returns `500` and names the resource and both types.
- Page titles and navigation labels take catalog keys through `Label`. A schema or record page's computed `title` becomes `heading`.
- `Plugin::boot` takes `&AnyPanel<U>`. A plugin registers its configuration and services once across panels through `config` and `services`.
- `Panel::navigation_groups` appends groups in registration order and keeps the first setting for each group.
- `ExportFormat` becomes a trait. Pass `Csv`, `Xlsx` or a tuple of formats to `ExportAction::formats`.
- A custom `TextList` implementation declares whether its column accepts null with `const NULLABLE: bool`.
- `widgets::Aggregates::aggregate(query, aggregate, within)` runs queries directly, taking optional query and `Within` arguments instead of `query()` and `within()`.
- Queued exports plan record keys in a job, avoiding request timeouts on million-record MariaDB lists before dispatching the writing batch.
- Export plans recheck panel access, tenant and export policy, stop at `PLAN_TIMEOUT` after 30 minutes, notify failures and delete frozen keys.
- Queue-fake tests run `BatchAssertions::queued_export_plan` with `app.job` before `assert_export_queued` or `queued_export` can find the batch.
- A live list doesn't poll while a Reverb connection reaches its panel, as a live widget doesn't.
- `--control-h`, `--control-h-sm` and `--control-h-lg` are the registry's 32, 28 and 36 px in the comfortable density and 28, 24 and 32 px in the compact one.
- Dark mode's inset, card, popover, row hover, hairline and neutral tint are lighter, so a card stands 1.1:1 off the page and a hairline 1.28:1 off a card.
- Dark mode's primary solid and hover keep 85 % of the brand's chroma, in the default theme (`#4c6cd9`) and in `Colors`' derived shades in both editions.
- Action triggers take the density's control heights, and a page header's and a relation manager's header actions the default one, as a list's toolbar actions do.
- An action in a link's view is a neutral ghost button, colored and carrying `data-halogen-color` only when the action sets a color.
- `StatusBadge`, a text column's or entry's badges and the filters form's change count are small rounded rectangles rather than pills, and `StatusBadge` is a plain `span`.
- The Filters button's count is text after its label, and the selection bar is one control high, so selecting a row moves nothing.
- Fields and outline buttons sit on the card's fill in light mode and stay transparent in dark, and every button the renderer composes takes the density's control height.
- A labelled trigger's count follows its label, and only an icon button keeps it on its corner.
- The selection bar offers the built-in bulk restore and force delete only while a record of the page is deleted, and the bulk delete only while one isn't, as Filament does by the trashed filter.
- A list's toolbar and pager follow the density's control heights, 44 px on a coarse pointer, and its current page shows as a muted fill in a heavier weight.
- A table's rows sit on the card under a header without a fill, whose labels are muted, and an unsorted column shows its sort arrows on hover or focus.
- A list's tabs are line tabs with rectangular counts, and its New button, column manager, saved views and Add filter draw no icon.
- A row of line tabs starts its selected tab's line at the content's edge, under the label rather than the tab's padding.
- A list's cards draw their actions a line high on the title's first line, with a coarse pointer's 44 px target in their hit areas, let the badge follow the title's text, centre the meta values on their labels and offer Select page above them.
- A table leaves its actions column out of a page whose rows show no action, pins the record's title column though another column holds the row's link, and ends a sortable end-aligned header's label at its values, with the arrows before it.
- `#[halogen::activity_log]` needs an `origin: Option<Json<Origin>>` column; queued runs, exports and imports carry their panel and tenant as `workplace`, so drain the queue before deploying.
- The HTTP API's list pages link their neighbours with the request's query string.
- A record action's run checks any version it sends on the locked record, not only an action's that requires one.
- Rust reads the panel's `database_transactions` setting at write time. `ResourceWrites::store`, `store_with_form` and `update`, `ResourceActions::run_action` and `run_bulk_action`, `ResourceImports::import_row` and `BoundRelation::link` drop the argument.
- An import's workflow takes its generated type's full path, so resources of the same name in different modules can both import. Finish active imports before deploying.
- `FileUpload::min_size_kb` and `max_size_kb` become `min_size` and `max_size`, and both editors' `file_attachments_max_size_kb` becomes `file_attachments_max_size`. Sizes stay in kilobytes.
- `SelectFilter::has_empty_option` becomes `empty_option` and `Select::disable_options_when_selected_in_sibling_repeater_items` becomes `distinct_sibling_options`.
- `Responsive::at`, `action::Actions::with_version` and `TableQuery::with_defaults` become `from`, `set_version` and `apply_defaults`.
- Rust's `table::Panel`, `form::Actions` and `tenancy::OwnedBy` become `table::CollapsiblePanel`, `form::FormActions` and `tenancy::Ownership`.
- `halogen::form::FormData` and `halogen::testing::FormData` are one type. Use `insert` on borrowed data and chain `set` on owned data.
- A relation manager's `label` becomes `title`, including `ManagesRelation::title`. Its model labels move to `Table::model_label` and `Table::plural_model_label`.
- Go's `form.NewRepeaterColumn` becomes `form.NewTableColumn`, `RelationManager.Label` becomes `Title` and a select uses `DistinctSiblingOptions`.
- Go spells comparisons `GT`, `GTE`, `LT` and `LTE`, with `GTField`, `GTEField`, `LTField` and `LTEField` for comparisons between fields.
- Go's `ExistsInFunc` becomes `ExistsInWhere`. Both `ExistsIn` and `ExistsInWhere` take typed column callbacks in place of strings.
- Go's `NewCustomPage` takes a `CustomPageDefinition` and returns a `*CustomPage` in place of a `*RegisteredPage`.
- Go's `halogentest.AssertRecordActionURL` becomes `AssertRecordActionHasURL`.

### Removed

- `halogen::TS`, `halogen::ts_rs` and ts-rs derives leave the crates; the JSON Schema contract defines wire types.
- The `custom-components` feature is removed; `halogen::custom` and render hooks are always built.
- `packages/core/src/schema.gen.ts` and `paginator.ts` are replaced by contract-generated types.
- `ActionDefinition::rate_limit_with` is replaced by `rate_limit(Limit)`; `Table::searches_with` is replaced by `search_mode`.
- `halogen::columns!` is removed; framework models receive blanket `ModelColumn`, `HasRelation`, `HasUniqueRule`, `HasExistsRule`, `HasQuery`, `HasKey`, `StoredRecords` and `Aggregates` implementations.
- `make:halogen-resource` stops generating `columns!` declarations; applications remove their existing invocations.
- `halogen::table` stops exporting `limited_total` and `reversed_window`.
- `Export::into_queued` becomes private and `Resource::forget_imported_rows` leaves the public API. `halogen:prune` cleans up import receipts.
- Core exports helpers by name. The [upgrade guide](https://github.com/halogenhq/halogen/blob/v0.5.0/docs/rust/upgrade/0-3.md#removed-exports) lists the exports removed from `@halogenhq/core` and `@halogenhq/core/table`.

### Fixed

- Money masks and number inputs preserve the digits of large integers and decimals that a JavaScript number would round.
- The component registry reports whether a name is already registered, belongs to a built-in or uses the reserved `Halogen/` prefix.
- `TagsInput::new` accepts `null` for a nullable list column.
- Inline dashboard filters share a row under the title at the control height. The layout takes them as `headerFilters`, leaving the page's `filters` intact.
- A relation manager's header actions share the toolbar where they fit and take a row of their own on a narrow list.
- A list's pager keeps its buttons muted beside the page links.
- Solid buttons use the primary fill, joined icon buttons keep a neutral outline and a field hint's action reads as a link.
- Time segments fit two digits and a segmented time input starts at a stepped input's width. Both ends of a date range use the field's fill.
- Pressed toggle buttons keep their outline in forced colours and drop the extra ring. The colour picker shows its gradients.
- WebKit lays out a fieldset's legend as a heading.
- The collapsed sidebar shows the tenant's initials and gives each badge dot its count's text colour.
- The top bar drops the divider when there are no breadcrumbs. On phones the search button matches the avatar's size and keeps its touch target.
- A dialog's close button sits on the heading's line.
- In-panel links in the sidebar and user menu keep the current page loaded during navigation, even with absolute URLs. Activity shows as current on its page.
- Relation managers and relation pages return `404` when the parent falls outside the resource's scope.
- A cell edit in an infinite list reloads only its row. Fields derived from a draft follow the draft's values.
- The Forge labels the tenant menu **Current publication**, shows a numeric post count for staff and places the reading time filter's bounds side by side.
- Comboboxes and command lists announce their results, loading and removed chips in the panel's language.
- The Columns manager applies its draft once Apply has closed it, so a slow device doesn't keep it on the page.
- A client-side table builds once, with its features, and keeps a selection made on its first paint.
- Two imports that resolve one record by a column at once create it once: each row finds and writes its record under a cache lock of the panel, tenant, resource and value.
- Full-text search with a column withheld by `visible_for` falls back to `Contains` on MySQL and MariaDB instead of answering 500.
- Schema field defaults, text-column defaults and challenge/confirmation passkey options preserve null when deserializing and serializing.
- Release packaging includes `@halogenhq/react`'s library build instead of building only the excluded panel bundle.
- Form headings wrap hints below labels when inline-label columns are too narrow.
- `TableWidget` tabs can override the default from `filter(TAB, ..)`.
- `TableWidget` record-action modals load records through the resource list instead of failing on dashboards.
- Table-widget actions reload only their widget and navigation badges instead of resetting the whole dashboard to skeletons.
- Date-picker calendars use seven equal columns and place navigation arrows beside the heading.
- Date inputs and time segments show focus halos and invalid rings.
- Stepped time pickers display options using the formatting locale's clock.
- Date ranges report a missing endpoint on blur; zone offsets remain beside controls when errors appear.
- Date filters label each endpoint and open their calendar from either input.
- Sortable headers align typography with cells; sort-level numbers appear only when the first level has a header.
- Truncated column titles use ellipses and full-text tooltips; striped and hovered rows remain distinguishable.
- Toolbar actions match toolbar height; the column manager marks the fixed title as pinned and adds icon-button tooltips.
- Phone cards place actions on the first line, move badges below long titles and align metadata baselines.
- Truncated card values retain their tooltip hit areas.
- Keyboard-focused controls scroll clear of sticky bars; editor toolbars stick below section links using `--sticky-offset` and `scroll-padding-block`.
- Sticky action bars inherit the page tone in Chromium; banner actions share their text's row when space permits.
- Scrollable sub-navigation fades at its edges; sub-navigation and section links reach 44 px on coarse pointers.
- Sidebar badges center on touch screens; avatar rings follow their corners.
- User menus open outside the topbar row, avoiding WebKit width changes.
- Tenant menus retain space while loading; loading-shell sidebars match the application.
- Sheets translate close-button labels; logged-in error pages name their home destination.
- Render hooks paint with their page, preventing layout shifts while custom-element or registered component code loads.
- Markdown-editor shortcuts use Cmd on macOS and Ctrl elsewhere.
- Key-value row deletion preserves following rows' text and focus; query-builder rules retain focus when preceding rules are removed.
- List tabs identify the list as their panel through UI SDK; right-to-left icons mirror from first paint.
- A `NavigationItem`'s `badge_with` runs only for users who see its item; an item naming a cluster member fails the boot; route checks read clustered and `custom_page_with` paths as served.
- The maintenance page, a `419` and a session lock's `423` carry the panel's Content Security Policy.
- A relation manager's table loads only once its tab's `relation` is in the URL, which a load sent earlier could drop.
- An import checks the policy's `import` before the file's rules, so a user it refuses gets `403` whatever the file.
- Collaboration channels, `assert_schema_snapshot` and record and bulk action write events find a nested resource by its bound slug.
- Docs previews and the renderer's corpus test draw an infolist's suffix and header actions.
- A cluster member's `NAVIGATION_ACTIVE_ICON` fails the boot, as `navigation_active_icon` beside `cluster` fails to compile.
- `TextColumn::relationship` over a to-many relation leaves out the related records in the trash when the related resource soft-deletes them.
- The React renderer's class merge keeps the type roles before a text color, so the brand monogram keeps `text-small`.

[0.3.0]: https://github.com/halogenhq/halogen/compare/v0.2.0...v0.3.0

## [0.2.0] - 2026-12-10

[Upgrade to 0.2](https://github.com/halogenhq/halogen/blob/v0.5.0/docs/rust/upgrade/0-2.md).

### Added

- `record_sub_navigation` lists authorized View, edit, record, relation and nested-resource pages; `sub_navigation_position` places it at the start, top or end.
- `#[halogen::page(resource, record)]` adds scoped record pages at `{resource}/{key}/{slug}`, with `components`, `mount`, optional version-checked `submit`, `authorize_submit` and `title`.
- `relation::<M>()` opens a manager on its own page, requiring owner View access and the related resource's write policy.
- `#[halogen::resource(parent, parent_relationship)]` nests resources under parent records with scoped authorization, parent breadcrumbs and 404 responses across parents.
- Nested resources reject unsupported exports, imports, uploads and saved views at boot.
- `#[halogen::resource(simple)]` opens create/edit modals through `?create=1` and `?edit=12`, with Precognition, version checks and create-another behavior.
- Simple resources omit create/edit pages; `ResourcePage::simple_url` links their modals and `make:halogen-resource --simple` generates them.
- `#[halogen::cluster]` groups resources and schema pages under shared navigation, URL prefixes, breadcrumbs and sub-navigation; `make:halogen-cluster` generates one.
- `NavigationItem::resource`, `page`, `parent_item` and `active_icon` add typed links, nested items and active-state icons.
- `Panel::navigation_using` builds navigation per user; `top_navigation`, `without_navigation` and `without_topbar` configure the shell with boot validation.
- Schema pages add `authorize_submit`, showing denial messages read-only and returning 403 on submission.
- Schema pages add dynamic `title`, `subheading`, header/footer widgets and resource/source `PageTable`s with query state under `table`.
- `SettingsPage::url` supplies typed URLs to navigation and notifications.
- Schema-page submissions/actions use panel transactions; custom handlers/actions use their page transaction, also enabled by `database_transactions`.
- `PageActionGroup` groups header actions with labels, icons and trigger styling.
- Custom-page `Query` types URL parameters; partial visits reload `props` alone.
- `PageHandler` adds authorized POST handlers with validated `Input` and ts-rs-exported `Output` at `{panel}/{slug}/{name}`.
- Failed custom-page modules show an error inside the layout, naming the page and module.
- `make:halogen-page --form` and `--read-only` generate data, mount, submit and tests.
- Custom-component generators scaffold missing asset modules with `vite.halogen.config.ts`, build/watch scripts and panel registration.
- `@halogenhq/react` exports `useIsRequesting`.
- `ToggleColumn`, `CheckboxColumn`, static/enum `SelectColumn` and `TextInputColumn` edit rows through `PATCH {panel}/{resource}/{key}/columns/{column}`.
- Editable columns enforce update policies, form rules and row versions, rolling back optimistic changes on failures unless `without_optimistic` disables them.
- `Table::search_mode` adds Contains, PostgreSQL Trigram, indexed FullText on every engine including SQLite FTS5, and feature-gated model search Engine.
- Full-text results rank by relevance until sorted; engine results are capped and intersected with the list query.
- `count_limit(n)` caps counting, displaying `n+` with previous/next navigation and no last-page link.
- `ActionDefinition::optimistic` applies a `RowPatch` before dispatch and rolls back failed actions with a danger toast.
- `undoable` restores changed values under update authorization, preserving later record changes for record and bulk actions.
- `ActionResult::undo::<A>` offers an authorized action under a toast that stays until dismissed.
- `#[halogen::resource(soft_deletes)]` excludes trash from lists, counts, options and managers, requiring restore and force-delete policies.
- `TrashedFilter`, `RestoreAction`, `ForceDeleteAction` and their bulk forms operate on trash.
- Soft deletes skip confirmation and offer Restore for records and selections; relation managers follow their related resource's deletion behavior.
- `ContainerSize` spans `Xs` at 20 rem through `Xl7` at 80 rem; `Responsive<T>` sizes form, table, widget and schema components by region.
- `Columns` fits at least 14 rem per column in forms, layouts, repeaters, block pickers, cards, dashboards and filters.
- `column_order` reorders fields, layouts and entries globally or at selected container sizes; `ScreenSize` names window breakpoints.
- `card_title`, `card_description`, `card_badge` and `card_meta` place columns on phone cards; defaults use the title, first badge and two metadata columns.
- List toolbars combine search, overflow actions, Filters and View controls for sorting, grouping, columns and saved views; narrow lists move filters into View.
- Selection bars replace toolbar content with counts, Select all, Clear and bulk actions.
- `Panel::density(Density::Compact)` tightens controls, rows, navigation and gaps through `data-halogen-density`.
- The topbar adds a command-palette search field, notification bell and avatar menu.
- Design tokens add typography roles, layout sizes, layers, elevation and density dimensions beside shadcn names.
- Renderer exports add `PageHeader`, `Section`, `Toolbar`, `ActionButton`, `FilterTrigger`, `SelectionBar`, `EmptyState`, `Banner`, `DescriptionList`, `StickyActionBar`, `StatusBadge`, `ResponsiveDialog` and `ResponsiveDialogContent`.
- `useIsBelow(ScreenSize)` adds breakpoint queries; core's `preset.css` provides pattern utilities.
- Core exports `COLOR_CLASSES` and `colorClass`; `@halogenhq/core/page-cards` lays out forms and infolists as cards.
- Renderer checks add `ui:check` for unchanged shadcn-generated primitives and `values:check` for arbitrary values.
- The testing kit adds `update_column`, nested-resource `under`, `record_page`, `submit_record_page`, `undo_url`, `toast_action_url` and `assert_no_toast_action`.
- `Panel::broadcasting` sends writes through Reverb private channels authorized by resource policies at `POST {panel}/broadcasting/auth`.
- Lists show update counts and Refresh, or reload through `Table::auto_refresh`; polling covers panels without Reverb.
- Edit forms follow other browsers' saves and show presence; database notifications update toasts and bell counts across open panels.
- Render hooks cover password resets, topbar, tenants, global search, page headers, widgets, sub-navigation, list tabs, tables and managers.
- Render hooks support resource/page scopes, per-visit props and visibility abilities; extensions add stylesheets, routes, authenticated routes, `Plugin::boot` and `Panel::boot_using`.
- Global search queries declared columns through resource scopes and policies at `GET {panel}/global-search`.
- Multi-factor authentication adds authenticator apps, recovery codes, email codes and passkeys with post-password challenges and profile management.
- Multi-factor authentication supports `required`, `required_for` and `OneTimeCodeInput`.
- `requires_password_confirmation` redirects actions to `{panel}/confirm-password`, using the second factor or password, login throttles and `PasswordConfirmed` and `PasswordConfirmationFailed` events.
- Password confirmation returns to the originating page and reopens record-action modals; `password_confirmation` defaults to three hours and tests use `with_password_confirmed`.
- `Panel::registration` adds typed signup at `{panel}/register`, throttled by IP/login, dispatching `Registered`, authenticating and proceeding to email verification.
- `make:halogen-page --registration` generates signup; panels without login link back to the application login, loading guest Inertia visits in full.
- `email_change_verification` and `request_email_change` retain the old address until verification, send a revert link and dispatch `EmailChangeRequested`, `EmailChanged` and `EmailChangeReverted`.
- `EmailChangeLinks` reads verification and revert URLs from the mail fake.
- `Panel::social_login` adds provider buttons and `HasSocialLogin` account linking through framework social auth, followed by panel access and second-factor checks.
- `Panel::guest_access` exposes authorized lists and View pages read-only, builds guest navigation and redirects other visits to login.
- Guest policies and query/filter/search/tab/ternary callbacks accept `Option<&User>`; callbacks requiring `&User` expose no guest records.
- `Panel::discussions`, `#[halogen::discussion]` and `halogen:install --discussions` add record/page Markdown threads in a sheet with replies and live messages.
- Discussion mentions notify authorized readers; delivery rechecks access and links each recipient to their reachable page.
- `discussion_mail` selects email reasons; `SendDiscussionEmail` rechecks access during sending, and `DiscussionMailAssertions` supports tests.
- `RichEditor::collaborative` shares drafts and carets among authorized editors through `collaboration_draft`, installer scaffolding and `Panel::collaboration_drafts`.
- Collaborative drafts change records only on save and never trigger autosave; any participant's save settles attached images for every editor.
- Collaboration admission evaluates saved field conditions; refused users edit alone, `halogen:prune` removes idle drafts and test helpers assert sync and attachments.
- Resource `create_using`, `save_using`, `delete_using` and built-in action `using` replace persistence while preserving policies, validation, hooks, transactions, events and logs.
- `RecordStore` supports external records, declared capabilities, `Stored::Stale` version conflicts and `store_problems` diagnostics.
- Store-backed resources add lists and optional Create, edit and View pages under policies, validation, versions, write events and activity logs.
- Store boot checks name unsupported pages/actions; `store::url`, `current_url`, `assert_store_conforms` and `StoreFixtures` provide links and conformance tests.
- `Action::queued`, `BulkAction::queued` and `BulkCollectionAction::queued` reauthorize records, show cancellable progress and summarize results in database notifications.
- Imports use durable workflows with once-only row writes; failed runs remain resumable through `workflow:retry` until `halogen:prune` clears them.
- Queued exports freeze record keys at dispatch to avoid duplicates when ordering changes.
- `Panel::activity_log` records writes, actions and security events; record timelines respect field access and `activity_log_page(ability)` lists panel activity.
- `#[halogen::activity_log]`, `halogen:install --activity-log` and `activity_log_retention` configure storage and pruning.
- `PanelId` types distinguish panels: `Panel::new` uses `Admin`, and `id::<Write>` registers `Panel<User, Write>` with its own handlers.
- Boot rejects duplicate panel IDs, duplicate domain/path pairs and IDs assigned after ID-bound registrations.
- `Panel::domain` enables host-specific panels sharing paths; activity logs, broadcasts and channel names retain their panel domain.
- Resource and page `url_in::<P>` methods link other panels; redirects and resource URLs retain the request's panel.
- `page_with` and `custom_page_with` configure shared page types per panel with `PageOptions`, preserving the page's access check.
- `PageOptions` controls slug, navigation label, group, sort and badge; `without_navigation_group` removes a panel-specific group.
- Custom handlers register in each panel, reject unknown names with 404 and expose tenant-aware `PageHandler::url` and `url_in`.
- `halogen::is_panel` identifies the request or job's panel; widget `Context::is_panel` identifies its dashboard panel.
- `Actions`, `BulkActions` and `PageActions` support `in_panel`; other panels neither display nor run those actions.
- `PageActions::add_with` and `PageActionGroup::add_with` configure individual placements; each panel delivers its own discussion notifications and emails.
- `halogen:doctor` and `halogen:prune` cover every panel; test requests select registered paths/domains and activity logs through `app.halogen().panel::<P>()`.
- `make:halogen-panel` generates an ID and registers after existing providers, placing its module before attributed modules.
- `make:halogen-page --panel` generates, registers, tests and loads custom assets in the selected panel after its ID declaration.
- `Panel::tenant<T>` and `HasTenants<T>` scope pages, resources, dashboards, uploads and searches under `{panel}/{tenant}`; missing or inaccessible tenants return 404.
- Tenant entry chooses the default tenant or registration page, otherwise returning a 403 error page with `tenancy.waiting`.
- `tenant_slug_attribute`, `tenant_route_prefix` and `tenant_middleware` customize routes; login, password confirmation and account routes retain the panel path.
- Tenant requests share their path as `panel.path`; remembered queries, layouts, filters, polling, recent records and discussion read positions are tenant-specific.
- `tenancy::key`, `url` and `is_reserved_slug` expose request/job keys, tenant homes and reserved paths; generated URLs retain tenant context.
- `tenant_menu_items` adds links and actions at `{panel}/{tenant}/tenant-menu/actions/{name}`; switcher and menu visibility have opt-outs.
- `tenant_registration` and `tenant_profile` add authorized pages at `{panel}/new` and the tenant's model-named slug, alongside the user's profile.
- Activity logs retain tenant ownership after record deletion; schema-page discussions keep one thread per tenant.
- Test helpers add `tenant`, `page_discussion` and `post_page_message` for tenant-scoped requests and threads.
- Boot rejects tenant panels with guest access, tenant settings without a tenant model and slug columns belonging to another model.
- Tenant page generators add registration/profile pages; `home_url_using` resolves typed user-specific, tenant-aware home URLs for paths and logos.
- Queued actions, exports, imports and discussion deliveries carry panel and tenant context across queue implementations.
- Action/export/import jobs recheck panel access and tenant membership, returning 403 when access is lost.
- Export files and import failures are isolated by user, panel and tenant; cross-context downloads return 404.
- Tenant test `scope` runs application code in context; `assert_resource_smoke` uses the user's default tenant.
- Saved views use panel path and tenant key; `halogen:doctor` accepts tenant-composite unique indexes and recommends tenant-prefixed sort indexes.
- Resources declare direct, parent or pivot ownership through `tenant` and `tenant_ownership_relationship`, or opt out with `without_tenant_scope`.
- Tenant-scoped writes assign ownership on creation and verify it on save; uniqueness is tenant-specific and boot rejects missing or mismatched declarations.
- Stores enforce their own tenant scope; `scoped_query` shares resource scope with badges/widgets and cached widgets include tenant keys.
- `tenant_domain` routes tenants by host, returning 404 for missing tenants or denied membership; tenant pages answer only on that host.
- Tenant-domain login, logout and password confirmation use full-page `inertia::location` navigation to the panel domain or application host.
- Boot rejects tenant domains without exactly one `{tenant}` label, or combined with slug attributes or route prefixes.
- `tenant_billing_provider` adds a billing page and menu item; `tenant_billing_route_slug` customizes its path.
- `requires_tenant_subscription` gates tenant visits and writes, redirecting to billing with a toast or returning JSON 402 without executing the operation.
- Subscription gates exempt billing, logout, account/profile, tenant profile and tenant-menu actions; resource/page declarations and `CustomPage::REQUIRES_TENANT_SUBSCRIPTION` can override requirements.
- Subscription checks cover nested resources, relation pages/managers and related resources reached through options or option forms.
- Boot rejects required subscriptions without providers, mismatched billing models and billing slugs colliding with resource/page routes.
- `assert_tenant_isolation` verifies cross-tenant requests return 404 or omit records and perform no writes.
- `assert_tenant_owns` checks forged creation ownership and rejects foreign relationships, counting every tab without filters; both assertions use `StoredRecords` from `columns!`.
- Tenant menus head the sidebar, loading switchers on open and enabling search from ten tenants, with profile, billing, registration and custom items.
- `TenantMenuBefore`, `TenantMenuAfter`, `panel.tenant`, optional `tenants` and core's tenant-menu entry support tenant menu rendering.
- Cross-origin tenant links load fully; Inertia visits to `{panel}` use `inertia::location` for default-tenant hosts.
- Realtime channels include tenant segments; `RecordsChanged::tenant` confines broadcasts, and tenant broadcasting-auth endpoints verify membership.
- Panel-level broadcasting authorization permits only user channels; discussion mentions, replies and deliveries require membership and retain tenant URLs.
- `Panel::formatting_locale` and its callback select a BCP 47 locale independently of the catalog, defaulting to request locale and rejecting malformed tags.
- `panel.formattingLocale`, `halogen::i18n::formatting_locale` and `useFormattingLocale` expose the selected locale.
- `TextEntry`, `Stat` and `ChartWidget` add per-value `locale`; money and numeric inputs parse local separators and report unparseable text as field errors.
- Catalog `layout.direction = rtl` mirrors navigation, charts and directional icons with logical popup/toast placement and shadcn primitives generated with `rtl: true`.
- `halogen::ai::can` intersects credential grants with policies for read, write, delete and action scopes, optionally narrowed to resources.
- `Panel::access_tokens`, `#[halogen::access_token]` and `halogen:install --ai` add hashed, once-displayed tokens with scanner-compatible `{prefix}{id}{secret}{crc}` formatting and pruning.
- `Panel::mcp(Mcp::new())` adds `POST {panel}/mcp`, RFC 9728 challenges, audience/origin validation and per-address throttling.
- `Mcp::oauth` and `oauth_store` provide OAuth 2.1 authorization codes with PKCE, SSRF-hardened Client ID Metadata Document fetching and optional dynamic registration.
- OAuth adds RFC 8414 metadata, rotating refresh tokens with replay revocation, RFC 7009 revocation and stepped-up consent.
- `HALOGEN_MCP_IDP_ISSUER` enables ID-JAG exchange for short-lived tokens, linking by subject or initially verified email.
- `AiAccess` lists tokens and clients, marks identity-provider connections and supports creation/revocation; administrators use `revoke_ai_access` on another user's View page.
- AI access emits `AccessTokenCreated`, `AccessTokenRevoked`, `AiClientAuthorized`, `AiClientRevoked`, `AiScopeElevated` and `AiGrantRefused`; tests use `app.halogen().access_token`.

### Changed

- Halogen requires Laravel Rust `^0.3.0`; generated migrations take `Transaction`, and the application supplies a driver alongside Halogen's driver-free `database` feature.
- Fields, columns and entries accept `laravel::db::Json`; rich/code editors holding arbitrary JSON bind to `serde_json::Value`.
- Expired CSRF tokens use `TokenMismatch`, HTTP 403 and `X-CSRF-Error: token-mismatch`; visits retain their page with a toast, distinct from policy denials.
- Collaborative sync retries CSRF mismatches; framework debug error pages use the request nonce under the panel's CSP.
- Handlers, middleware and routes carry panel ID types; `ResourcePage::url` takes user/panel types and `Panel<User>` defaults to `Admin`.
- `Plugin<U, P = Admin>` registers per panel; generated crate plugins implement every panel ID.
- `app.halogen()` finds Admin's registered path; custom pages declare `Query` and receive it in `props`, using `()` when empty.
- Durable imports require workflow and `imported_rows` tables alongside database notifications; tests use workflow `assert_started`, and `QueuedImport::run_chunk` takes `RunId`.
- `userStorageKey` accepts shared `auth` and `panel` instead of a user ID.
- Numbered lists count beside queries, reuse query-string `total` on page turns and read last pages from the end for column sorts.
- Relationship searches match related record keys; terms parsed as column types use exact matching.
- Resource `can_view_any`, `index_schema`, `index`, `count`, `view_record`, `lazy_entries`, `expansion` and `scope` accept optional users.
- `Table::visible_to`, `Table::expansion_states`, `Entry::is_visible_to`, `Infolist::access` and `Infolist::access_to` accept optional users for guest authorization.
- `Flex::from`, `Split::from`, `labeled_from`, column/widget visibility, grids, columns, cards, block pickers and filters use container sizes or responsive counts.
- `Dashboard::columns` returns `Columns`; `Sidebar::breakpoint` takes `ScreenSize`; bare spans/starts apply at every size, aside sections at `3xl`, inline labels at `sm`.
- Filters default to a button, use four columns under the 14 rem rule and show beside lists from `3xl`, or `4xl` in asides.
- Page headers fill one primary action, outline others and overflow into More with destructive actions last.
- Action modal widths follow schema, defaulting to medium confirmations/slide-overs and 2xl with fields/content/footer actions; phones use bottom sheets.
- `modal_icon` defaults to warning only for danger actions; `modal_icon_color` follows action color.
- Numeric fields without `Option` or defaults become required on writing pages.
- Numbers/dates use request formatting locale; numeric text inputs parse its separators, and core `formatNumber` and `groupTitle` accept locale arguments.
- Forms and View pages render in cards, grouping fields between sections; contents links track visible sections and disabled/read-only controls have distinct appearances.
- Default density uses 36 px controls; the user menu moves to the topbar avatar unless positioned in the sidebar.
- Column, filter, export/import, saved-view, shortcut and relation-manager dialogs use bottom sheets below window `sm`.
- Tokens adopt shadcn names: `--input`, 14/20 px `text-sm` and a 0.375 rem radius scale; primitives use unedited `ui-sdk-nova` registry files.
- Documentation moves to top-level `docs/` and halogenhq.dev, with compiled Shop examples, Markdown and `llms.txt`; installed agent skills link there.

### Fixed

- Pinned table columns measure offsets and shadows on their scroller after mounting/resizing, keeping titles clear of checkboxes.
- Empty client-side results omit misleading pagination counts.
- Mount-time field normalization leaves forms clean; autosave delays start only after user changes.
- Locked-record wizards navigate and show validation refusals without throwing; error displays preserve the steps row's position.
- Form controls align despite required marks/affixes; both date-range endpoints open calendars at schema-defined widths.
- Action-menu group labels and command-palette secondary text align; phone modal footers wrap without empty icon space and toasts clear sticky action bars.
- Touch tabs fit their labels and scroll when space runs out.
- Create navigation abandons list background reloads, preventing late tab, badge or widget responses from restoring the list.
- Catalog-key action labels resolve in the request locale instead of at boot.

### Removed

- Halogen removes `sqlx` and its JSON implementations in favour of `laravel::db::Json` and `serde_json::Value`.
- `Breakpoint` and `Breakpoints<T>` leave schema, form, table and widget exports, JSON and core types, replaced by container/responsive/column/screen types.
- `TestPanel::path` is replaced by `panel::<P>()`; `assert_import_queued` by workflow `assert_started`; `QueuedExport::records_of` and `write_chunk` are removed.
- Renderer `useIsMobile` becomes `useIsBelow`; core filters remove `filtersLayoutOf` and `MAX_INLINE_FILTERS`.
- `--input-border` and `border-input-border` become `--input` and `border-input`.
- Catalog keys `errors.page_expired`, `errors.descriptions.page_expired`, `layout.sidebar.description` and `table.selection.more` are removed.
- Crates stop shipping the docs directory and `docs-path.sh`.

[0.2.0]: https://github.com/halogenhq/halogen/compare/v0.1.0...v0.2.0

## [0.1.0] - 2026-12-08

First public release.

### Added

- `Panel<U>` mounts `/admin` by default as a Laravel Rust service provider with its own session, CSRF and Inertia middleware.
- `Panel::new` requires a policy access method; login is throttled by `LOGIN_FIELD`, supports remember-me and returns to the intended page.
- `without_login` redirects guests to application login; typed `login::<P>` supports custom layouts, extra input and pre-password authentication hooks.
- `password_reset_pages` customizes reset forms; auth route-slug setters reject invalid or conflicting paths at boot.
- Password inputs support reveal controls, disabled through `without_revealable_passwords`.
- Notifications flash together in order; `markdown_body` sanitizes Markdown and `color` tints toasts.
- `NotificationAction::run` invokes authorized, rate-limited record actions; `close` dismisses their toast.
- `notifications_position` and `database_notifications_position` place toasts and bells; renderer exports add `toast` and `openDatabaseNotifications`.
- `#[halogen::resource(model, policy)]` builds CRUD pages from forms/tables, deriving slugs and labels from the model.
- Resource policies guard every read and write; typed model setters preserve hooks and events.
- Forms add `TextInput` email/password/tel/URL modes and affixes, `Textarea`, static/searchable/multiple `Select`, `Toggle` and date/date-time `DateTimePicker`.
- `Select::relationship` searches options under the related resource's authorization; multiple selects bind to JSON list columns.
- `create_option_form` and `edit_option_form` open related-resource modals under their policies and write paths, respecting field visibility and record-targeted uploads.
- `Select::tree` selects hierarchical records; `ignore_record` rejects self/descendant parents under row locks during saving.
- `halogen::columns!` exposes typed model columns and compile-time field compatibility.
- Builder validation adds `required`, `required_on`, `unique`, `max_length`, `regex` and other server rules with client hints.
- Forms trim text before validation; panel/field `without_trim` disables trimming, and `strip_characters` removes selected characters.
- `Panel::form_defaults` sets shared defaults; individual fields override them, including picker seconds.
- `default_with` computes create-page defaults for the current user.
- `after_state_hydrated` and `mutate_dehydrated_state` transform typed values; `dehydrated_when_hidden` retains hidden field values.
- `Derive::Uppercase`, `Derive::Trim` and `derive_from_template` add value derivations.
- `Form::disabled_when` makes stored records read-only; `form_locked` explains locks and rejects saves with 409.
- Required marks follow fixed, operation-specific and expression rules, expose accessible required text and support `without_required_mark`.
- Forms use `noValidate` for server errors; submit buttons preserve width while showing spinners and `aria-busy`.
- `live_validation` validates fields on blur using Precognition `Validate-Only`, without writes, optionally through panel defaults.
- `Text::markdown` sanitizes hints/helper text; `hint_color`, `hint_icon_tooltip`, inline labels and typed label/content slots customize presentation.
- `Slot::character_count` adds counters; rich-editor toolbars add tables, H4–H6, highlight, typed text colors, lead paragraphs, small print, collapsible sections and grids.
- `ToolbarButtonGroup`, overflow menus and sticky toolbars organize rich-editor controls; `without_sticky_toolbar` disables sticking.
- Rich editors add node-specific floating toolbars, height bounds, resizable images and link protocols.
- `RichEditorPlugin` declares sanitizer elements/nodes/marks alongside extensions loaded by `registerHalogenEditorExtensions` through shared `@tiptap/core`.
- Rich editors and tags inputs use 16 px text below `md`.
- `custom_block` validates configuration before returning previews, renders through `CustomBlock::render` and saves only declared block kinds.
- `Mentions` searches related-resource records within scope, with configurable columns/query; enum merge tags insert placeholders.
- `rich_content::render` renders stored HTML or TipTap JSON for pages/emails, resolving blocks, merge tags, mentions and private images signed for 30 minutes.
- `MarkdownEditor` attachments use upload tokens and persist URLs on the attachment disk.
- `Repeater` adds card, grid, typed-table, compact and simple-field layouts, item numbers and defaults respecting `min_items`.
- Repeaters support insertion between items, add-button alignment, delete confirmation and typed client item actions.
- List items, blocks, files and tags support drag handles and announced keyboard movement; `reorderable_with_buttons` adds up/down controls.
- JSON repeaters and builders support every field type with item paths; upload tokens bound to another path produce field-level 422 errors.
- Nested relationship selects use `{resource}/fields/{path}/options`, enforce related-resource ViewAny access and preload selected labels on edit.
- Nested `options_from` reads item parents; field policies apply per item, and nested option forms fail boot checks.
- `distinct` rejects repeated nonblank item values, ignoring false/null/empty text; sibling-selected option disabling also applies distinct validation.
- Builders inherit repeater insertion, alignment, confirmation and reorder controls; blocks add labels, icons, groups and `max_items`.
- Builder pickers add icons, columns, width, search, number/label-truncation opt-outs and read-only previews with Edit controls.
- `FileUpload` supports resource forms, action modals, schema pages and JSON repeater/builder items through immediate `POST {panel}/uploads` requests.
- Upload tokens bind session, target and field path; only authorized target saves, submissions or action runs consume them.
- Uploads limit users to 60 files per minute; `max_pending_upload_bytes` caps unsaved bytes.
- Bulk actions, user-menu actions and has-many repeaters reject file fields at boot; relation-manager file controls remain locked.
- `FileUpload::image` identifies images by content and rejects SVG; browser preparation corrects EXIF orientation.
- Image editors add aspect ratios, circle cropping, automatic cropping/resizing and avatars.
- File type/size, image dimension/aspect-ratio and file-count rules run at upload and save.
- File controls add signed private downloads/open links, visibility, preview/delete/paste opt-outs, grid layout, ordering, append mode and parallel-upload limits.
- `file_name_using` customizes stored names; `store_file_names_in` preserves original client filenames.
- Validation adds `required_unless`, `required_with`, `required_without`, `required_if_accepted`, prefix/suffix rules and their negative forms.
- Validation adds `not_regex`, `ascii`, `ulid`, `mac_address`, `ipv4`, `ipv6`, `different`, `exists_in` and `exists_in_where`.
- Pickers validate `after_date` and `before_date` with `Date::Now`/`Today` through Laravel Rust's clock.
- Tables add `TextColumn`, `BadgeColumn`, `BooleanColumn`, `DateColumn`, `TernaryFilter` and static/relationship `SelectFilter`.
- `filters_form_columns` configures labelled grids above tables or dropdowns with Reset; toolbar search, Filters and Columns share one row.
- Multiple select filters show checked options and counts, search beyond seven options, virtualize beyond 100 and use sheets on phones.
- `DateFilter` offers ranges and presets on one calendar; `time` adds endpoint times.
- List `query` props return applied sort, page size, search and filters; empty results hide pagination and page turns scroll to table tops.
- Tables add whitelisted searches/sorts, selection, policy-checked bulk deletion, page-size selection and cursor pagination.
- Wide tables pin checkboxes, titles and actions with scroll shadows and sticky headers; `record_actions_position` moves actions before columns or cells.
- Selected rows are tinted; partial selection displays an indeterminate header checkbox.
- `TextColumn::markdown` and `html` render sanitized content on the server; `words`, `size`, `weight` and `font_family` control text.
- Date columns add styles, time zones and date/date-time/time/since tooltips; lists add bullets, expandable limits and separators.
- Number columns add `divide_by`, `locale` and compact formatting; icon columns add size, lists and wrapping.
- Image columns add square sizing, width/height/size, rings, overlap and wrapping; `ColorColumn` displays colors.
- `description_using`, `tooltip_using`, `color_using` and `icon_using` run per row with typed colors/icons.
- `groups` offers selectable groups through `group`; `default_group` applies without a query and empty `group=` disables grouping.
- `Group::date` groups by request-zone day; labels and descending order customize group headers and ordering before row sorts.
- Paginated groups expose boundaries; cursor pagination rejects nullable grouping columns or label grouping at boot.
- `filters_form_schema` adds grids/sections alongside filter column, width and height controls.
- `FiltersLayout` adds `Modal`, `AboveContentCollapsible`, `BelowContent`, `BeforeContent`, `BeforeContentCollapsible`, `AfterContent` and `AfterContentCollapsible`.
- Every filter layout becomes a sheet below `md`, retaining filter chips.
- Popup/modal/sheet filters defer until Apply; `without_deferred_filters` disables it, `defer_filters` enables it inline and `always_on` bypasses Add filter.
- Filter controls load separately; `QueryFilter::schema` validates typed input for resource filter methods.
- `QueryFilter::indicators` creates chips; `Indicator::removing` clears one input field and `removable` clears the filter.
- `QueryBuilder` adds typed text, number, date, boolean, select and relationship constraints with inverse operators and nested AND/OR groups.
- Query-builder requests use `filter[builder]`, validate declared constraints and cap rules/depth at 100/5 unless lowered; incompatible constraint columns fail compilation.
- `searchable_individually` adds `search_columns[name]`; `without_global_search` excludes columns from list search.
- Computed columns use `searchable_by` source columns; `search_using` invokes named resource search methods.
- Search placeholders default to searched column names; debounce defaults to 500 ms and `search_on_blur` waits for blur or Enter.
- `default_sort_by` adds multilevel sorting; `Sort::using` invokes named methods, and shift-click adds up to five whitelisted query-string levels.
- `Tab::query` invokes resource methods; `Tab::constraint` supports null/set/comparison/membership rules, `badge_color` styles counts and `default_tab` selects the initial tab.
- `TernaryFilter::query` invokes a named callback with `Option<bool>`.
- `infinite_scroll` uses cursors, while embedded tables use previous/next; `without_pagination` and All-page options respect `max_selectable_records`.
- `extreme_pagination_links` adds first/last links; pagination also supports typed page numbers.
- Shift-click selects row ranges; select-all exclusions resolve within search, column-search, filter and tab scope under selection caps.
- Out-of-scope excluded keys are ignored; changing search or filters clears selections.
- `client_side` loads at most 1,000 records for browser sorting/searching; filters and tabs still request the server.
- Client-side boot checks reject grouping, method/alternate-column sorts, unsupported search sources, non-single-page modes and excessive selection caps.
- `with_polling_toggle` remembers per-viewer pause state and requires polling at boot.
- `TableSource<U>` supplies keyed `Row` records from external sources through `SourceQuery`, declaring sortable/searchable/filterable capabilities and reporting mismatches through `source_problems`.
- Table-source sorts end with row keys; unsorted paginated sources sort by key to avoid missing or duplicated records.
- `Panel::saved_views` adds separately loaded Views menus unless disabled per table.
- Saved views store search, filters, sort, group, tab, page size and columns, with rename, overwrite, delete and default-view operations.
- Default views apply only without queries and write their state to the URL; every application revalidates the table whitelist.
- Saved views remain private unless `share_views` permits sharing; other users can apply/copy shared views, while unauthorized ownership access returns 404.
- `#[halogen::saved_view]` supplies storage at `POST {panel}/{resource}/saved-views` and `PATCH`/`DELETE {panel}/{resource}/saved-views/{id}`.
- Tests add `call_bulk_action_on_matching_except`, saved-view create/update/delete helpers, choice/change types and page view assertions.
- Relation managers run custom record actions and modal View actions; toolbars add detach, dissociate, delete and custom bulk actions.
- Relation-manager `add_with` configures header modals, slide-overs and widths; attach/associate pickers add preloading, search columns and option scopes.
- Attach actions support duplicates; manager badges load after rendering and `is_visible(owner)` controls access to their presentation.
- `RelationGroup` combines managers in tabs; `combine_with_form_tabs` includes form/infolist first, and lone managers appear as headed sections.
- `TestRelationManager` adds `view` and `call_bulk_action`; `call_action` accepts input.
- Resource `export` and `import` add toolbar buttons; `ExportColumn` supports values, joined relations, counts/sums/averages, computed/formatted states and labels/affixes/limits.
- Export cells prevent spreadsheet formulas unless `without_formula_injection_protection` disables protection.
- Export dialogs offer checkbox columns selected from table visibility by default, row counts and configured CSV/XLSX formats.
- CSV exports stream up to 50,000 rows within five minutes by default; larger, explicitly queued and XLSX exports use queue batches.
- Queued export files arrive through database notifications; `ExportBulkAction` applies the same dialog and limits to selections.
- Imports detect CSV separators and UTF-8/UTF-16/Windows-1252 encodings, or read the first Excel sheet through calamine.
- Imports return 422 at `max_bytes` and `max_rows`, defaulting to 20 MiB and 10,000 rows.
- Import caps also enforce 200 columns, 32 KiB cells and workbook expansion within ten times `max_bytes`.
- Imports add `header_offset`, `update_only` and column `cast`, `fallback`, `separator`, `ignore_blank_state`, `guess`, `sensitive` and `example` options.
- Import dialogs parse CSV headers consistently with the server, suggest mappings and link example CSV at `{resource}/import/example`.
- Export/import abilities use optional policies falling back to ViewAny/Create, checked at triggers, requests and every job.
- `exports_retention` defaults to one week for queued export/import files; expired downloads return a 410 error page.
- Export tests add `export_with`, `ExportChoice` for columns/format/keys and `export_rows_with`.
- `Dashboard` adds authorized widget pages with header actions, titles and sidebar entries; empty slugs select home and `dashboard::<D>` registers other paths.
- Dashboard typed filters validate queries before widgets run; `SHOULD_PERSIST_FILTERS` remembers state and `HAS_FILTERS_IN_MODAL` moves controls into a modal.
- `Panel::home_url` redirects panel roots instead of a home dashboard.
- Resource header/footer widgets can target Index/Edit/View; widget props defer independently and charts wait until visible.
- Widgets add access checks, eager loading, polling, caching, column spans, breakpoint visibility and placeholder heights.
- Stats add icons, typed list URLs, descriptions, sparklines, colors, money and previous-period comparisons; empty overviews support actionable empty states.
- Charts add line, bar, area, pie, doughnut, polar-area, radar, scatter and bubble plots.
- Charts add stacking, horizontal layout, axes, height, collapse, curves, empty states and typed filters.
- `Trend` buckets dates from minutes through years consistently across engines, with localized labels and Monday weeks unless `week_starts_on` changes them.
- `Partition` groups foreign keys in one query with labels; `TableWidget` retains resource policies/scopes and supports query, filtering, sorting, pagination and actions.
- `page_options` tests dashboard and schema-page select endpoints.
- `halogen-schema` defines versioned JSON (`v: 1`) and generated TypeScript types.
- `halogen-react` embeds the prebuilt `@halogenhq/react` bundle using shadcn UI SDK components, UI SDK 0.1.0-beta.24 and TanStack Table.
- The renderer includes persistent sidebar layouts, dark mode, toasts and page/control code splitting; applications serve it without Node.
- `halogen:install` scaffolds panel/access policy; `--saved-views` adds its model/migration and `--agents` adds a Filament translation skill with bundled-doc lookup.
- `make:halogen-resource --generate` derives resources from model structs; `HalogenServiceProvider::<React>` registers commands and selects the installer's renderer.

### Changed

- The renderer replaces Base UI, cmdk and tinykeys with shadcn's UI SDK base, using one component library.
- UI primitives use `render` composition without providers and browser-top-layer popups.
- UI SDK's Notifications toast region announces danger toasts assertively; CSP nonces come from `csp-nonce` without changing directives.
- The command palette uses UI SDK `Command` fuzzy matching on labels/keywords; registered shortcuts populate the help sheet and pause during dialogs.
- `TagsInput` becomes a multiple free-value `Combobox` with chips.
- Resource `input` declares derived typed extra inputs; fields bind them like columns, hooks receive them before the user and tests use `FormData::set`.
- Typed extra inputs replace `TextInput::virtual_field` and `FormData::set_virtual`.
- `Select::default_for` becomes field-wide `default_with`; `ImageColumn::size` becomes `image_height`, alongside width and combined size.
- Relation-manager record/toolbar actions use `Actions<Self>` and `BulkActions<Self>` instead of `RecordActions`; header actions retain `HeaderActions<Self>`.
- Action `key_bindings` use space-separated UI SDK syntax; boot rejects unsupported Alt comma/period/slash and Shift comma/period combinations.
- Panels choose `halogen_react::React`; missing renderers or schema-version mismatches fail boot, while React remains the only renderer with unchanged panel behavior.
- `HalogenServiceProvider::<React>::new` supplies the installer's renderer; assets move to `/vendor/halogen-react/` with JavaScript, CSS, fonts and Vite manifest.
- Core owns schema/component/element types, formatting and translation; its registry entry replaces `@halogenhq/react/registry`.
- The renderer retains UI primitives, layout, tables, forms and hooks; neither package re-exports the other.
- Import maps add core, its registry and `@inertiajs/core`, sharing the panel's Inertia router.
- Precision tokens, preset and fonts move to core; generated themes still import the renderer stylesheet.
- `AssetModule::new` and `embedded` take renderer types; `Panel::asset_module` accepts typed modules instead of strings.
- Boot rejects renderer-mismatched modules and embedded namespaces reserved as `halogen` or `halogen-{id}`.
- Component registration accepts dynamic loaders instead of lazy components; icon registration accepts Lucide icon nodes instead of components.
- `make:halogen-page --custom` replaces `--react`; generators use renderer templates and `halogen:stubs` publishes them.
- Custom pages add typed header `PageAction`s, authorized by page and action, at `POST {panel}/{slug}/actions/{action}`.
- `make:halogen-action --page` generates page actions; `call_page_action` tests them.
- Standard custom elements register through typed `CustomElements` asset modules and `registerHalogenElement`, retaining server component types across renderers.
- Component, custom-page and plugin generators add `--element`.
- `assert_plugin_conforms` names the renderer; `assert_renderer_conforms` verifies its contract and frontend conformance runs corpus/element cases through renderer mounts.
- Throttled login/password-reset requests return field-level 422 errors with wait times, preserving forms instead of 429 toasts.
- Failed reset-email queueing is reported internally while preserving the same response as an unknown address.
- Flash uses ordered `toasts` instead of `toast`; notification assertions match any item.
- Login props replace `canResetPassword` with `requestPasswordResetUrl`.

[0.1.0]: https://github.com/halogenhq/halogen/releases/tag/v0.1.0
