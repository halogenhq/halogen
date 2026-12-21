---
title: Filament map
description: Look up a Filament 6 declaration and find its Halogen builder, hook or command.
type: reference
related:
  - getting-started/coming-from-filament
  - reference/commands
  - reference/index
  - getting-started/how-it-works
---

Start with the [Filament 6](https://filamentphp.com/docs/6.x) name on the left. For a walkthrough, see [Coming from Filament](../getting-started/coming-from-filament.md). For signatures, see the [package APIs](index.md#package-apis).

## Declarations

| Filament 6 | Halogen |
|---|---|
| `TextInput::make('name')` | :rust[`TextInput::new(Product::name)`]:go[`form.NewTextInput(&p.Name)`] |
| `maxLength(255)` | :rust[`max_length(255)`]:go[`MaxLength(255)`] |
| `label('SKU')` | :rust[`label("SKU")`]:go[`Label("SKU")`] |
| `components`, `schema` | :rust[`components` or `schema` with a tuple]:go[`form.New` or `Schema` with variadic arguments] |
| `'customer.name'` | :rust[`TextColumn::relationship(Order::customer, Customer::name)`]:go[`table.NewRelationshipTextColumn(&o.Customer, "name")`] |
| `Action::make('ship')` | :rust[`Action<OrderResource>`]:go[`MarkAsShipped` with `Definition` and `Handle`] |
| `callAction('ship')` | :rust[`call_action::<OrderResource,MarkAsShipped>`]:go[`CallAction` with `"mark-as-shipped"`] |
| `$get('featured')` | :rust[`field(Product::featured).is_true()`]:go[`form.Field(&p.Featured).IsTrue()`] |
| `getCreateAuthorizationResponse` | :rust[Policy `create`]:go[Policy `Create`] |
| `Heroicon` | :rust[`Icon::ShoppingCart`]:go[`schema.IconShoppingCart`] |

## Commands

See [Commands](commands.md) for flags and registration.

| Filament 6 | Halogen |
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
| `make:filament-form-field`, `make:filament-table-column`, `make:filament-infolist-entry` | `make:halogen-component`, optionally `--column` or `--entry` |
| `make:filament-theme` | `make:halogen-theme` |
| Plugin skeleton | :rust[`make:halogen-plugin StockAlerts --crate`]:go[`make:halogen-plugin StockAlerts --module`] |
| Icon package | `make:halogen-icon-set` |
| Publish stubs | `halogen:stubs` |
| `filament:check-translations` | Catalog check at boot |
| `filament:optimize`, `filament:optimize-clear` | Renderer assets ship in the binary |
| `filament:upgrade` | Follow the [upgrade guide](../rust/upgrade/0-5.md) |

## Panels

:go[Build account settings with `accounts.NewRegistration` and `accounts.NewMultiFactorAuthentication`.]

| Filament 6 | Halogen |
|---|---|
| `PanelProvider` | :rust[`providers.add(admin::panel())`]:go[`laravel.Options.Packages`] |
| `canAccessPanel` | :rust[`Panel::new(AdminPolicy::view_panel)`]:go[`halogen.NewPanel("admin", policies.ViewPanel)`] |
| `path` | :rust[`path("/admin")`]:go[`Path("/admin")`] |
| `domain` | :rust[`domain`]:go[`Domain`] |
| `id` | :rust[`PanelId`, `id::<Warehouse>()`]:go[First argument of `NewPanel`] |
| `getCurrentPanel` | :rust[`halogen::is_panel::<Warehouse>()`]:go[`panels.CurrentPanel(ctx).ID()`] |
| `spa` | Inertia by default |
| `login` | :rust[`login`, `without_login`]:go[`Login`, `WithoutLogin`] |
| `registration`, `passwordReset` | :rust[`registration`, `password_reset`]:go[`Registration`, `PasswordReset`] |
| `emailVerification`, `profile` | :rust[`email_verification`, `profile`]:go[`EmailVerification`, `Profile`] |
| `multiFactorAuthentication` | :rust[`multi_factor_authentication`, `app`, `email`, `passkeys`]:go[`MultiFactorAuthentication`, `App`, `Email`, `Passkeys`] |
| `MultiFactorAuthenticationProvider`, `getManagementSchemaComponents` | :rust[`provider`, `actions`]:go[`Provider`, `Actions`] |
| `resources`, `pages` | :rust[`resource`, `page`]:go[`Resources`, `Pages`] |
| `plugin` | :rust[`plugin`, `plugin_with`]:go[`Plugins`] |
| Plugin marketplace | [Plugin directory](../extending/publish-a-plugin.md#list-it-in-the-plugin-directory) |

## Appearance and navigation

| Filament 6 | Halogen |
|---|---|
| `colors` | :rust[`colors`, `primary`]:go[`Colors`, `Primary`] |
| `darkMode(false)`, `defaultThemeMode` | :rust[`without_dark_mode`, `default_theme_mode`]:go[`WithoutDarkMode`, `DefaultThemeMode`] |
| `brandName`, `brandLogo`, `brandLogoHeight` | :rust[`brand_name`, `brand_logo`, `brand_logo_height`]:go[`BrandName`, `BrandLogo`, `BrandLogoHeight`] |
| `darkModeBrandLogo`, `favicon` | :rust[`dark_mode_brand_logo`, `favicon`]:go[`DarkModeBrandLogo`, `Favicon`] |
| `font` | :rust[`font`, `Font::new`, `url`]:go[`Font`, `NewFont`, `URL`] |
| `viteTheme` | :rust[`theme`]:go[`Theme`] |
| Theme package | :rust[`theme_preset`]:go[`ThemePreset`] |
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
| Blade Icons set | :rust[`icon_set`]:go[`IconSet`] |

## Panel behavior

| Filament 6 | Halogen |
|---|---|
| `unsavedChangesAlerts` | :rust[`unsaved_changes_alerts`]:go[`UnsavedChangesAlerts`] |
| `databaseTransactions` | :rust[`database_transactions`]:go[`DatabaseTransactions`] |
| `databaseNotifications` | :rust[`database_notifications`]:go[`DatabaseNotifications`] |
| `globalSearch(false)`, `globalSearchKeyBindings` | :rust[`without_global_search`, `global_search_key_bindings`]:go[`WithoutGlobalSearch`, `GlobalSearchKeyBindings`] |
| `globalSearch` | :rust[`global_search_provider`]:go[`GlobalSearchProviders`] |
| `renderHook` | :rust[`render_hook`, `RenderHook::SidebarNavEnd`]:go[`RenderHooks`, `schema.RenderHookSidebarNavEnd`] |
| `FilamentAsset::register` | :rust[`asset_module`]:go[`AssetModules`] |
| `broadcasting` | :rust[`broadcasting`]:go[`Broadcasting`] |
| `FilamentTimezone::set` | :rust[`timezone`, `timezone_with`]:go[`Timezone`, `TimezoneFunc`] |

## Tenancy

| Filament 6 | Halogen |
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

:rust[Implement `ResourceHooks` for models, `StoreHooks` for record stores and `RelationManagerHooks` for relation managers.]:go[Set the user type once with `panels := halogen.For[models.User]()`.]

| Filament 6 | Halogen |
|---|---|
| `Resource`, `$model` | :rust[`halogen::resource`, `model`, `policy`, `ResourceHooks`]:go[`panels.NewResource`, `Policy`] |
| `$recordTitleAttribute`, `$slug` | :rust[`record_title_attribute`, `slug`]:go[`RecordTitleAttribute`, `Slug`] |
| `$modelLabel`, `$pluralModelLabel` | :rust[`model_label`, `plural_model_label`]:go[`ModelLabel`, `PluralModelLabel`] |
| `$navigationLabel`, `$navigationIcon`, `$navigationGroup`, `$navigationSort` | :rust[`navigation_label`, `navigation_icon`, `navigation_group`, `navigation_sort`]:go[`NavigationLabel`, `NavigationIcon`, `NavigationGroup`, `NavigationSort`] |
| `$navigationParentItem`, `$activeNavigationIcon` | :rust[`navigation_parent_item`, `navigation_active_icon`]:go[`NavigationParentItem`, `NavigationActiveIcon`] |
| `form` | :rust[`form`]:go[`Form`] |
| `table` | :rust[`table`]:go[`Table`] |
| `infolist` | :rust[`infolist`]:go[`Infolist`] |
| `getEloquentQuery` | :rust[`query`]:go[`QueryFunc`] |
| `getRelations` | :rust[`relation_managers`]:go[`RelationManagers`] |
| `getPages` | :rust[The resource supplies List, Create, Edit and View]:go[`WithoutCreatePage`, `WithoutEditPage`, `WithoutViewPage`] |
| `ManageRecords` | :rust[`simple`]:go[`Simple`] |
| `$parentResource` | :rust[`parent`, `parent_relationship`]:go[`ParentResource`] |
| `SoftDeletes` | :rust[`soft_deletes`]:go[`SoftDeletes`] |
| `restore`, `forceDelete` | :rust[`restore`, `force_delete`]:go[`Restore`, `ForceDelete`] |

## Lifecycle and links

| Filament 6 | Halogen |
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

| Filament 6 | Halogen |
|---|---|
| `$title`, `$navigationLabel`, `$navigationIcon`, `$shouldRegisterNavigation` | :rust[`title`, `navigation_label`, `navigation_icon`, `navigation`]:go[`NewPage`, `NavigationLabel`, `NavigationIcon`, `WithoutNavigation`] |
| Custom page or dashboard | :rust[`PanelPage`, `NAVIGATION_ICON`, `NAVIGATION_ACTIVE_ICON`, `NAVIGATION_PARENT_ITEM`, `SHOULD_REGISTER_NAVIGATION`]:go[`NewCustomPage`, `NewDashboard`] |
| `getHeaderWidgets`, `getFooterWidgets` | :rust[`header_widgets`, `footer_widgets`]:go[`HeaderWidgets`, `FooterWidgets`] |
| `getRecordSubNavigation` | :rust[`record_sub_navigation`, `SubNavigation`]:go[`RecordSubNavigation`, `NewSubNavigation`] |
| `InteractsWithRecord` | :rust[`halogen::page` with `resource`]:go[`NewRecordPage`] |
| `ManageRelatedRecords` | :rust[`relation`]:go[`Relation`] |
| `Cluster`, `$clusterBreadcrumb` | :rust[`halogen::Cluster`, `breadcrumb`]:go[`halogen.NewCluster`, `Breadcrumb`] |
| `$cluster` | :rust[`cluster`]:go[`Cluster`] |
## Forms

:rust[Use the field type's constructor in `halogen::form`.]:go[Use the `form` package. For a matching name such as `Toggle`, call `form.NewToggle`. Apply the same rule in `table` and `entries`.]

| Filament 6 | Halogen |
|---|---|
| `TextInput`, `required`, `maxLength` | :rust[`TextInput`, `required`, `max_length`]:go[`NewTextInput`, `Required`, `MaxLength`] |
| `email`, `tel`, `password`, `revealable` | :rust[`email`, `tel`, `password`, `revealable`]:go[`Email`, `Tel`, `Password`, `Revealable`] |
| `prefix`, `suffix`, `mask` | :rust[`prefix`, `suffix`, `mask`]:go[`Prefix`, `Suffix`, `Mask`] |
| `Select`, `relationship` | :rust[`Select::relationship`]:go[`NewSelect`, `Relationship`] |
| `searchable`, `preload` | :rust[`searchable`, `preload`]:go[`Searchable`, `Preload`] |
| `createOptionForm`, `editOptionForm` | :rust[`create_option_form`, `create_option_form_with`, `edit_option_form`]:go[`CreateOptionForm`, `CreateOptionFormWith`, `EditOptionForm`] |
| `Select`, `options` | :rust[`Select::new`, `enum_options`]:go[`NewSelect`, `EnumOptions`] |
| Category tree | :rust[`Select::tree`]:go[`NewTreeSelect`] |
| `MorphToSelect`, `types` | :rust[`MorphToSelect`, `MorphToSelectType`]:go[`NewMorphToSelect`, `NewMorphToSelectType`] |
| `Toggle`, `Checkbox`, `Radio`, `ToggleButtons`, `CheckboxList` | Same field names |
| `DatePicker`, `DateTimePicker`, `TimePicker` | :rust[Same pickers, `native`]:go[Same pickers] |
| `Textarea`, `RichEditor`, `MarkdownEditor`, `CodeEditor` | Same editors |
| `FileUpload`, `image`, `multiple`, `reorderable` | :rust[`FileUpload` on a list, `image`, `reorderable`]:go[`NewFileUpload` on a list, `Image`, `Reorderable`] |
| `TagsInput`, `KeyValue`, `ColorPicker`, `Slider`, `Hidden` | Same field names |
| `Repeater`, `relationship` | :rust[`Repeater::has_many`]:go[`NewHasManyRepeater`] |
| `Repeater`, `schema` | :rust[`Repeater::new`, `schema`, `halogen::Input`]:go[`NewRepeater`, `Schema`] |
| `Builder`, `blocks` | :rust[`Builder`, `block`, `halogen::Blocks`]:go[`NewBuilder`, `Block`, `NewBuilderBlock`] |
| `Section`, `Fieldset`, `Grid`, `Group`, `Tabs`, `Wizard`, `Flex`, `FusedGroup` | Same layouts |
| `columns`, `columnSpan` | :rust[`columns`, `column_span`, `Responsive::from`]:go[`Columns`, `ColumnSpan`, `ResponsiveColumnSpan`] |
| `__('shop.in_stock')` | :rust[`label`]:go[`Label`] |
| `JsField` | :rust[`CustomField`]:go[`NewCustomField`] |

## State and validation

| Filament 6 | Halogen |
|---|---|
| `Hidden`, `default` | :rust[`Hidden::fill_on_create`]:go[`NewHidden`, `FillOnCreateFunc`] |
| `visible` | :rust[`visible_when`]:go[`VisibleWhen`] |
| `hiddenOn`, `disabledOn` | :rust[`hidden_on`, `disabled_on`]:go[`HiddenOn`, `DisabledOn`] |
| `live`, `afterStateUpdated` | :rust[`after_state_updated`]:go[`AfterStateUpdated`] |
| `live(onBlur: true)`, `live(debounce: 500)` | :rust[`live_on_blur`, `live_debounced`]:go[`LiveOnBlur`, `LiveDebounced`] |
| `suffixAction` | :rust[`suffix_action`]:go[`SuffixAction`, `action.NewFormAction`] |
| `unique(ignoreRecord: true)` | :rust[`unique`]:go[`Unique`] |
| `rules`, `regex` | :rust[`rules`, `regex`, `min_length`]:go[`Rules`, `Regex`, `MinLength`, `RulesFunc`] |

## Tables

| Filament 6 | Halogen |
|---|---|
| `TextColumn`, `searchable`, `sortable` | :rust[`TextColumn`, `searchable`, `sortable`]:go[`NewTextColumn`, `Searchable`, `Sortable`] |
| `TextColumn::make('customer.name')` | :rust[`TextColumn::relationship`]:go[`NewRelationshipTextColumn`] |
| `badge`, `color`, `icon` | :rust[`badge`, `labels`, `colors`, `icon_with`]:go[`Badge`, `Labels`, `Colors`, `IconFunc`] |
| `money`, `dateTime`, `since` | :rust[`money("USD")`, `date_time`, `since`]:go[`Money("USD")`, `DateTime`, `Since`] |
| `counts` | :rust[`TextColumn::count`]:go[`NewCountTextColumn`] |
| `color`, `description` | :rust[`color_with`, `description_with`]:go[`ColorFunc`, `DescriptionFunc`] |
| `IconColumn`, `ImageColumn`, `ColorColumn` | Same columns |
| `ToggleColumn`, `CheckboxColumn`, `SelectColumn`, `TextInputColumn` | Same editable columns |
| `recordUrl`, `recordUrl(null)` | :rust[`record_url_with`, `without_record_url`]:go[`RecordURLFunc`, `WithoutRecordURL`] |
| `recordClasses`, `striped` | :rust[`record_color_with`, `striped`]:go[`RecordColorFunc`, `Striped`] |
| `stackedOnMobile` | :rust[Default. Disable with `without_stacked_on_mobile`.]:go[Default. Disable with `WithoutStackedOnMobile`.] |
| `summarize` | :rust[`summarize`, `Sum`, `Average`]:go[`Summarize`, `NewSum`, `NewAverage`] |

## List queries and selection

| Filament 6 | Halogen |
|---|---|
| `searchable(isIndividual: true)` | :rust[`searchable_individually`]:go[`SearchableIndividually`] reads `search_columns[name]` |
| `searchUsing`, `Scout` | :rust[`search_mode`, `SearchMode::FullText`, `SearchMode::Trigram`, `search_with`, `search_engine`]:go[`SearchMode`, `SearchModeFullText`, `SearchModeTrigram`, `SearchFunc`] |
| `defaultSort` | :rust[`default_sort_by`, `Sort::desc`]:go[`DefaultSort`] |
| `sortable` | :rust[`Sort::named`, `query_with`]:go[`NewNamedSort`, `QueryFunc`, `DefaultSortBy`] |
| `groups`, `defaultGroup` | :rust[`groups`, `Group`, `labels`, `default_group`]:go[`Groups`, `NewGroup`, `Labels`, `DefaultGroup`] |
| `getTabs`, `modifyQueryUsing`, `badge` | :rust[`tabs`, `Tab`, `filter`, `query_with`, `badge_count`]:go[`Tabs`, `NewTab`, `Filter`, `QueryFunc`, `BadgeCount`] |
| `paginated`, `paginationMode` | :rust[`paginated`, `cursor_paginate`, `simple_paginate`]:go[`Paginated`, `CursorPaginate`, `SimplePaginate`] |
| `maxSelectableRecords`, `selectCurrentPageOnly` | :rust[`max_selectable_records`, `select_current_page_only`]:go[`MaxSelectableRecords`, `SelectCurrentPageOnly`] |
| `poll('10s')` | :rust[`poll(Duration::from_secs(10))`]:go[`Poll(10 * time.Second)`] |
| `persistFiltersInSession` | Browser remembers the query unless you set :rust[`without_query_persistence`]:go[`WithoutQueryPersistence`] |
| `records` | :rust[`TableSource`, `halogen::Row`]:go[`NewStoreResource`, `TableSource`] |
| `reorderable` | :rust[`reorderable`]:go[`Reorderable`] |

## Filters

| Filament 6 | Halogen |
|---|---|
| `TernaryFilter` | :rust[`TernaryFilter::new`]:go[`NewTernaryFilter`] |
| `TernaryFilter`, `queries` | :rust[`TernaryFilter::query`, `query_with`]:go[`NewQueryTernaryFilter`, `QueryFunc`] |
| `SelectFilter`, `options` | :rust[`SelectFilter`, `options`]:go[`NewSelectFilter`, `Options`, `EnumOptions`] |
| `SelectFilter`, `relationship` | :rust[`SelectFilter::relationship`]:go[`NewRelationshipSelectFilter`] |
| Date range | :rust[`DateFilter`]:go[`NewDateFilter`] |
| `TrashedFilter` | :rust[`TrashedFilter`]:go[`NewTrashedFilter`] |
| `Filter`, `query` | :rust[`QueryFilter`, `query_with`]:go[`NewQueryFilter`, `QueryFunc`] |
| `QueryBuilder`, `constraints` | :rust[`QueryBuilder`, `constraints`, `TextConstraint`, `NumberConstraint`]:go[`NewQueryBuilder`, `Constraints`, `NewTextConstraint`, `NewNumberConstraint`] |
| `filtersLayout`, `deferFilters` | :rust[`filters_layout`, `FiltersLayout::AboveContent`, `defer_filters`]:go[`FiltersLayout`, `FiltersLayoutAboveContent`, `DeferFilters`] |

## Infolists

| Filament 6 | Halogen |
|---|---|
| `TextEntry`, `money` | :rust[`TextEntry`, `money`]:go[`NewTextEntry`, `Money`] |
| `IconEntry`, `ImageEntry`, `ColorEntry` | Same entries |
| `CodeEntry`, `KeyValueEntry`, `RepeatableEntry` | Same entries |
| `visible` | :rust[`visible_with`, `visible_for`]:go[`VisibleFunc`, `VisibleFor`] |

## Actions

:go[Use `action.NewEditAction` for `EditAction` and the same naming rule for other built-ins.]

| Filament 6 | Halogen |
|---|---|
| `Action`, `action` | :rust[`Action<OrderResource>`]:go[`action.NewRecordAction`, `Definition`, `Handle`] |
| `schema` | :rust[`Input`, `schema`]:go[`action.Definition`, `Schema`] |
| `recordActions`, `toolbarActions` | :rust[`record_actions`, `toolbar_actions`]:go[`RecordActions`, `ToolbarActions`] |
| `getHeaderActions` | :rust[`index_header_actions`, `create_header_actions`, `edit_header_actions`, `view_header_actions`]:go[`IndexHeaderActions`, `CreateHeaderActions`, `EditHeaderActions`, `ViewHeaderActions`] |
| `BulkAction` | :rust[`BulkAction`, `BulkCollectionAction`]:go[`NewBulkAction`, `NewBulkCollectionAction`] |
| Header action without a record | :rust[`ResourceAction`]:go[`NewResourceAction`] |
| `requiresConfirmation`, `modalHeading` | :rust[`requires_confirmation`, `modal_heading`]:go[`RequiresConfirmation`, `ModalHeading`] |
| `keyBindings` | :rust[`key_bindings`, `KeyBinding::primary`]:go[`KeyBindings`, `NewKeyBinding`] |
| `Notification`, `success` | :rust[`ActionResult::success`]:go[`action.Success`] |
| `successRedirectUrl` | :rust[`redirect`]:go[`Redirect`] |
| `url`, `openUrlInNewTab` | :rust[`UrlAction`, `url_with`, `open_url_in_new_tab`]:go[`NewURLAction`, `URLFunc`, `OpenURLInNewTab`] |
| `chunkSelectedRecords(100)` | :rust[`queued`]:go[`Queued`] |
| `deselectRecordsAfterCompletion` | :rust[`deselect_records_after_completion`]:go[`DeselectRecordsAfterCompletion`] |
| `CreateAction`, `ViewAction`, `EditAction`, `ReplicateAction` | Same actions |
| `DeleteAction`, `RestoreAction`, `ForceDeleteAction` | Same actions plus `DeleteBulkAction`, `RestoreBulkAction`, `ForceDeleteBulkAction` |
| `AttachAction`, `DetachAction`, `AssociateAction`, `DissociateAction` | Relation actions plus `DetachBulkAction`, `DissociateBulkAction` |
| `ExportAction`, `ImportAction`, `ExportBulkAction` | :rust[`export`, `import`, `ExportBulkAction`]:go[`Export`, `Import`, `action.NewExportBulkAction`] |
| `formats` | :rust[`formats`, `ExportFormat`, `Xlsx`, `Csv`]:go[`Formats`, `export.Format`, `xlsx.Workbook`, `export.CSV`] |

## Dashboards and widgets

| Filament 6 | Halogen |
|---|---|
| `Dashboard` | :rust[`dashboard`]:go[`NewDashboard`] |
| `Dashboard::getTitle` | :rust[`PanelPage::title`]:go[`Title`] |
| `HasFiltersForm`, `filtersForm` | :rust[`Filters`, `filters`]:go[`NewDashboard`, `Filters`] |
| `StatsOverviewWidget`, `Stat` | :rust[`StatsOverviewWidget`, `Stat::new`, `Stat::of`, `count`]:go[`NewStatsOverview`, `NewStat`, `NewStatAggregate`, `Count`, `Sum`] |
| `ChartWidget`, `getData` | :rust[`ChartWidget::line`, `Trend::of`]:go[`NewLineChart`, `NewTrend`] |
| `TableWidget` | :rust[`TableWidget`]:go[`NewTableWidget`] |
| `canView`, `$columnSpan`, `$isLazyLoaded`, `$pollingInterval` | :rust[`visible_for`, `column_span`, `eager`, `poll`]:go[`VisibleFor`, `ColumnSpan`, `Eager`, `Poll`] |

## Tests

:rust[Import `InteractsWithHalogen` and `AssertsHalogenPages` from `halogen::testing`.]:go[Use `halogentest` with the record's route key.]

| Filament 6 | Halogen |
|---|---|
| `livewire` | :rust[`app.halogen().index::<OrderResource>()`]:go[`halogentest.ReadList`] |
| `assertCanSeeTableRecords` | :rust[`assert_halogen`, `assert_can_see_table_records`]:go[`AssertCanSeeTableRecords`] |
| `searchTable`, `sortTable`, `filterTable` | :rust[`search`, `sort`, `filter`]:go[`?search=10263`, `?sort=-placed_at`, `?filter[status]=pending`] |
| `fillForm`, `call('create')` | :rust[`store`, `FormData`]:go[`halogentest.ResourceAt`, `Store`] |
| `assertHasFormErrors` | :rust[`assert_has_form_errors`]:go[`AssertHasFormErrors`] |
| `callAction` | :rust[`call_action`]:go[`halogentest.CallAction`] |
| `selectTableRecords` | :rust[`call_bulk_action`]:go[`halogentest.CallBulkAction`] |
| `assertNotified` | :rust[`assert_notified`]:go[`halogentest.AssertNotified`] |
| `setCurrentPanel`, `setTenant` | :rust[`panel`, `tenant`]:go[Include both in the URL] |

## Features without a direct equivalent

| Filament 6 | Halogen |
|---|---|
| Livewire and Blade | [Custom pages](../panels/pages.md#custom-pages) and [components](../extending/custom-components.md) |
| `visibleJs`, `hiddenJs` | Typed expressions |
| Strict authorization switch | Policies are mandatory |
| `make:filament-livewire-form`, `make:filament-livewire-table`, `make:filament-livewire-schema` | Resource or page |
| `make:filament-rich-content-custom-block` | :rust[`CustomBlock`]:go[`form.NewCustomBlock`] |
| Spatie plugins and Shield | Application models and policies |
## Halogen features

| Task | Use |
|---|---|
| Check field types | :rust[Typed columns]:go[Field pointers] |
| Check declarations | [Boot checks](boot-errors.md) |
| Check the database | [`halogen:doctor`](commands.md#halogendoctor) |
| Choose a renderer | :rust[`renderer::<React>()`]:go[`Renderer(react.New())`] |
| Share components | [Custom elements](../extending/custom-elements.md) |
| Limit page data | [Projection](../users-and-access/authorization.md) |
| Show pending changes | [Optimistic actions](../actions/results.md) with :rust[`optimistic` or `optimistic_with`]:go[`Optimistic` or `OptimisticFunc`] |
| Reverse a write | [Undo](../actions/results.md) |
| Merge concurrent edits | [Stale saves](../resources/lifecycle-hooks.md) |
| Check access | [Smoke tests](../test-and-deploy/set-up-tests.md) and snapshots with :rust[`assert_resource_smoke`, `assert_schema_snapshot`]:go[`AssertResourceSmoke`, `AssertSchemaSnapshot`] |
| Check tenant boundaries | [Tenant isolation](../test-and-deploy/test-actions.md) with :rust[`assert_tenant_isolation`]:go[`AssertTenantIsolation`] |
| Share work | [Saved views](../tables/saved-views.md), [activity log](../resources/activity-log.md), [discussions and collaborative editing](../panels/collaboration.md#discussions) |
| Connect clients | [MCP server](../integrations/mcp-server.md) and [HTTP API](../integrations/http-api.md) |
