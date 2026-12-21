---
title: Filament to Halogen
description: Translate Filament 6 calls, classes and commands into Halogen's Go builders, field pointers and action types, and find what either side lacks.
type: reference
related:
  - reference/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Find a Filament 6 call in the left column and use the Go declaration beside it. For a whole workflow, read [how the two frameworks compare](../getting-started/coming-from-filament.md).

## The rules of the translation

Keep the concept's name and use Go's grammar around it. A field, a column or an entry takes a pointer into the probe, the zero value of the model that the form, table or infolist function receives. A constructor is `NewX` in its area's package, and an action is a type. A setter's suffix says what it takes: an operation (`On`), an expression (`When`), a function that runs on the server (`Func`), a policy ability (`For`) or a container size (`From`). Laravel's validation names keep their meaning.

Filament is a naming reference, not a spec. A PHP method that takes a value or a closure becomes a family of setters in Halogen, never one method that takes either, so check the signature of the one you pick. A title or a label takes `i18n.Words`: a `string`, or an `i18n.Label` from a catalog. A function that does I/O or reads the request takes `ctx context.Context` first.

| Filament 6 | Halogen |
|---|---|
| `TextInput::make('name')` | `form.NewTextInput(&p.Name)`: constructors are `NewX`, and a field is a pointer into the probe |
| `->maxLength(255)` | `.MaxLength(255)`: setters are exported methods that return the builder |
| `->label('SKU')` | `.Label("SKU")` |
| `->components([...])`, `->schema([...])` | `form.New(...)`, `.Schema(...)`: variadic arguments, so one list mixes fields and layouts |
| `'customer.name'` | `table.NewRelationshipTextColumn(&o.Customer, "name")`: the relation is a field of the probe too |
| `Action::make('ship')` | `MarkAsShipped`, a type with `Definition`, `Authorize` and `Handle`, placed with `action.NewRecordAction(MarkAsShipped{})` |
| `callAction('ship')` | `halogentest.CallAction(browser, record, "mark-as-shipped", input)`: an action's name comes from its type's |
| `fn (Get $get) => $get('featured')` | `form.Field(&p.Featured).IsTrue()`: a typed condition, not a closure |
| `getCreateAuthorizationResponse()` and its siblings | The `Create` function of the resource's `Policy` and its siblings, which the boot requires |
| A Heroicon name | A constant of `schema`: `schema.IconShoppingCart` |

## Commands

Each command runs as `laravel <command>`, and [Console commands](commands.md) lists their flags.

| Filament 6 | Halogen |
|---|---|
| `php artisan filament:install --panels` | `laravel halogen:install` |
| `make:filament-user` | `make:halogen-user` |
| `make:filament-resource Product --generate` | `make:halogen-resource Product --generate` |
| `make:filament-resource Category --simple` | `make:halogen-resource Category --simple` |
| `make:filament-relation-manager CustomerResource orders number` | `make:halogen-relation-manager Customer Orders` |
| `make:filament-page` | `make:halogen-page`, with `--form`, `--read-only`, `--custom`, `--profile`, `--registration`, `--tenant-registration` or `--tenant-profile` |
| `make:filament-widget` | `make:halogen-widget`, with `--stats`, `--chart` or `--table --model Order` |
| `make:filament-cluster` | `make:halogen-cluster`, which writes a `*halogen.Cluster` variable |
| `make:filament-exporter`, `make:filament-importer` | `make:halogen-exporter`, `make:halogen-importer` |
| `make:filament-panel` | `make:halogen-panel` |
| `make:filament-theme` | `make:halogen-theme`, the application's own theme; with `--module`, a theme module that any panel layers with `ThemePreset` |
| `make:filament-form-field`, `make:filament-table-column`, `make:filament-infolist-entry` | `make:halogen-component`, with `--column` or `--entry` |
| A plugin's skeleton | `make:halogen-plugin`, with `--module` |
| An icon set's package | `make:halogen-icon-set`, the repository of an [icon set](../../panels/branding.md#icon-sets) module |
| Publishing stubs | `halogen:stubs` |
| `filament:optimize`, `filament:cache-components`, `filament:assets`, `filament:upgrade` | None: the renderer's assets are embedded in your binary. Build your own themes and asset modules before deployment, and upgrade the panel and its renderer, packages of one module, with `go get halogenhq.dev/halogen/console`. |
| `filament:check-translations` | The boot check: a catalog of `i18n.NewCatalog` needs every key in each panel locale. `Translations` refuses a key that Halogen has no message for, and keeps the English message of a key that it leaves out. |

## Panels

A panel is a value that its builder configures, and [Panels](../../panels/index.md) covers each option.

| Filament 6 | Halogen |
|---|---|
| `class AdminPanelProvider extends PanelProvider` | `func Panel() *halogen.Panel[models.User]`, listed in `laravel.Options.Packages` |
| `$panel->path('admin')` | `.Path("/admin")`, where the default is `/` and the panel's ID |
| `->login()`, `->passwordReset()`, `->emailVerification()`, `->profile()` | A login page by default, which `.Login(page)` replaces and `.WithoutLogin()` removes; `.PasswordReset()`, `.EmailVerification()`, `.Profile(ProfilePage())` |
| `->registration()` | `.Registration(accounts.NewRegistration(..))` |
| `->resources([...])`, `->pages([...])` | `.Resources(Orders(), Customers())`, `.Pages(SettingsPage())` |
| `$title`, `$navigationLabel`, `$navigationIcon`, `$shouldRegisterNavigation` on a page | The title that `halogen.NewPage` takes, then `.NavigationLabel(..)`, `.NavigationIcon(..)` and `.WithoutNavigation()`, which a custom page and a dashboard take too |
| `->plugin(...)` | `.Plugins(reviews.New[models.User]())`, with the plugin's own setters on its value |
| Filament's plugin marketplace | The [plugin directory](../../extending/publish-a-plugin.md#list-it-in-the-plugin-directory), where a listing names the package of each language and the releases it was checked on. The application installs the module with `go get`. |
| A second `PanelProvider` with `->id('wholesale')` | A second `halogen.NewPanel("wholesale", ..)`, listed beside the first |
| `->domain('wholesale.example.com')` | `.Domain("wholesale.example.com")` |
| `Filament::getCurrentPanel()->getId() === 'wholesale'` | `panels.CurrentPanel(ctx).ID() == "wholesale"`, in a request and in the jobs that it dispatches |
| `canAccessPanel()` on the user | The policy function that `halogen.NewPanel("admin", policies.ViewPanel)` takes |
| `->spa()` | Halogen's only mode: the panel is one Inertia app |
| `->colors(['primary' => Color::Indigo])` | `.Colors(halogen.NewColors().Primary("#3654d5"))`, any opaque CSS color |
| `->darkMode(false)`, `->defaultThemeMode(ThemeMode::Dark)` | `.WithoutDarkMode()`, `.DefaultThemeMode(schema.ThemeModeDark)` |
| `->brandLogo()`, `->darkModeBrandLogo()`, `->brandLogoHeight()`, `->favicon()`, `->brandName()` | `.BrandLogo(..)`, `.DarkModeBrandLogo(..)`, `.BrandLogoHeight(..)`, `.Favicon(..)`, `.BrandName(..)` |
| `->font('Inter')` | `.Font(halogen.NewFont("Inter").URL(".."))` |
| `->viteTheme(..)` | `.Theme("/build/halogen/theme.css")`, the stylesheet that `make:halogen-theme` writes and Tailwind compiles |
| A theme package | `.ThemePreset(softtheme.New())`, a theme module whose stylesheet the page links after the panel's `Theme`, so the module's rules win. Several presets layer in the order you add them. |
| `->navigationGroups([...])` | `.NavigationGroups(navigation.NewGroup("Sales").Icon(schema.IconShoppingCart))`, which a resource joins with `NavigationGroup("Sales")` |
| `NavigationItem::make(..)->url(..)` | `.NavigationItems(navigation.NewItem("Storefront").URL(..))` |
| `NavigationItem::make(..)->parentItem(..)`, `->activeIcon(..)` | `navigation.NewItem(..).ParentItem(Products())`, under the item of a resource or a page that the panel registers; `.ActiveIcon(schema.IconShoppingBag)` |
| `->navigation(fn (NavigationBuilder $b) => ..)` | `.NavigationFunc(func(user *models.User) *navigation.Builder { .. })` |
| `->topNavigation()`, `->topbar(false)`, `->navigation(false)`, `->breadcrumbs(false)` | `.TopNavigation()`, `.WithoutTopbar()`, `.WithoutNavigation()`, `.WithoutBreadcrumbs()` |
| `->userMenuItems([...])` | `.UserMenuItems(..)`, with `navigation.NewMenuItem` links and `navigation.NewActionMenuItem(action.NewPanelAction(..))` actions |
| `->sidebarCollapsibleOnDesktop()`, `->sidebarWidth(..)` | `.Sidebar(halogen.NewSidebar()..)`, with `Width`, `FullyCollapsible` and `WithoutCollapsing` |
| `->maxContentWidth(..)` | `.MaxContentWidth(..)` on the panel, a resource or a page |
| `->unsavedChangesAlerts()` | `.UnsavedChangesAlerts()` |
| `->databaseTransactions()` | `.DatabaseTransactions()` |
| `->databaseNotifications()` | `.DatabaseNotifications(store)`, over the store that `halogen:install --notifications` writes |
| `->globalSearch(false)`, `->globalSearchKeyBindings([..])` | `.WithoutGlobalSearch()`, `.GlobalSearchKeyBindings("mod+k", "/")` |
| `->globalSearch(HandbookProvider::class)` | `.GlobalSearchProviders(Handbook{})`, a `halogen.GlobalSearchProvider[models.User]` whose results show beside the resources' rather than in their place |
| `->renderHook(PanelsRenderHook::SIDEBAR_NAV_END, ..)` | `.RenderHooks(panels.NewRenderHook(schema.RenderHookSidebarNavEnd, "Component"))` |
| `FilamentAsset::register([Js::make(..)])` | `.AssetModules(halogen.NewAssetModule(halogen.RendererID("react"), "/build/halogen-extensions/extensions.js"))` |
| `FilamentIcon::register([..])` | `.Icons(map[schema.IconAlias]schema.Icon{schema.IconAliasTablesSearchField: schema.IconTextSearch})` |
| A Blade Icons set, with a service provider that registers an icon for every alias | An [icon set](../../panels/branding.md#icon-sets) module, `.IconSet(phosphoricons.New())`, whose drawings travel with the responses, under the panel's own `Icons` |
| `->multiFactorAuthentication([..])` | `.MultiFactorAuthentication(accounts.NewMultiFactorAuthentication().App(..).Email(..).Passkeys(..))` |
| A `MultiFactorAuthenticationProvider` with `getManagementSchemaComponents()` | `.Provider(..)` with an `accounts.MultiFactorAuthenticationProvider[models.User]`, whose `Actions` adds the user menu actions that set it up and turn it off |
| `->broadcasting()` | `.Broadcasting()` |
| `FilamentTimezone::set(..)` | `.Timezone("Asia/Ho_Chi_Minh")`, or `.TimezoneFunc(func(user *models.User) string { .. })` |

## Tenancy

Tenancy is typed by the tenant's model, and [Tenant boundaries](../../users-and-access/tenancy.md) explains the scope that it adds.

| Filament 6 | Halogen |
|---|---|
| `->tenant(Team::class, slugAttribute: 'slug')` | `.Tenant[models.Store]()` and `.TenantSlugAttribute(func(s *models.Store) *string { return &s.Slug })` |
| `HasTenants`, `getTenants()`, `canAccessTenant()`, `HasDefaultTenant` | `tenancy.HasTenants[models.Store]` on the user, with `Tenants` and `CanAccessTenant`, and `tenancy.HasDefaultTenant[models.Store]` with `DefaultTenant` |
| `HasName`, `HasAvatar` on the tenant | `tenancy.Tenant` with `TenantName`, and `tenancy.HasTenantAvatar` with `TenantAvatarURL` |
| `Filament::getTenant()` | `tenancy.Key[int64](ctx)` |
| `->tenantRoutePrefix(..)`, `->tenantMiddleware([..])` | `.TenantRoutePrefix(..)`, `.TenantMiddleware(..)` |
| `->tenantDomain('{tenant:slug}.example.com')` | `.TenantDomain("{tenant}.example.com")` |
| `->tenantRegistration(..)`, `->tenantProfile(..)` | `.TenantRegistration(page)`, `.TenantProfile(page)` |
| `->tenantBillingProvider(..)`, `->requiresTenantSubscription()` | `.TenantBillingProvider(provider)`, a `tenancy.BillingProvider[models.Store]`, and `.RequiresTenantSubscription()` |
| `$tenantOwnershipRelationshipName`, `$isScopedToTenant = false` | `.TenantOwnershipRelationship(func(c *models.Coupon) *int64 { return &c.StoreID })`, or `.WithoutTenantScope()`, on the resource. The boot refuses a resource that says neither. |

## Resources

A resource is a value of `panels.NewResource[models.Order]()`, whose setters take its form, table, infolist and hooks as functions. [Resources](../../resources/index.md) covers its pages and hooks.

| Filament 6 | Halogen |
|---|---|
| `class OrderResource extends Resource` with `$model` | `func Orders() *halogen.Resource[models.Order, models.User]`, which returns `panels.NewResource[models.Order]().Policy(..)` |
| `$recordTitleAttribute`, `$navigationIcon`, `$navigationGroup`, `$navigationSort`, `$slug`, `$modelLabel`, `$pluralModelLabel` | `.RecordTitleAttribute(func(o *models.Order) *string { return &o.Number })`, `.NavigationIcon(schema.IconShoppingCart)`, `.NavigationGroup("Sales")`, `.NavigationSort(1)`, `.Slug("..")`, `.ModelLabel("..")`, `.PluralModelLabel("..")` |
| `$navigationParentItem`, `$activeNavigationIcon` | `.NavigationParentItem(Products())`, the resource whose item it nests under, and `.NavigationActiveIcon(schema.IconShoppingBag)` |
| `form(Schema $schema)` | `.Form(func(o *models.Order) *form.Form { .. })` |
| `table(Table $table)` | `.Table(func(o *models.Order) *table.Table { .. })` |
| `infolist(Schema $schema)` | `.Infolist(func(o *models.Order) *entries.Infolist { .. })` |
| `getEloquentQuery()` | `.QueryFunc(func(ctx context.Context, query *model.Builder[models.Order], user *models.User) *model.Builder[models.Order] { .. })`, which bounds every read and write |
| `getRelations()` | `.RelationManagers(OrderItemsManager())` |
| `getPages()` with `ListRecords`, `CreateRecord`, `EditRecord`, `ViewRecord` | The list, create, edit and View pages, which `WithoutCreatePage`, `WithoutEditPage` and `WithoutViewPage` leave out |
| `ManageRecords` (a simple resource) | `.Simple()`: the list creates and edits in modals at `?create=1` and `?edit={key}` |
| `beforeCreate()`, `afterCreate()`, `beforeSave()`, `afterSave()` | `.BeforeCreate`, `.AfterCreate`, `.BeforeSave`, `.AfterSave`, `.BeforeDelete`, `.AfterDelete` |
| `mutateFormDataBeforeCreate()`, `mutateFormDataBeforeSave()`, `mutateFormDataBeforeFill()` | `.MutateBeforeCreate`, `.MutateBeforeSave`, `.MutateBeforeFill`, over a typed `*form.FormData[models.Order]` |
| `handleRecordCreation()`, `handleRecordUpdate()` | `.CreateRecordFunc`, `.SaveRecordFunc`, `.DeleteRecordFunc` |
| `getRedirectUrl()`, `getCreatedNotification()` | `.CreatePageRedirectFunc`, `.EditPageRedirectFunc`, `.CreatedNotificationFunc`, `.SavedNotificationFunc` |
| `->resourceCreatePageRedirect('index')`, `->resourceEditPageRedirect('view')` | `.ResourceCreatePageRedirect(halogen.RedirectPageIndex)`, `.ResourceEditPageRedirect(halogen.RedirectPageView)` on the panel |
| `EditRecord::stickyFormActions()`, `$areFormActionsSticky` | Sticky by default; `.WithoutStickyFormActions()` turns it off, and `.Autosave(5 * time.Second)` saves by itself |
| `OrderResource::getUrl('edit', ['record' => $order])` | `Orders().EditURL(ctx, order)` |
| `CreateAction::make()->fillForm([..])` as a link | `Orders().CreateURL(ctx, func(data *form.FormData[models.Order]) { .. })` |
| `getHeaderWidgets()`, `getFooterWidgets()` on a page | `.HeaderWidgets(..)`, `.FooterWidgets(..)`, restricted to some of the resource's pages with the widget's `On` |
| `getGloballySearchableAttributes()`, `getGlobalSearchResultDetails()` | `.GloballySearchableAttributes(func(o *models.Order) []any { return []any{&o.Number} })`, `.GlobalSearchResultDetailsFunc(..)` |
| `getRecordSubNavigation()` | `.RecordSubNavigation(panels.NewSubNavigation[models.Order]()..)` |
| A custom page with `InteractsWithRecord` | `panels.NewRecordPage[PackingSlip, models.Order]("Packing slip")`, a record page, whose form takes file fields like the edit page's |
| `ManageRelatedRecords` | The sub-navigation's `Relation`, a relation page |
| `$parentResource` | `.ParentResource(Orders(), func(i *models.OrderItem) **models.Order { return &i.Order })` |
| `class CatalogCluster extends Cluster` with `$navigationIcon`, `$clusterBreadcrumb` | `halogen.NewCluster("Catalog").NavigationIcon(schema.IconStore).Breadcrumb(..)`, whose title, navigation label and breadcrumb take `i18n.Words` |
| `$cluster = CatalogCluster::class` | `.Cluster(CatalogCluster)` on a resource, a page or a dashboard |
| `SoftDeletes` with `getRecordRouteBindingEloquentQuery()` | `.SoftDeletes(func(p *models.Product) **time.Time { return &p.DeletedAt })` |
| `restore()`, `forceDelete()` on the policy | `Restore` and `ForceDelete` in the resource's `Policy`, required with `SoftDeletes` |

## Forms

Fields take pointers into the model's probe, and [Forms](../../forms/index.md) covers each field and layout.

| Filament 6 | Halogen |
|---|---|
| `TextInput::make('sku')->required()->maxLength(32)` | `form.NewTextInput(&p.SKU).Required().MaxLength(32)` |
| `->email()`, `->tel()`, `->password()->revealable()` | `.Email()`, `.Tel()`, `.Password().Revealable()` |
| `->prefix('$')`, `->suffix('units')`, `->mask(RawJs::make(..))` | `.Prefix("$")`, `.Suffix("units")`, `.Mask(..)` with a `schema.Mask` |
| `Select::make('customer_id')->relationship('customer', 'name')` | `form.NewSelect(&o.CustomerID).Relationship(&o.Customer, "name")` |
| `->searchable()->preload()` | `.Searchable().Preload()` |
| `->createOptionForm([..])`, `->editOptionForm([..])` | `.CreateOptionForm()`, which opens the related resource's form, or `.CreateOptionFormWith(func(c *models.Customer) *form.Form { .. })` with fields of its own; `.EditOptionForm()` edits the selected record in the related resource's form |
| `Select::make('status')->options(OrderStatus::class)` | `form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...)` |
| A tree select over `parent_id` | `form.NewTreeSelect(&p.CategoryID, &p.Category, "name", "parent_id")` |
| `MorphToSelect::make('target')->types([Type::make(Product::class)->titleAttribute('name')])` | `form.NewMorphToSelect(&b.Target, form.NewMorphToSelectType[models.Product]("name"))` |
| `Toggle`, `Checkbox`, `Radio`, `ToggleButtons`, `CheckboxList` | The same names, with `New` |
| `DatePicker`, `DateTimePicker`, `TimePicker` | `form.NewDatePicker`, `form.NewDateTimePicker`, `form.NewTimePicker`, which draw their own calendar unless `.Native()` |
| `Textarea`, `RichEditor`, `MarkdownEditor`, `CodeEditor` | The same names, with `New` |
| `FileUpload::make('images')->image()->multiple()->reorderable()` | `form.NewFileUpload(&p.Images).Image().Reorderable()`, several files on a list field |
| `TagsInput`, `KeyValue`, `ColorPicker`, `Slider`, `Hidden` | The same names, with `New` |
| `Repeater::make('items')->relationship()` | `form.NewHasManyRepeater(&o.Items)` |
| `Repeater::make(..)->schema([..])` over JSON | `form.NewRepeater(&p.Specs).Schema(func(item *models.Spec) []form.Component { .. })` |
| `Builder::make(..)->blocks([..])` | `form.NewBuilder(&p.Content).Block(form.NewBuilderBlock("hero", func(b *Hero) []form.Component { .. }))` |
| `Hidden::make('user_id')->default(auth()->id())` | `form.NewHidden(&o.UserID).FillOnCreateFunc(..)`, which the server writes on create whatever the input holds |
| `->visible(fn (Get $get) => $get('featured'))` | `.VisibleWhen(form.Field(&p.Featured).IsTrue())` |
| `->hiddenOn(Operation::Edit)`, `->disabledOn(..)` | `.HiddenOn(schema.OperationEdit)`, `.DisabledOn(..)` |
| `->live()->afterStateUpdated(fn (Set $set) => ..)` | `.AfterStateUpdated(func(ctx context.Context, state *form.State) error { .. })`, which reads and writes the form's state on the server |
| `->live(onBlur: true)`, `->live(debounce: 500)` | `.LiveOnBlur()`, `.LiveDebounced(500 * time.Millisecond)` |
| `->suffixAction(Action::make(..)..)` | `.SuffixAction(action.NewFormAction(UseCustomerCountry{}))`, a form action type |
| `->unique(ignoreRecord: true)` | `.Unique()`, which ignores the edited record |
| `->rules([..])`, `->regex(..)` | `.Rules(..)` with Laravel Go's rules, `.Regex(..)`, `.MinLength(..)`, and the resource's `RulesFunc` |
| `Section`, `Fieldset`, `Grid`, `Group`, `Tabs`, `Wizard`, `Flex`, `FusedGroup` | The same names, with `New` |
| `->columns(['sm' => 2])`, `->columnSpan(['md' => 2])` | `.Columns(2)`, `.ColumnSpan(2)`, and `.ResponsiveColumnSpan(..)` measured on the container, not the window |
| `__('shop.in_stock')` as a label | `.Label(Text.Label(ShopTextInStock))`, a key of a catalog of `i18n.NewCatalog` |
| A `JsField` or a custom field's view | `form.NewCustomField(&p.Dimensions, "Component")` and your component, registered in an asset module or as a custom element |

## Tables

Columns take pointers into the probe too, and [Tables, queries and filters](../../tables/index.md) covers each column and option.

| Filament 6 | Halogen |
|---|---|
| `TextColumn::make('number')->searchable()->sortable()` | `table.NewTextColumn(&o.Number).Searchable().Sortable()` |
| `TextColumn::make('customer.name')` | `table.NewRelationshipTextColumn(&o.Customer, "name")` |
| `->badge()->color(..)->icon(..)` | `.Badge().Labels(..).Colors(..)`, and `.IconFunc(func(o *models.Order) schema.Icon { .. })` |
| `->money('usd')`, `->dateTime()`, `->since()` | `.Money("USD")`, `.DateTime()`, `.Since()` |
| `->counts('items')` | `table.NewCountTextColumn(&o.Items)` |
| `->color(fn (Order $record) => ..)`, `->description(fn ..)` | `.ColorFunc(..)`, `.DescriptionFunc(..)`, run on the server for each row |
| `IconColumn`, `ImageColumn`, `ColorColumn` | The same names, with `New` |
| `ToggleColumn`, `CheckboxColumn`, `SelectColumn`, `TextInputColumn` | The same names, with `New`, writing through the form field of their name |
| `->searchable(isIndividual: true)` | `.SearchableIndividually()`, read from `search_columns[col]` |
| `->searchUsing(..)`, Scout | `.SearchMode(schema.SearchModeFullText)` or `schema.SearchModeTrigram`, or `.SearchFunc(func(ctx context.Context, query *model.Builder[models.Product], user *models.User, search string) *model.Builder[models.Product] { .. })` |
| `->defaultSort('placed_at', 'desc')` | `.DefaultSort(&o.PlacedAt, table.SortDirectionDesc)` |
| `->sortable(query: fn ..)` | `table.NewNamedSort("name", ..).QueryFunc(func(query *model.Builder[models.Order], direction table.SortDirection) *model.Builder[models.Order] { .. })`, a level of `.DefaultSortBy(..)` |
| `->groups([Group::make('status')])`, `->defaultGroup(..)` | `.Groups(table.NewGroup(&o.Status).Labels(..))`, `.DefaultGroup(..)` |
| `getTabs()` with `Tab::make()->modifyQueryUsing(..)->badge(..)` | `.Tabs(table.NewTab("pending").Filter(&o.Status, models.OrderStatusPending).BadgeCount())`, or a tab's `QueryFunc` |
| `->paginated([10, 25, 50])`, `->paginationMode(PaginationMode::Cursor)` | `.Paginated(10, 25, 50)`, `.CursorPaginate()`, `.SimplePaginate()` |
| `->maxSelectableRecords(..)`, `->selectCurrentPageOnly()` | `.MaxSelectableRecords(..)`, 1,000 unless set; `.SelectCurrentPageOnly()` |
| `->poll('10s')` | `.Poll(10 * time.Second)` |
| `->recordUrl(fn ..)`, `->recordUrl(null)` | `.RecordURLFunc(func(o *models.Order) string { .. })`, `.WithoutRecordURL()` |
| `->recordClasses(..)`, `->striped()` | `.RecordColorFunc(..)`, `.Striped()` |
| `->stackedOnMobile()` | The default: cards on phones, which `.WithoutStackedOnMobile()` turns off |
| `->persistFiltersInSession()` and its siblings | The default: the browser remembers each user's last query, which `.WithoutQueryPersistence()` turns off |
| `->records(fn () => ..)` from an API | `halogen.NewStoreResource` over a `TableSource` of your own records |
| `->reorderable('sort')` | `.Reorderable(&c.Sort)`, authorized by the policy's `Reorder` |
| `->summarize([Sum::make(), Average::make()])` | `.Summarize(table.NewSum(), table.NewAverage())` on a number column |

## Filters

Filters are typed by the field that they filter, and [Filter basics](../../tables/filters.md) covers what every kind shares.

| Filament 6 | Halogen |
|---|---|
| `TernaryFilter::make('featured')` | `table.NewTernaryFilter(&p.Featured)` |
| `TernaryFilter::make('has_orders')->queries(..)` | `table.NewQueryTernaryFilter("has_orders").QueryFunc(..)` |
| `SelectFilter::make('status')->options(..)` | `table.NewSelectFilter(&p.Status).EnumOptions(..)`, or `.Options(..)` |
| `SelectFilter::make('category')->relationship('category', 'name')` | `table.NewRelationshipSelectFilter(&p.Category, "name")` |
| A date range built from `DatePicker`s | `table.NewDateFilter(&o.PlacedAt)` |
| `TrashedFilter::make()` | `table.NewTrashedFilter()` |
| `Filter::make('low_stock')->query(fn ..)` | `table.NewQueryFilter("low_stock").QueryFunc(func(ctx context.Context, query *model.Builder[models.Product], user *models.User) *model.Builder[models.Product] { .. })` |
| `QueryBuilder::make()->constraints([..])` | `table.NewQueryBuilder().Constraints(table.NewTextConstraint(&p.Name), table.NewNumberConstraint(&p.Price))` |
| `->filtersLayout(FiltersLayout::AboveContent)`, `->deferFilters()` | `.FiltersLayout(schema.FiltersLayoutAboveContent)`; the filters of a popover, a modal or a sheet wait for Apply by default, and `.DeferFilters()` makes a layout beside the list wait too |

## Infolists

Entries mirror columns, and [Infolists](../../infolists/index.md) covers each one.

| Filament 6 | Halogen |
|---|---|
| `TextEntry::make('total')->money('usd')` | `entries.NewTextEntry(&o.Total).Money("USD")` |
| `IconEntry`, `ImageEntry`, `ColorEntry`, `CodeEntry`, `KeyValueEntry`, `RepeatableEntry` | The same names, with `New`, in package `entries` |
| `->visible(fn (Order $record) => ..)` | `.VisibleFunc(func(o *models.Order) bool { .. })` or `.VisibleFor(..)` with an ability; a hidden entry's value never reaches the page |

## Actions

Actions are types, and [Actions](../../actions/index.md) covers their definition, authorization and placement.

| Filament 6 | Halogen |
|---|---|
| `Action::make('ship')->action(fn (Order $record) => ..)` | `type MarkAsShipped struct{}` with `Definition`, `Authorize` and `Handle` methods, placed with `action.NewRecordAction` |
| `->schema([..])` on an action | The input type, the second type argument of `action.Definition[models.Order, ShipInput]`, laid out by `.Schema(func(in *ShipInput) []form.Component { .. })` |
| `->recordActions([..])`, `->toolbarActions([..])` | `.RecordActions(..)`, `.ToolbarActions(..)` on the resource |
| `getHeaderActions()` on each page | `.IndexHeaderActions`, `.CreateHeaderActions`, `.EditHeaderActions`, `.ViewHeaderActions` |
| `BulkAction::make(..)->action(fn (Collection $records) => ..)` | `action.NewBulkAction`, whose `Handle` takes one record; `action.NewBulkCollectionAction` for all at once |
| A header action with no record | `action.NewResourceAction` |
| `->requiresConfirmation()`, `->modalHeading(..)` | `.RequiresConfirmation()`, `.ModalHeading(..)` on the definition |
| `->keyBindings(['mod+s'])` | `.KeyBindings(action.NewKeyBinding(action.KeyS).Primary())` |
| `Notification::make()->title('Shipped.')->success()->send()` | `action.Success("Shipped.")`, the result that `Handle` returns |
| `->successRedirectUrl(..)` | `.Redirect(url)` on the result |
| `->url(fn ..)->openUrlInNewTab()` | `action.NewURLAction[models.Order]("Track parcel").URLFunc(..).OpenURLInNewTab()` |
| `->chunkSelectedRecords(100)` in a job | `.Queued()`: jobs of 100 records with progress and a notification |
| `->deselectRecordsAfterCompletion()` | `.DeselectRecordsAfterCompletion()` |
| `EditAction`, `DeleteAction`, `ViewAction`, `CreateAction`, `ReplicateAction`, `RestoreAction`, `ForceDeleteAction`, `DeleteBulkAction`, `RestoreBulkAction`, `ForceDeleteBulkAction` | Built-ins of the same names, as `action.NewEditAction()` |
| `AttachAction`, `DetachAction`, `AssociateAction`, `DissociateAction`, `DetachBulkAction`, `DissociateBulkAction` | A relation manager's built-ins of the same names, as `action.NewAttachAction()` |
| `ExportAction`, `ImportAction`, `ExportBulkAction` | The resource's `Export` and `Import`, and `action.NewExportBulkAction()` |
| `->formats([ExportFormat::Xlsx, ExportFormat::Csv])`, a class implementing the `ExportFormat` contract | `export.New().Formats(xlsx.Workbook{}, export.CSV{})`, each an `export.Format`, the built-in ones and your own |

## Dashboards and widgets

Dashboards and widgets are values and types, and [Dashboards and widgets](../../widgets/index.md) covers their content.

| Filament 6 | Halogen |
|---|---|
| `class Dashboard extends BaseDashboard` | `panels.NewDashboard[struct{}]("")`, as Shop's `ShopDashboard`, registered with `.Dashboards(ShopDashboard())` |
| `Dashboard::getTitle()` falling back to the translated "Dashboard" | The home dashboard's heading, unless `.Title(..)` sets one; a dashboard at a slug of its own needs one |
| `HasFiltersForm`, `filtersForm()` | `panels.NewDashboard[SalesFilters]("sales")` with `.Filters(func(f *SalesFilters) *form.Form { .. })` |
| `StatsOverviewWidget` with `Stat::make(..)` | A widget type whose `Content` returns `widgets.NewStatsOverview(..)`, with `widgets.NewStat(..)` and `widgets.NewStatAggregate(orders).Count(ctx)` or `.Sum(ctx, ..)` |
| `ChartWidget` with `getData()` and Trend | A widget type whose `Content` returns `widgets.NewLineChart()` with `widgets.NewTrend(orders, ..)` |
| `TableWidget` | A widget type whose `Content` returns `widgets.NewTableWidget[models.Order]()` |
| `canView()`, `$columnSpan`, `$isLazyLoaded`, `$pollingInterval` | `.VisibleFor(..)`, `.ColumnSpan(2)`, `.Eager()`, `.Poll(..)` on `widgets.New(ShopOverview{})` |

## Tests

Tests send requests through `laraveltest` and read the pages with `halogentest`, and [Testing a panel](../../test-and-deploy/index.md) covers each helper. A record is named by its route key, which for Shop's orders is the number.

| Filament 6 | Halogen |
|---|---|
| `livewire(ListOrders::class)->assertCanSeeTableRecords($orders)` | `halogentest.ReadList(t, browser.Get("/admin/orders")).AssertCanSeeTableRecords(order.Number)` |
| `->searchTable('10263')`, `->sortTable(..)`, `->filterTable(..)` | The list's query string: `?search=10263`, `?sort=-placed_at`, `?filter[status]=pending` |
| `->fillForm([..])->call('create')` | `halogentest.ResourceAt("/admin/customers").Store(t, browser, map[string]any{"name": "Ann"})` |
| `->assertHasFormErrors(['email'])` | `.AssertHasFormErrors("email")` on the form page that `halogentest.ReadFormPage` reads |
| `->callAction('ship')` | `halogentest.CallAction(browser, "/admin/orders/10263", "mark-as-shipped", nil)` |
| `->selectTableRecords(..)->callAction(TestAction::make('ship')->table()->bulk())` | `halogentest.CallBulkAction(browser, "/admin/orders", "mark-selected-as-shipped", []any{a.Number, b.Number}, nil)` |
| `->assertNotified()` | `halogentest.AssertNotified(t, response, schema.StatusSuccess, "Order #10263 shipped.")` |
| `Filament::setCurrentPanel(..)`, `Filament::setTenant(..)` | The panel's and the tenant's path in the URL, such as `/admin/acme/orders` |

## Not in Halogen

These Filament capabilities have no matching Halogen declaration. Choose an application-level solution only where its boundary and authorization stay explicit.

| Filament 6 | In Halogen |
|---|---|
| Livewire components and Blade views in the panel | None. The panel is an Inertia app: write a [custom page](../../panels/pages.md#custom-pages) or a [custom component](../../extending/custom-components.md) for your renderer, or a custom element. |
| `visibleJs()`, `hiddenJs()` and other JavaScript strings | None. Visibility rules are typed expressions that the browser interprets and the server checks again, and nothing runs `eval`. |
| Strict authorization mode | None: every resource is strict. A policy without a function that the resource needs fails the boot. |
| `make:filament-livewire-form`, `-table`, `-schema`, standalone forms and tables outside a panel | None. Forms and tables live in resources, pages and widgets. |
| `make:filament-rich-content-custom-block` | None. Write the block's config type by hand for `form.NewCustomBlock`. |
| The Spatie plugins and Shield | None. Use Laravel Go's policies and your own models. |

## Halogen only

These capabilities rest on Halogen's contract, its boot checks or its SPA boundary, and Filament has no direct counterpart.

| Halogen | Does |
|---|---|
| Typed fields and builders | A builder over a field of a type that it can't edit fails to compile, and one over a field that isn't a column fails the boot |
| The [boot check](boot-errors.md) | `laravel.New` returns every misconfiguration of the panels at once, and the application doesn't start |
| [`halogen:doctor`](commands.md#halogendoctor) | Checks the panel against its database: missing columns, indexes and unsafe defaults |
| A renderer chosen as a value | `.Renderer(react.New())`, with the bundle embedded in the module and served from your binary |
| [Custom elements](../../extending/custom-elements.md) | Components written once, without a framework, for every renderer |
| [Projection](../../users-and-access/authorization.md) | Each page sends only the columns that its fields, columns and entries show |
| [Optimistic actions](../../actions/results.md) | `.Optimistic(..)` shows a run's outcome in its rows at once, or `.OptimisticFunc(..)` from the row as it shows, which sends the row's version; a refused run puts the rows back |
| [Undo](../../actions/results.md) | A toast takes a run back |
| [Stale-save protection](../../resources/lifecycle-hooks.md) | A save of a record changed since it opened shows a merge instead of overwriting |
| [Smoke tests](../../test-and-deploy/set-up-tests.md#smoke-tests) and schema snapshots | `halogentest.AssertResourceSmoke` walks a resource through every page and write as allowed and denied users |
| The [tenant isolation kit](../../test-and-deploy/test-actions.md#tenancy) | `halogentest.AssertTenantIsolation` checks that no request reaches another tenant's records |
| [Saved views](../../tables/saved-views.md), the [activity log](../../resources/activity-log.md), [discussions](../../panels/collaboration.md#discussions), [collaborative rich text](../../panels/collaboration.md#collaborative-editing) | Built in, each over a store that `halogen:install` writes |
| The [MCP server](../../integrations/mcp-server.md) and the [HTTP API](../../integrations/http-api.md) | The same resources, under the same policies, for AI clients, scripts and other services |

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- How-to: [Organize the navigation](../../panels/navigation.md)
- Testing: [Smoke-test every resource](../../test-and-deploy/set-up-tests.md#smoke-tests)
- Reference: [Testing helpers and assertions](https://pkg.go.dev/halogenhq.dev/halogen/halogentest)
