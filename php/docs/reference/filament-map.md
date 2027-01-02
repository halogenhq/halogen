# Filament Map

Look up a name you know from Filament and find the Halogen name for it.

## Introduction

If you know [Filament 5](https://filamentphp.com/docs/5.x), you know most of Halogen's names too. Search this page for a Filament name to find the Halogen name beside it.

For a guided start, read [Coming from Filament](../getting-started/coming-from-filament.md). To see how the names are made, read [Method names](method-names.md).

## First examples

These examples show how a few common lines look:

| In Filament | In Halogen |
|---|---|
| `TextInput::make('name')` | `TextInput::make($product->name)` |
| `maxLength(255)` | `maxLength(255)` |
| `label('SKU')` | `label('SKU')` |
| `components`, `schema` | `Form::make` or `schema`, with a list of the fields |
| `'customer.name'` | `TextColumn::relationship($order->customer->name)` |
| `Action::make('ship')` | A class that extends `Halogen\Action\Action` |
| `callAction('ship')` | `callAction(MarkAsShipped::class, $order)` |
| `$get('featured')` | `field($product->featured)->isTrue()` |
| `getCreateAuthorizationResponse` | The `create` check of your policy |
| `Heroicon` | `Icon::ShoppingCart` |

## Commands

[Commands](commands.md) explains each of these and its options:

| In Filament | In Halogen |
|---|---|
| `filament:install --panels` | `halogen:install` |
| `make:filament-user` | `make:halogen-user` |
| `make:filament-panel` | `halogen:install warehouse` |
| `make:filament-resource Product --generate` | `make:halogen-resource Product`, which always reads the table |
| `make:filament-resource Category --simple` | `make:halogen-resource Category --simple` |
| `make:filament-relation-manager` | `make:halogen-relation-manager` |
| `make:filament-page` | `make:halogen-page` |
| `make:filament-widget` | `make:halogen-widget` |
| `make:filament-cluster` | `make:halogen-cluster` |
| `make:filament-importer`, `make:filament-exporter` | `make:halogen-importer`, `make:halogen-exporter` |
| `make:filament-form-field`, `make:filament-table-column`, `make:filament-infolist-entry` | `make:halogen-component`, with `--column` or `--entry` for the last two |
| `make:filament-theme` | `make:halogen-theme` |
| The plugin skeleton | `make:halogen-plugin StockAlerts --package --repository https://github.com/acme/halogen-stock-alerts` |
| A package of icons | [An icon set](../panels/appearance.md#icon-sets), in a package that you write |
| Publishing the stubs | `vendor:publish --tag=halogen-stubs` |
| `filament:check-translations` | `halogen:doctor`, which lists the labels that a language leaves in English |
| `filament:optimize`, `filament:optimize-clear` | `halogen:cache`, `halogen:clear`. Laravel's `optimize` and `optimize:clear` run them too. |
| `filament:upgrade` | `vendor:publish --tag=halogen-assets --force` |

## Panel

You configure a panel in one place, as you do in a panel provider. [Panel methods](panel-methods.md) lists everything it has.

### Setup and accounts

These methods decide where the panel is and who may sign in:

| In Filament | In Halogen |
|---|---|
| `PanelProvider` | `Halogen\PanelProvider`, whose `panel` method takes nothing and returns `Panel::make('admin')` |
| `canAccessPanel` | `accessFor('open-admin')`, with an ability of Laravel's gate |
| `path` | `path('/admin')` |
| `domain` | `domain` |
| `id` | The argument of `Panel::make` |
| `getCurrentPanel` | `CurrentPanel::is('warehouse')`, `CurrentPanel::id()` |
| `spa` | Always on |
| `login` | `login`, `withoutLogin` |
| `registration`, `passwordReset` | `registration`, `passwordReset` |
| `emailVerification`, `profile` | `emailVerification`, `profile` |
| `multiFactorAuthentication` | `multiFactorAuthentication` with `MultiFactorAuthentication::make`, `app`, `email`, `passkeys` |
| `MultiFactorAuthenticationProvider`, `getManagementSchemaComponents` | `provider`, `actions` |
| `resources`, `pages` | `resources`, `pages` |
| `discoverResources`, `discoverPages` | `discover` |
| `plugin` | `plugins` |
| The plugin marketplace | The [plugin directory](../plugins/publish-a-plugin.md#list-it-in-the-plugin-directory) |

### Appearance and navigation

These methods change how the panel looks and what its menu shows:

| In Filament | In Halogen |
|---|---|
| `colors` | `colors`, `primary` |
| `darkMode(false)`, `defaultThemeMode` | `defaultThemeMode`, `withoutThemeSwitcher` |
| `brandName`, `brandLogo`, `brandLogoHeight` | `brandName`, `brandLogo`, `brandLogoHeight` |
| `darkModeBrandLogo`, `favicon` | `darkModeBrandLogo`, `favicon` |
| `font` | `font`, `Font::make`, `url` |
| `viteTheme` | `theme` |
| A theme package | `themePreset` |
| `navigationGroups` | `navigationGroups`, `NavigationGroup` |
| `NavigationItem`, `url` | `navigationItems`, `NavigationItem`, `url` |
| `parentItem`, `activeIcon` | `parentItem`, `activeIcon` |
| `navigation` | `navigationUsing` |
| `topNavigation`, `topbar(false)` | `topNavigation`, `withoutTopbar` |
| `navigation(false)`, `breadcrumbs(false)` | `withoutNavigation`, `withoutBreadcrumbs` |
| `userMenuItems` | `userMenuItems`, `MenuItem::make`, `MenuItem::action` |
| `sidebarCollapsibleOnDesktop`, `sidebarWidth` | `sidebar`, `fullyCollapsible`, `withoutCollapsing`, `width` |
| `maxContentWidth` | `maxContentWidth` |
| `FilamentIcon::register` | `icon`, `IconAlias` |
| A Blade Icons set | `iconSet` |

### Behavior

These methods change how the panel works for everyone:

| In Filament | In Halogen |
|---|---|
| `unsavedChangesAlerts` | On by default. `withoutUnsavedChangesAlerts` turns it off |
| `databaseTransactions` | Always on, for each write with its hooks |
| `databaseNotifications` | `databaseNotifications` |
| `globalSearch(false)`, `globalSearchKeyBindings` | `withoutGlobalSearch`, `globalSearchKeyBindings` |
| `globalSearch` | `globalSearchProviders` |
| `renderHook` | `renderHooks`, `RenderHook::SidebarNavEnd` |
| `FilamentAsset::register` | `assetModules` |
| `broadcasting` | `broadcasting` |
| `FilamentTimezone::set` | `timezone`, `timezoneUsing` |

### Tenants

A panel for several stores or teams uses these names. [Tenancy](../users/tenancy.md) explains them:

| In Filament | In Halogen |
|---|---|
| `tenant`, `slugAttribute` | `tenant(Store::class)`, `slugAttribute` |
| `HasTenants`, `getTenants`, `canAccessTenant`, `HasDefaultTenant` | `HasTenants`, `panelTenants`, `canAccessTenant`, `HasDefaultTenant` |
| `HasName`, `HasAvatar` | `Tenant`, `tenantName`, `HasTenantAvatar`, `tenantAvatarUrl` |
| `Filament::getTenant` | `app(CurrentTenant::class)->get()` |
| `tenantRoutePrefix`, `tenantMiddleware` | `tenantRoutePrefix`, `tenantMiddleware` |
| `tenantDomain` | `tenantDomain('{tenant}.example.com')` |
| `tenantRegistration`, `tenantProfile` | `tenantRegistration`, `tenantProfile` |
| `tenantBillingProvider`, `requiresTenantSubscription` | `tenantBillingProvider`, `requiresTenantSubscription` |
| `$tenantOwnershipRelationshipName` | `tenantOwnershipRelationship` |
| `$isScopedToTenant = false` | `isScopedToTenant`, a method that returns `false` |

## Resources

A resource extends `Halogen\Resource`, as in Filament, but its methods aren't static. What Filament keeps in a static property, such as `$navigationLabel`, is a method here. The icon, the group and the place in the sidebar are in the attribute `#[Navigation]`, and the address is in `#[Slug]`. Only `$model` stays a property, and a `PostResource` for `App\Models\Post` doesn't need it. [Resource methods](resource-methods.md) lists the rest:

| In Filament | In Halogen |
|---|---|
| `Resource`, `$model` | `Resource`, `$model` |
| `$recordTitleAttribute`, `$slug` | `recordTitle`, `#[Slug]` |
| `$modelLabel`, `$pluralModelLabel` | `modelLabel`, `pluralModelLabel` |
| `$navigationLabel`, `$navigationIcon`, `$navigationGroup`, `$navigationSort` | `navigationLabel`, and `#[Navigation]` for the icon, the group and the sort |
| `$navigationParentItem`, `$activeNavigationIcon` | `navigationParentItem`, `navigationActiveIcon` |
| `getNavigationBadge` | `navigationBadge`, from the interface `HasNavigationBadge` |
| `form` | `form` |
| `table` | `table` |
| `infolist` | `infolist` |
| `getEloquentQuery` | `query` |
| `getRelations` | `relationManagers` |
| `getPages` | A resource has all of its pages. You may [leave some out](../resources/index.md#leaving-out-pages) with `hasCreatePage`, `hasEditPage` and `hasViewPage`. |
| `ManageRecords` | `isSimple` |
| `$parentResource` | `parentRelationship` |
| `SoftDeletes` | The same trait, which Halogen finds on your model |
| `getRecordRouteBindingEloquentQuery` without the scope of `SoftDeletes` | Nothing to write. A record in the trash opens on its own pages. |
| `restore`, `forceDelete` | `restore`, `forceDelete` |
| `replicate` | `replicate`, after `view` and `create` |

### Saving and links

These methods run around a save, and link to the pages of a resource:

| In Filament | In Halogen |
|---|---|
| `beforeCreate`, `afterCreate`, `beforeSave`, `afterSave` | The same names, on the resource |
| `before` and `after` of `DeleteAction` | `beforeDelete`, `afterDelete` |
| `mutateFormDataBeforeFill`, `mutateFormDataBeforeCreate`, `mutateFormDataBeforeSave` | `mutateBeforeFill`, `mutateBeforeCreate`, `mutateBeforeSave` |
| `handleRecordCreation`, `handleRecordUpdate` | `createRecord`, `saveRecord`, `deleteRecord` |
| `getRedirectUrl`, `getCreatedNotification` | `createPageRedirect`, `editPageRedirect`, `createdNotification`, `savedNotification` |
| `refreshFormData` | Nothing to call. After an action the page draws its buttons and entries again, and a save of the open form [keeps what the action wrote](../resources/editing-records.md#stale-saves). |
| `resourceCreatePageRedirect`, `resourceEditPageRedirect` | `resourceCreatePageRedirect`, `resourceEditPageRedirect` |
| `stickyFormActions`, `$areFormActionsSticky` | `hasStickyFormActions`, `autosave` |
| `getUrl('edit')` | `editUrl` |
| `CreateAction`, `fillForm` | `createUrl` |
| `getGloballySearchableAttributes`, `getGlobalSearchResultDetails` | `globalSearch`, with `GlobalSearch::make` and `detailsUsing` |
| `getGlobalSearchEloquentQuery` | `queryUsing` on `GlobalSearch` |

## Pages and clusters

These names belong to the pages you add beside your resources:

| In Filament | In Halogen |
|---|---|
| `$title`, `$navigationLabel`, `$navigationIcon`, `$shouldRegisterNavigation` | `title`, `navigationLabel`, `#[Navigation]`, `hasNavigation` |
| A page or dashboard of your own | `Page`, `FormPage`, `CustomPage`, `Dashboard` |
| `getHeaderWidgets`, `getFooterWidgets` | `headerWidgets`, `footerWidgets` |
| `getRecordSubNavigation` | `recordSubNavigation`, `SubNavigationPage` |
| `InteractsWithRecord` | `RecordPage`, `RecordFormPage` |
| `ManageRelatedRecords` | `SubNavigationPage::relation` |
| `Cluster`, `$clusterBreadcrumb` | `Halogen\Cluster`, `breadcrumb` |
| `$cluster` | `cluster` |

## Forms

Every field is in the `Halogen\Form` namespace, under the name it has in Filament. Look at your imports when you move a form, because a class of Filament has the same short name.

| In Filament | In Halogen |
|---|---|
| `TextInput`, `required`, `maxLength` | `TextInput`, `required`, `maxLength` |
| `email`, `tel`, `password`, `revealable` | `email`, `tel`, `password`, `revealable` |
| `prefix`, `suffix`, `mask` | `prefix`, `suffix`, `mask` |
| `numeric`, `integer`, `step`, `minValue`, `maxValue` | `numeric`, `integer`, `step`, `minValue`, `maxValue` |
| `placeholder`, `helperText`, `hiddenLabel`, `inlineLabel` | `placeholder`, `helperText`, `hiddenLabel`, `inlineLabel` |
| `Select`, `relationship` | `Select::relationship` |
| `searchable`, `preload` | `searchable`, `preload` |
| `createOptionForm`, `editOptionForm` | `createOptionForm`, `createOptionFormUsing`, `editOptionForm` |
| `Select`, `options` | `Select::make`, `options`, `Select::enum` |
| `options` with a closure that reads `$get` | `optionsUsing`, which loads them again when [the other field](../forms/select.md#options-that-depend-on-another-field) changes |
| `selectablePlaceholder(false)` | `withoutSelectablePlaceholder` |
| `HasLabel`, `HasColor`, `HasIcon`, `HasDescription` | `HasLabel`, `HasColor` and `HasIcon` on an [enum](../resources/enums.md), and `descriptions` on the field |
| A tree of categories | `TreeSelect::relationship` |
| `MorphToSelect`, `types` | `MorphToSelect`, `MorphType` |
| `Toggle`, `Checkbox`, `Radio`, `ToggleButtons`, `CheckboxList` | The same names |
| `inline` on `Radio`, `grouped` on `ToggleButtons` | `inline`, `grouped` |
| `DatePicker`, `DateTimePicker`, `TimePicker` | The same names, with `native` for the pickers of the browser |
| `minDate`, `maxDate` with a closure | `afterOrEqual`, `beforeOrEqual` with another field, `afterDate`, `beforeDate` with today |
| `Textarea`, `RichEditor`, `MarkdownEditor`, `CodeEditor` | The same names |
| `FileUpload`, `image`, `multiple`, `reorderable` | `FileUpload`, `image`, `reorderable`. It takes several files when the column holds a list. |
| `acceptedFileTypes`, `maxFiles` | `acceptedFileTypes`, `maxFiles` |
| `TagsInput`, `KeyValue`, `ColorPicker`, `Slider`, `Hidden` | The same names |
| `Repeater`, `relationship` | `Repeater::hasMany` |
| `defaultItems`, `orderColumn`, `extraItemActions` | `defaultItems`, `orderColumn`, `extraItemActions` |
| `disableOptionsWhenSelectedInSiblingRepeaterItems` | `distinctSiblingOptions` |
| `Repeater`, `schema` | `Repeater::make`, with a class for the item |
| `Builder`, `blocks` | `Builder`, `blocks`, `BuilderBlock` |
| `Section`, `Fieldset`, `Grid`, `Group`, `Tabs`, `Wizard`, `Flex`, `FusedGroup` | The same names |
| `columns`, `columnSpan` | `columns`, `columnSpan` |
| `columnSpanFull`, `columnStart` | `columnSpanFull`, `columnStart` |
| `grow(false)` | `withoutGrow` |
| `__('shop.in_stock')` | `label` |
| `JsField` | `CustomField` |

### State and validation

These methods react to what the user types and check it:

| In Filament | In Halogen |
|---|---|
| `Hidden`, `default` | `Hidden`, `default` |
| `default` with a closure | `defaultUsing` |
| `visible` | `visibleWhen` |
| `hiddenOn`, `disabledOn` | `hiddenOn`, `disabledOn` |
| `disabled` with `dehydrated` | `readOnly`, which shows the value and never saves it. Set it on the server in a [hook](../resources/lifecycle-hooks.md). |
| `live`, `afterStateUpdated` | `afterStateUpdated` |
| `live(onBlur: true)`, `live(debounce: 500)` | `liveOnBlur`, `liveDebounced` |
| `suffixAction` | `suffixAction`, with a class that extends `FormAction` |
| `unique(ignoreRecord: true)` | `unique` |
| `rules`, `regex` | `rules`, `regex`, `minLength` |

## Tables

These names belong to the columns and rows of a table:

| In Filament | In Halogen |
|---|---|
| `TextColumn`, `searchable`, `sortable` | `TextColumn`, `searchable`, `sortable` |
| `TextColumn::make('customer.name')` | `TextColumn::relationship` |
| `badge`, `color`, `icon` | `badge`, `TextColumn::enum`, `colors`, `icons`, `iconUsing` |
| `money` with a closure | `moneyUsing` |
| `money`, `dateTime`, `since` | `money('USD')`, `dateTime`, `since` |
| `date`, `numeric`, `limit`, `placeholder` | `date`, `numeric`, `limit`, `placeholder` |
| `markdown`, `html`, `copyable`, `tooltip` | `markdown`, `html`, `copyable`, `tooltip` |
| `weight`, `alignEnd` | `weight`, `alignment(Alignment::End)` |
| `toggleable`, `toggleable(isToggledHiddenByDefault: true)`, `toggledHiddenByDefault` | `toggleable`, `toggleableHiddenByDefault` |
| `counts` | `TextColumn::count` |
| `getStateUsing`, `state` | `TextColumn::computed`, `TextColumn::loaded` |
| `color`, `description` | `colorUsing`, `description`, `descriptionUsing` |
| `IconColumn`, `ImageColumn`, `ColorColumn` | The same names |
| `ToggleColumn`, `CheckboxColumn`, `SelectColumn`, `TextInputColumn` | The same names |
| `recordUrl`, `recordUrl(null)` | `recordUrlUsing`, `withoutRecordUrl` |
| `recordClasses`, `striped` | `recordColorUsing`, `striped` |
| `stackedOnMobile` | On by default. Turn it off with `withoutStackedOnMobile`. |
| `summarize` | `summarize`, `Sum`, `Average` |
| `ColumnGroup` | `ColumnGroup` |
| `Split`, `Stack`, `Panel` | `Split`, `Stack`, `Panel` |

### Searching, sorting and selecting

These methods decide which records a table shows and in which order:

| In Filament | In Halogen |
|---|---|
| `searchable(isIndividual: true)` | `searchableIndividually`, with `search_columns[name]` in the address |
| `searchUsing`, `Scout` | `searchMode`, `SearchMode::FullText`, `SearchMode::Trigram`, `searchUsing`, `searchEngine` |
| `defaultSort` | `defaultSort`, `defaultSortBy` |
| `sortable` | `Sort::using` |
| `groups`, `defaultGroup` | `groups`, `Group`, `labels`, `defaultGroup` |
| `getTabs`, `modifyQueryUsing`, `badge` | `tabs`, `Tab`, `filter`, `queryUsing`, `badgeCount` |
| `lazyLoadedBadge`, `badgeColor` | `badgeCount`, `badgeColor` |
| `paginated`, `paginationMode` | `paginated`, `cursorPaginate`, `simplePaginate` |
| `defaultPaginationPageOption` | `defaultPaginationPageOption` |
| `maxSelectableRecords`, `selectCurrentPageOnly` | `maxSelectableRecords`, `selectCurrentPageOnly` |
| `poll('10s')` | `poll(10)` |
| `persistFiltersInSession` | On by default. Turn it off with `withoutQueryPersistence`. |
| `records` | `recordStore`, `TableSource` |
| `reorderable` | `reorderable`, which shows the whole list on one page |

### Filters

These filters narrow a table:

| In Filament | In Halogen |
|---|---|
| `TernaryFilter` | `TernaryFilter::make` |
| `TernaryFilter`, `queries` | `TernaryFilter::query`, `queryUsing` |
| `SelectFilter`, `options` | `SelectFilter`, `options`, `SelectFilter::enum` |
| `SelectFilter`, `relationship` | `SelectFilter::relationship` |
| A range of dates | `DateFilter` |
| `TrashedFilter` | `TrashedFilter` |
| `Filter`, `query` | `QueryFilter`, `queryUsing` |
| `QueryBuilder`, `constraints` | `QueryBuilder`, `constraints`, `TextConstraint`, `NumberConstraint` |
| `BooleanConstraint`, `DateConstraint` | `BooleanConstraint`, `DateConstraint` |
| `indicateUsing` | `indicatorsUsing` |
| `filtersLayout`, `deferFilters` | `filtersLayout`, `FiltersLayout::AboveContent`, `deferFilters` |

## Infolists

A view page shows these entries:

| In Filament | In Halogen |
|---|---|
| `TextEntry`, `money` | `TextEntry`, `money` |
| `IconEntry`, `ImageEntry`, `ColorEntry` | The same names. A [`FileEntry`](../infolists/file-entry.md) lists files, which Filament leaves to plugins |
| `CodeEntry`, `KeyValueEntry`, `RepeatableEntry` | The same names |
| `visible` | `visibleUsing`, `visibleFor` |

## Actions

The built-in actions keep their names, in the `Halogen\Action` namespace. The other names are close too:

| In Filament | In Halogen |
|---|---|
| `Action`, `action` | `Action`, `ability`, `handle` |
| `schema` | `Input`, and `schema` in `definition` |
| `recordActions`, `toolbarActions` | `recordActions`, `toolbarActions` |
| `groupedBulkActions` | `toolbarActions` |
| `ActionGroup` | `ActionGroup` |
| `getHeaderActions` | `indexHeaderActions`, `createHeaderActions`, `editHeaderActions`, `viewHeaderActions` |
| `BulkAction` | `BulkAction`, `BulkCollectionAction` |
| A header action without a record | `ResourceAction` |
| `requiresConfirmation`, `modalHeading` | `requiresConfirmation`, `modalHeading` |
| `modalDescription`, `modalIcon`, `modalIconColor` | `modalDescription`, `modalIcon`, `modalIconColor` |
| `modalWidth`, `slideOver`, `modalSubmitActionLabel` | `modalWidth`, `slideOver`, `modalSubmitActionLabel` |
| `extraModalFooterActions` | `extraFooterAction` |
| `fillForm` | `fillUsing` |
| Entries in the `schema` of a modal | `content` |
| `visible`, `hidden`, `disabled` with a closure | `visibleUsing`, `disabledUsing` |
| `label`, `icon`, `color`, `badge` with a closure | `labelUsing`, `iconUsing`, `colorUsing`, `countBadgeUsing` |
| `keyBindings` | `keyBindings`, `KeyBinding::make` |
| `Notification`, `success` | `ActionResult::success` |
| `sendToDatabase` | `sendToDatabase`, `queueToDatabase` |
| `successRedirectUrl` | `redirect` |
| `url`, `openUrlInNewTab` | `UrlAction`, `urlUsing`, `openUrlInNewTab` |
| `chunkSelectedRecords(100)` | `queued` |
| `deselectRecordsAfterCompletion` | `deselectRecordsAfterCompletion` |
| `CreateAction`, `ViewAction`, `EditAction`, `ReplicateAction` | The same names |
| `excludeAttributes`, `mutateRecordDataUsing` | `excludedAttributes`, `mutateRecordDataUsing` |
| Related records copied in the `after` of `ReplicateAction` | `copiedItems` |
| `DeleteAction`, `RestoreAction`, `ForceDeleteAction` | The same names. For selected records, use `DeleteBulkAction`, `RestoreBulkAction` and `ForceDeleteBulkAction`. |
| `AttachAction`, `DetachAction`, `AssociateAction`, `DissociateAction` | The same names. For selected records, use `DetachBulkAction` and `DissociateBulkAction`. |
| `ExportAction`, `ImportAction`, `ExportBulkAction` | `export`, `import`, `ExportBulkAction` |
| `ImportColumn`, `requiredMapping`, `example`, `resolveRecord` | `ImportColumn`, `requiredMapping`, `example`, `resolveRecord` |
| `formats` | `formats`, `Halogen\Export\Format`, `Xlsx`, `Csv` |

## Dashboards and widgets

These names belong to a dashboard and what it shows:

| In Filament | In Halogen |
|---|---|
| `Dashboard` | `Dashboard`, whose empty `#[Slug('')]` makes it the home page |
| `Dashboard::getTitle` | `title` |
| `HasFiltersForm`, `filtersForm` | `filtersForm`, with a class for `$filters` |
| `StatsOverviewWidget`, `Stat` | `StatsOverviewWidget`, `Stat::make`, `Stat::count`, `Stat::sum` |
| `description`, `descriptionIcon`, `chart` of a `Stat` | `description`, `descriptionIcon`, `chart` |
| `InteractsWithPageTable`, `getPageTableQuery` | `tableQuery`, which has the search, the filters and the tab of [the list](../widgets/dashboards.md#resource-widgets) |
| `ChartWidget`, `getData` | `ChartWidget`, `Chart::line`, `Trend::of` |
| `TableWidget` | `TableWidget` |
| `canView`, `$columnSpan`, `$isLazyLoaded`, `$pollingInterval` | `Widget::make`, then `visibleFor`, `columnSpan`, `eager`, `poll` |

## Tests

Use the `Halogen\Testing\InteractsWithPanels` trait in your tests. It works with Pest and with PHPUnit. [Testing](../testing/index.md) shows them in use:

| In Filament | In Halogen |
|---|---|
| `livewire` | `$this->panel()->resource(OrderResource::class)->index()` |
| `assertCanSeeTableRecords` | `assertCanSeeTableRecords` |
| `searchTable`, `sortTable`, `filterTable` | `search`, `sort`, `filter` |
| `fillForm`, `call('create')` | `store` |
| `assertHasFormErrors` | `assertInvalid` |
| `callAction` | `callAction` |
| `selectTableRecords` | `callBulkAction` |
| `assertNotified` | `assertNotified` |
| `setCurrentPanel`, `setTenant` | The arguments of `$this->panel()` |

## What works another way

A few parts of Filament have no counterpart with the same name. This is what to use for them:

| In Filament | In Halogen |
|---|---|
| Livewire and Blade | [Pages](../panels/custom-pages.md#custom-pages) and [components](../customization/custom-components.md) of your own |
| `visibleJs`, `hiddenJs` | `visibleWhen`, `hiddenWhen`, which run in the browser [without JavaScript](../forms/conditional-fields.md) |
| Strict authorization | Always on. Every resource has a [policy](../users/authorization.md). |
| `make:filament-livewire-form`, `make:filament-livewire-table`, `make:filament-livewire-schema` | A resource or a page |
| `make:filament-rich-content-custom-block` | `CustomBlock` |
| The Spatie plugins and Shield | Plugins from the [directory](https://halogenhq.dev/plugins) |

Three habits change as well:

- **Finding your classes.** One method, `discover`, finds the resources and the pages of a directory. You name the widgets in `widgets` or on their dashboard.
- **Closures.** In Filament, most methods take a closure that sees the record or the form. In Halogen, use the method whose name ends in `Using` or `When` for that.
- **Fields without a column.** A field takes a column of your model. Use `$order->input('notify')` for a [value that you don't save](../forms/fields.md#extra-inputs).

## What Halogen adds

These features of Halogen have no row above. Each has a page or a section of its own:

| To | Use |
|---|---|
| Catch a wrong field type | PHPStan and the test of your panel, since a field takes the column of the model |
| Catch a mistake before anyone opens the panel | The [checks at startup](error-messages.md) |
| Check your database and assets | [`halogen:doctor`](commands.md#halogendoctor) |
| Choose what draws the panel | `renderer(React::class)`, `renderer(Vue::class)`, `renderer(Svelte::class)` |
| Share a component without a framework | [Custom elements](../customization/custom-elements.md) |
| Keep a value away from some users | [Field authorization](../users/authorization.md#field-authorization) |
| Show a change before the server answers | `optimistic` or `optimisticUsing` on [an action](../actions/results-and-undo.md#optimistic) |
| Take back a change | [Undo](../actions/results-and-undo.md#undo) |
| Notice that someone else saved first | [Stale saves](../resources/editing-records.md#stale-saves) |
| Test every page of a resource at once | [Smoke tests](../testing/index.md#smoke-tests), with `assertWorks` and `assertSchemaSnapshot` |
| Test that stores can't see each other | `assertTenantIsolation`, in [tests with tenants](../testing/actions-and-accounts.md#tenancy) |
| Work together | [Saved views](../tables/tabs-and-saved-views.md#saved-views), [dashboards that each user arranges](../widgets/dashboards.md#layouts), the [activity log](../resources/activity-log.md) and [discussions](../panels/collaboration.md#discussions) |
| Let AI clients and scripts in | The [MCP server](../ai-and-api/mcp-server.md) and the [HTTP API](../ai-and-api/http-api.md) |
