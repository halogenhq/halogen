---
title: Filament Map
description: Look up a name you know from Filament 6 and find the Halogen name for it.
type: reference
related:
  - getting-started/coming-from-filament
  - reference/method-names
  - reference/commands
  - getting-started/how-it-works
---

## Introduction

If you know [Filament 6](https://filamentphp.com/docs/6.x), you know most of Halogen's names too. Search this page for the Filament name, and you find the Halogen name beside it.

For a guided start, read [Coming from Filament](../getting-started/coming-from-filament.md). To see how the names are made, read [Method names](method-names.md).

## First examples

These examples show how a few common lines look:

| In Filament | In Halogen |
|---|---|
| `TextInput::make('name')` | :rust[`TextInput::new(Product::name)`]:go[`form.NewTextInput(&p.Name)`] |
| `maxLength(255)` | :rust[`max_length(255)`]:go[`MaxLength(255)`] |
| `label('SKU')` | :rust[`label("SKU")`]:go[`Label("SKU")`] |
| `components`, `schema` | :rust[`components` or `schema`, with the fields in a tuple]:go[`form.New` or `Schema`, with the fields as arguments] |
| `'customer.name'` | :rust[`TextColumn::relationship(Order::customer, Customer::name)`]:go[`table.NewRelationshipTextColumn(&o.Customer, "name")`] |
| `Action::make('ship')` | :rust[A type that implements `Action<OrderResource>`]:go[A type with `Definition`, `Authorize` and `Handle`] |
| `callAction('ship')` | :rust[`call_action::<OrderResource, MarkAsShipped>`]:go[`CallAction` with `"mark-as-shipped"`] |
| `$get('featured')` | :rust[`field(Product::featured).is_true()`]:go[`form.Field(&p.Featured).IsTrue()`] |
| `getCreateAuthorizationResponse` | The :rust[`create`]:go[`Create`] check of your policy |
| `Heroicon` | :rust[`Icon::ShoppingCart`]:go[`schema.IconShoppingCart`] |

## Commands

[Commands](commands.md) explains each of these and its options:

| In Filament | In Halogen |
|---|---|
| `filament:install --panels` | `halogen:install` |
| `make:filament-user` | `make:halogen-user` |
| `make:filament-panel` | `make:halogen-panel` |
| `make:filament-resource Product --generate` | `make:halogen-resource Product --generate` |
| `make:filament-resource Category --simple` | `make:halogen-resource Category --simple` |
| `make:filament-relation-manager` | `make:halogen-relation-manager` |
| `make:filament-page` | `make:halogen-page` |
| `make:filament-widget` | `make:halogen-widget` |
| `make:filament-cluster` | `make:halogen-cluster` |
| `make:filament-importer`, `make:filament-exporter` | `make:halogen-importer`, `make:halogen-exporter` |
| `make:filament-form-field`, `make:filament-table-column`, `make:filament-infolist-entry` | `make:halogen-component`, with `--column` or `--entry` for the last two |
| `make:filament-theme` | `make:halogen-theme` |
| The plugin skeleton | :rust[`make:halogen-plugin StockAlerts --crate`]:go[`make:halogen-plugin StockAlerts --module --repository https://github.com/acme/halogen-stock-alerts`] |
| A package of icons | :rust[`make:halogen-icon-set Phosphor`]:go[`make:halogen-icon-set Phosphor --repository https://github.com/acme/halogen-phosphor-icons`] |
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
| `PanelProvider` | :rust[`providers.add(admin::panel())`]:go[`laravel.Options.Packages`] |
| `canAccessPanel` | :rust[`Panel::new(AdminPolicy::view_panel)`]:go[`halogen.NewPanel("admin", policies.ViewPanel)`] |
| `path` | :rust[`path("/admin")`]:go[`Path("/admin")`] |
| `domain` | :rust[`domain`]:go[`Domain`] |
| `id` | :rust[`id::<Warehouse>()`, with a type that implements `PanelId`]:go[The first argument of `NewPanel`] |
| `getCurrentPanel` | :rust[`halogen::is_panel::<Warehouse>()`]:go[`panels.CurrentPanel(ctx).ID()`] |
| `spa` | Always on |
| `login` | :rust[`login`, `without_login`]:go[`Login`, `WithoutLogin`] |
| `registration`, `passwordReset` | :rust[`registration`, `password_reset`]:go[`Registration` with `accounts.NewRegistration`, `PasswordReset`] |
| `emailVerification`, `profile` | :rust[`email_verification`, `profile`]:go[`EmailVerification`, `Profile`] |
| `multiFactorAuthentication` | :rust[`multi_factor_authentication`, `app`, `email`, `passkeys`]:go[`MultiFactorAuthentication` with `accounts.NewMultiFactorAuthentication`, `App`, `Email`, `Passkeys`] |
| `MultiFactorAuthenticationProvider`, `getManagementSchemaComponents` | :rust[`provider`, `actions`]:go[`Provider`, `Actions`] |
| `resources`, `pages` | :rust[`resource`, `page`]:go[`Resources`, `Pages`] |
| `plugin` | :rust[`plugin`, `plugin_with`]:go[`Plugins`] |
| The plugin marketplace | The [plugin directory](../plugins/publish-a-plugin.md#list-it-in-the-plugin-directory) |

### Appearance and navigation

These methods change how the panel looks and what its menu shows:

| In Filament | In Halogen |
|---|---|
| `colors` | :rust[`colors`, `primary`]:go[`Colors`, `Primary`] |
| `darkMode(false)`, `defaultThemeMode` | :rust[`default_theme_mode`, `without_theme_switcher`]:go[`DefaultThemeMode`, `WithoutThemeSwitcher`] |
| `brandName`, `brandLogo`, `brandLogoHeight` | :rust[`brand_name`, `brand_logo`, `brand_logo_height`]:go[`BrandName`, `BrandLogo`, `BrandLogoHeight`] |
| `darkModeBrandLogo`, `favicon` | :rust[`dark_mode_brand_logo`, `favicon`]:go[`DarkModeBrandLogo`, `Favicon`] |
| `font` | :rust[`font`, `Font::new`, `url`]:go[`Font`, `NewFont`, `URL`] |
| `viteTheme` | :rust[`theme`]:go[`Theme`] |
| A theme package | :rust[`theme_preset`]:go[`ThemePreset`] |
| `navigationGroups` | :rust[`navigation_groups`, `NavigationGroup`]:go[`NavigationGroups`, `navigation.NewGroup`] |
| `NavigationItem`, `url` | :rust[`navigation_item`, `NavigationItem`, `url`]:go[`NavigationItems`, `navigation.NewItem`, `URL`] |
| `parentItem`, `activeIcon` | :rust[`parent_item`, `active_icon`]:go[`ParentItem`, `ActiveIcon`] |
| `navigation` | :rust[`navigation_with`]:go[`NavigationFunc`] |
| `topNavigation`, `topbar(false)` | :rust[`top_navigation`, `without_topbar`]:go[`TopNavigation`, `WithoutTopbar`] |
| `navigation(false)`, `breadcrumbs(false)` | :rust[`without_navigation`, `without_breadcrumbs`]:go[`WithoutNavigation`, `WithoutBreadcrumbs`] |
| `userMenuItems` | :rust[`user_menu_items`]:go[`UserMenuItems`, `NewMenuItem`, `NewActionMenuItem`] |
| `sidebarCollapsibleOnDesktop`, `sidebarWidth` | :rust[`sidebar`, `fully_collapsible`, `without_collapsing`, `width`]:go[`Sidebar`, `FullyCollapsible`, `WithoutCollapsing`, `Width`] |
| `maxContentWidth` | :rust[`max_content_width`]:go[`MaxContentWidth`] |
| `FilamentIcon::register` | :rust[`icons`, `IconAlias`]:go[`Icons`, `schema.IconAlias`] |
| A Blade Icons set | :rust[`icon_set`]:go[`IconSet`] |

### Behavior

These methods change how the panel works for everyone:

| In Filament | In Halogen |
|---|---|
| `unsavedChangesAlerts` | On by default. :rust[`without_unsaved_changes_alerts`]:go[`WithoutUnsavedChangesAlerts`] turns it off |
| `databaseTransactions` | :rust[`database_transactions`]:go[`DatabaseTransactions`] |
| `databaseNotifications` | :rust[`database_notifications`]:go[`DatabaseNotifications`] |
| `globalSearch(false)`, `globalSearchKeyBindings` | :rust[`without_global_search`, `global_search_key_bindings`]:go[`WithoutGlobalSearch`, `GlobalSearchKeyBindings`] |
| `globalSearch` | :rust[`global_search_provider`]:go[`GlobalSearchProviders`] |
| `renderHook` | :rust[`render_hook`, `RenderHook::SidebarNavEnd`]:go[`RenderHooks`, `schema.RenderHookSidebarNavEnd`] |
| `FilamentAsset::register` | :rust[`asset_module`]:go[`AssetModules`] |
| `broadcasting` | :rust[`broadcasting`]:go[`Broadcasting`] |
| `FilamentTimezone::set` | :rust[`timezone`, `timezone_with`]:go[`Timezone`, `TimezoneFunc`] |

### Tenants

A panel for several stores or teams uses these names. [Tenancy](../users/tenancy.md) explains them:

| In Filament | In Halogen |
|---|---|
| `tenant`, `slugAttribute` | :rust[`tenant::<Store>()`, `tenant_slug_attribute`]:go[`Tenant[models.Store]()`, `TenantSlugAttribute`] |
| `HasTenants`, `getTenants`, `canAccessTenant`, `HasDefaultTenant` | :rust[`tenants`, `can_access_tenant`, `default_tenant`]:go[`Tenants`, `CanAccessTenant`, `DefaultTenant`] |
| `HasName`, `HasAvatar` | :rust[`name`, `avatar_url`]:go[`TenantName`, `TenantAvatarURL`] |
| `Filament::getTenant` | :rust[`halogen::tenancy::key::<Store>()?`]:go[`tenancy.Key[int64](ctx)`] |
| `tenantRoutePrefix`, `tenantMiddleware` | :rust[`tenant_route_prefix`, `tenant_middleware`]:go[`TenantRoutePrefix`, `TenantMiddleware`] |
| `tenantDomain` | :rust[`tenant_domain("{tenant}.example.com")`]:go[`TenantDomain("{tenant}.example.com")`] |
| `tenantRegistration`, `tenantProfile` | :rust[`tenant_registration`, `tenant_profile`]:go[`TenantRegistration`, `TenantProfile`] |
| `tenantBillingProvider`, `requiresTenantSubscription` | :rust[`tenant_billing_provider`, `requires_tenant_subscription`]:go[`TenantBillingProvider`, `RequiresTenantSubscription`] |
| `$tenantOwnershipRelationshipName` | :rust[`tenant_ownership_relationship`]:go[`TenantOwnershipRelationship`] |
| `$isScopedToTenant = false` | :rust[`without_tenant_scope`]:go[`WithoutTenantScope`] |

## Resources

:rust[A resource implements `ResourceHooks`. For [data of your own](../resources/custom-data-sources.md), it implements `StoreHooks`, and a relation manager implements `RelationManagerHooks`.]:go[You name the user type once, with `panels := halogen.For[models.User]()`. Then you create each resource from `panels`.] [Resource methods](resource-methods.md) lists the rest:

| In Filament | In Halogen |
|---|---|
| `Resource`, `$model` | :rust[`#[halogen::resource]`, `model`, `policy`, `ResourceHooks`]:go[`panels.NewResource`, `Policy`] |
| `$recordTitleAttribute`, `$slug` | :rust[`record_title_attribute`, `slug`]:go[`RecordTitleAttribute`, `Slug`] |
| `$modelLabel`, `$pluralModelLabel` | :rust[`model_label`, `plural_model_label`]:go[`ModelLabel`, `PluralModelLabel`] |
| `$navigationLabel`, `$navigationIcon`, `$navigationGroup`, `$navigationSort` | :rust[`navigation_label`, `navigation_icon`, `navigation_group`, `navigation_sort`]:go[`NavigationLabel`, `NavigationIcon`, `NavigationGroup`, `NavigationSort`] |
| `$navigationParentItem`, `$activeNavigationIcon` | :rust[`navigation_parent_item`, `navigation_active_icon`]:go[`NavigationParentItem`, `NavigationActiveIcon`] |
| `form` | :rust[`form`]:go[`Form`] |
| `table` | :rust[`table`]:go[`Table`] |
| `infolist` | :rust[`infolist`]:go[`Infolist`] |
| `getEloquentQuery` | :rust[`query`]:go[`QueryFunc`] |
| `getRelations` | :rust[`relation_managers`]:go[`RelationManagers`] |
| `getPages` | A resource has all of its pages. You may [leave some out](../resources/index.md#leaving-out-pages). |
| `ManageRecords` | :rust[`simple`]:go[`Simple`] |
| `$parentResource` | :rust[`parent`, `parent_relationship`]:go[`ParentResource`] |
| `SoftDeletes` | :rust[`soft_deletes`]:go[`SoftDeletes`] |
| `restore`, `forceDelete` | :rust[`restore`, `force_delete`]:go[`Restore`, `ForceDelete`] |
| `replicate` | :rust[`replicate`]:go[`Replicate`], after :rust[`view` and `create`]:go[`View` and `Create`] |

### Saving and links

These methods run around a save, and link to the pages of a resource:

| In Filament | In Halogen |
|---|---|
| `beforeCreate`, `afterCreate`, `beforeSave`, `afterSave`, `beforeDelete`, `afterDelete` | :rust[`before_create`, `after_create`, `before_save`, `after_save`, `before_delete`, `after_delete`]:go[`BeforeCreate`, `AfterCreate`, `BeforeSave`, `AfterSave`, `BeforeDelete`, `AfterDelete`] |
| `mutateFormDataBeforeFill`, `mutateFormDataBeforeCreate`, `mutateFormDataBeforeSave` | :rust[`mutate_before_fill`, `mutate_before_create`, `mutate_before_save`]:go[`MutateBeforeFill`, `MutateBeforeCreate`, `MutateBeforeSave`] |
| `handleRecordCreation`, `handleRecordUpdate` | :rust[`create_record`, `save_record`, `delete_record`]:go[`CreateRecordFunc`, `SaveRecordFunc`, `DeleteRecordFunc`] |
| `getRedirectUrl`, `getCreatedNotification` | :rust[`create_page_redirect`, `edit_page_redirect`, `created_notification`, `saved_notification`]:go[`CreatePageRedirectFunc`, `EditPageRedirectFunc`, `CreatedNotificationFunc`, `SavedNotificationFunc`] |
| `resourceCreatePageRedirect`, `resourceEditPageRedirect` | :rust[`resource_create_page_redirect`, `resource_edit_page_redirect`]:go[`ResourceCreatePageRedirect`, `ResourceEditPageRedirect`] |
| `stickyFormActions`, `$areFormActionsSticky` | :rust[`without_sticky_form_actions`, `autosave`]:go[`WithoutStickyFormActions`, `Autosave`] |
| `getUrl('edit')` | :rust[`url`, `ResourcePage::Edit`]:go[`EditURL`] |
| `CreateAction`, `fillForm` | :rust[`create_url_with`]:go[`CreateURL`] |
| `getGloballySearchableAttributes`, `getGlobalSearchResultDetails` | :rust[`globally_searchable_attributes`, `global_search_result_details`]:go[`GloballySearchableAttributes`, `GlobalSearchResultDetailsFunc`] |

## Pages and clusters

These names belong to the pages you add beside your resources:

| In Filament | In Halogen |
|---|---|
| `$title`, `$navigationLabel`, `$navigationIcon`, `$shouldRegisterNavigation` | :rust[`title`, `navigation_label`, `navigation_icon`, `navigation`]:go[`NewPage`, `NavigationLabel`, `NavigationIcon`, `WithoutNavigation`] |
| A page or dashboard of your own | :rust[`PanelPage`, `NAVIGATION_ICON`, `NAVIGATION_ACTIVE_ICON`, `NAVIGATION_PARENT_ITEM`, `SHOULD_REGISTER_NAVIGATION`]:go[`NewCustomPage`, `NewDashboard`] |
| `getHeaderWidgets`, `getFooterWidgets` | :rust[`header_widgets`, `footer_widgets`]:go[`HeaderWidgets`, `FooterWidgets`] |
| `getRecordSubNavigation` | :rust[`record_sub_navigation`, `SubNavigation`]:go[`RecordSubNavigation`, `NewSubNavigation`] |
| `InteractsWithRecord` | :rust[`#[halogen::page]` with `resource`]:go[`NewRecordPage`] |
| `ManageRelatedRecords` | :rust[`relation`]:go[`Relation`] |
| `Cluster`, `$clusterBreadcrumb` | :rust[`halogen::Cluster`, `breadcrumb`]:go[`halogen.NewCluster`, `Breadcrumb`] |
| `$cluster` | :rust[`cluster`]:go[`Cluster`] |

## Forms

:rust[Every field is in `halogen::form`, under the name it has in Filament.]:go[Every field is in the `form` package, and its name starts with `New`. For example, `Toggle` is `form.NewToggle`. The columns in `table` and the entries in `entries` follow the same rule.]

| In Filament | In Halogen |
|---|---|
| `TextInput`, `required`, `maxLength` | :rust[`TextInput`, `required`, `max_length`]:go[`NewTextInput`, `Required`, `MaxLength`] |
| `email`, `tel`, `password`, `revealable` | :rust[`email`, `tel`, `password`, `revealable`]:go[`Email`, `Tel`, `Password`, `Revealable`] |
| `prefix`, `suffix`, `mask` | :rust[`prefix`, `suffix`, `mask`]:go[`Prefix`, `Suffix`, `Mask`] |
| `Select`, `relationship` | :rust[`Select::relationship`]:go[`NewSelect`, `Relationship`] |
| `searchable`, `preload` | :rust[`searchable`, `preload`]:go[`Searchable`, `Preload`] |
| `createOptionForm`, `editOptionForm` | :rust[`create_option_form`, `create_option_form_with`, `edit_option_form`]:go[`CreateOptionForm`, `CreateOptionFormWith`, `EditOptionForm`] |
| `Select`, `options` | :rust[`Select::new`, `options`, `enum_options`]:go[`NewSelect`, `Options`, `EnumOptions`] |
| A tree of categories | :rust[`Select::tree`]:go[`NewTreeSelect`] |
| `MorphToSelect`, `types` | :rust[`MorphToSelect`, `MorphToSelectType`]:go[`NewMorphToSelect`, `NewMorphToSelectType`] |
| `Toggle`, `Checkbox`, `Radio`, `ToggleButtons`, `CheckboxList` | The same names |
| `DatePicker`, `DateTimePicker`, `TimePicker` | The same names, with :rust[`native`]:go[`Native`] for the pickers of the browser |
| `Textarea`, `RichEditor`, `MarkdownEditor`, `CodeEditor` | The same names |
| `FileUpload`, `image`, `multiple`, `reorderable` | :rust[`FileUpload`, `image`, `reorderable`. It takes several files when the column holds a list.]:go[`NewFileUpload`, `Image`, `Reorderable`. It takes several files when the column holds a list.] |
| `TagsInput`, `KeyValue`, `ColorPicker`, `Slider`, `Hidden` | The same names |
| `Repeater`, `relationship` | :rust[`Repeater::has_many`]:go[`NewHasManyRepeater`] |
| `Repeater`, `schema` | :rust[`Repeater::new`, `schema`, `halogen::Input`]:go[`NewRepeater`, `Schema`] |
| `Builder`, `blocks` | :rust[`Builder`, `block`, `halogen::Blocks`]:go[`NewBuilder`, `Block`, `NewBuilderBlock`] |
| `Section`, `Fieldset`, `Grid`, `Group`, `Tabs`, `Wizard`, `Flex`, `FusedGroup` | The same names |
| `columns`, `columnSpan` | :rust[`columns`, `column_span`, `Responsive::from`]:go[`Columns`, `ColumnSpan`, `ResponsiveColumnSpan`] |
| `__('shop.in_stock')` | :rust[`label`]:go[`Label`] |
| `JsField` | :rust[`CustomField`]:go[`NewCustomField`] |

### State and validation

These methods react to what the user types and check it:

| In Filament | In Halogen |
|---|---|
| `Hidden`, `default` | :rust[`Hidden::fill_on_create`]:go[`NewHidden`, `FillOnCreateFunc`] |
| `visible` | :rust[`visible_when`]:go[`VisibleWhen`] |
| `hiddenOn`, `disabledOn` | :rust[`hidden_on`, `disabled_on`]:go[`HiddenOn`, `DisabledOn`] |
| `live`, `afterStateUpdated` | :rust[`live`, `after_state_updated`]:go[`Live`, `AfterStateUpdated`] |
| `live(onBlur: true)`, `live(debounce: 500)` | :rust[`live_on_blur`, `live_debounced`]:go[`LiveOnBlur`, `LiveDebounced`] |
| `suffixAction` | :rust[`suffix_action`]:go[`SuffixAction`, `action.NewFormAction`] |
| `unique(ignoreRecord: true)` | :rust[`unique`]:go[`Unique`] |
| `rules`, `regex` | :rust[`rules`, `regex`, `min_length`]:go[`Rules`, `Regex`, `MinLength`, `RulesFunc`] |

## Tables

These names belong to the columns and rows of a table:

| In Filament | In Halogen |
|---|---|
| `TextColumn`, `searchable`, `sortable` | :rust[`TextColumn`, `searchable`, `sortable`]:go[`NewTextColumn`, `Searchable`, `Sortable`] |
| `TextColumn::make('customer.name')` | :rust[`TextColumn::relationship`]:go[`NewRelationshipTextColumn`] |
| `badge`, `color`, `icon` | :rust[`badge`, `labels`, `colors`, `icon_with`]:go[`Badge`, `Labels`, `Colors`, `IconFunc`] |
| `money`, `dateTime`, `since` | :rust[`money("USD")`, `date_time`, `since`]:go[`Money("USD")`, `DateTime`, `Since`] |
| `counts` | :rust[`TextColumn::count`]:go[`NewCountTextColumn`] |
| `color`, `description` | :rust[`color_with`, `description_with`]:go[`ColorFunc`, `DescriptionFunc`] |
| `IconColumn`, `ImageColumn`, `ColorColumn` | The same names |
| `ToggleColumn`, `CheckboxColumn`, `SelectColumn`, `TextInputColumn` | The same names |
| `recordUrl`, `recordUrl(null)` | :rust[`record_url_with`, `without_record_url`]:go[`RecordURLFunc`, `WithoutRecordURL`] |
| `recordClasses`, `striped` | :rust[`record_color_with`, `striped`]:go[`RecordColorFunc`, `Striped`] |
| `stackedOnMobile` | On by default. Turn it off with :rust[`without_stacked_on_mobile`]:go[`WithoutStackedOnMobile`]. |
| `summarize` | :rust[`summarize`, `Sum`, `Average`]:go[`Summarize`, `NewSum`, `NewAverage`] |

### Searching, sorting and selecting

These methods decide which records a table shows and in which order:

| In Filament | In Halogen |
|---|---|
| `searchable(isIndividual: true)` | :rust[`searchable_individually`]:go[`SearchableIndividually`], with `search_columns[name]` in the address |
| `searchUsing`, `Scout` | :rust[`search_mode`, `SearchMode::FullText`, `SearchMode::Trigram`, `search_with`, `search_engine`]:go[`SearchMode`, `SearchModeFullText`, `SearchModeTrigram`, `SearchFunc`] |
| `defaultSort` | :rust[`default_sort_by`, `Sort::desc`]:go[`DefaultSort`] |
| `sortable` | :rust[`Sort::named`, `query_with`]:go[`NewNamedSort`, `QueryFunc`, `DefaultSortBy`] |
| `groups`, `defaultGroup` | :rust[`groups`, `Group`, `labels`, `default_group`]:go[`Groups`, `NewGroup`, `Labels`, `DefaultGroup`] |
| `getTabs`, `modifyQueryUsing`, `badge` | :rust[`tabs`, `Tab`, `filter`, `query_with`, `badge_count`]:go[`Tabs`, `NewTab`, `Filter`, `QueryFunc`, `BadgeCount`] |
| `paginated`, `paginationMode` | :rust[`paginated`, `cursor_paginate`, `simple_paginate`]:go[`Paginated`, `CursorPaginate`, `SimplePaginate`] |
| `maxSelectableRecords`, `selectCurrentPageOnly` | :rust[`max_selectable_records`, `select_current_page_only`]:go[`MaxSelectableRecords`, `SelectCurrentPageOnly`] |
| `poll('10s')` | :rust[`poll(Duration::from_secs(10))`]:go[`Poll(10 * time.Second)`] |
| `persistFiltersInSession` | On by default. Turn it off with :rust[`without_query_persistence`]:go[`WithoutQueryPersistence`]. |
| `records` | :rust[`TableSource`, `halogen::Row`]:go[`NewStoreResource`, `TableSource`] |
| `reorderable` | :rust[`reorderable`]:go[`Reorderable`] |

### Filters

These filters narrow a table:

| In Filament | In Halogen |
|---|---|
| `TernaryFilter` | :rust[`TernaryFilter::new`]:go[`NewTernaryFilter`] |
| `TernaryFilter`, `queries` | :rust[`TernaryFilter::query`, `query_with`]:go[`NewQueryTernaryFilter`, `QueryFunc`] |
| `SelectFilter`, `options` | :rust[`SelectFilter`, `options`]:go[`NewSelectFilter`, `Options`, `EnumOptions`] |
| `SelectFilter`, `relationship` | :rust[`SelectFilter::relationship`]:go[`NewRelationshipSelectFilter`] |
| A range of dates | :rust[`DateFilter`]:go[`NewDateFilter`] |
| `TrashedFilter` | :rust[`TrashedFilter`]:go[`NewTrashedFilter`] |
| `Filter`, `query` | :rust[`QueryFilter`, `query_with`]:go[`NewQueryFilter`, `QueryFunc`] |
| `QueryBuilder`, `constraints` | :rust[`QueryBuilder`, `constraints`, `TextConstraint`, `NumberConstraint`]:go[`NewQueryBuilder`, `Constraints`, `NewTextConstraint`, `NewNumberConstraint`] |
| `filtersLayout`, `deferFilters` | :rust[`filters_layout`, `FiltersLayout::AboveContent`, `defer_filters`]:go[`FiltersLayout`, `FiltersLayoutAboveContent`, `DeferFilters`] |

## Infolists

A view page shows these entries:

| In Filament | In Halogen |
|---|---|
| `TextEntry`, `money` | :rust[`TextEntry`, `money`]:go[`NewTextEntry`, `Money`] |
| `IconEntry`, `ImageEntry`, `ColorEntry` | The same names. A [`FileEntry`](../infolists/file-entry.md) lists files, which Filament leaves to plugins |
| `CodeEntry`, `KeyValueEntry`, `RepeatableEntry` | The same names |
| `visible` | :rust[`visible_with`, `visible_for`]:go[`VisibleFunc`, `VisibleFor`] |

## Actions

:rust[The built-in actions keep their names.]:go[The built-in actions keep their names, with `New` in front. For example, `EditAction` is `action.NewEditAction`.] The other names are close too:

| In Filament | In Halogen |
|---|---|
| `Action`, `action` | :rust[`Action<OrderResource>`]:go[`action.NewRecordAction`, `Definition`, `Authorize`, `Handle`] |
| `schema` | :rust[`Input`, `schema`]:go[`action.Definition`, `Schema`] |
| `recordActions`, `toolbarActions` | :rust[`record_actions`, `toolbar_actions`]:go[`RecordActions`, `ToolbarActions`] |
| `getHeaderActions` | :rust[`index_header_actions`, `create_header_actions`, `edit_header_actions`, `view_header_actions`]:go[`IndexHeaderActions`, `CreateHeaderActions`, `EditHeaderActions`, `ViewHeaderActions`] |
| `BulkAction` | :rust[`BulkAction`, `BulkCollectionAction`]:go[`NewBulkAction`, `NewBulkCollectionAction`] |
| A header action without a record | :rust[`ResourceAction`]:go[`NewResourceAction`] |
| `requiresConfirmation`, `modalHeading` | :rust[`requires_confirmation`, `modal_heading`]:go[`RequiresConfirmation`, `ModalHeading`] |
| `keyBindings` | :rust[`key_bindings`, `KeyBinding::primary`]:go[`KeyBindings`, `NewKeyBinding`] |
| `Notification`, `success` | :rust[`ActionResult::success`]:go[`action.Success`] |
| `successRedirectUrl` | :rust[`redirect`]:go[`Redirect`] |
| `url`, `openUrlInNewTab` | :rust[`UrlAction`, `url_with`, `open_url_in_new_tab`]:go[`NewURLAction`, `URLFunc`, `OpenURLInNewTab`] |
| `chunkSelectedRecords(100)` | :rust[`queued`]:go[`Queued`] |
| `deselectRecordsAfterCompletion` | :rust[`deselect_records_after_completion`]:go[`DeselectRecordsAfterCompletion`] |
| `CreateAction`, `ViewAction`, `EditAction`, `ReplicateAction` | The same names |
| `DeleteAction`, `RestoreAction`, `ForceDeleteAction` | The same names. For selected records, use `DeleteBulkAction`, `RestoreBulkAction` and `ForceDeleteBulkAction`. |
| `AttachAction`, `DetachAction`, `AssociateAction`, `DissociateAction` | The same names. For selected records, use `DetachBulkAction` and `DissociateBulkAction`. |
| `ExportAction`, `ImportAction`, `ExportBulkAction` | :rust[`export`, `import`, `ExportBulkAction`]:go[`Export`, `Import`, `action.NewExportBulkAction`] |
| `formats` | :rust[`formats`, `ExportFormat`, `Xlsx`, `Csv`]:go[`Formats`, `export.Format`, `xlsx.Workbook`, `export.CSV`] |

## Dashboards and widgets

These names belong to a dashboard and what it shows:

| In Filament | In Halogen |
|---|---|
| `Dashboard` | :rust[`dashboard`]:go[`NewDashboard`] |
| `Dashboard::getTitle` | :rust[`PanelPage::title`]:go[`Title`] |
| `HasFiltersForm`, `filtersForm` | :rust[`Filters`, `filters`]:go[`NewDashboard`, `Filters`] |
| `StatsOverviewWidget`, `Stat` | :rust[`StatsOverviewWidget`, `Stat::new`, `Stat::of`, `count`]:go[`NewStatsOverview`, `NewStat`, `NewStatAggregate`, `Count`, `Sum`] |
| `ChartWidget`, `getData` | :rust[`ChartWidget::line`, `Trend::of`]:go[`NewLineChart`, `NewTrend`] |
| `TableWidget` | :rust[`TableWidget`]:go[`NewTableWidget`] |
| `canView`, `$columnSpan`, `$isLazyLoaded`, `$pollingInterval` | :rust[`visible_for`, `column_span`, `eager`, `poll`]:go[`VisibleFor`, `ColumnSpan`, `Eager`, `Poll`] |

## Tests

:rust[Import `InteractsWithHalogen` and `AssertsHalogenPages` from `halogen::testing` to use these methods.]:go[These helpers are in the `halogentest` package.] [Testing](../testing/index.md) shows them in use:

| In Filament | In Halogen |
|---|---|
| `livewire` | :rust[`app.halogen().index::<OrderResource>()`]:go[`halogentest.ReadList`] |
| `assertCanSeeTableRecords` | :rust[`assert_halogen`, `assert_can_see_table_records`]:go[`AssertCanSeeTableRecords`] |
| `searchTable`, `sortTable`, `filterTable` | :rust[`search`, `sort`, `filter`]:go[`?search=10263`, `?sort=-placed_at`, `?filter[status]=pending`] |
| `fillForm`, `call('create')` | :rust[`store`, `FormData`]:go[`halogentest.ResourceAt`, `Store`] |
| `assertHasFormErrors` | :rust[`assert_has_form_errors`]:go[`AssertHasFormErrors`] |
| `callAction` | :rust[`call_action`]:go[`halogentest.CallAction`] |
| `selectTableRecords` | :rust[`call_bulk_action`]:go[`halogentest.CallBulkAction`] |
| `assertNotified` | :rust[`assert_notified`]:go[`halogentest.AssertNotified`] |
| `setCurrentPanel`, `setTenant` | :rust[`panel`, `tenant`]:go[Write both in the address you request] |

## What works another way

A few parts of Filament have no counterpart with the same name. This is what to use for them:

| In Filament | In Halogen |
|---|---|
| Livewire and Blade | [Pages](../panels/custom-pages.md#custom-pages) and [components](../customization/custom-components.md) of your own, in React |
| `visibleJs`, `hiddenJs` | :rust[`visible_when`, `hidden_when`]:go[`VisibleWhen`, `HiddenWhen`], which run in the browser [without JavaScript](../forms/conditional-fields.md) |
| Strict authorization | Always on. Every resource has a [policy](../users/authorization.md). |
| `make:filament-livewire-form`, `make:filament-livewire-table`, `make:filament-livewire-schema` | A resource or a page |
| `make:filament-rich-content-custom-block` | :rust[`CustomBlock`]:go[`form.NewCustomBlock`] |
| The Spatie plugins and Shield | Your own models and policies |

## What Halogen adds

Halogen also has features that you may not expect. Each of these has a page or a section of its own:

| To | Use |
|---|---|
| Catch a wrong field type | The compiler, since a field takes :rust[a typed column]:go[a pointer to a field] |
| Catch a mistake before anyone opens the panel | The [checks at startup](error-messages.md) |
| Check your database and assets | [`halogen:doctor`](commands.md#halogendoctor) |
| Choose what draws the panel | :rust[`renderer::<React>()`]:go[`Renderer(react.New())`] |
| Share a component without a framework | [Custom elements](../customization/custom-elements.md) |
| Keep a value away from some users | [Field authorization](../users/authorization.md#field-authorization) |
| Show a change before the server answers | :rust[`optimistic` or `optimistic_with`]:go[`Optimistic` or `OptimisticFunc`] on [an action](../actions/results-and-undo.md#optimistic) |
| Take back a change | [Undo](../actions/results-and-undo.md#undo) |
| Notice that someone else saved first | [Stale saves](../resources/editing-records.md#stale-saves) |
| Test every page of a resource at once | [Smoke tests](../testing/index.md#smoke-tests), with :rust[`assert_resource_smoke` and `assert_schema_snapshot`]:go[`AssertResourceSmoke` and `AssertSchemaSnapshot`] |
| Test that stores can't see each other | :rust[`assert_tenant_isolation`]:go[`AssertTenantIsolation`], in [tests with tenants](../testing/actions-and-accounts.md#tenancy) |
| Work together | [Saved views](../tables/tabs-and-saved-views.md#saved-views), the [activity log](../resources/activity-log.md) and [discussions](../panels/collaboration.md#discussions) |
| Let AI clients and scripts in | The [MCP server](../ai-and-api/mcp-server.md) and the [HTTP API](../ai-and-api/http-api.md) |
