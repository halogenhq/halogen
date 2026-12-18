---
title: Filament to Halogen
description: Translate Filament 6 calls, classes and commands into Halogen's typed Rust declarations, and find what either side lacks.
type: reference
related:
  - reference/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
roadmap: [P65]
---

Find a Filament 6 call in the left column and use the Rust declaration beside it. For a whole workflow, read [how the two frameworks compare](../getting-started/coming-from-filament.md).

## The rules of the translation

Keep the concept's name and use Rust's grammar around it. Fields, columns and entries take typed model columns, constructors are `new`, and actions are types. A setter's suffix says what it takes: an operation (`_on`), an expression (`_when`), a closure run on the server (`_with`), a policy ability (`_for`) or a container size (`_from`). Laravel's validation names keep their meaning.

Filament is a naming reference, not a spec. A PHP method that takes a value or a closure becomes a family of setters in Halogen, never one overloaded method, so check the signature of the one you pick. A title or a label takes words or a key of a catalog enum, and a trait's title is a `fn title() -> Label`.

| Filament 6 | Halogen |
|---|---|
| `TextInput::make('name')` | `TextInput::new(Product::name)`: constructors are `new`, and columns are typed |
| `->maxLength(255)` | `.max_length(255)`: methods are snake case |
| `->label('SKU')` | `.label("SKU")` |
| `->components([...])`, `->schema([...])` | `.components((...))`, `.schema((...))`: a tuple, so one list mixes types. One item is `(item,)`. |
| `'customer.name'` | `TextColumn::relationship(Order::customer, Customer::name)`: relations are typed too |
| `Action::make('ship')` | `MarkAsShipped`, a type that implements `Action<OrderResource>` |
| `callAction('ship')` | `call_action::<OrderResource, MarkAsShipped>(..)`: actions are named by type |
| `fn (Get $get) => $get('featured')` | `field(Product::featured).is_true()`: a typed condition, not a closure |
| `getCreateAuthorizationResponse()` and its siblings | The policy's `create` and its siblings, which the resource requires at compile time |
| A Heroicon name | An associated constant: `Icon::ShoppingCart` |

## Commands

Each command runs as `laravel <command>`, and [Console commands](commands.md) lists their flags.

| Filament 6 | Halogen |
|---|---|
| `php artisan filament:install --panels` | `laravel halogen:install` |
| `make:filament-user` | `make:halogen-user`, which `halogen:install` writes into your app |
| `make:filament-resource Product --generate` | `make:halogen-resource Product --generate` |
| `make:filament-resource Category --simple` | `make:halogen-resource Category --simple` |
| `make:filament-relation-manager CustomerResource orders number` | `make:halogen-relation-manager Customer orders` |
| `make:filament-page` | `make:halogen-page`, with `--form`, `--read-only`, `--custom`, `--profile`, `--registration`, `--tenant-registration` or `--tenant-profile` |
| `make:filament-widget` | `make:halogen-widget`, with `--stats`, `--chart` or `--table --resource OrderResource` |
| `make:filament-cluster` | `make:halogen-cluster`, which writes a `#[derive(halogen::Cluster)]` struct |
| `make:filament-exporter`, `make:filament-importer` | `make:halogen-exporter`, `make:halogen-importer` |
| `make:filament-panel` | `make:halogen-panel` |
| `make:filament-theme` | `make:halogen-theme`, the application's own theme; with `--crate`, a theme crate that any panel layers with `.theme_preset::<T>()` |
| `make:filament-form-field`, `make:filament-table-column`, `make:filament-infolist-entry` | `make:halogen-component`, with `--column` or `--entry` |
| A plugin's skeleton | `make:halogen-plugin`, with `--crate` |
| An icon set's package | `make:halogen-icon-set`, the repository of an [icon set](../panels/icons.md#publish-a-set) crate |
| Publishing stubs | `halogen:stubs` |
| `filament:optimize`, `filament:cache-components`, `filament:assets`, `filament:upgrade` | None: the renderer's assets are embedded in your binary. Build your own themes and asset modules before deployment, and upgrade with `cargo update -p halogen -p halogen-react`. |
| `filament:check-translations` | The boot check: an application catalog needs every key in each panel locale. Halogen's own translations refuse an unknown key and fall back to English for a key that they leave out. |

## Panels

A panel is a value that its builder configures, and [Panels](../panels/index.md) covers each option.

| Filament 6 | Halogen |
|---|---|
| `class AdminPanelProvider extends PanelProvider` | `pub fn panel() -> Panel<User>`, registered with `providers.add(admin::panel())` |
| `$panel->path('admin')` | `.path("/admin")`, the default |
| `->login()`, `->passwordReset()`, `->emailVerification()`, `->profile()` | A login page by default, which `.login::<P>()` replaces and `.without_login()` removes; `.password_reset()`, `.email_verification()`, `.profile::<ProfilePage>()` |
| `->registration()` | `.registration::<..>()` |
| `->resources([...])`, `->pages([...])` | `.resource::<OrderResource>()`, `.page::<StoreSettingsPage>()`, one call each |
| `$title`, `$navigationLabel`, `$navigationIcon`, `$shouldRegisterNavigation` on a page | `title = ..`, `navigation_label = ..`, `navigation_icon = ..` and `navigation = false` on `#[halogen::page]`; on a custom page's or a dashboard's `PanelPage`, `fn title() -> Label`, `fn navigation_label() -> Label`, `NAVIGATION_ICON` and `SHOULD_REGISTER_NAVIGATION` |
| `->plugin(...)` | `.plugin::<Reviews>()`, or `.plugin_with(Reviews::default()..)` with the plugin's own setters |
| Filament's plugin marketplace | The [plugin directory](../plugins/publish.md#list-it-in-the-plugin-directory), where a listing names the package of each edition and the releases it was checked on. The application installs the crate with `cargo add`. |
| A second `PanelProvider` with `->id('wholesale')` | A `PanelId` type and `.id::<Wholesale>()`, a `Panel<User, Wholesale>` |
| `->domain('wholesale.example.com')` | `.domain("wholesale.example.com")` |
| `Filament::getCurrentPanel()->getId() === 'wholesale'` | `halogen::is_panel::<Wholesale>()` |
| `canAccessPanel()` on the user | The policy method that `Panel::new(AdminPolicy::view_panel)` takes |
| `->spa()` | Halogen's only mode: the panel is one Inertia app |
| `->colors(['primary' => Color::Indigo])` | `.colors(Colors::new().primary("#3654d5"))`, any opaque CSS color |
| `->darkMode(false)`, `->defaultThemeMode(ThemeMode::Dark)` | `.without_dark_mode()`, `.default_theme_mode(ThemeMode::Dark)` |
| `->brandLogo()`, `->darkModeBrandLogo()`, `->brandLogoHeight()`, `->favicon()`, `->brandName()` | `.brand_logo(..)`, `.dark_mode_brand_logo(..)`, `.brand_logo_height(..)`, `.favicon(..)`, `.brand_name(..)` |
| `->font('Inter')` | `.font(Font::new("Inter").url(".."))` |
| `->viteTheme(..)` | `.theme("/build/halogen/theme.css")`, the stylesheet that `make:halogen-theme` writes and Tailwind compiles |
| A theme package | `.theme_preset::<Soft>()`, a theme crate whose stylesheet the page links after the panel's `theme`, so the crate's rules win. Several presets layer in the order you add them. |
| `->navigationGroups([...])` | `.navigation_groups([NavigationGroup::new(Department::Sales).icon(Icon::ShoppingCart)])`, a group named by an enum's value |
| `NavigationItem::make(..)->url(..)` | `.navigation_item(NavigationItem::new("Storefront").url(..))` |
| `NavigationItem::make(..)->parentItem(..)`, `->activeIcon(..)` | `NavigationItem::new(..).parent_item::<ProductResource>()`, under the item of a resource or a page that the panel registers; `.active_icon(Icon::ShoppingBag)` |
| `->navigation(fn (NavigationBuilder $b) => ..)` | `.navigation_with(\|builder, user: &User\| ..)` |
| `->topNavigation()`, `->topbar(false)`, `->navigation(false)`, `->breadcrumbs(false)` | `.top_navigation()`, `.without_topbar()`, `.without_navigation()`, `.without_breadcrumbs()` |
| `->userMenuItems([...])` | `.user_menu_items([..])`, with links and typed actions |
| `->sidebarCollapsibleOnDesktop()`, `->sidebarWidth(..)` | `.sidebar(Sidebar::new()..)` |
| `->maxContentWidth(..)` | `.max_content_width(Width::Full)` on the panel, and `max_content_width = ..` on `#[halogen::resource]` and `#[halogen::page]` |
| `->unsavedChangesAlerts()` | `.unsaved_changes_alerts()` |
| `->databaseTransactions()` | `.database_transactions()` |
| `->databaseNotifications()` | `.database_notifications::<DatabaseNotification>()`, over the model that `halogen:install --notifications` writes |
| `->globalSearch(false)`, `->globalSearchKeyBindings([..])` | `.without_global_search()`, `.global_search_key_bindings([KeyBinding::primary(Key::K)])` |
| `->globalSearch(HandbookProvider::class)` | `.global_search_provider(Handbook)`, an `impl GlobalSearchProvider<User>` whose results show beside the resources' rather than in their place |
| `->renderHook(PanelsRenderHook::SIDEBAR_NAV_END, ..)` | `.render_hook::<C>(RenderHook::SidebarNavEnd, props)` |
| `FilamentAsset::register([Js::make(..)])` | `.asset_module(AssetModule::new(React, "/build/halogen-extensions/extensions.js"))` |
| `FilamentIcon::register([..])` | `.icons([(IconAlias::TablesSearchField, Icon::TextSearch)])` |
| A Blade Icons set, with a service provider that registers an icon for every alias | An [icon set](../panels/icons.md#icon-sets) crate, `.icon_set::<halogen_phosphor_icons::Phosphor>()`, whose drawings travel with the responses, under the panel's own `icons` |
| `->multiFactorAuthentication([..])` | `.multi_factor_authentication(MultiFactorAuthentication::new().app(..).email(..).passkeys(..))` |
| A `MultiFactorAuthenticationProvider` with `getManagementSchemaComponents()` | `.provider(..)` with an `impl MultiFactorAuthenticationProvider<User>`, whose `fn actions` adds the user menu actions that set it up and turn it off |
| `->broadcasting()` | `.broadcasting()`, over Reverb |
| `FilamentTimezone::set(..)` | `.timezone("Asia/Ho_Chi_Minh")`, or `.timezone_with(\|user: &User\| ..)` |

## Tenancy

Tenancy is typed by the tenant's model, and [Tenant boundaries](../tenancy/index.md) explains the scope that it adds.

| Filament 6 | Halogen |
|---|---|
| `->tenant(Team::class, slugAttribute: 'slug')` | `.tenant::<Store>()` and `.tenant_slug_attribute(Store::slug)` |
| `HasTenants`, `getTenants()`, `canAccessTenant()`, `HasDefaultTenant` | `impl HasTenants<Store> for User`, with `tenants`, `can_access_tenant` and `default_tenant` |
| `HasName`, `HasAvatar` on the tenant | `impl Tenant for Store`, with `name` and `avatar_url` |
| `Filament::getTenant()` | `halogen::tenancy::key::<Store>()?` |
| `->tenantRoutePrefix(..)`, `->tenantMiddleware([..])` | `.tenant_route_prefix(..)`, `.tenant_middleware(..)` |
| `->tenantDomain('{tenant:slug}.example.com')` | `.tenant_domain("{tenant}.example.com")` |
| `->tenantRegistration(..)`, `->tenantProfile(..)` | `.tenant_registration::<P>()`, `.tenant_profile::<P>()` |
| `->tenantBillingProvider(..)`, `->requiresTenantSubscription()` | `.tenant_billing_provider(provider)`, `.requires_tenant_subscription()` |
| `$tenantOwnershipRelationshipName`, `$isScopedToTenant = false` | `tenant = Store, tenant_ownership_relationship = Coupon::store_id`, or `without_tenant_scope`, on `#[halogen::resource]`. The boot refuses a resource that says neither. |

## Resources

A resource is an `impl halogen::ResourceHooks` under `#[halogen::resource]`, whose methods are its hooks, each checked against the trait. [Resources](../resources/index.md) covers its pages and hooks.

| Filament 6 | Halogen |
|---|---|
| `class OrderResource extends Resource` with `$model` | `#[halogen::resource(model = Order, policy = OrderPolicy)] impl halogen::ResourceHooks for OrderResource { .. }` |
| `$recordTitleAttribute`, `$navigationIcon`, `$navigationGroup`, `$navigationSort`, `$slug`, `$modelLabel`, `$pluralModelLabel` | `record_title_attribute = Order::number`, `navigation_icon = Icon::ShoppingCart`, `navigation_group = Department::Sales`, `navigation_sort = 1`, `slug = ".."`, `model_label = ".."`, `plural_model_label = ".."` |
| `$navigationParentItem`, `$activeNavigationIcon` | `navigation_parent_item = ProductResource`, the type of the resource or page whose item it nests under, and `navigation_active_icon = Icon::ShoppingBag`, on `#[halogen::resource]` and `#[halogen::page]`. A custom page or a dashboard sets `NAVIGATION_PARENT_ITEM` to `Some(NavigationParent::of::<ProductResource>())` and `NAVIGATION_ACTIVE_ICON` on its `PanelPage`. A cluster's member takes neither. |
| `form(Schema $schema)` | `fn form(form: Form<Order>) -> Form<Order>` |
| `table(Table $table)` | `fn table(table: Table<Order>) -> Table<Order>` |
| `infolist(Schema $schema)` | `fn infolist(infolist: Infolist<Order>) -> Infolist<Order>` |
| `getEloquentQuery()` | `fn query(query: Builder<Order>, user: Option<&User>, configuration: &()) -> Builder<Order>`, which bounds every read and write |
| `getRelations()` | `fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self>` |
| `getPages()` with `ListRecords`, `CreateRecord`, `EditRecord`, `ViewRecord` | The macro's list, create, edit and View pages |
| `ManageRecords` (a simple resource) | `simple` in the attribute: the list creates and edits in modals at `?create=1` and `?edit={key}` |
| `beforeCreate()`, `afterCreate()`, `beforeSave()`, `afterSave()` | `async fn` `before_create`, `after_create`, `before_save`, `after_save`, `before_delete`, `after_delete` in the hooks' `impl` |
| `mutateFormDataBeforeCreate()`, `mutateFormDataBeforeSave()`, `mutateFormDataBeforeFill()` | `mutate_before_create`, `mutate_before_save`, `mutate_before_fill`, over a typed `FormData<Order>` |
| `handleRecordCreation()`, `handleRecordUpdate()` | `create_record`, `save_record`, `delete_record` |
| `getRedirectUrl()`, `getCreatedNotification()` | `fn create_page_redirect`, `fn edit_page_redirect`, `fn created_notification`, `fn saved_notification` |
| `->resourceCreatePageRedirect('index')`, `->resourceEditPageRedirect('view')` | `.resource_create_page_redirect(RedirectPage::Index)`, `.resource_edit_page_redirect(RedirectPage::View)` on the panel |
| `EditRecord::stickyFormActions()`, `$areFormActionsSticky` | Sticky by default; `without_sticky_form_actions` turns it off, and `autosave = Duration::from_secs(5)` saves by itself |
| `OrderResource::getUrl('edit', ['record' => $order])` | `OrderResource::url(ResourcePage::Edit(&order.number))` |
| `CreateAction::make()->fillForm([..])` as a link | `OrderResource::create_url_with(\|data\| data.insert(Order::customer_id, customer.id))` |
| `getHeaderWidgets()`, `getFooterWidgets()` on a page | `fn header_widgets`, `fn footer_widgets`, on resource pages, restricted with `on(WidgetPage::Index)` |
| `getGloballySearchableAttributes()`, `getGlobalSearchResultDetails()` | `globally_searchable_attributes = [Order::number, (Order::customer, Customer::name)]`, `fn global_search_result_details` |
| `getRecordSubNavigation()` | `fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self>` |
| A custom page with `InteractsWithRecord` | `#[halogen::page(resource = OrderResource, title = "Packing slip")] impl halogen::RecordPage for PackingSlipPage`, a record page, whose form takes file fields like the edit page's |
| `ManageRelatedRecords` | `SubNavigation::relation::<ItemsRelationManager>()`, a relation page |
| `$parentResource` | `parent = OrderResource, parent_relationship = OrderItem::order` |
| `class CatalogCluster extends Cluster` with `$navigationIcon`, `$clusterBreadcrumb` | `#[derive(halogen::Cluster)]` on a unit struct, with `#[cluster(navigation_icon = Icon::Store, breadcrumb = "Catalog")]`, whose `title`, `navigation_label` and `breadcrumb` take words or a catalog key |
| `$cluster = CatalogCluster::class` | `cluster = CatalogCluster` on a resource or a schema page, or `CLUSTER` on a custom page's or a dashboard's `PanelPage` |
| `SoftDeletes` with `getRecordRouteBindingEloquentQuery()` | `soft_deletes = Product::deleted_at` over an `Option<Timestamp>` |
| `restore()`, `forceDelete()` on the policy | `restore(user, record)`, `force_delete(user, record)`, required with `soft_deletes` |

## Forms

Fields take the model's typed columns, and [Forms](../forms/index.md) covers each field and layout.

| Filament 6 | Halogen |
|---|---|
| `TextInput::make('sku')->required()->maxLength(32)` | `TextInput::new(Product::sku).required().max_length(32)` |
| `->email()`, `->tel()`, `->password()->revealable()` | `.email()`, `.tel()`, `.password().revealable()` |
| `->prefix('$')`, `->suffix('units')`, `->mask(RawJs::make(..))` | `.prefix("$")`, `.suffix("units")`, `.mask(Money { .. })` |
| `Select::make('customer_id')->relationship('customer', 'name')` | `Select::relationship(Order::customer_id, Customer::name)` |
| `->searchable()->preload()` | `.searchable().preload()` |
| `->createOptionForm([..])`, `->editOptionForm([..])` | `.create_option_form()`, which opens the related resource's form, or `.create_option_form_with(\|form\| ..)` with fields of its own; `.edit_option_form()` edits the selected record in the related resource's form |
| `Select::make('status')->options(OrderStatus::class)` | `Select::new(Order::status).enum_options()` |
| A tree select over `parent_id` | `Select::tree(Product::category_id, Category::name, Category::parent_id)` |
| `MorphToSelect::make('target')->types([Type::make(Product::class)->titleAttribute('name')])` | `MorphToSelect::new(Banner::target_type, Banner::target_id, (MorphToSelectType::new(Product::name),))` |
| `Toggle`, `Checkbox`, `Radio`, `ToggleButtons`, `CheckboxList` | The same names, with `new` |
| `DatePicker`, `DateTimePicker`, `TimePicker` | The same names, which draw their own calendar unless `.native()` |
| `Textarea`, `RichEditor`, `MarkdownEditor`, `CodeEditor` | The same names. `RichEditor` writes HTML, or TipTap's JSON on a `Json<Value>` column. |
| `FileUpload::make('images')->image()->multiple()->reorderable()` | `FileUpload::new(Product::images).image().reorderable()`, several files on a list column |
| `TagsInput`, `KeyValue`, `ColorPicker`, `Slider`, `Hidden` | The same names |
| `Repeater::make('items')->relationship()` | `Repeater::has_many(Order::items)` |
| `Repeater::make(..)->schema([..])` over JSON | `Repeater::new(column).schema(\|item: Form<T>\| ..)` over a `Json<Vec<T>>` whose `T` derives `halogen::Input` |
| `Builder::make(..)->blocks([..])` | `Builder::new(column).block(..)` over an enum that derives `halogen::Blocks` |
| `Hidden::make('user_id')->default(auth()->id())` | `Hidden::fill_on_create(column, \|user: &User\| user.id)`, which the server writes on create whatever the input holds |
| `->visible(fn (Get $get) => $get('featured'))` | `.visible_when(field(Product::featured).is_true())` |
| `->hiddenOn(Operation::Edit)`, `->disabledOn(..)` | `.hidden_on(Operation::Edit)`, `.disabled_on(..)` |
| `->live()->afterStateUpdated(fn (Set $set) => ..)` | `.after_state_updated(f)`, where `f` reads and writes a `FormState<Order>` on the server |
| `->live(onBlur: true)`, `->live(debounce: 500)` | `.live_on_blur()`, `.live_debounced(Duration::from_millis(500))` |
| `->suffixAction(Action::make(..)..)` | `.suffix_action::<UseCustomerCountry>()`, a `FormAction` type |
| `->unique(ignoreRecord: true)` | `.unique()`, which ignores the edited record |
| `->rules([..])`, `->regex(..)` | Typed rules, such as `.regex(..)` and `.min_length(..)`, and `fn rules` in the resource |
| `Section`, `Fieldset`, `Grid`, `Group`, `Tabs`, `Wizard`, `Flex`, `FusedGroup` | The same names, with `new` |
| `->columns(['sm' => 2])`, `->columnSpan(['md' => 2])` | `.columns(2)` or `Responsive::new(1).from(ContainerSize::Sm, 2)`, measured on the container, not the window |
| `__('shop.in_stock')` as a label | `.label(ShopText::Stock)`, a key of a catalog enum |
| A `JsField` or a custom field's view | A `CustomField` type and your component, registered with `registerHalogenComponent` or as a custom element |

## Tables

Columns take the model's typed columns too, and [Tables, queries and filters](../tables/index.md) covers each column and option.

| Filament 6 | Halogen |
|---|---|
| `TextColumn::make('number')->searchable()->sortable()` | `TextColumn::new(Order::number).searchable().sortable()` |
| `TextColumn::make('customer.name')` | `TextColumn::relationship(Order::customer, Customer::name)` |
| `->badge()->color(..)->icon(..)` | `.badge().labels(OrderStatus::options()).colors(OrderStatus::colors())`, from the enum's derives, and `.icon_with(\|order: &Order\| Some(order.status.icon()))` |
| `->money('usd')`, `->dateTime()`, `->since()` | `.money("USD")`, `.date_time()`, `.since()` |
| `->counts('items')` | `TextColumn::count(Order::items)` |
| `->color(fn (Order $record) => ..)`, `->description(fn ..)` | `.color_with(\|order: &Order\| ..)`, `.description_with(..)`, run on the server for each row |
| `IconColumn`, `ImageColumn`, `ColorColumn` | The same names |
| `ToggleColumn`, `CheckboxColumn`, `SelectColumn`, `TextInputColumn` | The same names, writing through the form field of their name |
| `->searchable(isIndividual: true)` | `.searchable_individually()`, read from `search_columns[col]` |
| `->searchUsing(..)`, Scout | `.search_mode(SearchMode::FullText)` or `Trigram`, `.search_engine(Product::search)` behind Halogen's `search` feature, or `.search_with(\|query, user: &User, search: &str\| ..)` |
| `->defaultSort('placed_at', 'desc')` | `.default_sort_by([Sort::desc(Order::placed_at)])` |
| `->sortable(query: fn ..)` | `Sort::named("name", ..).query_with(\|query, direction\| ..)` |
| `->groups([Group::make('status')])`, `->defaultGroup(..)` | `.groups((Group::new(Order::status).labels(OrderStatus::options()),))`, `.default_group(..)` |
| `getTabs()` with `Tab::make()->modifyQueryUsing(..)->badge(..)` | `.tabs([Tab::new("pending").filter(Order::status, OrderStatus::Pending).badge_count()])`, or a tab's `.query_with(\|query, user: &User\| ..)` |
| `->paginated([10, 25, 50])`, `->paginationMode(PaginationMode::Cursor)` | `.paginated([10, 25, 50])`, `.cursor_paginate()`, `.simple_paginate()` |
| `->maxSelectableRecords(..)`, `->selectCurrentPageOnly()` | `.max_selectable_records(..)`, 1,000 unless set; `.select_current_page_only()` |
| `->poll('10s')` | `.poll(Duration::from_secs(10))` |
| `->recordUrl(fn ..)`, `->recordUrl(null)` | `.record_url_with(\|order: &Order\| ..)`, `.without_record_url()` |
| `->recordClasses(..)`, `->striped()` | `.record_color_with(\|order: &Order\| ..)`, `.striped()` |
| `->stackedOnMobile()` | The default: cards on phones, which `.without_stacked_on_mobile()` turns off |
| `->persistFiltersInSession()` and its siblings | The default: the browser remembers each user's last query |
| `->records(fn () => ..)` from an API | A `TableSource` with a `#[derive(halogen::Row)]` struct |
| `->reorderable('sort')` | `.reorderable(column)`, authorized by the policy's `reorder` |
| `->summarize([Sum::make(), Average::make()])` | `.summarize((Sum::new(), Average::new()))` on a number column, a tuple as with `components`; one summary goes alone, `.summarize(Sum::new())` |

## Filters

Filters are typed by the column that they filter, and [Filter basics](../tables/filter-basics.md) covers what every kind shares.

| Filament 6 | Halogen |
|---|---|
| `TernaryFilter::make('featured')` | `TernaryFilter::new(Product::featured)` |
| `TernaryFilter::make('has_orders')->queries(..)` | `TernaryFilter::query("has_orders").query_with(\|query, user: &User, value\| ..)` |
| `SelectFilter::make('status')->options(..)` | `SelectFilter::new(Product::status).options(ProductStatus::options())` |
| `SelectFilter::make('category')->relationship('category', 'name')` | `SelectFilter::relationship(Product::category, Category::name)` |
| A date range built from `DatePicker`s | `DateFilter::new(Order::placed_at)` |
| `TrashedFilter::make()` | `TrashedFilter::new()` |
| `Filter::make('low_stock')->query(fn ..)` | `QueryFilter::new("low_stock").query_with(\|query, user: &User\| ..)` |
| `QueryBuilder::make()->constraints([..])` | `QueryBuilder::new().constraints((TextConstraint::new(..), NumberConstraint::new(..)))` |
| `->filtersLayout(FiltersLayout::AboveContent)`, `->deferFilters()` | `.filters_layout(FiltersLayout::AboveContent)`; the filters of a popover, a modal or a sheet wait for Apply by default, and `.defer_filters()` makes a layout beside the list wait too |

## Infolists

Entries mirror columns, and [Infolists](../infolists/index.md) covers each one.

| Filament 6 | Halogen |
|---|---|
| `TextEntry::make('total')->money('usd')` | `TextEntry::new(Order::total).money("USD")` |
| `IconEntry`, `ImageEntry`, `ColorEntry`, `CodeEntry`, `KeyValueEntry`, `RepeatableEntry` | The same names |
| `->visible(fn (Order $record) => ..)` | `.visible_with(\|order: &Order\| ..)` or `.visible_for(OrderPolicy::..)`; a hidden entry's value never reaches the page |

## Actions

Actions are types, and [Actions](../actions/index.md) covers their definition, authorization and placement.

| Filament 6 | Halogen |
|---|---|
| `Action::make('ship')->action(fn (Order $record) => ..)` | `#[derive(Action)] struct MarkAsShipped;` with `impl Action<OrderResource>`: `definition`, `authorize`, `handle` |
| `->schema([..])` on an action | `type Input = ShipInput;`, a struct that derives `halogen::Input`, laid out by `.schema((..))` |
| `->recordActions([..])`, `->toolbarActions([..])` | `fn record_actions(actions: Actions<Self>) -> Actions<Self>`, `fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self>` |
| `getHeaderActions()` on each page | `fn index_header_actions`, `create_header_actions`, `edit_header_actions`, `view_header_actions` |
| `BulkAction::make(..)->action(fn (Collection $records) => ..)` | `impl BulkAction<OrderResource>`, whose `handle` takes one record; `BulkCollectionAction` for all at once |
| A header action with no record | `impl ResourceAction<OrderResource>` |
| `->requiresConfirmation()`, `->modalHeading(..)` | `.requires_confirmation()`, `.modal_heading(..)` |
| `->keyBindings(['mod+s'])` | `.key_bindings([KeyBinding::primary(Key::S)])` |
| `Notification::make()->title('Shipped.')->success()->send()` | `ActionResult::success("Shipped.")` |
| `->successRedirectUrl(..)` | `.redirect(url)` on the result |
| `->url(fn ..)->openUrlInNewTab()` | `UrlAction::new("Track parcel").url_with(\|order: &Order\| ..).open_url_in_new_tab()` |
| `->chunkSelectedRecords(100)` in a job | `.queued()`: jobs of 100 records with progress and a notification |
| `->deselectRecordsAfterCompletion()` | `.deselect_records_after_completion()` |
| `EditAction`, `DeleteAction`, `ViewAction`, `CreateAction`, `ReplicateAction`, `RestoreAction`, `ForceDeleteAction`, `DeleteBulkAction`, `RestoreBulkAction`, `ForceDeleteBulkAction` | Built-ins of the same names |
| `AttachAction`, `DetachAction`, `AssociateAction`, `DissociateAction`, `DetachBulkAction`, `DissociateBulkAction` | A relation manager's built-ins of the same names |
| `ExportAction`, `ImportAction`, `ExportBulkAction` | `fn export`, `fn import` in the resource, and `ExportBulkAction` |
| `->formats([ExportFormat::Xlsx, ExportFormat::Csv])`, a class implementing the `ExportFormat` contract | `.formats((Xlsx, Csv))`, each a type that implements `ExportFormat`, the built-in ones and your own |

## Dashboards and widgets

Dashboards and widgets are types too, and [Dashboards and widgets](../widgets/index.md) covers their content.

| Filament 6 | Halogen |
|---|---|
| `class Dashboard extends BaseDashboard` | A type implementing `PanelPage` and `Dashboard`, as Shop's `ShopDashboard`, registered with `.dashboard::<ShopDashboard>()` |
| `Dashboard::getTitle()` falling back to the translated "Dashboard" | The home dashboard's heading, unless its `PanelPage` returns a `title`; a dashboard at a slug of its own needs one |
| `HasFiltersForm`, `filtersForm()` | `type Filters = SalesFilters;` with `fn filters(form: Form<SalesFilters>)` |
| `StatsOverviewWidget` with `Stat::make(..)` | `type Content = StatsOverviewWidget;` with `Stat::new(..)`, `Stat::of(Order::query()).count()`, `Stat::of(Order::query()).sum(Order::total)` |
| `ChartWidget` with `getData()` and Trend | `type Content = ChartWidget;` with `ChartWidget::line()` and `Trend::of(orders, Order::placed_at).sum(Order::total)` |
| `TableWidget` | `type Content = TableWidget<OrderResource>;` |
| `canView()`, `$columnSpan`, `$isLazyLoaded`, `$pollingInterval` | `.visible_for(..)`, `.column_span(2)`, `.eager()`, `.poll(..)` |

## Tests

Tests send requests through `app.halogen()`, and [Testing a panel](../testing/index.md) covers each helper. A record is named by its route key, which for Shop's orders is the number.

| Filament 6 | Halogen |
|---|---|
| `livewire(ListOrders::class)->assertCanSeeTableRecords($orders)` | `app.halogen().index::<OrderResource>().acting_as(&admin).await.assert_halogen().assert_can_see_table_records([&order.number])` |
| `->searchTable('10263')`, `->sortTable(..)`, `->filterTable(..)` | `.search("10263")`, `.sort(Order::placed_at, SortDirection::Desc)`, `.filter(Order::status, ..)` before `.index::<OrderResource>()` |
| `->fillForm([..])->call('create')` | `.store::<CustomerResource>(FormData::new().set(Customer::name, "Ann"))` |
| `->assertHasFormErrors(['email'])` | `.assert_has_form_errors([Customer::email])` |
| `->callAction('ship')` | `.call_action::<OrderResource, MarkAsShipped>(&order.number, ())` |
| `->selectTableRecords(..)->callAction(TestAction::make('ship')->table()->bulk())` | `.call_bulk_action::<OrderResource, MarkSelectedAsShipped>([&a.number, &b.number], ())` |
| `->assertNotified()` | `.assert_notified(Status::Success, "Order #10263 shipped.")` |
| `Filament::setCurrentPanel(..)`, `Filament::setTenant(..)` | `app.halogen().panel::<Wholesale>()`, `.tenant(&store)` |

## Not in Halogen

These Filament capabilities have no matching Halogen declaration. Choose an application-level solution only where its boundary and authorization stay explicit.

| Filament 6 | In Halogen |
|---|---|
| Livewire components and Blade views in the panel | None. The panel is an Inertia app: write a [custom page](../pages/custom-pages.md) or a [custom component](../extending/custom-components.md) for your renderer, or a custom element. |
| `visibleJs()`, `hiddenJs()` and other JavaScript strings | None. Visibility rules are typed expressions that the browser interprets and the server checks again, and nothing runs `eval`. |
| Strict authorization mode | None: every resource is strict. A policy without a method that the resource needs fails to compile. |
| `make:filament-livewire-form`, `-table`, `-schema`, standalone forms and tables outside a panel | None. Forms and tables live in resources, pages and widgets. |
| `make:filament-rich-content-custom-block` | None. Write the `CustomBlock` type by hand. |
| The Spatie plugins and Shield | None. Use Laravel for Rust's policies and your own models. |

## Halogen only

These capabilities rest on Halogen's contract, compiler or SPA boundary, and Filament has no direct counterpart.

| Halogen | Does |
|---|---|
| Typed columns and builders | A field on a column that doesn't exist, or of a type that it can't edit, fails to compile |
| The [boot check](boot-errors.md) | The panel refuses to start, with a list of every misconfiguration |
| [`halogen:doctor`](commands.md#halogendoctor) | Checks the panel against its database: missing columns, indexes and unsafe defaults |
| A renderer chosen as a type | `.renderer::<React>()`, with the bundle embedded in the crate and served from your binary |
| [Custom elements](../extending/custom-elements.md) | Components written once, without a framework, for every renderer |
| [Projection](../resources/authorization.md) | Each page sends only the columns that its fields, columns and entries show |
| [Optimistic actions](../actions/optimistic.md) | `.optimistic(RowPatch::new().set(Order::status, OrderStatus::Shipped))` shows a run's outcome in its rows at once, or `.optimistic_with(\|record\| ..)` from the row as it shows, which sends the row's version; a refused run puts the rows back |
| [Undo](../actions/undo.md) | A toast takes a run back |
| [Stale-save protection](../resources/stale-saves.md) | A save of a record changed since it opened shows a merge instead of overwriting |
| [Smoke tests](../testing/smoke-tests.md) and schema snapshots | One call walks a resource through every page and write as allowed and denied users |
| The [tenant isolation kit](../testing/tenancy.md) | `assert_tenant_isolation` checks that no request reaches another tenant's records |
| [Saved views](../tables/saved-views.md), the [activity log](../resources/activity-log.md), [discussions](../realtime/discussions.md), [collaborative rich text](../realtime/collaborative-editing.md) | Built in, each over a model that `halogen:install` writes |
| The [MCP server](../integrations/mcp-server.md), [HTTP API](../integrations/http-api.md) and [assistant](../integrations/assistant.md) | The same resources, under the same policies, for AI clients and scripts |

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- How-to: [Organize the navigation](../panels/navigation.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Testing helpers and assertions](../testing/reference.md)
