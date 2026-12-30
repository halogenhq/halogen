# Filament Map

Look up a name you know from Filament and find the Halogen name for it.

## Introduction

If you know [Filament 6](https://github.com/filamentphp/filament/tree/6.x/docs), you know most of Halogen's names too. Search this page for a Filament name to find the Halogen name beside it.

For a guided start, read [Coming from Filament](../getting-started/coming-from-filament.md). To see how the names are made, read [Method names](method-names.md).

## First examples

These examples show how a few common lines look:

| In Filament | In Halogen |
|---|---|
| `TextInput::make('name')` | `form.NewTextInput(&p.Name)` |
| `maxLength(255)` | `MaxLength(255)` |
| `label('SKU')` | `Label("SKU")` |
| `components`, `schema` | `form.New` or `Schema`, with the fields as arguments |
| `'customer.name'` | `table.NewTextColumn(&o.Customer.Name)` |
| `Action::make('ship')` | A type with `Definition`, `Authorize` and `Handle` |
| `callAction('ship')` | `CallAction` with `"mark-as-shipped"` |
| `$get('featured')` | `form.Field(&p.Featured).IsTrue()` |
| `getCreateAuthorizationResponse` | The `Create` check of your policy |
| `Heroicon` | `schema.IconShoppingCart` |

## Commands

[Commands](commands.md) explains each of these and its options:

| In Filament | In Halogen |
|---|---|
| `filament:install --panels` | `halogen:install` |
| `make:filament-user` | `make:halogen-user` |
| `make:filament-panel` | `make:halogen-panel` |
| `make:filament-resource Product --generate` | `make:halogen-resource Product`, which always reads the table |
| `make:filament-resource Category --simple` | `make:halogen-resource Category --simple` |
| `make:filament-relation-manager` | `make:halogen-relation-manager` |
| `make:filament-page` | `make:halogen-page` |
| `make:filament-widget` | `make:halogen-widget` |
| `make:filament-cluster` | `make:halogen-cluster` |
| `make:filament-importer`, `make:filament-exporter` | `make:halogen-importer`, `make:halogen-exporter` |
| `make:filament-form-field`, `make:filament-table-column`, `make:filament-infolist-entry` | `make:halogen-component`, with `--column` or `--entry` for the last two |
| `make:filament-theme` | `make:halogen-theme` |
| The plugin skeleton | `make:halogen-plugin StockAlerts --module --repository https://github.com/acme/halogen-stock-alerts` |
| A package of icons | `make:halogen-icon-set Phosphor --repository https://github.com/acme/halogen-phosphor-icons` |
| Publishing the stubs | `halogen:stubs` |
| `filament:check-translations` | Nothing to run. Halogen checks your translations when the application starts. |
| `filament:optimize`, `filament:optimize-clear` | Nothing to run. The panel is part of your binary. |
| `filament:upgrade` | Follow the [upgrade guide](../prologue/upgrade/index.md) |

## Panel

You configure a panel in one place, as you do in a panel provider. [Panel methods](panel-methods.md) lists everything it has.

### Setup and accounts

These methods decide where the panel is and who may sign in:

| In Filament | In Halogen |
|---|---|
| `PanelProvider` | `laravel.Options.Packages` |
| `canAccessPanel` | `halogen.NewPanel("admin", policies.ViewPanel)` |
| `path` | `Path("/admin")` |
| `domain` | `Domain` |
| `id` | The first argument of `NewPanel` |
| `getCurrentPanel` | `panels.CurrentPanel(ctx).ID()` |
| `spa` | Always on |
| `login` | `Login`, `WithoutLogin` |
| `registration`, `passwordReset` | `Registration` with `accounts.NewRegistration`, `PasswordReset` |
| `emailVerification`, `profile` | `EmailVerification`, `Profile` |
| `multiFactorAuthentication` | `MultiFactorAuthentication` with `accounts.NewMultiFactorAuthentication`, `App`, `Email`, `Passkeys` |
| `MultiFactorAuthenticationProvider`, `getManagementSchemaComponents` | `Provider`, `Actions` |
| `resources`, `pages` | `Resources`, `Pages` |
| `discoverResources`, `discoverPages` | `Resources`, `Pages`, with each one |
| `plugin` | `Plugins` |
| The plugin marketplace | The [plugin directory](../plugins/publish-a-plugin.md#list-it-in-the-plugin-directory) |

### Appearance and navigation

These methods change how the panel looks and what its menu shows:

| In Filament | In Halogen |
|---|---|
| `colors` | `Colors`, `Primary` |
| `darkMode(false)`, `defaultThemeMode` | `DefaultThemeMode`, `WithoutThemeSwitcher` |
| `brandName`, `brandLogo`, `brandLogoHeight` | `BrandName`, `BrandLogo`, `BrandLogoHeight` |
| `darkModeBrandLogo`, `favicon` | `DarkModeBrandLogo`, `Favicon` |
| `font` | `Font`, `NewFont`, `URL` |
| `viteTheme` | `Theme` |
| A theme package | `ThemePreset` |
| `navigationGroups` | `NavigationGroups`, `navigation.NewGroup` |
| `NavigationItem`, `url` | `NavigationItems`, `navigation.NewItem`, `URL` |
| `parentItem`, `activeIcon` | `ParentItem`, `ActiveIcon` |
| `navigation` | `NavigationFunc` |
| `topNavigation`, `topbar(false)` | `TopNavigation`, `WithoutTopbar` |
| `navigation(false)`, `breadcrumbs(false)` | `WithoutNavigation`, `WithoutBreadcrumbs` |
| `userMenuItems` | `UserMenuItems`, `NewMenuItem`, `NewActionMenuItem` |
| `sidebarCollapsibleOnDesktop`, `sidebarWidth` | `Sidebar`, `FullyCollapsible`, `WithoutCollapsing`, `Width` |
| `maxContentWidth` | `MaxContentWidth` |
| `FilamentIcon::register` | `Icons`, `schema.IconAlias` |
| A Blade Icons set | `IconSet` |

### Behavior

These methods change how the panel works for everyone:

| In Filament | In Halogen |
|---|---|
| `unsavedChangesAlerts` | On by default. `WithoutUnsavedChangesAlerts` turns it off |
| `databaseTransactions` | `DatabaseTransactions` |
| `databaseNotifications` | `DatabaseNotifications` |
| `globalSearch(false)`, `globalSearchKeyBindings` | `WithoutGlobalSearch`, `GlobalSearchKeyBindings` |
| `globalSearch` | `GlobalSearchProviders` |
| `renderHook` | `RenderHooks`, `schema.RenderHookSidebarNavEnd` |
| `FilamentAsset::register` | `AssetModules` |
| `broadcasting` | `Broadcasting` |
| `FilamentTimezone::set` | `Timezone`, `TimezoneFunc` |

### Tenants

A panel for several stores or teams uses these names. [Tenancy](../users/tenancy.md) explains them:

| In Filament | In Halogen |
|---|---|
| `tenant`, `slugAttribute` | `Tenant[models.Store]()`, `TenantSlugAttribute` |
| `HasTenants`, `getTenants`, `canAccessTenant`, `HasDefaultTenant` | `Tenants`, `CanAccessTenant`, `DefaultTenant` |
| `HasName`, `HasAvatar` | `TenantName`, `TenantAvatarURL` |
| `Filament::getTenant` | `tenancy.Key[int64](ctx)` |
| `tenantRoutePrefix`, `tenantMiddleware` | `TenantRoutePrefix`, `TenantMiddleware` |
| `tenantDomain` | `TenantDomain("{tenant}.example.com")` |
| `tenantRegistration`, `tenantProfile` | `TenantRegistration`, `TenantProfile` |
| `tenantBillingProvider`, `requiresTenantSubscription` | `TenantBillingProvider`, `RequiresTenantSubscription` |
| `$tenantOwnershipRelationshipName` | `TenantOwnershipRelationship` |
| `$isScopedToTenant = false` | `WithoutTenantScope` |

## Resources

You name the user type once, with `panels := halogen.For[models.User]()`. Then you create each resource from `panels`. [Resource methods](resource-methods.md) lists the rest:

| In Filament | In Halogen |
|---|---|
| `Resource`, `$model` | `panels.NewResource`, `Policy` |
| `$recordTitleAttribute`, `$slug` | `RecordTitleAttribute`, `Slug` |
| `$modelLabel`, `$pluralModelLabel` | `ModelLabel`, `PluralModelLabel` |
| `$navigationLabel`, `$navigationIcon`, `$navigationGroup`, `$navigationSort` | `NavigationLabel`, `NavigationIcon`, `NavigationGroup`, `NavigationSort` |
| `$navigationParentItem`, `$activeNavigationIcon` | `NavigationParentItem`, `NavigationActiveIcon` |
| `getNavigationBadge` | `NavigationBadgeFunc` |
| `form` | `Form` |
| `table` | `Table` |
| `infolist` | `Infolist` |
| `getEloquentQuery` | `Scope`, `QueryFunc` |
| `getRelations` | `RelationManagers` |
| `getPages` | A resource has all of its pages. You may [leave some out](../resources/index.md#leaving-out-pages). |
| `ManageRecords` | `Simple` |
| `$parentResource` | `ParentResource` |
| `SoftDeletes` | `SoftDeletes` |
| `getRecordRouteBindingEloquentQuery` without the scope of `SoftDeletes` | Nothing to write. A record in the trash opens on its own pages. |
| `restore`, `forceDelete` | `Restore`, `ForceDelete` |
| `replicate` | `Replicate`, after `View` and `Create` |

### Saving and links

These methods run around a save, and link to the pages of a resource:

| In Filament | In Halogen |
|---|---|
| `beforeCreate`, `afterCreate`, `beforeSave`, `afterSave` | `BeforeCreate`, `AfterCreate`, `BeforeSave`, `AfterSave` |
| `before` and `after` of `DeleteAction` | `BeforeDelete`, `AfterDelete` |
| `mutateFormDataBeforeFill`, `mutateFormDataBeforeCreate`, `mutateFormDataBeforeSave` | `MutateBeforeFill`, `MutateBeforeCreate`, `MutateBeforeSave` |
| `handleRecordCreation`, `handleRecordUpdate` | `CreateRecordFunc`, `SaveRecordFunc`, `DeleteRecordFunc` |
| `getRedirectUrl`, `getCreatedNotification` | `CreatePageRedirectFunc`, `EditPageRedirectFunc`, `CreatedNotificationFunc`, `SavedNotificationFunc` |
| `refreshFormData` | Nothing to call. After an action the page draws its buttons and entries again, and a save of the open form [keeps what the action wrote](../resources/editing-records.md#stale-saves). |
| `resourceCreatePageRedirect`, `resourceEditPageRedirect` | `ResourceCreatePageRedirect`, `ResourceEditPageRedirect` |
| `stickyFormActions`, `$areFormActionsSticky` | `WithoutStickyFormActions`, `Autosave` |
| `getUrl('edit')` | `EditURL` |
| `CreateAction`, `fillForm` | `CreateURL` |
| `getGloballySearchableAttributes`, `getGlobalSearchResultDetails` | `GloballySearchableAttributes`, `GlobalSearchResultDetailsFunc` |
| `getGlobalSearchEloquentQuery` | `ModifyGlobalSearchQueryFunc` |

## Pages and clusters

These names belong to the pages you add beside your resources:

| In Filament | In Halogen |
|---|---|
| `$title`, `$navigationLabel`, `$navigationIcon`, `$shouldRegisterNavigation` | `NewPage`, `NavigationLabel`, `NavigationIcon`, `WithoutNavigation` |
| A page or dashboard of your own | `NewCustomPage`, `NewDashboard` |
| `getHeaderWidgets`, `getFooterWidgets` | `HeaderWidgets`, `FooterWidgets` |
| `getRecordSubNavigation` | `RecordSubNavigation`, `NewSubNavigation` |
| `InteractsWithRecord` | `NewRecordPage` |
| `ManageRelatedRecords` | `Relation` |
| `Cluster`, `$clusterBreadcrumb` | `halogen.NewCluster`, `Breadcrumb` |
| `$cluster` | `Cluster` |

## Forms

Every field is in the `form` package, and its name starts with `New`. For example, `Toggle` is `form.NewToggle`. The columns in `table` and the entries in `entries` follow the same rule.

| In Filament | In Halogen |
|---|---|
| `TextInput`, `required`, `maxLength` | `NewTextInput`, `Required`, `MaxLength` |
| `email`, `tel`, `password`, `revealable` | `Email`, `Tel`, `Password`, `Revealable` |
| `prefix`, `suffix`, `mask` | `Prefix`, `Suffix`, `Mask` |
| `numeric`, `integer`, `step`, `minValue`, `maxValue` | `Numeric`, `Integer`, `Step`, `MinValue`, `MaxValue` |
| `placeholder`, `helperText`, `hiddenLabel`, `inlineLabel` | `Placeholder`, `HelperText`, `HiddenLabel`, `InlineLabel` |
| `Select`, `relationship` | `NewSelect`, `Relationship` |
| `searchable`, `preload` | `Searchable`, `Preload` |
| `createOptionForm`, `editOptionForm` | `CreateOptionForm`, `CreateOptionFormWith`, `EditOptionForm` |
| `Select`, `options` | `NewSelect`, `Options`, `EnumOptions` |
| `options` with a closure that reads `$get` | `OptionsFunc`, which loads them again when [the other field](../forms/select.md#options-that-depend-on-another-field) changes |
| `selectablePlaceholder(false)` | `WithoutSelectablePlaceholder` |
| `HasLabel`, `HasColor`, `HasIcon`, `HasDescription` | The methods `Label`, `Color` and `Icon` of an [enum](../resources/enums.md) |
| A tree of categories | `NewTreeSelect` |
| `MorphToSelect`, `types` | `NewMorphToSelect`, `NewMorphToSelectType` |
| `Toggle`, `Checkbox`, `Radio`, `ToggleButtons`, `CheckboxList` | The same names |
| `inline` on `Radio`, `grouped` on `ToggleButtons` | `Inline`, `Grouped` |
| `DatePicker`, `DateTimePicker`, `TimePicker` | The same names, with `Native` for the pickers of the browser |
| `minDate`, `maxDate` with a closure | `AfterOrEqual`, `BeforeOrEqual` with another field, `AfterDate`, `BeforeDate` with today |
| `Textarea`, `RichEditor`, `MarkdownEditor`, `CodeEditor` | The same names |
| `FileUpload`, `image`, `multiple`, `reorderable` | `NewFileUpload`, `Image`, `Reorderable`. It takes several files when the column holds a list. |
| `acceptedFileTypes`, `maxFiles` | `AcceptedFileTypes`, `MaxFiles` |
| `TagsInput`, `KeyValue`, `ColorPicker`, `Slider`, `Hidden` | The same names |
| `Repeater`, `relationship` | `NewHasManyRepeater` |
| `defaultItems`, `orderColumn`, `extraItemActions` | `DefaultItems`, `OrderColumn`, `ExtraItemActions` |
| `disableOptionsWhenSelectedInSiblingRepeaterItems` | `DistinctSiblingOptions` |
| `Repeater`, `schema` | `NewRepeater`, `Schema` |
| `Builder`, `blocks` | `NewBuilder`, `Block`, `NewBuilderBlock` |
| `Section`, `Fieldset`, `Grid`, `Group`, `Tabs`, `Wizard`, `Flex`, `FusedGroup` | The same names |
| `columns`, `columnSpan` | `Columns`, `ColumnSpan`, `ResponsiveColumnSpan` |
| `columnSpanFull`, `columnStart` | `ColumnSpanFull`, `ColumnStart` |
| `grow(false)` | `WithoutGrow` |
| `__('shop.in_stock')` | `Label` |
| `JsField` | `NewCustomField` |

### State and validation

These methods react to what the user types and check it:

| In Filament | In Halogen |
|---|---|
| `Hidden`, `default` | `NewHidden`, `FillOnCreateFunc` |
| `default` with a closure | `DefaultFunc` |
| `visible` | `VisibleWhen` |
| `hiddenOn`, `disabledOn` | `HiddenOn`, `DisabledOn` |
| `disabled` with `dehydrated` | `ReadOnly`, which shows the value and never saves it. Set it on the server in a [hook](../resources/lifecycle-hooks.md). |
| `live`, `afterStateUpdated` | `Live`, `AfterStateUpdated` |
| `live(onBlur: true)`, `live(debounce: 500)` | `LiveOnBlur`, `LiveDebounced` |
| `suffixAction` | `SuffixAction`, `action.NewFormAction` |
| `unique(ignoreRecord: true)` | `Unique` |
| `rules`, `regex` | `Rules`, `Regex`, `MinLength`, `RulesFunc` |

## Tables

These names belong to the columns and rows of a table:

| In Filament | In Halogen |
|---|---|
| `TextColumn`, `searchable`, `sortable` | `NewTextColumn`, `Searchable`, `Sortable` |
| `TextColumn::make('customer.name')` | `NewTextColumn(&o.Customer.Name)` |
| `badge`, `color`, `icon` | `Badge`, `EnumLabels`, `EnumColors`, `EnumIcons`, `IconFunc` |
| `money` with a closure | `MoneyFunc` |
| `money`, `dateTime`, `since` | `Money("USD")`, `DateTime`, `Since` |
| `date`, `numeric`, `limit`, `placeholder` | `Date`, `Numeric`, `Limit`, `Placeholder` |
| `markdown`, `html`, `copyable`, `tooltip` | `Markdown`, `HTML`, `Copyable`, `Tooltip` |
| `weight`, `alignEnd` | `Weight`, `Alignment(schema.AlignmentEnd)` |
| `toggleable`, `toggleable(isToggledHiddenByDefault: true)`, `toggledHiddenByDefault` | `Toggleable`, `ToggleableHiddenByDefault` |
| `counts` | `NewCountTextColumn` |
| `getStateUsing`, `state` | `NewComputedTextColumn`, `NewLoadedTextColumn` |
| `color`, `description` | `ColorFunc`, `DescriptionFunc` |
| `IconColumn`, `ImageColumn`, `ColorColumn` | The same names |
| `ToggleColumn`, `CheckboxColumn`, `SelectColumn`, `TextInputColumn` | The same names |
| `recordUrl`, `recordUrl(null)` | `RecordURLFunc`, `WithoutRecordURL` |
| `recordClasses`, `striped` | `RecordColorFunc`, `Striped` |
| `stackedOnMobile` | On by default. Turn it off with `WithoutStackedOnMobile`. |
| `summarize` | `Summarize`, `NewSum`, `NewAverage` |
| `ColumnGroup` | `NewColumnGroup` |
| `Split`, `Stack`, `Panel` | `NewSplit`, `NewStack`, `NewPanel` |

### Searching, sorting and selecting

These methods decide which records a table shows and in which order:

| In Filament | In Halogen |
|---|---|
| `searchable(isIndividual: true)` | `SearchableIndividually`, with `search_columns[name]` in the address |
| `searchUsing`, `Scout` | `SearchMode`, `SearchModeFullText`, `SearchModeTrigram`, `SearchFunc` |
| `defaultSort` | `DefaultSort` |
| `sortable` | `NewNamedSort`, `OrderFunc`, `DefaultSortBy` |
| `groups`, `defaultGroup` | `Groups`, `NewGroup`, `Labels`, `DefaultGroup` |
| `getTabs`, `modifyQueryUsing`, `badge` | `Tabs`, `NewTab`, `Filter`, `Scope`, `QueryFunc`, `BadgeCount` |
| `lazyLoadedBadge`, `badgeColor` | `BadgeCount`, `BadgeColor` |
| `paginated`, `paginationMode` | `Paginated`, `CursorPaginate`, `SimplePaginate` |
| `defaultPaginationPageOption` | `DefaultPaginationPageOption` |
| `maxSelectableRecords`, `selectCurrentPageOnly` | `MaxSelectableRecords`, `SelectCurrentPageOnly` |
| `poll('10s')` | `Poll(10 * time.Second)` |
| `persistFiltersInSession` | On by default. Turn it off with `WithoutQueryPersistence`. |
| `records` | `NewStoreResource`, `TableSource` |
| `reorderable` | `Reorderable`, which shows the whole list on one page |

### Filters

These filters narrow a table:

| In Filament | In Halogen |
|---|---|
| `TernaryFilter` | `NewTernaryFilter` |
| `TernaryFilter`, `queries` | `NewQueryTernaryFilter`, `QueryFunc` |
| `SelectFilter`, `options` | `NewSelectFilter`, `Options`, `EnumOptions` |
| `SelectFilter`, `relationship` | `NewRelationshipSelectFilter` |
| A range of dates | `NewDateFilter` |
| `TrashedFilter` | `NewTrashedFilter` |
| `Filter`, `query` | `NewQueryFilter`, `Scope`, `QueryFunc` |
| `QueryBuilder`, `constraints` | `NewQueryBuilder`, `Constraints`, `NewTextConstraint`, `NewNumberConstraint` |
| `BooleanConstraint`, `DateConstraint` | `NewBooleanConstraint`, `NewDateConstraint` |
| `indicateUsing` | `IndicatorsFunc` |
| `filtersLayout`, `deferFilters` | `FiltersLayout`, `FiltersLayoutAboveContent`, `DeferFilters` |

## Infolists

A view page shows these entries:

| In Filament | In Halogen |
|---|---|
| `TextEntry`, `money` | `NewTextEntry`, `Money` |
| `IconEntry`, `ImageEntry`, `ColorEntry` | The same names. A [`FileEntry`](../infolists/file-entry.md) lists files, which Filament leaves to plugins |
| `CodeEntry`, `KeyValueEntry`, `RepeatableEntry` | The same names |
| `visible` | `VisibleFunc`, `VisibleFor` |

## Actions

The built-in actions keep their names, with `New` in front. For example, `EditAction` is `action.NewEditAction`. The other names are close too:

| In Filament | In Halogen |
|---|---|
| `Action`, `action` | `action.NewRecordAction`, `Definition`, `Authorize`, `Handle` |
| `schema` | `action.Definition`, `Schema` |
| `recordActions`, `toolbarActions` | `RecordActions`, `ToolbarActions` |
| `groupedBulkActions` | `ToolbarActions` |
| `ActionGroup` | `NewActionGroup` |
| `getHeaderActions` | `IndexHeaderActions`, `CreateHeaderActions`, `EditHeaderActions`, `ViewHeaderActions` |
| `BulkAction` | `NewBulkAction`, `NewBulkCollectionAction` |
| A header action without a record | `NewResourceAction` |
| `requiresConfirmation`, `modalHeading` | `RequiresConfirmation`, `ModalHeading` |
| `modalDescription`, `modalIcon`, `modalIconColor` | `ModalDescription`, `ModalIcon`, `ModalIconColor` |
| `modalWidth`, `slideOver`, `modalSubmitActionLabel` | `ModalWidth`, `SlideOver`, `ModalSubmitActionLabel` |
| `extraModalFooterActions` | `ExtraFooterAction` |
| `fillForm` | `FillFunc` |
| Entries in the `schema` of a modal | `Content` |
| `visible`, `hidden`, `disabled` with a closure | `VisibleFunc`, `DisabledFunc` |
| `label`, `icon`, `color`, `badge` with a closure | `LabelFunc`, `IconFunc`, `ColorFunc`, `BadgeFunc` |
| `keyBindings` | `KeyBindings`, `NewKeyBinding` |
| `Notification`, `success` | `action.Success` |
| `sendToDatabase` | `SendToDatabase`, `QueueToDatabase` |
| `successRedirectUrl` | `Redirect` |
| `url`, `openUrlInNewTab` | `NewURLAction`, `URLFunc`, `OpenURLInNewTab` |
| `chunkSelectedRecords(100)` | `Queued` |
| `deselectRecordsAfterCompletion` | `DeselectRecordsAfterCompletion` |
| `CreateAction`, `ViewAction`, `EditAction`, `ReplicateAction` | The same names |
| `excludeAttributes`, `mutateRecordDataUsing` | `ExcludedAttributes`, `MutateRecordDataFunc` |
| Related records copied in the `after` of `ReplicateAction` | `CopiedItems` |
| `DeleteAction`, `RestoreAction`, `ForceDeleteAction` | The same names. For selected records, use `DeleteBulkAction`, `RestoreBulkAction` and `ForceDeleteBulkAction`. |
| `AttachAction`, `DetachAction`, `AssociateAction`, `DissociateAction` | The same names. For selected records, use `DetachBulkAction` and `DissociateBulkAction`. |
| `ExportAction`, `ImportAction`, `ExportBulkAction` | `Export`, `Import`, `action.NewExportBulkAction` |
| `ImportColumn`, `requiredMapping`, `example`, `resolveRecord` | `imports.NewColumn`, `RequiredMapping`, `Example`, `ResolveRecord` |
| `formats` | `Formats`, `export.Format`, `xlsx.Workbook`, `export.CSV` |

## Dashboards and widgets

These names belong to a dashboard and what it shows:

| In Filament | In Halogen |
|---|---|
| `Dashboard` | `NewDashboard` |
| `Dashboard::getTitle` | `Title` |
| `HasFiltersForm`, `filtersForm` | `NewDashboard`, `Filters` |
| `StatsOverviewWidget`, `Stat` | `NewStatsOverview`, `NewStat`, `NewStatAggregate`, `Count`, `Sum` |
| `description`, `descriptionIcon`, `chart` of a `Stat` | `Description`, `DescriptionIcon`, `Chart` |
| `InteractsWithPageTable`, `getPageTableQuery` | `TableQuery`, which has the search, the filters and the tab of [the list](../widgets/dashboards.md#resource-widgets) |
| `ChartWidget`, `getData` | `NewLineChart`, `NewTrend` |
| `TableWidget` | `NewTableWidget` |
| `canView`, `$columnSpan`, `$isLazyLoaded`, `$pollingInterval` | `VisibleFor`, `ColumnSpan`, `Eager`, `Poll` |

## Tests

These helpers are in the `halogentest` package. [Testing](../testing/index.md) shows them in use:

| In Filament | In Halogen |
|---|---|
| `livewire` | `halogentest.ReadList` |
| `assertCanSeeTableRecords` | `AssertCanSeeTableRecords` |
| `searchTable`, `sortTable`, `filterTable` | `?search=10263`, `?sort=-placed_at`, `?filter[status]=pending` |
| `fillForm`, `call('create')` | `halogentest.ResourceAt`, `Store` |
| `assertHasFormErrors` | `AssertHasFormErrors` |
| `callAction` | `halogentest.CallAction` |
| `selectTableRecords` | `halogentest.CallBulkAction` |
| `assertNotified` | `halogentest.AssertNotified` |
| `setCurrentPanel`, `setTenant` | Write both in the address you request |

## What works another way

A few parts of Filament have no counterpart with the same name. This is what to use for them:

| In Filament | In Halogen |
|---|---|
| Livewire and Blade | [Pages](../panels/custom-pages.md#custom-pages) and [components](../customization/custom-components.md) of your own |
| `visibleJs`, `hiddenJs` | `VisibleWhen`, `HiddenWhen`, which run in the browser [without JavaScript](../forms/conditional-fields.md) |
| Strict authorization | Always on. Every resource has a [policy](../users/authorization.md). |
| `make:filament-livewire-form`, `make:filament-livewire-table`, `make:filament-livewire-schema` | A resource or a page |
| `make:filament-rich-content-custom-block` | `form.NewCustomBlock` |
| The Spatie plugins and Shield | Plugins from the [directory](https://halogenhq.dev/plugins) |

## What Halogen adds

These features of Halogen have no row above. Each has a page or a section of its own:

| To | Use |
|---|---|
| Catch a wrong field type | The compiler, since a field takes a pointer to a field |
| Catch a mistake before anyone opens the panel | The [checks at startup](.md) |
| Check your database and assets | [`halogen:doctor`](commands.md#halogendoctor) |
| Choose what draws the panel | `Renderer(react.New())`, `Renderer(vue.New())`, `Renderer(svelte.New())` |
| Share a component without a framework | [Custom elements](../customization/custom-elements.md) |
| Keep a value away from some users | [Field authorization](../users/authorization.md#field-authorization) |
| Show a change before the server answers | `Optimistic` or `OptimisticFunc` on [an action](../actions/results-and-undo.md#optimistic) |
| Take back a change | [Undo](../actions/results-and-undo.md#undo) |
| Notice that someone else saved first | [Stale saves](../resources/editing-records.md#stale-saves) |
| Test every page of a resource at once | [Smoke tests](../testing/index.md#smoke-tests), with `AssertResourceSmoke` and `AssertSchemaSnapshot` |
| Test that stores can't see each other | `AssertTenantIsolation`, in [tests with tenants](../testing/actions-and-accounts.md#tenancy) |
| Work together | [Saved views](../tables/tabs-and-saved-views.md#saved-views), [dashboards that each user arranges](../widgets/dashboards.md#layouts), the [activity log](../resources/activity-log.md) and [discussions](../panels/collaboration.md#discussions) |
| Let AI clients and scripts in | The [MCP server](../ai-and-api/mcp-server.md) and the [HTTP API](../ai-and-api/http-api.md) |
