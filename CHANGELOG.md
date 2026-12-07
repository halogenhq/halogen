# Changelog

All notable changes to this project are documented in this file. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - Unreleased

The first public release.

### Added

- **Panels**
  - `Panel<U>`, a Laravel for Rust service provider that mounts an admin panel (`/admin` by default) with its own session, CSRF and Inertia stack.
  - Access is gated by a required `#[policy]` method: `Panel::new(AdminPolicy::view_panel)`.
  - Throttled login keyed on the user's `LOGIN_FIELD`, with remember-me and a return to the intended page.
  - `without_login()` sends guests to the app's own login page instead.
  - `login::<P>()` makes a `halogen::auth::Login` type the login page, whose `form` lays out the panel's `LoginFields` among fields and layouts of its own, with typed extra data and an `authenticate` hook that checks the request before the password. `password_reset_pages::<Q, R>()` does the same for the two password reset pages.
  - `login_route_slug`, `request_password_reset_route_slug` and `reset_password_route_slug` move the auth pages, and the boot check refuses an invalid slug or a resource or page that takes one.
  - The panel's password inputs reveal what was typed, which `without_revealable_passwords()` turns off.
  - A request flashes every toast it sends, shown together in order, so a write hook's toast sits beside the save's. `Notification::markdown_body` renders sanitized Markdown, `color` tints the toast, and `NotificationAction::run::<R, A>(&key)` gives a toast a button that runs a record action under its authorization and rate limit, with `close()` to close the toast.
  - `notifications_position(..)` places the toasts and `database_notifications_position(..)` the bell, and `@halogenhq/react` exports `toast()` and `openDatabaseNotifications()` for host components.
- **Resources**
  - `#[halogen::resource(model, policy)]` turns `form()` and `table()` builders into a full CRUD resource.
  - Slugs and labels are derived from the model.
  - Every read and write is checked against the policy.
  - Writes go through the model's typed setters, so model hooks and events run.
- **Forms**
  - `TextInput` (`email`, `password`, `tel`, `url`, prefix/suffix), `Textarea`, `Select` (static options, searchable, multiple for JSON list columns), `Toggle`, `DateTimePicker` (dates or date and time).
  - `Select::relationship`, with server-side option search authorized by the related resource.
  - `create_option_form()` and `edit_option_form()` open the related resource's form in a modal beside a relationship select, under that resource's policy and write path; the edit modal leaves out the fields the user may not see, and its uploads target the related record.
  - `Select::tree(key, title, parent)` chooses a record of a nested model, and with `ignore_record()` the server refuses, under row locks in the save's transaction, a parent that is the edited record or sits under it.
  - Fields bind to typed model columns through `halogen::columns!(Model)`, so a field on the wrong column type fails to compile.
  - Validation is declared on the builders: `required`, `required_on`, `unique`, `max_length`, `regex` and more. It produces server rules and client hints.
  - Text is trimmed before validation, a default that `Panel::form_defaults(FormDefaults::new().without_trim())` or a field's `without_trim()` turns off, and `strip_characters([..])` removes characters as well.
  - `Panel::form_defaults(FormDefaults::new()..)` sets the panel's form defaults, such as pickers `without_seconds()`, which a picker's `seconds()` overrides.
  - Every field takes `default_with(|user| ..)`, a default for the user who opens the create page.
  - `after_state_hydrated` and `mutate_dehydrated_state` change a field's value as the form fills and once it validates, typed by the column; `dehydrated_when_hidden()` keeps a hidden field's value.
  - `Derive::Uppercase`, `Derive::Trim` and `derive_from_template(columns, "{} | {}")` join the derivations.
  - `Form::disabled_when(..)` makes an edit form read-only over its stored record, and a resource's `form_locked(record, user)` does so with a reason, refusing a save with `409`.
  - A required field's label carries a mark that screen readers read as "required", following `required`, `required_on` and `required_when`; `without_required_mark()` leaves it out.
  - Every panel form is `noValidate`, so the server's errors show under each field instead of the browser's bubble, and each submit button shows a spinner and `aria-busy` while it waits, keeping its width.
  - `live_validation()`, or the panel's `FormDefaults::live_validation()`, validates a field on blur through Precognition's `Validate-Only`, which writes nothing.
  - `Text::markdown(..)` hints and helper text, sanitized on the server, with `hint_color` and `hint_icon_tooltip`; `inline_label()` on fields and layouts; and typed `after_label` and `below_content` slots, such as `Slot::character_count()`.
  - `RichEditor` gains tables, `H4` to `H6`, highlight, typed `text_colors`, lead paragraphs, small print, collapsible sections and grids, with dropdowns (`ToolbarButtonGroup`) and an overflow menu in a toolbar that stays in view unless `without_sticky_toolbar()`; `floating_toolbars` per node, `min_height`, `max_height`, `resizable_images` and `link_protocols`; and `plugin::<P>()`, whose `RichEditorPlugin` names the elements, nodes and marks that the sanitizers keep beside the TipTap extensions that `registerHalogenEditorExtensions` loads on the panel's shared `@tiptap/core`. The rich editor and the tags input write at 16 px below `md`.
  - Rules: `required_unless`, `required_with`, `required_without`, `required_if_accepted`, `starts_with`, `ends_with`, `doesnt_start_with`, `doesnt_end_with`, `not_regex`, `ascii`, `ulid`, `mac_address`, `ipv4`, `ipv6`, `different`, `exists_in(Model::col)` and `exists_in_where`, and a picker's `after_date` and `before_date` with `Date::Now` or `Date::Today`, read through Laravel for Rust's clock.
- **Tables**
  - Columns: `TextColumn`, `BadgeColumn`, `BooleanColumn`, `DateColumn`.
  - Filters: `TernaryFilter`, `SelectFilter`, with static or relationship options.
  - Filters lay out in a labelled grid whose columns `filters_form_columns` sets, above the table or in a dropdown headed "Filters" with its Reset, while the toolbar keeps its search, Filters and Columns on one row. A multiple select filter checks its options and counts them in its trigger, a filter of more than seven options searches them, a list of more than a hundred renders the rows in view, and a searchable filter opens in a sheet on a phone. `DateFilter` picks its range on one calendar with presets, and `DateFilter::time()` adds a time to each end. The list's `query` prop returns the sort, page size, search and filters that applied, and the pagination hides under an empty result and brings the table's top into view on a page turn.
  - Whitelisted search and sort, row selection, bulk delete with a policy check per record, a per-page selector, and cursor pagination.
  - A wide table scrolls sideways under its pinned checkboxes, title column and row actions, with edge shadows, and its header stays in view under the top bar. `record_actions_position(RecordActionsPosition::BeforeColumns)` or `BeforeCells` moves the row actions to the start. A selected row is tinted, and the header checkbox shows a minus while some rows are selected.
  - Column presentation: `TextColumn::markdown()` and `html()`, rendered and sanitized on the server; `words`, `size`, `weight` and `font_family`; `date_style`, `time_style`, `timezone` and the date, date-and-time, time and since tooltips; `bulleted`, `expandable_limited_list` and `separator`; `divide_by`, `locale` and `compact` numbers; `IconColumn::size`, `IconColumn::list` and `wrap`; `ImageColumn::square`, `image_width`, `image_height`, `image_size`, `ring`, `overlap` and `wrap`; and `ColorColumn`.
  - `description_using`, `tooltip_using`, `color_using` and `icon_using` closures, run on the server for each row and returning typed colors and icons.
- **Relation managers**
  - A manager's rows run the host's own actions, as `impl Action<PostsRelationManager> for Publish`, and `ViewAction` in a modal, and its toolbar runs `DetachBulkAction`, `DissociateBulkAction`, `DeleteBulkAction` and the host's bulk actions.
  - `add_with` sets a header action's modal, `slide_over()` and `modal_width`, and Attach's and Associate's picker: `preload()`, `search_columns`, `options_scope` and Attach's `allow_duplicates()`.
  - A manager's `badge(owner)`, which the page loads after it shows, and `is_visible(owner)`.
  - `RelationGroup` puts several managers in one tab, `combine_with_form_tabs()` puts the record's form or infolist in the first tab, and a record with one manager shows it as a section under its heading.
  - `TestRelationManager` gains `view` and `call_bulk_action`, and its `call_action` takes the action's input.
- **Schema:** `halogen-schema`, a versioned JSON contract (`v: 1`) with generated TypeScript types.
- **UI:** a prebuilt React renderer in the `halogen-react` crate, which embeds the bundle of `@halogenhq/react`, built on shadcn/ui's `ui-sdk` base over UI SDK (`@ui-sdk/react` and `@ui-sdk/core` 0.1.0-beta.24) and TanStack Table. It has a sidebar with persistent layouts, dark mode, toasts, and code splitting by page and by form control, so a page loads only the controls and layouts that its schema draws. The host app needs no Node.
- **Commands**
  - `halogen:install` scaffolds the panel and its access policy.
  - `halogen:install --agents` writes an agent skill that translates Filament into Halogen, with a script that finds the docs bundled in the installed crate.
  - `make:halogen-resource {model} --generate` writes a resource from the model struct.
  - Register them with `HalogenServiceProvider::<React>`, which names the renderer that `halogen:install` writes into the panel.

### Changed

- **The renderer moved from shadcn/ui's Base UI base to its `ui-sdk` base, on UI SDK (P58, D54).** The renderer has one component library, and Base UI, cmdk and tinykeys leave it.
  - The UI primitives that `@halogenhq/react` exports take UI SDK's API: composition with `render`, no providers, and popups that open in the browser's top layer.
  - Toasts render in UI SDK's toast region, named Notifications, and a danger toast is announced assertively.
  - UI SDK reads the nonce of the panel's Content Security Policy from the page's `csp-nonce` meta tag. The policy's directives are unchanged.
  - The command palette is UI SDK's `Command`, with fuzzy matching on labels and keywords.
  - Keyboard shortcuts run on UI SDK's shortcuts. The shortcut sheet lists them from its registry, and they pause while a dialog is open.
  - `TagsInput` is a multiple `Combobox` with chips and free values.
- **A form's inputs without a column are typed extra inputs.** A resource declares them with `input = PostInput` on a `#[derive(halogen::Input)]` struct, a field binds to one as to a column, such as `TextInput::new(StaffInput::password_confirmation)`, a write hook receives the struct typed before the user, and a test sets one with `FormData::set`. They replace `TextInput::virtual_field` and `FormData::set_virtual`.
- **`Select::default_for` is `default_with`,** which every field takes.
- **`ImageColumn::size` is `image_height`,** Filament's name, beside `image_width` and `image_size`.
- **A relation manager's actions take the lists that a resource's take.** Its `record_actions` is an `Actions<Self>` and its `toolbar_actions` a `BulkActions<Self>`, which replace `RecordActions`, and its `header_actions` stays a `HeaderActions<Self>`.
- **Key bindings are written in UI SDK's shortcut syntax.** An action's `key_bindings` serialize as one space-separated string, such as `p mod+shift+p`, and the panel's boot check refuses a binding that UI SDK can't match: Alt with `,`, `.` or `/`, and Shift with `,` or `.`.
- **The panel chooses its renderer, and the framework-free half of the frontend is `@halogenhq/core` (P63, D57).** React stays the only renderer, and the panel looks and behaves as it did; what a host writes changes as follows.
  - A panel names its renderer with `.renderer::<halogen_react::React>()`, from the `halogen-react` crate beside `halogen`. A panel without one, or with a renderer built for another schema version, fails to boot.
  - The commands' provider is `HalogenServiceProvider::<React>::new()`, and `halogen:install` writes the panel's renderer from it.
  - The bundle is served at `/vendor/halogen-react/` instead of `/vendor/halogen/`, as `app.js`, `app.css`, `fonts.css` and Vite's `manifest.json`.
  - Host code imports the schema types, the props its components receive, the custom elements' types, `formatDate`, `formatNumber` and the translator from `@halogenhq/core`, and the registry from `@halogenhq/core/registry` instead of `@halogenhq/react/registry`. `@halogenhq/react` keeps the UI primitives, the layout, the table, the form renderer and the hooks, such as `useTimeZone` and `useTranslator`, and neither package re-exports the other. The page's import map adds `@halogenhq/core`, `@halogenhq/core/registry` and `@inertiajs/core`, so a host module shares the panel's Inertia router.
  - Precision's tokens, preset and fonts are `@halogenhq/core/tokens.css`, `preset.css` and `fonts.css`, and a theme still imports the renderer's stylesheet, `@halogenhq/react/app.css`, which `make:halogen-theme` writes from the renderer.
  - An asset module is typed by what renders it: `AssetModule::new::<React>(url)` and `AssetModule::embedded::<React>(namespace, files, path)`, and `Panel::asset_module` takes one instead of a string. A host module of another renderer fails the boot, and an embedded module's namespace may not be `halogen` or `halogen-{id}`.
  - The registry takes loaders and icon nodes: `registerHalogenComponent(name, () => import('./map-picker'))` instead of a `lazy` component, and `registerHalogenIcon(name, iconNode)` with lucide's icon node instead of a component.
  - `make:halogen-page Name --custom` replaces `--react`, and the generators write the renderer's templates, which `halogen:stubs` copies beside Halogen's.
  - A custom page declares typed header actions with `CustomPage::header_actions`, with the `PageAction` types of a schema page, which run at `POST {panel}/{slug}/actions/{action}` under the page's `authorize` and their own. `make:halogen-action --page` writes one, and `call_page_action` tests it.
  - A component may be a standard custom element, which every renderer hosts: an `AssetModule::new::<CustomElements>(url)` or `embedded::<CustomElements>(..)` module registers it with `registerHalogenElement(name, tag, load)`, and its Rust type stays the same. `make:halogen-component --element`, `make:halogen-page --custom --element` and `make:halogen-plugin --element` write one.
  - `halogen::testing::assert_plugin_conforms::<User, P, R>()` names the renderer that boots the plugin, as `assert_plugin_conforms::<User, Redirects, React>()`. `assert_renderer_conforms::<R>()` checks a renderer against the contract, and `@halogenhq/conformance` runs the schema corpus and the custom elements' cases through a renderer's mount.
- **A throttled login, password reset link request or reset is invalid input on the login field,** a `422` whose message names the seconds to wait, so the page keeps its form, instead of a `429` with a toast. A reset email that fails to queue is reported, and the reply stays the one that an unknown address gets.
- **The page's flash holds `toasts`, a list, instead of `toast`.** `assert_notified` and `assert_notification` match any of the page's toasts, and the login page's props give `requestPasswordResetUrl` instead of `canResetPassword`.

[0.1.0]: https://github.com/halogenhq/halogen/releases/tag/v0.1.0
