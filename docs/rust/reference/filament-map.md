---
title: Filament to Halogen
description: Look up Filament 6 commands, page hooks and builders alongside the Rust declarations that serve the same purpose in Halogen.
type: reference
related:
  - getting-started/coming-from-filament
  - reference/server-api
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
roadmap: [P65]
---

Start with the Filament 6 class or method you use. The right column shows where to put the corresponding declaration in Rust. For a walkthrough, see [Coming from Filament](../getting-started/coming-from-filament.md).

## The rules of the translation

In Shop, the product name, the customer on an order and the action that ships it each have a Rust type. Use those types wherever Filament takes a string identifying a field, relationship or action.

| Filament 6                               | Halogen for Rust                                                                                        |
| ---------------------------------------- | ------------------------------------------------------------------------------------------------------- |
| `TextInput::make('name')`                | `TextInput::new(Product::name)` binds the field to a model column.                                      |
| `->maxLength(255)`                       | `.max_length(255)` uses the snake case spelling.                                                        |
| `->label('SKU')`                         | `.label("SKU")` accepts text. A catalog key such as `ShopText::Stock` supplies translated text.         |
| `->components([...])`, `->schema([...])` | Pass a tuple to `.components(..)` or `.schema(..)`. Keep the comma in `(item,)` for one component.      |
| `'customer.name'`                        | `TextColumn::relationship(Order::customer, Customer::name)` names the relation and the related column.  |
| `Action::make('ship')`                   | Shop's `MarkAsShipped` implements `Action<OrderResource>`. Tests use the same type.                     |
| `fn (Get $get) => $get('featured')`      | `field(Product::featured).is_true()` runs in the browser and on the server.                             |
| `getCreateAuthorizationResponse()`       | Implement `create` on the resource's policy. Rust checks that the policy supplies the required methods. |
| A Heroicon name                          | Use an icon constant such as `Icon::ShoppingCart`.                                                      |

Choose a setter by its argument. A fixed value takes the plain method name. Use `_on` for an operation, `_when` for an expression, `_with` for a server closure, `_for` for an ability and `_from` for a container size. Laravel validation rules keep their own names.

## Commands

Run the commands on the left with `php artisan` and those on the right with `laravel`. See [Console commands](commands.md) for arguments and generated files.

| Filament 6                                                                               | Halogen for Rust                                                                                                                            |
| ---------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| `filament:install --panels`                                                              | `halogen:install` generates the panel and the user command.                                                                                 |
| `make:filament-user`                                                                     | `make:halogen-user`                                                                                                                         |
| `make:filament-panel`                                                                    | `make:halogen-panel Warehouse`                                                                                                              |
| `make:filament-resource Product --generate`                                              | `make:halogen-resource Product --generate`                                                                                                  |
| `make:filament-resource Category --simple`                                               | `make:halogen-resource Category --simple`                                                                                                   |
| `make:filament-relation-manager CustomerResource orders number`                          | `make:halogen-relation-manager Customer orders`                                                                                             |
| `make:filament-page`                                                                     | `make:halogen-page` with `--form`, `--read-only`, `--custom`, `--profile`, `--registration`, `--tenant-registration` or `--tenant-profile`  |
| `make:filament-widget`                                                                   | `make:halogen-widget` with `--stats`, `--chart` or `--table --resource OrderResource`                                                       |
| `make:filament-cluster`                                                                  | `make:halogen-cluster Catalog`                                                                                                              |
| `make:filament-importer`, `make:filament-exporter`                                       | `make:halogen-importer`, `make:halogen-exporter`                                                                                            |
| `make:filament-form-field`, `make:filament-table-column`, `make:filament-infolist-entry` | `make:halogen-component` for a field. Add `--column` or `--entry` for the other kinds.                                                      |
| `make:filament-theme`                                                                    | `make:halogen-theme` for the application or `make:halogen-theme Soft --crate` for a reusable theme                                          |
| A plugin skeleton                                                                        | `make:halogen-plugin Reviews --crate`                                                                                                       |
| An icon package                                                                          | `make:halogen-icon-set Phosphor` generates an [icon set crate](../../panels/branding.md#icon-sets).                                           |
| Publish generator templates                                                              | `halogen:stubs`                                                                                                                             |
| `filament:check-translations`                                                            | The boot check validates application catalogs for every panel locale. Interface overrides reject unknown keys and can fall back to English. |
| `filament:optimize`, `filament:cache-components`, `filament:assets`                      | The binary embeds the renderer bundle. Build your application's themes and asset modules for deployment.                                    |
| `filament:upgrade`                                                                       | Update compatible releases with `cargo update -p halogen -p halogen-react`.                                                                 |

## Panels

Return a `Panel<User>` from `admin::panel()` and register it with the application's providers. [Panel configuration](../../panels/configuration.md) lists the defaults.

| Filament 6                                                           | Panel registration                                                                                                                                              |
| -------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `AdminPanelProvider extends PanelProvider`                           | `providers.add(admin::panel())`                                                                                                                                 |
| `canAccessPanel()`                                                   | `Panel::new(AdminPolicy::view_panel)`                                                                                                                           |
| `->path('admin')`, `->domain(..)`                                    | `.path("/admin")` is the default. Add `.domain("shop.example.com")` to limit the host.                                                                          |
| A second provider with `->id('warehouse')`                           | Implement `PanelId` for `Warehouse` and call `.id::<Warehouse>().path("/warehouse")` immediately after construction. The type becomes `Panel<User, Warehouse>`. |
| `Filament::getCurrentPanel()->getId()`                               | Test the current panel with `halogen::is_panel::<Warehouse>()`.                                                                                                 |
| `->spa()`                                                            | Browser pages share one Inertia application.                                                                                                                    |
| `->login()`                                                          | Login is enabled. Use `.login::<P>()` for your page or `.without_login()` for the host login.                                                                   |
| `->registration()`, `->passwordReset()`                              | `.registration::<P>()`, `.password_reset()`                                                                                                                     |
| `->emailVerification()`, `->profile()`                               | `.email_verification()`, `.profile::<P>()`                                                                                                                      |
| `->multiFactorAuthentication(..)`                                    | Pass `MultiFactorAuthentication::new()` with `.app(..)`, `.email(..)` or `.passkeys(..)` to `.multi_factor_authentication(..)`.                                 |
| `MultiFactorAuthenticationProvider::getManagementSchemaComponents()` | Register a `MultiFactorAuthenticationProvider<User>` with `.provider(..)`. Its `actions` method supplies setup and removal actions.                             |
| `->resources([...])`, `->pages([...])`                               | Register each type with `.resource::<OrderResource>()` or `.page::<P>()`.                                                                                       |
| `->plugin(..)`                                                       | `.plugin::<P>()` uses defaults. `.plugin_with(plugin)` takes a configured value.                                                                                |
| Plugin marketplace                                                   | Check the [plugin directory](../../extending/publish-a-plugin.md#list-it-in-the-plugin-directory) for compatible releases and install the crate with `cargo add`.             |

| Filament 6                                                    | Appearance and navigation                                                                                                          |
| ------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| `->colors(['primary' => Color::Indigo])`                      | `.colors(Colors::new().primary("#3654d5"))`                                                                                        |
| `->darkMode(false)`, `->defaultThemeMode(ThemeMode::Dark)`    | `.without_dark_mode()` or `.default_theme_mode(ThemeMode::Dark)`                                                                   |
| `->brandName(..)`, `->brandLogo(..)`, `->brandLogoHeight(..)` | `.brand_name(..)`, `.brand_logo(..)`, `.brand_logo_height(..)`                                                                     |
| `->darkModeBrandLogo(..)`, `->favicon(..)`                    | `.dark_mode_brand_logo(..)`, `.favicon(..)`                                                                                        |
| `->font('Inter')`                                             | `.font(Font::new("Inter").url(..))`                                                                                                |
| `->viteTheme(..)`, a theme package                            | `.theme("/build/halogen/theme.css")` selects the stylesheet. `.theme_preset::<T>()` layers presets after it in registration order. |
| `->navigationGroups([...])`                                   | `.navigation_groups([NavigationGroup::new(Department::Sales).icon(Icon::ShoppingCart)])`                                           |
| `NavigationItem::make(..)->url(..)`                           | `.navigation_item(NavigationItem::new("Storefront").url(..))`                                                                      |
| `->parentItem(..)`, `->activeIcon(..)`                        | `.parent_item::<ProductResource>()`, `.active_icon(Icon::ShoppingBag)` on a navigation item                                        |
| `->navigation(fn ..)`                                         | `.navigation_with(..)` receives the navigation builder and user.                                                                   |
| `->topNavigation()`, `->topbar(false)`                        | `.top_navigation()`, `.without_topbar()`                                                                                           |
| `->navigation(false)`, `->breadcrumbs(false)`                 | `.without_navigation()`, `.without_breadcrumbs()`                                                                                  |
| `->userMenuItems([...])`                                      | `.user_menu_items([..])` takes links and typed actions.                                                                            |
| `->sidebarCollapsibleOnDesktop()`, `->sidebarWidth(..)`       | `.sidebar(Sidebar::new().width("18rem"))` keeps the default collapse to icons.                                                     |
| `->maxContentWidth(..)`                                       | `.max_content_width(Width::Full)` on the panel or `max_content_width` on a resource or page attribute                              |
| `FilamentIcon::register(..)`                                  | `.icons([(IconAlias::TablesSearchField, Icon::TextSearch)])`                                                                       |
| A Blade Icons package                                         | Register a crate's drawings with `.icon_set::<S>()`. The panel's explicit aliases win.                                             |

| Filament 6                                               | Behavior and extensions                                                                                            |
| -------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| `->unsavedChangesAlerts()`, `->databaseTransactions()`   | `.unsaved_changes_alerts()`, `.database_transactions()`                                                            |
| `->databaseNotifications()`                              | `.database_notifications::<DatabaseNotification>()` with the model from `halogen:install --notifications`          |
| `->globalSearch(false)`, `->globalSearchKeyBindings(..)` | `.without_global_search()`, `.global_search_key_bindings([KeyBinding::primary(Key::K)])`                           |
| `->globalSearch(HandbookProvider::class)`                | `.global_search_provider(provider)` adds the results of a `GlobalSearchProvider<User>` alongside resource results. |
| `->renderHook(PanelsRenderHook::SIDEBAR_NAV_END, ..)`    | `.render_hook::<C>(RenderHook::SidebarNavEnd, props)`                                                              |
| `FilamentAsset::register([Js::make(..)])`                | `.asset_module(AssetModule::new(React, "/build/halogen-extensions/extensions.js"))`                                |
| `->broadcasting()`                                       | `.broadcasting()` for live updates through Reverb                                                                  |
| `FilamentTimezone::set(..)`                              | `.timezone("Asia/Ho_Chi_Minh")` or `.timezone_with(..)` for each user                                              |

## Tenancy

Choose the tenant model on the panel. Declare [ownership](../../users-and-access/tenancy.md#ownership) separately on each model resource.

| Filament 6                                                            | Halogen for Rust                                                                                            |
| --------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| `->tenant(Team::class, slugAttribute: 'slug')`                        | `.tenant::<Store>().tenant_slug_attribute(Store::slug)`                                                     |
| `HasTenants`, `getTenants()`, `canAccessTenant()`, `HasDefaultTenant` | Implement `tenants`, `can_access_tenant` and optionally `default_tenant` on `HasTenants<Store>` for `User`. |
| `HasName`, `HasAvatar`                                                | Implement `name` and `avatar_url` on `Tenant` for `Store`.                                                  |
| `Filament::getTenant()`                                               | `halogen::tenancy::key::<Store>()?` gives the active tenant's key.                                          |
| `->tenantRoutePrefix(..)`, `->tenantMiddleware(..)`                   | `.tenant_route_prefix(..)`, `.tenant_middleware(..)`                                                        |
| `->tenantDomain('{tenant:slug}.example.com')`                         | `.tenant_domain("{tenant}.example.com")` uses host routing. Omit path settings.                             |
| `->tenantRegistration(..)`, `->tenantProfile(..)`                     | `.tenant_registration::<P>()`, `.tenant_profile::<P>()`                                                     |
| `->tenantBillingProvider(..)`, `->requiresTenantSubscription()`       | `.tenant_billing_provider(provider)`, `.requires_tenant_subscription()`                                     |
| `$tenantOwnershipRelationshipName`                                    | `tenant = Store, tenant_ownership_relationship = Coupon::store_id` on `#[halogen::resource]`                |
| `$isScopedToTenant = false`                                           | Declare `without_tenant_scope` for shared records. Boot rejects an undeclared choice.                       |

## Resources

Put `#[halogen::resource(model = Order, policy = OrderPolicy)]` on `impl halogen::ResourceHooks for OrderResource`. The compiler checks each [hook](../../resources/lifecycle-hooks.md) against its trait. A [record store](../../resources/record-stores.md) implements `StoreHooks` and a [relation manager](../../resources/relation-managers.md) implements `RelationManagerHooks`.

| Filament 6                                                                     | Resource declaration                                                                                                                           |
| ------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| `Resource` with `$model`                                                       | The `model` and `policy` arguments identify the model and its policy.                                                                          |
| `$recordTitleAttribute`, `$slug`                                               | `record_title_attribute = Order::number`, `slug = "orders"`                                                                                    |
| `$modelLabel`, `$pluralModelLabel`                                             | `model_label`, `plural_model_label`                                                                                                            |
| `$navigationLabel`, `$navigationIcon`, `$navigationGroup`, `$navigationSort`   | `navigation_label`, `navigation_icon`, `navigation_group`, `navigation_sort`                                                                   |
| `$navigationParentItem`, `$activeNavigationIcon`                               | `navigation_parent_item = ProductResource`, `navigation_active_icon = Icon::ShoppingBag`                                                       |
| `form(Schema $schema)`, `table(Table $table)`, `infolist(Schema $schema)`      | Implement `form`, `table` and optionally `infolist`. They receive and return `Form<Order>`, `Table<Order>` and `Infolist<Order>` respectively. |
| `getEloquentQuery()`                                                           | `query` receives `Builder<Order>`, `Option<&User>` and a configuration reference. Return the query that bounds reads and writes.               |
| `getRelations()`                                                               | Add managers in `relation_managers` on `RelationManagers<Self>`.                                                                               |
| `getPages()` with `ListRecords`, `CreateRecord`, `EditRecord` and `ViewRecord` | The resource supplies the standard pages.                                                                                                      |
| `ManageRecords`                                                                | Set `simple` to open Create and Edit in list modals at `?create=1` and `?edit={key}`.                                                          |
| `$parentResource`                                                              | `parent = OrderResource, parent_relationship = OrderItem::order`                                                                               |
| `SoftDeletes`, `restore()`, `forceDelete()`                                    | Declare `soft_deletes = Product::deleted_at` and implement `restore` and `force_delete` on the policy.                                         |

| Filament 6                                                                                 | Lifecycle and links                                                                                                                     |
| ------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------- |
| `beforeCreate()`, `afterCreate()`, `beforeSave()`, `afterSave()`                           | Async hooks `before_create`, `after_create`, `before_save`, `after_save`. For deletion use `before_delete` and `after_delete`.          |
| `mutateFormDataBeforeFill()`, `mutateFormDataBeforeCreate()`, `mutateFormDataBeforeSave()` | `mutate_before_fill`, `mutate_before_create`, `mutate_before_save` receive mutable `FormData<Order>`.                                   |
| `handleRecordCreation()`, `handleRecordUpdate()`                                           | Replace persistence in `create_record`, `save_record` or `delete_record`.                                                               |
| `getRedirectUrl()`, `getCreatedNotification()`                                             | `create_page_redirect`, `edit_page_redirect`, `created_notification`, `saved_notification`                                              |
| `->resourceCreatePageRedirect('index')`, `->resourceEditPageRedirect('view')`              | Set panel defaults with `.resource_create_page_redirect(RedirectPage::Index)` and `.resource_edit_page_redirect(RedirectPage::View)`.   |
| `EditRecord::stickyFormActions()`, `$areFormActionsSticky`                                 | Actions stick by default. Disable this with `without_sticky_form_actions`. Set `autosave = Duration::from_secs(5)` for automatic saves. |
| `OrderResource::getUrl('edit', ..)`                                                        | `OrderResource::url(ResourcePage::Edit(&order.number))?`                                                                                |
| `CreateAction::make()->fillForm(..)` as a link                                             | `OrderResource::create_url_with(..)` takes a closure that can call `data.insert(Order::customer_id, customer.id)`.                      |
| `getGloballySearchableAttributes()`, `getGlobalSearchResultDetails()`                      | `globally_searchable_attributes = [Order::number, (Order::customer, Customer::name)]` and `global_search_result_details`                |

| Filament 6                                                                   | Pages and clusters                                                                                                                                                        |
| ---------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `$title`, `$navigationLabel`, `$navigationIcon`, `$shouldRegisterNavigation` | Set `title`, `navigation_label`, `navigation_icon` and `navigation = false` on `#[halogen::page(policy = ..)]` over `impl halogen::Page`.                                 |
| Custom page or dashboard metadata                                            | Implement `PanelPage` with `title`, `navigation_label`, `NAVIGATION_ICON`, `NAVIGATION_ACTIVE_ICON`, `NAVIGATION_PARENT_ITEM` and `SHOULD_REGISTER_NAVIGATION` as needed. |
| `getHeaderWidgets()`, `getFooterWidgets()`                                   | Use `header_widgets` and `footer_widgets`. Limit a widget to the list with `.on(WidgetPage::Index)`.                                                                      |
| `getRecordSubNavigation()`                                                   | Build `SubNavigation<Self>` in `record_sub_navigation`.                                                                                                                   |
| `InteractsWithRecord`                                                        | Place `#[halogen::page(resource = OrderResource)]` on `impl halogen::RecordPage` for the page type.                                                                       |
| `ManageRelatedRecords`                                                       | Call `.relation::<ItemsRelationManager>()` on the sub-navigation builder.                                                                                                 |
| `Cluster` with `$clusterBreadcrumb`                                          | Derive `halogen::Cluster` on a unit struct and set `#[cluster(breadcrumb = "Catalog")]`.                                                                                  |
| `$cluster = CatalogCluster::class`                                           | Use `cluster = CatalogCluster` on a resource or schema page, or `CLUSTER` on `PanelPage`.                                                                                 |

## Forms

Bind each [field](../../forms/index.md) to the column it edits. For a related record, supply the column that identifies it and the one the user sees.

| Filament 6                                                                     | Field or layout                                                                                                                                      |
| ------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
| `TextInput::make('sku')->required()->maxLength(32)`                            | `TextInput::new(Product::sku).required().max_length(32)`                                                                                             |
| `->email()`, `->tel()`, `->password()->revealable()`                           | `.email()`, `.tel()`, `.password().revealable()`                                                                                                     |
| `->prefix('$')`, `->suffix('units')`, `->mask(..)`                             | `.prefix("$")`, `.suffix("units")`, `.mask(..)` with a typed mask such as `Money`                                                                    |
| `Select::make('customer_id')->relationship('customer', 'name')`                | `Select::relationship(Order::customer_id, Customer::name)`                                                                                           |
| `->searchable()->preload()`                                                    | `.searchable().preload()`                                                                                                                            |
| `->createOptionForm(..)`, `->editOptionForm(..)`                               | `.create_option_form()` and `.edit_option_form()` reuse the related resource's form. Use `.create_option_form_with(..)` to choose the create fields. |
| `Select::make('status')->options(OrderStatus::class)`                          | `Select::new(Order::status).enum_options()`                                                                                                          |
| A category tree                                                                | `Select::tree(Product::category_id, Category::name, Category::parent_id)`                                                                            |
| `MorphToSelect::make('target')->types(..)`                                     | `MorphToSelect::new(Banner::target_type, Banner::target_id, (MorphToSelectType::new(Product::name), MorphToSelectType::new(Category::name)))`        |
| `Toggle`, `Checkbox`, `Radio`, `ToggleButtons`, `CheckboxList`                 | Use the matching field type with its column.                                                                                                         |
| `DatePicker`, `DateTimePicker`, `TimePicker`                                   | Use the matching picker. `.native()` selects the browser control.                                                                                    |
| `Textarea`, `RichEditor`, `MarkdownEditor`, `CodeEditor`                       | Use the matching editor. `RichEditor` accepts HTML or TipTap JSON on a `Json<Value>` column.                                                         |
| `FileUpload::make('images')->image()->multiple()->reorderable()`               | `FileUpload::new(Product::images).image().reorderable()` takes multiple files from the column's list type.                                           |
| `TagsInput`, `KeyValue`, `ColorPicker`, `Slider`, `Hidden`                     | Use the matching type from `halogen::form`.                                                                                                          |
| `Repeater::make('items')->relationship()`                                      | `Repeater::has_many(Order::items)`                                                                                                                   |
| `Repeater::make(..)->schema(..)` over JSON                                     | `Repeater::new(column).schema(..)` takes an item form for `Json<Vec<T>>`. Derive `halogen::Input` on `T`.                                            |
| `Builder::make(..)->blocks(..)`                                                | Derive `halogen::Blocks` on the enum. Call `.block(block, build)` for each variant on `Builder::new(column)`.                                        |
| `Section`, `Fieldset`, `Grid`, `Group`, `Tabs`, `Wizard`, `Flex`, `FusedGroup` | Use the matching layout type.                                                                                                                        |
| `->columns(['sm' => 2])`, `->columnSpan(..)`                                   | `.columns(Responsive::new(1).from(ContainerSize::Sm, 2))` and `.column_span(2)` use the container width.                                             |
| A custom field view                                                            | Implement `CustomField` and register the drawing with `registerHalogenComponent` or use a [custom element](../../extending/custom-elements.md).         |

| Filament 6                                        | State and validation                                                                                               |
| ------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| `Hidden::make('user_id')->default(auth()->id())`  | `Hidden::fill_on_create(column, fill)` computes the value on the server even if the browser submits another value. |
| `->visible(fn ..)`                                | `.visible_when(field(Product::featured).is_true())`                                                                |
| `->hiddenOn(Operation::Edit)`, `->disabledOn(..)` | `.hidden_on(Operation::Edit)`, `.disabled_on(..)`                                                                  |
| `->live()->afterStateUpdated(..)`                 | `.after_state_updated(..)` reads and writes `FormState<Order>` on the server.                                      |
| `->live(onBlur: true)`, `->live(debounce: 500)`   | `.live_on_blur()`, `.live_debounced(Duration::from_millis(500))`                                                   |
| `->suffixAction(..)`                              | `.suffix_action::<UseCustomerCountry>()` names a `FormAction` by type.                                             |
| `->unique(ignoreRecord: true)`                    | `.unique()` skips the record being edited.                                                                         |
| `->rules(..)`, `->regex(..)`                      | Use `.regex(..)`, `.min_length(..)` and the resource's `rules` hook.                                               |

## Tables

A [table](../../tables/index.md) declares the columns a user can see and the operations available on them. Shop displays the customer's name through a relationship and groups orders by status.

| Filament 6                                                          | Columns and presentation                                                                                       |
| ------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| `TextColumn::make('number')->searchable()->sortable()`              | `TextColumn::new(Order::number).searchable().sortable()`                                                       |
| `TextColumn::make('customer.name')`                                 | `TextColumn::relationship(Order::customer, Customer::name)`                                                    |
| `->badge()->color(..)->icon(..)`                                    | `.badge().labels(OrderStatus::options()).colors(OrderStatus::colors())` plus `.icon_with(..)` for the row icon |
| `->money('usd')`, `->dateTime()`, `->since()`                       | `.money("USD")`, `.date_time()`, `.since()`                                                                    |
| `->counts('items')`                                                 | `TextColumn::count(Order::items)`                                                                              |
| `->color(fn ..)`, `->description(fn ..)`                            | `.color_with(..)`, `.description_with(..)` receive each record.                                                |
| `IconColumn`, `ImageColumn`, `ColorColumn`                          | Use the same types from `halogen::table`.                                                                      |
| `ToggleColumn`, `CheckboxColumn`, `SelectColumn`, `TextInputColumn` | The matching editable column writes through its form field.                                                    |
| `->recordUrl(fn ..)`, `->recordUrl(null)`                           | `.record_url_with(..)`, `.without_record_url()`                                                                |
| `->recordClasses(..)`, `->striped()`                                | `.record_color_with(..)` sets a semantic color. `.striped()` alternates row shading.                           |
| `->stackedOnMobile()`                                               | Cards are the default on phones. Disable them with `.without_stacked_on_mobile()`.                             |
| `->summarize([Sum::make(), Average::make()])`                       | `.summarize((Sum::new(), Average::new()))` on a numeric column or `.summarize(Sum::new())` for one total       |

| Filament 6                                                  | List queries and selection                                                                                                                                         |
| ----------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `->searchable(isIndividual: true)`                          | `.searchable_individually()` reads `search_columns[col]`.                                                                                                          |
| `->searchUsing(..)`, Scout                                  | Choose `.search_mode(SearchMode::FullText)` or `SearchMode::Trigram`. Use `.search_with(..)` for a custom query or `.search_engine(..)` with the `search` feature. |
| `->defaultSort('placed_at', 'desc')`                        | `.default_sort_by([Sort::desc(Order::placed_at)])`                                                                                                                 |
| `->sortable(query: fn ..)`                                  | `Sort::named("waiting_first", SortDirection::Desc).query_with(..)` receives the query and direction.                                                               |
| `->groups(..)`, `->defaultGroup(..)`                        | `.groups((Group::new(Order::status).labels(OrderStatus::options()),))` and `.default_group(..)`                                                                    |
| `getTabs()`, `Tab::make()->modifyQueryUsing(..)->badge(..)` | `.tabs([Tab::new("pending").filter(Order::status, OrderStatus::Pending).badge_count()])` or a tab with `.query_with(..)`                                           |
| `->paginated(..)`, `->paginationMode(..)`                   | `.paginated([10, 25, 50])`, `.cursor_paginate()` or `.simple_paginate()`                                                                                           |
| `->maxSelectableRecords(..)`, `->selectCurrentPageOnly()`   | `.max_selectable_records(..)` changes the 1,000-record default. `.select_current_page_only()` restricts selection to one page.                                     |
| `->poll('10s')`                                             | `.poll(Duration::from_secs(10))`                                                                                                                                   |
| `->persistFiltersInSession()`                               | The browser remembers each user's query by default. Disable this with `.without_query_persistence()`.                                                              |
| `->records(fn ..)`                                          | Implement `TableSource` over a row type deriving `halogen::Row`.                                                                                                   |
| `->reorderable('sort')`                                     | `.reorderable(column)` checks the policy's `reorder` ability.                                                                                                      |

## Filters

For a [filter](../../tables/filters.md) on a stored value, start with its column. For a condition such as low stock, name the filter and supply the query.

| Filament 6                                                         | Halogen for Rust                                                                                                              |
| ------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------- |
| `TernaryFilter::make('featured')`                                  | `TernaryFilter::new(Product::featured)`                                                                                       |
| `TernaryFilter::make('has_orders')->queries(..)`                   | `TernaryFilter::query("has_orders").query_with(..)` receives the query, user and Boolean choice.                              |
| `SelectFilter::make('status')->options(..)`                        | `SelectFilter::new(Product::status).options(ProductStatus::options())`                                                        |
| `SelectFilter::make('category')->relationship('category', 'name')` | `SelectFilter::relationship(Product::category, Category::name)`                                                               |
| A range of dates                                                   | `DateFilter::new(Order::placed_at)`                                                                                           |
| `TrashedFilter::make()`                                            | `TrashedFilter::new()`                                                                                                        |
| `Filter::make('low_stock')->query(..)`                             | `QueryFilter::new("low_stock").query_with(..)` receives the query and user.                                                   |
| `QueryBuilder::make()->constraints(..)`                            | `QueryBuilder::new().constraints((TextConstraint::new(Product::name), NumberConstraint::new(Product::stock)))`                |
| `->filtersLayout(FiltersLayout::AboveContent)`, `->deferFilters()` | `.filters_layout(FiltersLayout::AboveContent).defer_filters()` waits for **Apply**. Popovers, modals and sheets already wait. |

## Infolists

Build a read-only [infolist](../../infolists/index.md) in the resource's `infolist` hook. The server omits hidden entry values from the page.

| Filament 6                                      | Halogen for Rust                                                                           |
| ----------------------------------------------- | ------------------------------------------------------------------------------------------ |
| `TextEntry::make('total')->money('usd')`        | `TextEntry::new(Order::total).money("USD")`                                                |
| `IconEntry`, `ImageEntry`, `ColorEntry`         | Import the matching type from `halogen::entries`.                                          |
| `CodeEntry`, `KeyValueEntry`, `RepeatableEntry` | Use the matching entry for code, key-value pairs or repeated items.                        |
| `->visible(fn ..)`                              | Use `.visible_with(..)` for a record condition or `.visible_for(..)` for a policy ability. |

## Actions

Shop declares `MarkAsShipped` once and places it on orders. The [action](../../actions/index.md) owns its input, authorization and work. The resource chooses where users can run it.

| Filament 6                                                            | Halogen for Rust                                                                                                                   |
| --------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| `Action::make('ship')->action(..)`                                    | Derive `Action` and implement `Action<OrderResource>` with `definition`, `authorize` and `handle`.                                 |
| `->schema(..)` on an action                                           | Set the associated `Input` type to `()` for no input or a struct deriving `halogen::Input`. Lay out its fields with `.schema(..)`. |
| `->recordActions(..)`, `->toolbarActions(..)`                         | Implement `record_actions` with `Actions<Self>` and `toolbar_actions` with `BulkActions<Self>`.                                    |
| `getHeaderActions()`                                                  | Choose `index_header_actions`, `create_header_actions`, `edit_header_actions` or `view_header_actions`.                            |
| `BulkAction::make(..)->action(..)`                                    | `BulkAction<OrderResource>` handles each order. `BulkCollectionAction` receives the selection together.                            |
| A header action without a record                                      | Implement `ResourceAction<OrderResource>`.                                                                                         |
| `->requiresConfirmation()`, `->modalHeading(..)`                      | `.requires_confirmation()`, `.modal_heading(..)`                                                                                   |
| `->keyBindings(['mod+s'])`                                            | `.key_bindings([KeyBinding::primary(Key::S)])`                                                                                     |
| `Notification::make()->title('Shipped.')->success()->send()`          | Return `ActionResult::success("Shipped.")`.                                                                                        |
| `->successRedirectUrl(..)`                                            | Chain `.redirect(url)` on the result.                                                                                              |
| `->url(fn ..)->openUrlInNewTab()`                                     | `UrlAction::new("Track parcel").url_with(..).open_url_in_new_tab()`                                                                |
| `->chunkSelectedRecords(100)` in a job                                | `.queued()` schedules one job per 100 records with progress and a notification.                                                    |
| `->deselectRecordsAfterCompletion()`                                  | `.deselect_records_after_completion()`                                                                                             |
| `CreateAction`, `ViewAction`, `EditAction`, `ReplicateAction`         | Place the matching built-in action.                                                                                                |
| `DeleteAction`, `RestoreAction`, `ForceDeleteAction`                  | Use the same names, or `DeleteBulkAction`, `RestoreBulkAction` and `ForceDeleteBulkAction` for selections.                         |
| `AttachAction`, `DetachAction`, `AssociateAction`, `DissociateAction` | Relation managers provide these actions plus `DetachBulkAction` and `DissociateBulkAction`.                                        |
| `ExportAction`, `ImportAction`, `ExportBulkAction`                    | Configure `export` and `import` on the resource. Place `ExportBulkAction` for selected records.                                    |
| `->formats([ExportFormat::Xlsx, ExportFormat::Csv])`                  | `.formats((Xlsx, Csv))` takes implementations of `ExportFormat`.                                                                   |

## Dashboards and widgets

Implement `PanelPage` and `Dashboard` on the [dashboard](../../widgets/dashboards.md) type. The dashboard places widgets and supplies their filters.

| Filament 6                                                      | Halogen for Rust                                                                                             |
| --------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| `Dashboard` subclass                                            | Register Shop's home with `.dashboard::<ShopDashboard>()`.                                                   |
| `Dashboard::getTitle()`                                         | Override `PanelPage::title` for a custom home heading. Give each dashboard at its own slug a title.          |
| `HasFiltersForm`, `filtersForm()`                               | Set the associated `Filters` type and build its form in `filters`.                                           |
| `StatsOverviewWidget`, `Stat::make(..)`                         | Use `StatsOverviewWidget` as `Content` with `Stat::new(..)` or await `Stat::of(Order::query()).count()`.     |
| `ChartWidget`, `getData()` and Trend                            | Build `ChartWidget::line()` with values from `Trend::of(orders, Order::placed_at).sum(Order::total).await?`. |
| `TableWidget`                                                   | Use `TableWidget<OrderResource>` as `Content`.                                                               |
| `canView()`, `$columnSpan`, `$isLazyLoaded`, `$pollingInterval` | Configure `.visible_for(..)`, `.column_span(2)`, `.eager()` and `.poll(..)` on the widget.                   |

## Tests

Import `InteractsWithHalogen` and `AssertsHalogenPages` from [`halogen::testing`](../../test-and-deploy/index.md) to send a request and inspect its page. Shop uses the order number as the route key. Pass that number to actions and assertions.

| Filament 6                                                  | Halogen for Rust                                                                                                                                              |
| ----------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `livewire(ListOrders::class)`                               | `app.halogen().index::<OrderResource>().acting_as(&admin).await`                                                                                              |
| `->assertCanSeeTableRecords(..)`                            | `.assert_halogen().assert_can_see_table_records([&order.number])` on the response                                                                             |
| `->searchTable(..)`, `->sortTable(..)`, `->filterTable(..)` | Before `.index::<OrderResource>()`, use `.search("10263")`, `.sort(Order::placed_at, SortDirection::Desc)` or `.filter(Order::status, OrderStatus::Pending)`. |
| `->fillForm(..)->call('create')`                            | `.store::<CustomerResource>(FormData::new().set(Customer::name, "Ann"))`                                                                                      |
| `->assertHasFormErrors(..)`                                 | `.assert_has_form_errors([Customer::email])`                                                                                                                  |
| `->callAction('ship')`                                      | `.call_action::<OrderResource, MarkAsShipped>(&order.number, ())`                                                                                             |
| `->selectTableRecords(..)` and a bulk action                | `.call_bulk_action::<OrderResource, MarkSelectedAsShipped>([&a.number, &b.number], ())`                                                                       |
| `->assertNotified()`                                        | `.assert_notified(Status::Success, "Order #10263 shipped.")`                                                                                                  |
| `Filament::setCurrentPanel(..)`, `Filament::setTenant(..)`  | Choose `.panel::<Warehouse>()` or `.tenant(&store)` on the test client.                                                                                       |

## Not in Halogen

These Filament features have no direct setting or generator in a Rust panel.

| Filament 6                                                                                     | Where to put the behavior                                                                                                             |
| ---------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| Livewire components and Blade views                                                            | Build a [custom page](../../panels/pages.md#custom-pages) or [custom component](../../extending/custom-components.md) for the Inertia application. |
| `visibleJs()`, `hiddenJs()`                                                                    | Express the condition with typed fields so the server can check it too.                                                               |
| Strict authorization switch                                                                    | Declare the required policy methods. A missing one fails compilation.                                                                 |
| `make:filament-livewire-form`, `make:filament-livewire-table`, `make:filament-livewire-schema` | Put the form or table on a resource, page or widget inside the panel.                                                                 |
| `make:filament-rich-content-custom-block`                                                      | Implement `CustomBlock` for your block type.                                                                                          |
| Spatie plugins and Shield                                                                      | Use your application's models and Laravel Rust policies.                                                                          |

## Halogen only

| Task                                           | Halogen feature                                                                                                                                                                                                     |
| ---------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Catch an incompatible field or misspelled hook | Typed columns and trait methods give compiler errors at the declaration.                                                                                                                                            |
| Check a deployment                             | The [boot check](boot-errors.md) reports configuration problems together. [`halogen:doctor`](commands.md#halogendoctor) inspects tables, columns and indexes.                                                       |
| Choose how to draw a panel                     | `.renderer::<React>()` selects an embedded bundle. [Custom elements](../../extending/custom-elements.md) work across renderers.                                                                                        |
| Limit the data sent to a page                  | [Projection](../../users-and-access/authorization.md) restricts values to what the user may see.                                                                                                                              |
| Show a change while a request runs             | [Optimistic actions](../../actions/results.md) use `.optimistic(RowPatch::new().set(Order::status, OrderStatus::Shipped))` or `.optimistic_with(..)`. A refusal restores the row.                                   |
| Recover from a write                           | Offer [undo](../../actions/results.md) in a toast or let the user merge a [stale save](../../resources/lifecycle-hooks.md).                                                                                                      |
| Check access as different users                | Use [`assert_resource_smoke`](../../test-and-deploy/set-up-tests.md#smoke-tests) for pages and writes, `assert_schema_snapshot` for the visible schema and [`assert_tenant_isolation`](../../test-and-deploy/test-actions.md#tenancy) for tenant boundaries.        |
| Share work                                     | Register stores for [saved views](../../tables/saved-views.md), [activity](../../resources/activity-log.md), [discussions](../../panels/collaboration.md#discussions) and [collaborative editing](../../panels/collaboration.md#collaborative-editing). |
| Let programs use resources                     | The [MCP server](../../integrations/mcp-server.md), [HTTP API](../../integrations/http-api.md) and [assistant](../../integrations/assistant.md) apply resource policies to the acting user.                                  |

## See also

- **Reference** [Server imports and macros](server-api.md)
- **Explanation** [Types, boot checks and request checks](../concepts/type-safety.md)
- **How-to** [Organize the navigation](../../panels/navigation.md)
- **Testing** [Find an assertion](https://docs.rs/halogen/latest/halogen/testing/)
