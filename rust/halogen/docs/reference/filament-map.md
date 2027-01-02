# Filament Map

Look up a name you know from Filament and find the Halogen name for it.

## Introduction

If you know [Filament 6](https://github.com/filamentphp/filament/tree/6.x/docs), you know most of Halogen's names too. Search this page for a Filament name to find the Halogen name beside it.

For a guided start, read [Coming from Filament](../getting-started/coming-from-filament.md). To see how the names are made, read [Method names](method-names.md).

## First examples

These examples show how a few common lines look:

| In Filament | In Halogen |
|---|---|
| `TextInput::make('name')` | `TextInput::new(Product::name)` |
| `maxLength(255)` | `max_length(255)` |
| `label('SKU')` | `label("SKU")` |
| `components`, `schema` | `components` or `schema`, with the fields in a tuple or a single field in an array |
| `'customer.name'` | `TextColumn::relationship(Order::customer, Customer::name)` |
| `Action::make('ship')` | A type that implements `Action` |
| `callAction('ship')` | `call_action::<OrderResource, MarkAsShipped>` |
| `$get('featured')` | `field(Product::featured).is_true()` |
| `getCreateAuthorizationResponse` | The `create` check of your policy |
| `Heroicon` | `Icon::ShoppingCart` |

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
| The plugin skeleton | `make:halogen-plugin StockAlerts --crate` |
| A package of icons | [An icon set](../panels/appearance.md#icon-sets), in a package that you write |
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
| `PanelProvider` | `providers.add(admin::panel())` |
| `canAccessPanel` | `Panel::new(AdminPolicy::view_panel)` |
| `path` | `path("/admin")` |
| `domain` | `domain` |
| `id` | `id::<Warehouse>()`, with a type that implements `PanelId` |
| `getCurrentPanel` | `halogen::is_panel::<Warehouse>()` |
| `spa` | Always on |
| `login` | `login`, `without_login` |
| `registration`, `passwordReset` | `registration`, `password_reset` |
| `emailVerification`, `profile` | `email_verification`, `profile` |
| `multiFactorAuthentication` | `multi_factor_authentication`, `app`, `email`, `passkeys` |
| `MultiFactorAuthenticationProvider`, `getManagementSchemaComponents` | `provider`, `actions` |
| `resources`, `pages` | `resource`, `page` |
| `discoverResources`, `discoverPages` | `resource`, `page`, for each class |
| `plugin` | `plugin`, `plugin_with` |
| The plugin marketplace | The [plugin directory](../plugins/publish-a-plugin.md#list-it-in-the-plugin-directory) |

### Appearance and navigation

These methods change how the panel looks and what its menu shows:

| In Filament | In Halogen |
|---|---|
| `colors` | `colors`, `primary` |
| `darkMode(false)`, `defaultThemeMode` | `default_theme_mode`, `without_theme_switcher` |
| `brandName`, `brandLogo`, `brandLogoHeight` | `brand_name`, `brand_logo`, `brand_logo_height` |
| `darkModeBrandLogo`, `favicon` | `dark_mode_brand_logo`, `favicon` |
| `font` | `font`, `Font::new`, `url` |
| `viteTheme` | `theme` |
| A theme package | `theme_preset` |
| `navigationGroups` | `navigation_groups`, `NavigationGroup` |
| `NavigationItem`, `url` | `navigation_item`, `NavigationItem`, `url` |
| `parentItem`, `activeIcon` | `parent_item`, `active_icon` |
| `navigation` | `navigation_with` |
| `topNavigation`, `topbar(false)` | `top_navigation`, `without_topbar` |
| `navigation(false)`, `breadcrumbs(false)` | `without_navigation`, `without_breadcrumbs` |
| `userMenuItems` | `user_menu_items` |
| `sidebarCollapsibleOnDesktop`, `sidebarWidth` | `sidebar`, `fully_collapsible`, `without_collapsing`, `width` |
| `maxContentWidth` | `max_content_width` |
| `FilamentIcon::register` | `icons`, `IconAlias` |
| A Blade Icons set | `icon_set` |

### Behavior

These methods change how the panel works for everyone:

| In Filament | In Halogen |
|---|---|
| `unsavedChangesAlerts` | On by default. `without_unsaved_changes_alerts` turns it off |
| `databaseTransactions` | `database_transactions` |
| `databaseNotifications` | `database_notifications` |
| `globalSearch(false)`, `globalSearchKeyBindings` | `without_global_search`, `global_search_key_bindings` |
| `globalSearch` | `global_search_provider` |
| `renderHook` | `render_hook`, `RenderHook::SidebarNavEnd` |
| `FilamentAsset::register` | `asset_module` |
| `broadcasting` | `broadcasting` |
| `FilamentTimezone::set` | `timezone`, `timezone_with` |

### Tenants

A panel for several stores or teams uses these names. [Tenancy](../users/tenancy.md) explains them:

| In Filament | In Halogen |
|---|---|
| `tenant`, `slugAttribute` | `tenant::<Store>()`, `tenant_slug_attribute` |
| `HasTenants`, `getTenants`, `canAccessTenant`, `HasDefaultTenant` | `tenants`, `can_access_tenant`, `default_tenant` |
| `HasName`, `HasAvatar` | `name`, `avatar_url` |
| `Filament::getTenant` | `halogen::tenancy::key::<Store>()?` |
| `tenantRoutePrefix`, `tenantMiddleware` | `tenant_route_prefix`, `tenant_middleware` |
| `tenantDomain` | `tenant_domain("{tenant}.example.com")` |
| `tenantRegistration`, `tenantProfile` | `tenant_registration`, `tenant_profile` |
| `tenantBillingProvider`, `requiresTenantSubscription` | `tenant_billing_provider`, `requires_tenant_subscription` |
| `$tenantOwnershipRelationshipName` | `tenant_ownership_relationship` |
| `$isScopedToTenant = false` | `without_tenant_scope` |

## Resources

A resource implements `ResourceHooks`. For [data of your own](../resources/custom-data-sources.md), it implements `StoreHooks`, and a relation manager implements `RelationManagerHooks`. [Resource methods](resource-methods.md) lists the rest:

| In Filament | In Halogen |
|---|---|
| `Resource`, `$model` | `#[halogen::resource]`, `model`, `policy`, `ResourceHooks` |
| `$recordTitleAttribute`, `$slug` | `record_title_attribute`, `slug` |
| `$modelLabel`, `$pluralModelLabel` | `model_label`, `plural_model_label` |
| `$navigationLabel`, `$navigationIcon`, `$navigationGroup`, `$navigationSort` | `navigation_label`, `navigation_icon`, `navigation_group`, `navigation_sort` |
| `$navigationParentItem`, `$activeNavigationIcon` | `navigation_parent_item`, `navigation_active_icon` |
| `getNavigationBadge` | `navigation_badge` |
| `form` | `form` |
| `table` | `table` |
| `infolist` | `infolist` |
| `getEloquentQuery` | `query` |
| `getRelations` | `relation_managers` |
| `getPages` | A resource has all of its pages. You may [leave some out](../resources/index.md#leaving-out-pages). |
| `ManageRecords` | `simple` |
| `$parentResource` | `parent`, `parent_relationship` |
| `SoftDeletes` | `soft_deletes` |
| `getRecordRouteBindingEloquentQuery` without the scope of `SoftDeletes` | Nothing to write. A record in the trash opens on its own pages. |
| `restore`, `forceDelete` | `restore`, `force_delete` |
| `replicate` | `replicate`, after `view` and `create` |

### Saving and links

These methods run around a save, and link to the pages of a resource:

| In Filament | In Halogen |
|---|---|
| `beforeCreate`, `afterCreate`, `beforeSave`, `afterSave` | `before_create`, `after_create`, `before_save`, `after_save` |
| `before` and `after` of `DeleteAction` | `before_delete`, `after_delete` |
| `mutateFormDataBeforeFill`, `mutateFormDataBeforeCreate`, `mutateFormDataBeforeSave` | `mutate_before_fill`, `mutate_before_create`, `mutate_before_save` |
| `handleRecordCreation`, `handleRecordUpdate` | `create_record`, `save_record`, `delete_record` |
| `getRedirectUrl`, `getCreatedNotification` | `create_page_redirect`, `edit_page_redirect`, `created_notification`, `saved_notification` |
| `refreshFormData` | Nothing to call. After an action the page draws its buttons and entries again, and a save of the open form [keeps what the action wrote](../resources/editing-records.md#stale-saves). |
| `resourceCreatePageRedirect`, `resourceEditPageRedirect` | `resource_create_page_redirect`, `resource_edit_page_redirect` |
| `stickyFormActions`, `$areFormActionsSticky` | `without_sticky_form_actions`, `autosave` |
| `getUrl('edit')` | `url`, `ResourcePage::Edit` |
| `CreateAction`, `fillForm` | `create_url_with` |
| `getGloballySearchableAttributes`, `getGlobalSearchResultDetails` | `globally_searchable_attributes`, `global_search_result_details` |
| `getGlobalSearchEloquentQuery` | `modify_global_search_query` |

## Pages and clusters

These names belong to the pages you add beside your resources:

| In Filament | In Halogen |
|---|---|
| `$title`, `$navigationLabel`, `$navigationIcon`, `$shouldRegisterNavigation` | `title`, `navigation_label`, `navigation_icon`, `navigation` |
| A page or dashboard of your own | `PanelPage`, `NAVIGATION_ICON`, `NAVIGATION_ACTIVE_ICON`, `NAVIGATION_PARENT_ITEM`, `SHOULD_REGISTER_NAVIGATION` |
| `getHeaderWidgets`, `getFooterWidgets` | `header_widgets`, `footer_widgets` |
| `getRecordSubNavigation` | `record_sub_navigation`, `SubNavigation` |
| `InteractsWithRecord` | `#[halogen::page]` with `resource` |
| `ManageRelatedRecords` | `relation` |
| `Cluster`, `$clusterBreadcrumb` | `halogen::Cluster`, `breadcrumb` |
| `$cluster` | `cluster` |

## Forms

Every field is in `halogen::form`, under the name it has in Filament.

| In Filament | In Halogen |
|---|---|
| `TextInput`, `required`, `maxLength` | `TextInput`, `required`, `max_length` |
| `email`, `tel`, `password`, `revealable` | `email`, `tel`, `password`, `revealable` |
| `prefix`, `suffix`, `mask` | `prefix`, `suffix`, `mask` |
| `numeric`, `integer`, `step`, `minValue`, `maxValue` | `numeric`, `integer`, `step`, `min_value`, `max_value` |
| `placeholder`, `helperText`, `hiddenLabel`, `inlineLabel` | `placeholder`, `helper_text`, `hidden_label`, `inline_label` |
| `Select`, `relationship` | `Select::relationship` |
| `searchable`, `preload` | `searchable`, `preload` |
| `createOptionForm`, `editOptionForm` | `create_option_form`, `create_option_form_with`, `edit_option_form` |
| `Select`, `options` | `Select::new`, `options`, `enum_options` |
| `options` with a closure that reads `$get` | `options_with`, which loads them again when [the other field](../forms/select.md#options-that-depend-on-another-field) changes |
| `selectablePlaceholder(false)` | `without_selectable_placeholder` |
| `HasLabel`, `HasColor`, `HasIcon`, `HasDescription` | The same names, which you derive on an [enum](../resources/enums.md) |
| A tree of categories | `Select::tree` |
| `MorphToSelect`, `types` | `MorphToSelect`, `MorphToSelectType` |
| `Toggle`, `Checkbox`, `Radio`, `ToggleButtons`, `CheckboxList` | The same names |
| `inline` on `Radio`, `grouped` on `ToggleButtons` | `inline`, `grouped` |
| `DatePicker`, `DateTimePicker`, `TimePicker` | The same names, with `native` for the pickers of the browser |
| `minDate`, `maxDate` with a closure | `after_or_equal`, `before_or_equal` with another field, `after_date`, `before_date` with today |
| `Textarea`, `RichEditor`, `MarkdownEditor`, `CodeEditor` | The same names |
| `FileUpload`, `image`, `multiple`, `reorderable` | `FileUpload`, `image`, `reorderable`. It takes several files when the column holds a list. |
| `acceptedFileTypes`, `maxFiles` | `accepted_file_types`, `max_files` |
| `TagsInput`, `KeyValue`, `ColorPicker`, `Slider`, `Hidden` | The same names |
| `Repeater`, `relationship` | `Repeater::has_many` |
| `defaultItems`, `orderColumn`, `extraItemActions` | `default_items`, `order_column`, `extra_item_actions` |
| `disableOptionsWhenSelectedInSiblingRepeaterItems` | `distinct_sibling_options` |
| `Repeater`, `schema` | `Repeater::new`, `schema`, `halogen::Input` |
| `Builder`, `blocks` | `Builder`, `block`, `halogen::Blocks` |
| `Section`, `Fieldset`, `Grid`, `Group`, `Tabs`, `Wizard`, `Flex`, `FusedGroup` | The same names |
| `columns`, `columnSpan` | `columns`, `column_span`, `Responsive::from` |
| `columnSpanFull`, `columnStart` | `column_span_full`, `column_start` |
| `grow(false)` | `without_grow` |
| `__('shop.in_stock')` | `label` |
| `JsField` | `CustomField` |

### State and validation

These methods react to what the user types and check it:

| In Filament | In Halogen |
|---|---|
| `Hidden`, `default` | `Hidden::fill_on_create` |
| `default` with a closure | `default_with` |
| `visible` | `visible_when` |
| `hiddenOn`, `disabledOn` | `hidden_on`, `disabled_on` |
| `disabled` with `dehydrated` | `read_only`, which shows the value and never saves it. Set it on the server in a [hook](../resources/lifecycle-hooks.md). |
| `live`, `afterStateUpdated` | `live`, `after_state_updated` |
| `live(onBlur: true)`, `live(debounce: 500)` | `live_on_blur`, `live_debounced` |
| `suffixAction` | `suffix_action` |
| `unique(ignoreRecord: true)` | `unique` |
| `rules`, `regex` | `rules`, `regex`, `min_length` |

## Tables

These names belong to the columns and rows of a table:

| In Filament | In Halogen |
|---|---|
| `TextColumn`, `searchable`, `sortable` | `TextColumn`, `searchable`, `sortable` |
| `TextColumn::make('customer.name')` | `TextColumn::relationship` |
| `badge`, `color`, `icon` | `badge`, `enum_labels`, `enum_colors`, `enum_icons`, `icon_with` |
| `money` with a closure | `money_with` |
| `money`, `dateTime`, `since` | `money("USD")`, `date_time`, `since` |
| `date`, `numeric`, `limit`, `placeholder` | `date`, `numeric`, `limit`, `placeholder` |
| `markdown`, `html`, `copyable`, `tooltip` | `markdown`, `html`, `copyable`, `tooltip` |
| `weight`, `alignEnd` | `weight`, `alignment(Alignment::End)` |
| `toggleable`, `toggleable(isToggledHiddenByDefault: true)`, `toggledHiddenByDefault` | `toggleable`, `toggleable_hidden_by_default` |
| `counts` | `TextColumn::count` |
| `getStateUsing`, `state` | `TextColumn::computed`, `TextColumn::loaded` |
| `color`, `description` | `color_with`, `description_with` |
| `IconColumn`, `ImageColumn`, `ColorColumn` | The same names |
| `ToggleColumn`, `CheckboxColumn`, `SelectColumn`, `TextInputColumn` | The same names |
| `recordUrl`, `recordUrl(null)` | `record_url_with`, `without_record_url` |
| `recordClasses`, `striped` | `record_color_with`, `striped` |
| `stackedOnMobile` | On by default. Turn it off with `without_stacked_on_mobile`. |
| `summarize` | `summarize`, `Sum`, `Average` |
| `ColumnGroup` | `ColumnGroup` |
| `Split`, `Stack`, `Panel` | `Split`, `Stack`, `CollapsiblePanel` |

### Searching, sorting and selecting

These methods decide which records a table shows and in which order:

| In Filament | In Halogen |
|---|---|
| `searchable(isIndividual: true)` | `searchable_individually`, with `search_columns[name]` in the address |
| `searchUsing`, `Scout` | `search_mode`, `SearchMode::FullText`, `SearchMode::Trigram`, `search_with`, `search_engine` |
| `defaultSort` | `default_sort_by`, `Sort::desc` |
| `sortable` | `Sort::named`, `order_with` |
| `groups`, `defaultGroup` | `groups`, `Group`, `labels`, `default_group` |
| `getTabs`, `modifyQueryUsing`, `badge` | `tabs`, `Tab`, `filter`, `scope`, `query_with`, `badge_count` |
| `lazyLoadedBadge`, `badgeColor` | `badge_count`, `badge_color` |
| `paginated`, `paginationMode` | `paginated`, `cursor_paginate`, `simple_paginate` |
| `defaultPaginationPageOption` | `default_pagination_page_option` |
| `maxSelectableRecords`, `selectCurrentPageOnly` | `max_selectable_records`, `select_current_page_only` |
| `poll('10s')` | `poll(Duration::from_secs(10))` |
| `persistFiltersInSession` | On by default. Turn it off with `without_query_persistence`. |
| `records` | `TableSource`, `halogen::Row` |
| `reorderable` | `reorderable`, which shows the whole list on one page |

### Filters

These filters narrow a table:

| In Filament | In Halogen |
|---|---|
| `TernaryFilter` | `TernaryFilter::new` |
| `TernaryFilter`, `queries` | `TernaryFilter::query`, `query_with` |
| `SelectFilter`, `options` | `SelectFilter`, `options` |
| `SelectFilter`, `relationship` | `SelectFilter::relationship` |
| A range of dates | `DateFilter` |
| `TrashedFilter` | `TrashedFilter` |
| `Filter`, `query` | `QueryFilter`, `scope`, `query_with` |
| `QueryBuilder`, `constraints` | `QueryBuilder`, `constraints`, `TextConstraint`, `NumberConstraint` |
| `BooleanConstraint`, `DateConstraint` | `BooleanConstraint`, `DateConstraint` |
| `indicateUsing` | `indicators_with` |
| `filtersLayout`, `deferFilters` | `filters_layout`, `FiltersLayout::AboveContent`, `defer_filters` |

## Infolists

A view page shows these entries:

| In Filament | In Halogen |
|---|---|
| `TextEntry`, `money` | `TextEntry`, `money` |
| `IconEntry`, `ImageEntry`, `ColorEntry` | The same names. A [`FileEntry`](../infolists/file-entry.md) lists files, which Filament leaves to plugins |
| `CodeEntry`, `KeyValueEntry`, `RepeatableEntry` | The same names |
| `visible` | `visible_with`, `visible_for` |

## Actions

The built-in actions keep their names. The other names are close too:

| In Filament | In Halogen |
|---|---|
| `Action`, `action` | `Action` |
| `schema` | `Input`, `schema` |
| `recordActions`, `toolbarActions` | `record_actions`, `toolbar_actions` |
| `groupedBulkActions` | `toolbar_actions` |
| `ActionGroup` | `ActionGroup` |
| `getHeaderActions` | `index_header_actions`, `create_header_actions`, `edit_header_actions`, `view_header_actions` |
| `BulkAction` | `BulkAction`, `BulkCollectionAction` |
| A header action without a record | `ResourceAction` |
| `requiresConfirmation`, `modalHeading` | `requires_confirmation`, `modal_heading` |
| `modalDescription`, `modalIcon`, `modalIconColor` | `modal_description`, `modal_icon`, `modal_icon_color` |
| `modalWidth`, `slideOver`, `modalSubmitActionLabel` | `modal_width`, `slide_over`, `modal_submit_action_label` |
| `extraModalFooterActions` | `extra_footer_action` |
| `fillForm` | `fill_with` |
| Entries in the `schema` of a modal | `content` |
| `visible`, `hidden`, `disabled` with a closure | `visible_with`, `disabled_with` |
| `label`, `icon`, `color`, `badge` with a closure | `label_with`, `icon_with`, `color_with`, `badge_with` |
| `keyBindings` | `key_bindings`, `KeyBinding::primary` |
| `Notification`, `success` | `ActionResult::success` |
| `sendToDatabase` | `send_to_database`, `queue_to_database` |
| `successRedirectUrl` | `redirect` |
| `url`, `openUrlInNewTab` | `UrlAction`, `url_with`, `open_url_in_new_tab` |
| `chunkSelectedRecords(100)` | `queued` |
| `deselectRecordsAfterCompletion` | `deselect_records_after_completion` |
| `CreateAction`, `ViewAction`, `EditAction`, `ReplicateAction` | The same names |
| `excludeAttributes`, `mutateRecordDataUsing` | `excluded_attributes`, `mutate_record_data_with` |
| Related records copied in the `after` of `ReplicateAction` | `copied_items` |
| `DeleteAction`, `RestoreAction`, `ForceDeleteAction` | The same names. For selected records, use `DeleteBulkAction`, `RestoreBulkAction` and `ForceDeleteBulkAction`. |
| `AttachAction`, `DetachAction`, `AssociateAction`, `DissociateAction` | The same names. For selected records, use `DetachBulkAction` and `DissociateBulkAction`. |
| `ExportAction`, `ImportAction`, `ExportBulkAction` | `export`, `import`, `ExportBulkAction` |
| `ImportColumn`, `requiredMapping`, `example`, `resolveRecord` | `ImportColumn`, `required_mapping`, `example`, `resolve_record` |
| `formats` | `formats`, `ExportFormat`, `Xlsx`, `Csv` |

## Dashboards and widgets

These names belong to a dashboard and what it shows:

| In Filament | In Halogen |
|---|---|
| `Dashboard` | `dashboard` |
| `Dashboard::getTitle` | `PanelPage::title` |
| `HasFiltersForm`, `filtersForm` | `Filters`, `filters` |
| `StatsOverviewWidget`, `Stat` | `StatsOverviewWidget`, `Stat::new`, `Stat::of`, `count` |
| `description`, `descriptionIcon`, `chart` of a `Stat` | `description`, `description_icon`, `chart` |
| `InteractsWithPageTable`, `getPageTableQuery` | `table_query`, which has the search, the filters and the tab of [the list](../widgets/dashboards.md#resource-widgets) |
| `ChartWidget`, `getData` | `ChartWidget::line`, `Trend::of` |
| `TableWidget` | `TableWidget` |
| `canView`, `$columnSpan`, `$isLazyLoaded`, `$pollingInterval` | `visible_for`, `column_span`, `eager`, `poll` |

## Tests

Import `InteractsWithHalogen` and `AssertsHalogenPages` from `halogen::testing` to use these methods. [Testing](../testing/index.md) shows them in use:

| In Filament | In Halogen |
|---|---|
| `livewire` | `app.halogen().index::<OrderResource>()` |
| `assertCanSeeTableRecords` | `assert_halogen`, `assert_can_see_table_records` |
| `searchTable`, `sortTable`, `filterTable` | `search`, `sort`, `filter` |
| `fillForm`, `call('create')` | `store`, `FormData` |
| `assertHasFormErrors` | `assert_has_form_errors` |
| `callAction` | `call_action` |
| `selectTableRecords` | `call_bulk_action` |
| `assertNotified` | `assert_notified` |
| `setCurrentPanel`, `setTenant` | `panel`, `tenant` |

## What works another way

A few parts of Filament have no counterpart with the same name. This is what to use for them:

| In Filament | In Halogen |
|---|---|
| Livewire and Blade | [Pages](../panels/custom-pages.md#custom-pages) and [components](../customization/custom-components.md) of your own |
| `visibleJs`, `hiddenJs` | `visible_when`, `hidden_when`, which run in the browser [without JavaScript](../forms/conditional-fields.md) |
| Strict authorization | Always on. Every resource has a [policy](../users/authorization.md). |
| `make:filament-livewire-form`, `make:filament-livewire-table`, `make:filament-livewire-schema` | A resource or a page |
| `make:filament-rich-content-custom-block` | `CustomBlock` |
| The Spatie plugins and Shield | Plugins from the [directory](https://halogenhq.dev/plugins) |

## What Halogen adds

These features of Halogen have no row above. Each has a page or a section of its own:

| To | Use |
|---|---|
| Catch a wrong field type | The compiler, since a field takes a typed column |
| Catch a mistake before anyone opens the panel | The [checks at startup](error-messages.md) |
| Check your database and assets | [`halogen:doctor`](commands.md#halogendoctor) |
| Choose what draws the panel | `renderer::<React>()`, `renderer::<Vue>()`, `renderer::<Svelte>()` |
| Share a component without a framework | [Custom elements](../customization/custom-elements.md) |
| Keep a value away from some users | [Field authorization](../users/authorization.md#field-authorization) |
| Show a change before the server answers | `optimistic` or `optimistic_with` on [an action](../actions/results-and-undo.md#optimistic) |
| Take back a change | [Undo](../actions/results-and-undo.md#undo) |
| Notice that someone else saved first | [Stale saves](../resources/editing-records.md#stale-saves) |
| Test every page of a resource at once | [Smoke tests](../testing/index.md#smoke-tests), with `assert_resource_smoke` and `assert_schema_snapshot` |
| Test that stores can't see each other | `assert_tenant_isolation`, in [tests with tenants](../testing/actions-and-accounts.md#tenancy) |
| Work together | [Saved views](../tables/tabs-and-saved-views.md#saved-views), [dashboards that each user arranges](../widgets/dashboards.md#layouts), the [activity log](../resources/activity-log.md) and [discussions](../panels/collaboration.md#discussions) |
| Let AI clients and scripts in | The [MCP server](../ai-and-api/mcp-server.md) and the [HTTP API](../ai-and-api/http-api.md) |
