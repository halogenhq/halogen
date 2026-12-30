# Halogen for Laravel Rust

The docs of this version.

## Prologue

- [Release Notes](prologue/release-notes.md): See what each release of Halogen added, and where to read about it.
- [Support Policy](prologue/support-policy.md): Find out which releases receive fixes, which Laravel versions and browsers a panel supports, how accessible it is and what your plugins and themes may rely on.
- [Project Status](prologue/project-status.md): Find out who maintains Halogen, how changes are checked, what the security reviews found and what to expect before 1.0.
- [Contributing](prologue/contributing.md): Report a bug, suggest a feature or change Halogen's code, and run the checks before you open a pull request.

## Upgrade Guide

- [Upgrade Guide](prologue/upgrade/index.md): Choose the guides you need, prepare your application and check each step before your users return.
- [Upgrade to 0.9](prologue/upgrade/0-9.md): Move a panel from Halogen 0.8 to 0.9, with the code before and after each change.
- [Upgrade to 0.8](prologue/upgrade/0-8.md): Move a panel from Halogen 0.7 to 0.8, with the code before and after each change.
- [Upgrade to 0.7](prologue/upgrade/0-7.md): Move a panel from Halogen 0.6 to 0.7, with the code before and after each change.
- [Upgrade to 0.6](prologue/upgrade/0-6.md): Move a panel from Halogen 0.5 to 0.6, with the code before and after each change.
- [Upgrade to 0.5](prologue/upgrade/0-5.md): Move a panel from Halogen 0.4 to 0.5, with the database changes, the renamed code and what to test.
- [Upgrade to 0.4](prologue/upgrade/0-4.md): Move a panel from Halogen 0.3 to 0.4, with the database changes, the renamed code and what to test.

## Getting Started

- [Getting Started](getting-started/index.md): See what a Halogen panel looks like, choose where to start and run the example store.
- [Installation](getting-started/installation.md): Add Halogen to your application, create a user and sign in to your panel.
- [Quickstart](getting-started/quickstart.md): Add a product list and form to your panel, from the database table to a passing test.
- [How It Works](getting-started/how-it-works.md): Follow a page from its address to the browser, and a save from the form to the database.
- [Coming From Filament](getting-started/coming-from-filament.md): Compare a Filament resource with its Halogen version, and see what works differently.
- [Beside a Laravel PHP Application](getting-started/beside-laravel-php.md): Run a panel on the database of your Laravel PHP application, and find the names you know from Nova.
- [AI Coding Agents](getting-started/ai-coding-agents.md): Give your coding agent the docs of your version and a way to inspect your panel.

## Tutorial

- [Building the Catalog](tutorial/catalog.md): Set up a store's admin panel and give it products, categories and two roles.
- [Customers and Orders](tutorial/customers-and-orders.md): Give the team a list of orders to work through and a page for each order.
- [Actions and the Dashboard](tutorial/actions-and-dashboard.md): Add a button that ships orders and a dashboard with the sales.
- [Testing and Shipping](tutorial/testing-and-shipping.md): Test the store as each role, check its database and put it on a server.

## Panels

- [Panels](panels/index.md): Create a panel, choose who may open it, and add pages, middleware and routes to it.
- [Navigation](panels/navigation.md): Arrange the sidebar in groups and clusters, add your own links and counts, and customize the user menu.
- [Custom Pages](panels/custom-pages.md): Build a settings page from fields, tables and widgets, or draw a page of your own.
- [Appearance](panels/appearance.md): Set the logo, colors, fonts and icons of a panel and the logo of its emails, choose light or dark, and size the sidebar and the content.
- [Notifications](panels/notifications.md): Show a message after an action, keep messages for a user and reach the tabs they have open.
- [Command Palette](panels/command-palette.md): Let your team search records, open pages and run actions from the keyboard.
- [Languages & Time Zones](panels/languages.md): Translate the panel, let users choose their language, and show dates and numbers the way they expect.
- [Realtime](panels/realtime.md): Keep lists, forms and dashboards up to date while several people work in the panel.
- [Collaboration](panels/collaboration.md): Let your team write a text together, discuss a record or a page, and ask the assistant there.

## Resources

- [Resources](resources/index.md): Give your team a table and a form for managing the records of a model.
- [Listing Records](resources/listing-records.md): Help your team find records, work from the list and use the same actions and filters on several resources.
- [Creating Records](resources/creating-records.md): Choose the fields, buttons, confirmation and destination for someone adding a record.
- [Editing Records](resources/editing-records.md): Change the Edit page, save a section on its own and handle two people editing the same record.
- [Drafts & Publishing](resources/drafts-and-publishing.md): Keep a record as a draft and publish it with a button that sets its status.
- [Viewing Records](resources/viewing-records.md): Show a record read-only, give readers their own permission and move through a filtered list.
- [Deleting Records](resources/deleting-records.md): Move records to the trash, find deleted records and decide who may restore or permanently delete them.
- [Managing Relationships](resources/managing-relationships.md): List, create, attach and associate related records on the pages of the record that owns them.
- [Nested Resources](resources/nested-resources.md): Give related records their own list, create and edit pages under the record that owns them.
- [File Library](resources/file-library.md): Keep pictures and files in folders, and let many records use the same one.
- [Record Pages](resources/record-pages.md): Give a record its own pages for one task or for a table of related records, and link them in its sub-navigation.
- [Labels & URLs](resources/labels-and-urls.md): Name a resource and its records, arrange the sidebar and link to the right page, panel or action.
- [Model Keys and Connections](resources/models.md): Use a UUID, a ULID or text as a primary key, list a database view, read a second database, and see what a composite primary key needs.
- [Enums](resources/enums.md): Give each value of an enum a label, a color, an icon and a description, and show them across the panel.
- [Global Search](resources/global-search.md): Let your team find a record from any page by typing part of its name in the command palette.
- [Lifecycle Hooks](resources/lifecycle-hooks.md): Change form values, stop a write or replace the way a resource creates, saves and deletes records.
- [Importing](resources/importing.md): Let your team add and update records from a CSV file or an Excel workbook, with the same rules as the form.
- [Exporting](resources/exporting.md): Let your team download the records of a list as a CSV file, an Excel workbook or a format of your own.
- [Lenses](resources/lenses.md): Give your team a second list of the same records, with its own URL, columns and query.
- [Activity Log](resources/activity-log.md): Keep a history of who changed each record, show it on the record's page and restore earlier values.
- [Custom Data Sources](resources/custom-data-sources.md): Build a resource over files, an API or any other data that isn't a model in your application.

## Forms

- [Forms](forms/index.md): Build a resource form and follow a field from the moment the form opens until the record is saved.
- [Fields](forms/fields.md): Label a field, help your team fill it in and decide when the form accepts its value.
- [Validation](forms/validation.md): Check what your team enters, from simple text rules to checks against the database.
- [Conditional Fields](forms/conditional-fields.md): Show, require or change a field as your team fills in another one.
- [Layout](forms/layout.md): Arrange fields in columns, put a sidebar beside them and add notes between them.
- [Sections, Tabs & Wizards](forms/sections.md): Group fields under a heading, split them into tabs or ask for them step by step.
- [Form Actions](forms/form-actions.md): Put a button beside a field or between fields to copy a value, fill an input or look up a record.
- [Drafts & Autosave](forms/drafts-and-autosave.md): Keep unsaved changes, warn before leaving a form and save it automatically.
- [Translatable Fields](forms/translatable-fields.md): Write a field in several languages, require some of them and find what isn't translated yet.
- [Text Input](forms/text-input.md): Collect one line of text, check a password or let your team enter a price or quantity.
- [Textarea](forms/textarea.md): Let your team write several lines of text and choose how much room the field takes.
- [Select](forms/select.md): Let your team choose one or more options from a list.
- [Relationship Select](forms/relationship-select.md): Let your team choose related records, create one without leaving the form or pick one from a tree.
- [Checkbox](forms/checkbox.md): Let your team answer yes or no with a checkbox, or confirm a statement.
- [Toggle](forms/toggle.md): Let your team turn a setting on or off with a switch.
- [Checkbox List](forms/checkbox-list.md): Let your team check several options from a list that is always in view.
- [Radio](forms/radio.md): Let your team choose one option from a short list that is always in view.
- [Toggle Buttons](forms/toggle-buttons.md): Show each option as a button that your team can press, with its own color and icon.
- [Date & Time Picker](forms/date-time-picker.md): Let your team pick a date, a time of day or both.
- [Date Range Picker](forms/date-range-picker.md): Let your team choose a start and an end from one calendar.
- [File Upload](forms/file-upload.md): Let your team upload files and images, and choose where to keep them.
- [Rich Editor](forms/rich-editor.md): Let your team format text with headings, lists, links and images, and render it on your site.
- [Markdown Editor](forms/markdown-editor.md): Let your team write Markdown with a toolbar and a preview.
- [Code Editor](forms/code-editor.md): Let your team edit code or JSON with line numbers.
- [Repeater](forms/repeater.md): Let your team edit a list of items, each with the same fields, from a JSON column or related records.
- [Builder](forms/builder.md): Let your team build content from blocks, where each kind of block has its own fields.
- [Tags Input](forms/tags-input.md): Let your team type a list of short words, such as labels or keywords.
- [Key-Value](forms/key-value.md): Let your team edit a list of names and their values.
- [Slider](forms/slider.md): Let your team set a number, or a low and a high number, by dragging.
- [Color Picker](forms/color-picker.md): Let your team pick a color or type its code.
- [Icon Picker](forms/icon-picker.md): Let your team search for an icon and save its name.
- [Phone Input](forms/phone-input.md): Let your team enter a phone number of any country, and save it in one format.
- [One-Time Code](forms/one-time-code-input.md): Ask for a code one digit at a time and submit the form when the last box fills.
- [Hidden](forms/hidden.md): Carry a value through a form without showing a control, or let the server set it when creating the record.

## Tables

- [Tables](tables/index.md): Build a table your team can search, sort and filter on a resource's list page.
- [Columns](tables/columns.md): Choose column headings, control who sees each value and arrange rows on narrow screens.
- [Searching](tables/searching.md): Choose what the search box looks through and keep it fast on large tables.
- [Sorting & Pagination](tables/sorting-and-pagination.md): Choose the order of your records and how many appear on each page.
- [Filters](tables/filters.md): Narrow a table by a choice, a date, a yes or no question or a condition you write.
- [Query Builder](tables/query-builder.md): Let your team build a filter from rules they choose and combine.
- [Grouping](tables/grouping.md): Put records with the same value, day or related record together under a heading.
- [Summaries](tables/summaries.md): Show totals, averages, counts and ranges below the columns of a table.
- [Layout](tables/layout.md): Style a table's rows, choose what a click does, show records as cards and word an empty list.
- [Board](tables/board.md): Show records as cards in columns, and let your team move them from one to another.
- [Calendar](tables/calendar.md): Show records by month, week or day, and let your team move them to another time.
- [Reordering](tables/reordering.md): Let your team put records in order and save each one's position in a column.
- [Tree](tables/tree.md): Show each record under its parent, and let your team put records in order and move them from one parent to another.
- [Tabs & Saved Views](tables/tabs-and-saved-views.md): Give a queue its own tab and let people save the way they like to see a list.
- [Custom Data](tables/custom-data.md): Show rows from another service in a table, or let the browser search and sort a short list.
- [Text Column](tables/text-column.md): Show text, badges, prices, dates and lists, with a description or an action for each row.
- [Icon Column](tables/icon-column.md): Show a status, a yes or no answer or a list of values as icons.
- [Image Column](tables/image-column.md): Show photos from URLs, a storage disk or another service, crop, stack and describe them, and open them over the list.
- [Color Column](tables/color-column.md): Show a swatch beside each color and let your team copy the values.
- [Progress Column](tables/progress-column.md): Compare a number with a target and change the bar's color as it fills.
- [Sparkline Column](tables/sparkline-column.md): Draw how a record's numbers change over time as a small line in its row.
- [Relationship Columns](tables/relationship-columns.md): Show values from related records, count or total them, and add values you compute yourself.
- [Editable Columns](tables/editable-columns.md): Let your team change a value in the list with a toggle, checkbox, select or text input.

## Infolists

- [Infolists](infolists/index.md): Choose what your team reads on a record's View page, in a confirmation or beside the fields of a form.
- [Entries](infolists/entries.md): Label an entry, link it, decide who sees it and arrange it beside the others.
- [Text Entry](infolists/text-entry.md): Show a record's text, dates, amounts and lists, or a value from related records and other services.
- [Icon Entry](infolists/icon-entry.md): Show a status or a yes or no answer as an icon beside its meaning.
- [Image Entry](infolists/image-entry.md): Show a record's photos from a disk, a URL or a plugin's table, size, crop and stack them, and open them over the page.
- [File Entry](infolists/file-entry.md): List a record's files with their name, type and size, and open them without leaving the page.
- [Color & Progress Entries](infolists/color-and-progress-entries.md): Show a swatch beside each color, or a bar that fills as a number nears its target.
- [Sparkline Entry](infolists/sparkline-entry.md): Draw how a record's numbers change over time as a small line on its page.
- [Code & Key-Value Entries](infolists/code-and-key-value-entries.md): Show JSON with its syntax highlighted, or a product's specifications as a table of two columns.
- [Repeatable Entry](infolists/repeatable-entry.md): Show each related record or stored item with entries of its own, one below another, side by side or in a table.

## Actions

- [Actions](actions/index.md): Write an action, choose where its button goes, customize how it looks and decide who may run it.
- [Built-in Actions](actions/built-in-actions.md): Use Halogen's own actions to view, edit, copy, delete, restore, import and export records.
- [Modals](actions/modals.md): Ask your team to confirm an action, fill in a few fields or enter a password before it runs.
- [Results & Undo](actions/results-and-undo.md): Tell your team what an action did, send them somewhere, give them a file or let them take it back.
- [Bulk Actions](actions/bulk-actions.md): Run an action on every record your team selects, and report which ones stayed behind.
- [Queued Actions](actions/queued-actions.md): Run a long action in the background, show its progress and limit how often it may run.

## Dashboards & Widgets

- [Dashboards & Widgets](widgets/index.md): Show figures, charts and tables on your panel's pages, and choose who sees them and when they refresh.
- [Dashboards](widgets/dashboards.md): Arrange widgets on your panel's home page and on pages of their own, with shared filters and actions.
- [Stats](widgets/stats.md): Show single figures side by side, with a comparison, a small line, a goal or a link to the records.
- [Charts](widgets/charts.md): Draw lines, bars, shares and points, from your own numbers or straight from your records.

## Users

- [Users](users/index.md): Decide who may open your panel, and choose the login, account and store features your team needs.
- [Login](users/login.md): Change the login form, log out idle users, limit failed logins, or send guests to a login page of your own.
- [Registration](users/registration.md): Let colleagues create their own account, choose who may, and ask them to verify their email address.
- [Password Reset](users/password-reset.md): Email a link to someone who forgot their password, and change the two pages that lead to a new one.
- [Inviting Colleagues](users/inviting-colleagues.md): Create an account for a colleague and email them an invitation, so that they choose their own password.
- [Profile](users/profile.md): Let users edit their own details, change their password or email address, log out other devices, and delete their account.
- [Social Login](users/social-login.md): Add GitHub, Google, Microsoft or another provider to your login page, and decide which user each account belongs to.
- [Company Login](users/company-login.md): Set up single sign-on (SSO) with the accounts of your company, and give each person the role of their group.
- [Multi-Factor Authentication](users/multi-factor-authentication.md): Ask your team for a second step at login, with an authenticator app, a code by email, a passkey or a provider of your own.
- [Authorization](users/authorization.md): Decide what each user may do, which records they may reach, and which fields they may see or change.
- [Policies](users/policies.md): See every question that a policy may answer, and what Halogen does when you leave one out.
- [Impersonation](users/impersonation.md): Let an admin open the panel as a colleague, and return to their own account when they are done.
- [Tenancy](users/tenancy.md): Keep the records of each store, team or company apart in one panel, and let users switch between them.
- [Tenant Domains & Billing](users/tenant-domains-and-billing.md): Let users open and edit their stores, give each store its own domain, and ask it to subscribe.

## AI & API

- [AI & API](ai-and-api/index.md): Let your team ask an assistant about their records, and let AI apps and scripts work with the same data.
- [Choosing What AI Can Do](ai-and-api/resource-access.md): Choose which records, fields and actions the assistant and AI apps can use.
- [Assistant](ai-and-api/assistant.md): Add a side panel where your team asks about records in their own words and approves each change before it runs.
- [Assistant Screens](ai-and-api/assistant-screens.md): Let the assistant answer with a screen of tables, figures and charts that users save, pin and share.
- [MCP Server](ai-and-api/mcp-server.md): Let AI apps such as Claude read your records and run your actions, as the user who connects them.
- [HTTP API](ai-and-api/http-api.md): Let scripts read and change your records over HTTP, with the rules your panel already has.
- [Access Tokens](ai-and-api/access-tokens.md): Let users create tokens for their scripts and AI apps, limit what each token may do, and revoke them.
- [OAuth](ai-and-api/oauth.md): Let users connect an AI app or another client to your panel by logging in and choosing what it may do.

## Customization

- [Customization](customization/index.md): Choose how to change the look of a panel, add your own content to its pages or draw a part of it yourself.
- [Themes](customization/themes.md): Restyle a panel with a CSS file of your own, install a theme that someone shared, or write one that any panel can use.
- [Design Tokens & CSS](customization/design-tokens.md): Find the CSS variable that sets a color, a corner or a space, and the attribute that selects each part of the panel.
- [Render Hooks](customization/render-hooks.md): Add your own content to a page that Halogen draws, and choose who sees it, on which pages and with what data.
- [Custom Components](customization/custom-components.md): Draw your own field, column, entry, filter or layout, and let Halogen validate and save its value.
- [Panel Controls](customization/panel-controls.md): Build your components from the buttons, sections, forms and hooks that the panel itself uses.
- [Custom Elements](customization/custom-elements.md): Write a component that works in every panel, in plain JavaScript or with a small library such as Lit.

## Plugins

- [Installing Plugins](plugins/index.md): Add a plugin to your panel, change its settings and find out what is wrong when the application doesn't start.
- [Building a Plugin](plugins/build-a-plugin.md): Put pages, buttons, widgets and settings in one plugin, and let each panel decide where they appear.
- [Publishing a Plugin](plugins/publish-a-plugin.md): Turn a plugin into a package that works in other applications, test it, release it and add it to the plugin directory.

## Testing

- [Testing](testing/index.md): Set up a test database, open a page as each role and check your whole panel with a few lines.
- [Testing Resources](testing/resources.md): Test the lists, forms, permissions, exports, pages and widgets of your panel as each role.
- [Testing Actions & Accounts](testing/actions-and-accounts.md): Test what your actions change, the events they send, how users log in and what each store may see.
- [Testing Plugins & APIs](testing/plugins-and-apis.md): Test a plugin, the MCP server and the HTTP API, and script what the assistant's model answers.

## Production

- [Deployment](production/deployment.md): Build your application, set it up for production and check a release before your team uses it.
- [Queues & Files](production/queues-and-files.md): Run the queue and the scheduler, and choose where uploads, exports and imports keep their files.
- [Performance](production/performance.md): Find what makes a page slow, keep large tables fast and show the first page sooner.
- [Security](production/security.md): Learn what the panel protects for you, what you decide yourself and how to set the content security policy.
- [Personal Data](production/personal-data.md): See what the panel stores about people, choose how long it stays, and find or remove one person.
- [Health Checks](production/health-checks.md): Check your panels against the database, tell a load balancer when a server is ready and see what happens in production.

## Reference

- [Commands](reference/commands.md): Look up every Halogen command, the files it writes and the options it takes.
- [Configuration](reference/configuration.md): Look up the environment variables a panel reads, and the features you may turn on or leave out.
- [Panel Methods](reference/panel-methods.md): Look up every method of the panel and the page that explains it.
- [Resource Methods](reference/resource-methods.md): Look up every option of a resource and the page that explains it.
- [Method Names](reference/method-names.md): Learn how Halogen names its methods, so that you can guess the one you need.
- [Databases](reference/databases.md): Look up how the panel searches, sorts and saves on PostgreSQL, MySQL, MariaDB and SQLite.
- [Events](reference/events.md): Look up each event a panel dispatches, what it holds and when your listener runs.
- [Error Messages](reference/error-messages.md): Find what a message means when your application doesn't compile or your panel doesn't start.
- [Filament Map](reference/filament-map.md): Look up a name you know from Filament and find the Halogen name for it.
- [Glossary](reference/glossary.md): Look up a word that these docs use and find out what it means.

## Building a Renderer

- [Building a Renderer](shared/index.md): Learn what a renderer does, how the server describes a panel to it, and how to build one of your own.
- [Schema](shared/schema.md): Read the data that describes a resource, name things as the server does, and evaluate the conditions of a field.
- [Page Props](shared/page-props.md): Find the pages that a renderer draws, the props of each one, and when those props arrive.
- [Records & Queries](shared/records-and-queries.md): Read the rows of a list, turn its pages, and read or write the search, filters and order in its URL.
- [Routes](shared/routes.md): Find the endpoints of a panel, what each one answers, how it reports an error and how often you may call it.
- [Broadcasts](shared/broadcasts.md): Listen to the changes that others make, reload what they affect, and edit a text together.
- [Catalog & Icons](shared/catalog-and-icons.md): Load the translated messages of a panel, fill in their placeholders, and draw the icons that the server names.
- [Renderer Contract](shared/renderer-contract.md): Build the files that a panel expects from a renderer, and draw its pages so that everyone can use them.
- [Element Contract](shared/element-contract.md): Host a custom element with its properties and events, and load the modules that applications and plugins add.
- [JavaScript Packages](shared/javascript-packages.md): Use the types and functions of Halogen's npm packages, for requests, records, numbers, dates and the registry.
- [Assistant Protocol](shared/assistant-protocol.md): Send a message to the assistant, read its answer as it arrives, and let the user approve what it wants to change.
