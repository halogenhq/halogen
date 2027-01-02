---
title: Filament Map
description: Look up a name you know from Filament and find the Halogen name for it.
---

## Introduction

If you know :rust[[Filament 6](https://github.com/filamentphp/filament/tree/6.x/docs)]:go[[Filament 6](https://github.com/filamentphp/filament/tree/6.x/docs)]:php[[Filament 5](https://filamentphp.com/docs/5.x)], you know most of Halogen's names too. Search this page for a Filament name to find the Halogen name beside it.

For a guided start, read [Coming from Filament](../getting-started/coming-from-filament.md). To see how the names are made, read [Method names](method-names.md).

## First examples

These examples show how a few common lines look:

| In Filament | In Halogen |
|---|---|
| `TextInput::make('name')` | :rust[`TextInput::new(Product::name)`]:go[`form.NewTextInput(&p.Name)`]:php[`TextInput::make($product->name)`] |
| `maxLength(255)` | :rust[`max_length(255)`]:go[`MaxLength(255)`]:php[`maxLength(255)`] |
| `label('SKU')` | :rust[`label("SKU")`]:go[`Label("SKU")`]:php[`label('SKU')`] |
| `components`, `schema` | :rust[`components` or `schema`, with the fields in a tuple or a single field in an array]:go[`form.New` or `Schema`, with the fields as arguments]:php[`Form::make` or `schema`, with a list of the fields] |
| `'customer.name'` | :rust[`TextColumn::relationship(Order::customer, Customer::name)`]:go[`table.NewTextColumn(&o.Customer.Name)`]:php[`TextColumn::relationship($order->customer->name)`] |
| `Action::make('ship')` | :rust[A type that implements `Action`]:go[A type with `Definition`, `Authorize` and `Handle`]:php[A class that extends `Halogen\Action\Action`] |
| `callAction('ship')` | :rust[`call_action::<OrderResource, MarkAsShipped>`]:go[`CallAction` with `"mark-as-shipped"`]:php[`callAction(MarkAsShipped::class, $order)`] |
| `$get('featured')` | :rust[`field(Product::featured).is_true()`]:go[`form.Field(&p.Featured).IsTrue()`]:php[`field($product->featured)->isTrue()`] |
| `getCreateAuthorizationResponse` | The :rust[`create`]:go[`Create`]:php[`create`] check of your policy |
| `Heroicon` | :rust[`Icon::ShoppingCart`]:go[`schema.IconShoppingCart`]:php[`Icon::ShoppingCart`] |

## Commands

[Commands](commands.md) explains each of these and its options:

| In Filament | In Halogen |
|---|---|
| `filament:install --panels` | `halogen:install` |
| `make:filament-user` | `make:halogen-user` |
| `make:filament-panel` | :rust[`make:halogen-panel`]:go[`make:halogen-panel`]:php[`halogen:install warehouse`] |
| `make:filament-resource Product --generate` | `make:halogen-resource Product`, which always reads the table |
| `make:filament-resource Category --simple` | `make:halogen-resource Category --simple` |
| `make:filament-relation-manager` | `make:halogen-relation-manager` |
| `make:filament-page` | `make:halogen-page` |
| `make:filament-widget` | `make:halogen-widget` |
| `make:filament-cluster` | `make:halogen-cluster` |
| `make:filament-importer`, `make:filament-exporter` | `make:halogen-importer`, `make:halogen-exporter` |
| `make:filament-form-field`, `make:filament-table-column`, `make:filament-infolist-entry` | `make:halogen-component`, with `--column` or `--entry` for the last two |
| `make:filament-theme` | `make:halogen-theme` |
| The plugin skeleton | :rust[`make:halogen-plugin StockAlerts --crate`]:go[`make:halogen-plugin StockAlerts --module --repository https://github.com/acme/halogen-stock-alerts`]:php[`make:halogen-plugin StockAlerts --package --repository https://github.com/acme/halogen-stock-alerts`] |
| A package of icons | [An icon set](../panels/appearance.md#icon-sets), in a package that you write |
| Publishing the stubs | :rust[`halogen:stubs`]:go[`halogen:stubs`]:php[`vendor:publish --tag=halogen-stubs`] |
| `filament:check-translations` | :rust[Nothing to run. Halogen checks your translations when the application starts.]:go[Nothing to run. Halogen checks your translations when the application starts.]:php[`halogen:doctor`, which lists the labels that a language leaves in English] |
| `filament:optimize`, `filament:optimize-clear` | :rust[Nothing to run. The panel is part of your binary.]:go[Nothing to run. The panel is part of your binary.]:php[`halogen:cache`, `halogen:clear`. Laravel's `optimize` and `optimize:clear` run them too.] |
| `filament:upgrade` | :rust[Follow the [upgrade guide](../prologue/upgrade/index.md)]:go[Follow the [upgrade guide](../prologue/upgrade/index.md)]:php[`vendor:publish --tag=halogen-assets --force`] |

## Panel

You configure a panel in one place, as you do in a panel provider. [Panel methods](panel-methods.md) lists everything it has.

### Setup and accounts

These methods decide where the panel is and who may sign in:

| In Filament | In Halogen |
|---|---|
| `PanelProvider` | :rust[`providers.add(admin::panel())`]:go[`laravel.Options.Packages`]:php[`Halogen\PanelProvider`, whose `panel` method takes nothing and returns `Panel::make('admin')`] |
| `canAccessPanel` | :rust[`Panel::new(AdminPolicy::view_panel)`]:go[`halogen.NewPanel("admin", policies.ViewPanel)`]:php[`accessFor('open-admin')`, with an ability of Laravel's gate] |
| `path` | :rust[`path("/admin")`]:go[`Path("/admin")`]:php[`path('/admin')`] |
| `domain` | :rust[`domain`]:go[`Domain`]:php[`domain`] |
| `id` | :rust[`id::<Warehouse>()`, with a type that implements `PanelId`]:go[The first argument of `NewPanel`]:php[The argument of `Panel::make`] |
| `getCurrentPanel` | :rust[`halogen::is_panel::<Warehouse>()`]:go[`panels.CurrentPanel(ctx).ID()`]:php[`CurrentPanel::is('warehouse')`, `CurrentPanel::id()`] |
| `spa` | Always on |
| `login` | :rust[`login`, `without_login`]:go[`Login`, `WithoutLogin`]:php[`login`, `withoutLogin`] |
| `authGuard` | :rust[`guard`, with a type that implements `RequestGuard`]:go[`Guard`, with a function]:php[`guard`] |
| `registration`, `passwordReset` | :rust[`registration`, `password_reset`]:go[`Registration` with `accounts.NewRegistration`, `PasswordReset`]:php[`registration`, `passwordReset`] |
| `emailVerification`, `profile` | :rust[`email_verification`, `profile`]:go[`EmailVerification`, `Profile`]:php[`emailVerification`, `profile`] |
| `multiFactorAuthentication` | :rust[`multi_factor_authentication`, `app`, `email`, `passkeys`]:go[`MultiFactorAuthentication` with `accounts.NewMultiFactorAuthentication`, `App`, `Email`, `Passkeys`]:php[`multiFactorAuthentication` with `MultiFactorAuthentication::make`, `app`, `email`, `passkeys`] |
| `MultiFactorAuthenticationProvider`, `getManagementSchemaComponents` | :rust[`provider`, `actions`]:go[`Provider`, `Actions`]:php[`provider`, `actions`] |
| `resources`, `pages` | :rust[`resource`, `page`]:go[`Resources`, `Pages`]:php[`resources`, `pages`] |
| `discoverResources`, `discoverPages` | :rust[`resource`, `page`, for each class]:go[`Resources`, `Pages`, with each one]:php[`discover`] |
| `plugin` | :rust[`plugin`, `plugin_with`]:go[`Plugins`]:php[`plugins`] |
| The plugin marketplace | The [plugin directory](../plugins/publish-a-plugin.md#list-it-in-the-plugin-directory) |

### Appearance and navigation

These methods change how the panel looks and what its menu shows:

| In Filament | In Halogen |
|---|---|
| `colors` | :rust[`colors`, `primary`]:go[`Colors`, `Primary`]:php[`colors`, `primary`] |
| `darkMode(false)`, `defaultThemeMode` | :rust[`default_theme_mode`, `without_theme_switcher`]:go[`DefaultThemeMode`, `WithoutThemeSwitcher`]:php[`defaultThemeMode`, `withoutThemeSwitcher`] |
| `brandName`, `brandLogo`, `brandLogoHeight` | :rust[`brand_name`, `brand_logo`, `brand_logo_height`]:go[`BrandName`, `BrandLogo`, `BrandLogoHeight`]:php[`brandName`, `brandLogo`, `brandLogoHeight`] |
| `darkModeBrandLogo`, `favicon` | :rust[`dark_mode_brand_logo`, `favicon`]:go[`DarkModeBrandLogo`, `Favicon`]:php[`darkModeBrandLogo`, `favicon`] |
| `font` | :rust[`font`, `Font::new`, `url`]:go[`Font`, `NewFont`, `URL`]:php[`font`, `Font::make`, `url`] |
| `viteTheme` | :rust[`theme`]:go[`Theme`]:php[`theme`] |
| A theme package | :rust[`theme_preset`]:go[`ThemePreset`]:php[`themePreset`] |
| `navigationGroups` | :rust[`navigation_groups`, `NavigationGroup`]:go[`NavigationGroups`, `navigation.NewGroup`]:php[`navigationGroups`, `NavigationGroup`] |
| `NavigationItem`, `url` | :rust[`navigation_item`, `NavigationItem`, `url`]:go[`NavigationItems`, `navigation.NewItem`, `URL`]:php[`navigationItems`, `NavigationItem`, `url`] |
| `parentItem`, `activeIcon` | :rust[`parent_item`, `active_icon`]:go[`ParentItem`, `ActiveIcon`]:php[`parentItem`, `activeIcon`] |
| `navigation` | :rust[`navigation_with`]:go[`NavigationFunc`]:php[`navigationUsing`] |
| `topNavigation`, `topbar(false)` | :rust[`top_navigation`, `without_topbar`]:go[`TopNavigation`, `WithoutTopbar`]:php[`topNavigation`, `withoutTopbar`] |
| `navigation(false)`, `breadcrumbs(false)` | :rust[`without_navigation`, `without_breadcrumbs`]:go[`WithoutNavigation`, `WithoutBreadcrumbs`]:php[`withoutNavigation`, `withoutBreadcrumbs`] |
| `userMenuItems` | :rust[`user_menu_items`]:go[`UserMenuItems`, `NewMenuItem`, `NewActionMenuItem`]:php[`userMenuItems`, `MenuItem::make`, `MenuItem::action`] |
| `sidebarCollapsibleOnDesktop`, `sidebarWidth` | :rust[`sidebar`, `fully_collapsible`, `without_collapsing`, `width`]:go[`Sidebar`, `FullyCollapsible`, `WithoutCollapsing`, `Width`]:php[`sidebar`, `fullyCollapsible`, `withoutCollapsing`, `width`] |
| `maxContentWidth` | :rust[`max_content_width`]:go[`MaxContentWidth`]:php[`maxContentWidth`] |
| `FilamentIcon::register` | :rust[`icons`, `IconAlias`]:go[`Icons`, `schema.IconAlias`]:php[`icon`, `IconAlias`] |
| A Blade Icons set | :rust[`icon_set`]:go[`IconSet`]:php[`iconSet`] |

### Behavior

These methods change how the panel works for everyone:

| In Filament | In Halogen |
|---|---|
| `unsavedChangesAlerts` | On by default. :rust[`without_unsaved_changes_alerts`]:go[`WithoutUnsavedChangesAlerts`]:php[`withoutUnsavedChangesAlerts`] turns it off |
| `databaseTransactions` | :rust[`database_transactions`]:go[`DatabaseTransactions`]:php[Always on, for each write with its hooks] |
| `databaseNotifications` | :rust[`database_notifications`]:go[`DatabaseNotifications`]:php[`databaseNotifications`] |
| `globalSearch(false)`, `globalSearchKeyBindings` | :rust[`without_global_search`, `global_search_key_bindings`]:go[`WithoutGlobalSearch`, `GlobalSearchKeyBindings`]:php[`withoutGlobalSearch`, `globalSearchKeyBindings`] |
| `globalSearch` | :rust[`global_search_provider`]:go[`GlobalSearchProviders`]:php[`globalSearchProviders`] |
| `renderHook` | :rust[`render_hook`, `RenderHook::SidebarNavEnd`]:go[`RenderHooks`, `schema.RenderHookSidebarNavEnd`]:php[`renderHooks`, `RenderHook::SidebarNavEnd`] |
| `FilamentAsset::register` | :rust[`asset_module`]:go[`AssetModules`]:php[`assetModules`] |
| `broadcasting` | :rust[`broadcasting`]:go[`Broadcasting`]:php[`broadcasting`] |
| `FilamentTimezone::set` | :rust[`timezone`, `timezone_with`]:go[`Timezone`, `TimezoneFunc`]:php[`timezone`, `timezoneUsing`] |

### Tenants

A panel for several stores or teams uses these names. [Tenancy](../users/tenancy.md) explains them:

| In Filament | In Halogen |
|---|---|
| `tenant`, `slugAttribute` | :rust[`tenant::<Store>()`, `tenant_slug_attribute`]:go[`Tenant[models.Store]()`, `TenantSlugAttribute`]:php[`tenant(Store::class)`, `slugAttribute`] |
| `HasTenants`, `getTenants`, `canAccessTenant`, `HasDefaultTenant` | :rust[`tenants`, `can_access_tenant`, `default_tenant`]:go[`Tenants`, `CanAccessTenant`, `DefaultTenant`]:php[`HasTenants`, `panelTenants`, `canAccessTenant`, `HasDefaultTenant`] |
| `HasName`, `HasAvatar` | :rust[`name`, `avatar_url`]:go[`TenantName`, `TenantAvatarURL`]:php[`Tenant`, `tenantName`, `HasTenantAvatar`, `tenantAvatarUrl`] |
| `Filament::getTenant` | :rust[`halogen::tenancy::key::<Store>()?`]:go[`tenancy.Key[int64](ctx)`]:php[`app(CurrentTenant::class)->get()`] |
| `tenantRoutePrefix`, `tenantMiddleware` | :rust[`tenant_route_prefix`, `tenant_middleware`]:go[`TenantRoutePrefix`, `TenantMiddleware`]:php[`tenantRoutePrefix`, `tenantMiddleware`] |
| `tenantDomain` | :rust[`tenant_domain("{tenant}.example.com")`]:go[`TenantDomain("{tenant}.example.com")`]:php[`tenantDomain('{tenant}.example.com')`] |
| `tenantRegistration`, `tenantProfile` | :rust[`tenant_registration`, `tenant_profile`]:go[`TenantRegistration`, `TenantProfile`]:php[`tenantRegistration`, `tenantProfile`] |
| `tenantBillingProvider`, `requiresTenantSubscription` | :rust[`tenant_billing_provider`, `requires_tenant_subscription`]:go[`TenantBillingProvider`, `RequiresTenantSubscription`]:php[`tenantBillingProvider`, `requiresTenantSubscription`] |
| `$tenantOwnershipRelationshipName` | :rust[`tenant_ownership_relationship`]:go[`TenantOwnershipRelationship`]:php[`tenantOwnershipRelationship`] |
| `$isScopedToTenant = false` | :rust[`without_tenant_scope`]:go[`WithoutTenantScope`]:php[`isScopedToTenant`, a method that returns `false`] |

## Resources

:rust[A resource implements `ResourceHooks`. For [data of your own](../resources/custom-data-sources.md), it implements `StoreHooks`, and a relation manager implements `RelationManagerHooks`.]:go[You name the user type once, with `panels := halogen.For[models.User]()`. Then you create each resource from `panels`.]:php[A resource extends `Halogen\Resource`, as in Filament, but its methods aren't static. What Filament keeps in a static property, such as `$navigationLabel`, is a method here. The icon, the group and the place in the sidebar are in the attribute `#[Navigation]`, and the address is in `#[Slug]`. Only `$model` stays a property, and a `PostResource` for `App\Models\Post` doesn't need it.] [Resource methods](resource-methods.md) lists the rest:

| In Filament | In Halogen |
|---|---|
| `Resource`, `$model` | :rust[`#[halogen::resource]`, `model`, `policy`, `ResourceHooks`]:go[`panels.NewResource`, `Policy`]:php[`Resource`, `$model`] |
| `$recordTitleAttribute`, `$slug` | :rust[`record_title_attribute`, `slug`]:go[`RecordTitleAttribute`, `Slug`]:php[`recordTitle`, `#[Slug]`] |
| `$modelLabel`, `$pluralModelLabel` | :rust[`model_label`, `plural_model_label`]:go[`ModelLabel`, `PluralModelLabel`]:php[`modelLabel`, `pluralModelLabel`] |
| `$navigationLabel`, `$navigationIcon`, `$navigationGroup`, `$navigationSort` | :rust[`navigation_label`, `navigation_icon`, `navigation_group`, `navigation_sort`]:go[`NavigationLabel`, `NavigationIcon`, `NavigationGroup`, `NavigationSort`]:php[`navigationLabel`, and `#[Navigation]` for the icon, the group and the sort] |
| `$navigationParentItem`, `$activeNavigationIcon` | :rust[`navigation_parent_item`, `navigation_active_icon`]:go[`NavigationParentItem`, `NavigationActiveIcon`]:php[`navigationParentItem`, `navigationActiveIcon`] |
| `getNavigationBadge` | :rust[`navigation_badge`]:go[`NavigationBadgeFunc`]:php[`navigationBadge`, from the interface `HasNavigationBadge`] |
| `form` | :rust[`form`]:go[`Form`]:php[`form`] |
| `table` | :rust[`table`]:go[`Table`]:php[`table`] |
| `infolist` | :rust[`infolist`]:go[`Infolist`]:php[`infolist`] |
| `getEloquentQuery` | :rust[`query`]:go[`Scope`, `QueryFunc`]:php[`query`] |
| `getRelations` | :rust[`relation_managers`]:go[`RelationManagers`]:php[`relationManagers`] |
| `getPages` | :rust[A resource has all of its pages. You may [leave some out](../resources/index.md#leaving-out-pages).]:go[A resource has all of its pages. You may [leave some out](../resources/index.md#leaving-out-pages).]:php[A resource has all of its pages. You may [leave some out](../resources/index.md#leaving-out-pages) with `hasCreatePage`, `hasEditPage` and `hasViewPage`.] |
| `ManageRecords` | :rust[`simple`]:go[`Simple`]:php[`isSimple`] |
| `$parentResource` | :rust[`parent`, `parent_relationship`]:go[`ParentResource`]:php[`parentRelationship`] |
| `SoftDeletes` | :rust[`soft_deletes`]:go[`SoftDeletes`]:php[The same trait, which Halogen finds on your model] |
| `getRecordRouteBindingEloquentQuery` without the scope of `SoftDeletes` | Nothing to write. A record in the trash opens on its own pages. |
| `restore`, `forceDelete` | :rust[`restore`, `force_delete`]:go[`Restore`, `ForceDelete`]:php[`restore`, `forceDelete`] |
| `replicate` | :rust[`replicate`]:go[`Replicate`]:php[`replicate`], after :rust[`view` and `create`]:go[`View` and `Create`]:php[`view` and `create`] |

### Saving and links

These methods run around a save, and link to the pages of a resource:

| In Filament | In Halogen |
|---|---|
| `beforeCreate`, `afterCreate`, `beforeSave`, `afterSave` | :rust[`before_create`, `after_create`, `before_save`, `after_save`]:go[`BeforeCreate`, `AfterCreate`, `BeforeSave`, `AfterSave`]:php[The same names, on the resource] |
| `before` and `after` of `DeleteAction` | :rust[`before_delete`, `after_delete`]:go[`BeforeDelete`, `AfterDelete`]:php[`beforeDelete`, `afterDelete`] |
| `before` and `after` of `RestoreAction` and `ForceDeleteAction` | :rust[`before_restore`, `after_restore`, `before_force_delete`, `after_force_delete`]:go[`BeforeRestore`, `AfterRestore`, `BeforeForceDelete`, `AfterForceDelete`]:php[`beforeRestore`, `afterRestore`, `beforeForceDelete`, `afterForceDelete`] |
| `mutateFormDataBeforeFill`, `mutateFormDataBeforeCreate`, `mutateFormDataBeforeSave` | :rust[`mutate_before_fill`, `mutate_before_create`, `mutate_before_save`]:go[`MutateBeforeFill`, `MutateBeforeCreate`, `MutateBeforeSave`]:php[`mutateBeforeFill`, `mutateBeforeCreate`, `mutateBeforeSave`] |
| `handleRecordCreation`, `handleRecordUpdate` | :rust[`create_record`, `save_record`, `delete_record`]:go[`CreateRecordFunc`, `SaveRecordFunc`, `DeleteRecordFunc`]:php[`createRecord`, `saveRecord`, `deleteRecord`] |
| `getRedirectUrl`, `getCreatedNotification` | :rust[`create_page_redirect`, `edit_page_redirect`, `created_notification`, `saved_notification`]:go[`CreatePageRedirectFunc`, `EditPageRedirectFunc`, `CreatedNotificationFunc`, `SavedNotificationFunc`]:php[`createPageRedirect`, `editPageRedirect`, `createdNotification`, `savedNotification`] |
| `refreshFormData` | Nothing to call. After an action the page draws its buttons and entries again, and a save of the open form [keeps what the action wrote](../resources/editing-records.md#stale-saves). |
| `resourceCreatePageRedirect`, `resourceEditPageRedirect` | :rust[`resource_create_page_redirect`, `resource_edit_page_redirect`]:go[`ResourceCreatePageRedirect`, `ResourceEditPageRedirect`]:php[`resourceCreatePageRedirect`, `resourceEditPageRedirect`] |
| `stickyFormActions`, `$areFormActionsSticky` | :rust[`without_sticky_form_actions`, `autosave`]:go[`WithoutStickyFormActions`, `Autosave`]:php[`hasStickyFormActions`, `autosave`] |
| `getUrl('edit')` | :rust[`url`, `ResourcePage::Edit`]:go[`EditURL`]:php[`editUrl`] |
| `CreateAction`, `fillForm` | :rust[`create_url_with`]:go[`CreateURL`]:php[`createUrl`] |
| `getGloballySearchableAttributes`, `getGlobalSearchResultDetails` | :rust[`globally_searchable_attributes`, `global_search_result_details`]:go[`GloballySearchableAttributes`, `GlobalSearchResultDetailsFunc`]:php[`globalSearch`, with `GlobalSearch::make` and `detailsUsing`] |
| `getGlobalSearchEloquentQuery` | :rust[`modify_global_search_query`]:go[`ModifyGlobalSearchQueryFunc`]:php[`queryUsing` on `GlobalSearch`] |

## Pages and clusters

These names belong to the pages you add beside your resources:

| In Filament | In Halogen |
|---|---|
| `$title`, `$navigationLabel`, `$navigationIcon`, `$shouldRegisterNavigation` | :rust[`title`, `navigation_label`, `navigation_icon`, `navigation`]:go[`NewPage`, `NavigationLabel`, `NavigationIcon`, `WithoutNavigation`]:php[`title`, `navigationLabel`, `#[Navigation]`, `hasNavigation`] |
| A page or dashboard of your own | :rust[`PanelPage`, `NAVIGATION_ICON`, `NAVIGATION_ACTIVE_ICON`, `NAVIGATION_PARENT_ITEM`, `SHOULD_REGISTER_NAVIGATION`]:go[`NewCustomPage`, `NewDashboard`]:php[`Page`, `FormPage`, `CustomPage`, `Dashboard`] |
| `getHeaderWidgets`, `getFooterWidgets` | :rust[`header_widgets`, `footer_widgets`]:go[`HeaderWidgets`, `FooterWidgets`]:php[`headerWidgets`, `footerWidgets`] |
| `getRecordSubNavigation` | :rust[`record_sub_navigation`, `SubNavigation`]:go[`RecordSubNavigation`, `NewSubNavigation`]:php[`recordSubNavigation`, `SubNavigationPage`] |
| `InteractsWithRecord` | :rust[`#[halogen::page]` with `resource`]:go[`NewRecordPage`]:php[`RecordPage`, `RecordFormPage`] |
| `ManageRelatedRecords` | :rust[`relation`]:go[`Relation`]:php[`SubNavigationPage::relation`] |
| `Cluster`, `$clusterBreadcrumb` | :rust[`halogen::Cluster`, `breadcrumb`]:go[`halogen.NewCluster`, `Breadcrumb`]:php[`Halogen\Cluster`, `breadcrumb`] |
| `$cluster` | :rust[`cluster`]:go[`Cluster`]:php[`cluster`] |

## Forms

:rust[Every field is in `halogen::form`, under the name it has in Filament.]:go[Every field is in the `form` package, and its name starts with `New`. For example, `Toggle` is `form.NewToggle`. The columns in `table` and the entries in `entries` follow the same rule.]:php[Every field is in the `Halogen\Form` namespace, under the name it has in Filament. Look at your imports when you move a form, because a class of Filament has the same short name.]

| In Filament | In Halogen |
|---|---|
| `TextInput`, `required`, `maxLength` | :rust[`TextInput`, `required`, `max_length`]:go[`NewTextInput`, `Required`, `MaxLength`]:php[`TextInput`, `required`, `maxLength`] |
| `email`, `tel`, `password`, `revealable` | :rust[`email`, `tel`, `password`, `revealable`]:go[`Email`, `Tel`, `Password`, `Revealable`]:php[`email`, `tel`, `password`, `revealable`] |
| `prefix`, `suffix`, `mask` | :rust[`prefix`, `suffix`, `mask`]:go[`Prefix`, `Suffix`, `Mask`]:php[`prefix`, `suffix`, `mask`] |
| `numeric`, `integer`, `step`, `minValue`, `maxValue` | :rust[`numeric`, `integer`, `step`, `min_value`, `max_value`]:go[`Numeric`, `Integer`, `Step`, `MinValue`, `MaxValue`]:php[`numeric`, `integer`, `step`, `minValue`, `maxValue`] |
| `placeholder`, `helperText`, `hiddenLabel`, `inlineLabel` | :rust[`placeholder`, `helper_text`, `hidden_label`, `inline_label`]:go[`Placeholder`, `HelperText`, `HiddenLabel`, `InlineLabel`]:php[`placeholder`, `helperText`, `hiddenLabel`, `inlineLabel`] |
| `Select`, `relationship` | :rust[`Select::relationship`]:go[`NewSelect`, `Relationship`]:php[`Select::relationship`] |
| `searchable`, `preload` | :rust[`searchable`, `preload`]:go[`Searchable`, `Preload`]:php[`searchable`, `preload`] |
| `createOptionForm`, `editOptionForm` | :rust[`create_option_form`, `create_option_form_with`, `edit_option_form`]:go[`CreateOptionForm`, `CreateOptionFormWith`, `EditOptionForm`]:php[`createOptionForm`, `createOptionFormUsing`, `editOptionForm`] |
| `Select`, `options` | :rust[`Select::new`, `options`, `enum_options`]:go[`NewSelect`, `Options`, `EnumOptions`]:php[`Select::make`, `options`, `Select::enum`] |
| `options` with a closure that reads `$get` | :rust[`options_with`]:go[`OptionsFunc`]:php[`optionsUsing`], which loads them again when [the other field](../forms/select.md#options-that-depend-on-another-field) changes |
| `selectablePlaceholder(false)` | :rust[`without_selectable_placeholder`]:go[`WithoutSelectablePlaceholder`]:php[`withoutSelectablePlaceholder`] |
| `HasLabel`, `HasColor`, `HasIcon`, `HasDescription` | :rust[The same names, which you derive on an [enum](../resources/enums.md)]:go[The methods `Label`, `Color` and `Icon` of an [enum](../resources/enums.md)]:php[`HasLabel`, `HasColor` and `HasIcon` on an [enum](../resources/enums.md), and `descriptions` on the field] |
| A tree of categories | :rust[`Select::tree`]:go[`NewTreeSelect`]:php[`TreeSelect::relationship`] |
| `MorphToSelect`, `types` | :rust[`MorphToSelect`, `MorphToSelectType`]:go[`NewMorphToSelect`, `NewMorphToSelectType`]:php[`MorphToSelect`, `MorphType`] |
| `Toggle`, `Checkbox`, `Radio`, `ToggleButtons`, `CheckboxList` | The same names |
| `inline` on `Radio`, `grouped` on `ToggleButtons` | :rust[`inline`, `grouped`]:go[`Inline`, `Grouped`]:php[`inline`, `grouped`] |
| `DatePicker`, `DateTimePicker`, `TimePicker` | The same names, with :rust[`native`]:go[`Native`]:php[`native`] for the pickers of the browser |
| `minDate`, `maxDate` with a closure | :rust[`after_or_equal`, `before_or_equal` with another field, `after_date`, `before_date` with today]:go[`AfterOrEqual`, `BeforeOrEqual` with another field, `AfterDate`, `BeforeDate` with today]:php[`afterOrEqual`, `beforeOrEqual` with another field, `afterDate`, `beforeDate` with today] |
| `Textarea`, `RichEditor`, `MarkdownEditor`, `CodeEditor` | The same names |
| `FileUpload`, `image`, `multiple`, `reorderable` | :rust[`FileUpload`, `image`, `reorderable`. It takes several files when the column holds a list.]:go[`NewFileUpload`, `Image`, `Reorderable`. It takes several files when the column holds a list.]:php[`FileUpload`, `image`, `reorderable`. It takes several files when the column holds a list.] |
| `acceptedFileTypes`, `maxFiles` | :rust[`accepted_file_types`, `max_files`]:go[`AcceptedFileTypes`, `MaxFiles`]:php[`acceptedFileTypes`, `maxFiles`] |
| `TagsInput`, `KeyValue`, `ColorPicker`, `Slider`, `Hidden` | The same names |
| `Repeater`, `relationship` | :rust[`Repeater::has_many`]:go[`NewHasManyRepeater`]:php[`Repeater::hasMany`] |
| `defaultItems`, `orderColumn`, `extraItemActions` | :rust[`default_items`, `order_column`, `extra_item_actions`]:go[`DefaultItems`, `OrderColumn`, `ExtraItemActions`]:php[`defaultItems`, `orderColumn`, `extraItemActions`] |
| `disableOptionsWhenSelectedInSiblingRepeaterItems` | :rust[`distinct_sibling_options`]:go[`DistinctSiblingOptions`]:php[`distinctSiblingOptions`] |
| `Repeater`, `schema` | :rust[`Repeater::new`, `schema`, `halogen::Input`]:go[`NewRepeater`, `Schema`]:php[`Repeater::make`, with a class for the item] |
| `Builder`, `blocks` | :rust[`Builder`, `block`, `halogen::Blocks`]:go[`NewBuilder`, `Block`, `NewBuilderBlock`]:php[`Builder`, `blocks`, `BuilderBlock`] |
| `Section`, `Fieldset`, `Grid`, `Group`, `Tabs`, `Wizard`, `Flex`, `FusedGroup` | The same names |
| `columns`, `columnSpan` | :rust[`columns`, `column_span`, `Responsive::from`]:go[`Columns`, `ColumnSpan`, `ResponsiveColumnSpan`]:php[`columns`, `columnSpan`] |
| `columnSpanFull`, `columnStart` | :rust[`column_span_full`, `column_start`]:go[`ColumnSpanFull`, `ColumnStart`]:php[`columnSpanFull`, `columnStart`] |
| `grow(false)` | :rust[`without_grow`]:go[`WithoutGrow`]:php[`withoutGrow`] |
| `__('shop.in_stock')` | :rust[`label`]:go[`Label`]:php[`label`] |
| `JsField` | :rust[`CustomField`]:go[`NewCustomField`]:php[`CustomField`] |

### State and validation

These methods react to what the user types and check it:

| In Filament | In Halogen |
|---|---|
| `Hidden`, `default` | :rust[`Hidden::fill_on_create`]:go[`NewHidden`, `FillOnCreateFunc`]:php[`Hidden`, `default`] |
| `default` with a closure | :rust[`default_with`]:go[`DefaultFunc`]:php[`defaultUsing`] |
| `visible` | :rust[`visible_when`]:go[`VisibleWhen`]:php[`visibleWhen`] |
| `hiddenOn`, `disabledOn` | :rust[`hidden_on`, `disabled_on`]:go[`HiddenOn`, `DisabledOn`]:php[`hiddenOn`, `disabledOn`] |
| `disabled` with `dehydrated` | :rust[`read_only`]:go[`ReadOnly`]:php[`readOnly`], which shows the value and never saves it. Set it on the server in a [hook](../resources/lifecycle-hooks.md). |
| `live`, `afterStateUpdated` | :rust[`live`, `after_state_updated`]:go[`Live`, `AfterStateUpdated`]:php[`afterStateUpdated`] |
| `live(onBlur: true)`, `live(debounce: 500)` | :rust[`live_on_blur`, `live_debounced`]:go[`LiveOnBlur`, `LiveDebounced`]:php[`liveOnBlur`, `liveDebounced`] |
| `suffixAction` | :rust[`suffix_action`]:go[`SuffixAction`, `action.NewFormAction`]:php[`suffixAction`, with a class that extends `FormAction`] |
| `unique(ignoreRecord: true)` | :rust[`unique`]:go[`Unique`]:php[`unique`] |
| `rules`, `regex` | :rust[`rules`, `regex`, `min_length`]:go[`Rules`, `Regex`, `MinLength`, `RulesFunc`]:php[`rules`, `regex`, `minLength`] |

## Tables

These names belong to the columns and rows of a table:

| In Filament | In Halogen |
|---|---|
| `TextColumn`, `searchable`, `sortable` | :rust[`TextColumn`, `searchable`, `sortable`]:go[`NewTextColumn`, `Searchable`, `Sortable`]:php[`TextColumn`, `searchable`, `sortable`] |
| `TextColumn::make('customer.name')` | :rust[`TextColumn::relationship`]:go[`NewTextColumn(&o.Customer.Name)`]:php[`TextColumn::relationship`] |
| `badge`, `color`, `icon` | :rust[`badge`, `enum_labels`, `enum_colors`, `enum_icons`, `icon_with`]:go[`Badge`, `EnumLabels`, `EnumColors`, `EnumIcons`, `IconFunc`]:php[`badge`, `TextColumn::enum`, `colors`, `icons`, `iconUsing`] |
| `money` with a closure | :rust[`money_with`]:go[`MoneyFunc`]:php[`moneyUsing`] |
| `money`, `dateTime`, `since` | :rust[`money("USD")`, `date_time`, `since`]:go[`Money("USD")`, `DateTime`, `Since`]:php[`money('USD')`, `dateTime`, `since`] |
| `date`, `numeric`, `limit`, `placeholder` | :rust[`date`, `numeric`, `limit`, `placeholder`]:go[`Date`, `Numeric`, `Limit`, `Placeholder`]:php[`date`, `numeric`, `limit`, `placeholder`] |
| `markdown`, `html`, `copyable`, `tooltip` | :rust[`markdown`, `html`, `copyable`, `tooltip`]:go[`Markdown`, `HTML`, `Copyable`, `Tooltip`]:php[`markdown`, `html`, `copyable`, `tooltip`] |
| `weight`, `alignEnd` | :rust[`weight`, `alignment(Alignment::End)`]:go[`Weight`, `Alignment(schema.AlignmentEnd)`]:php[`weight`, `alignment(Alignment::End)`] |
| `toggleable`, `toggleable(isToggledHiddenByDefault: true)`, `toggledHiddenByDefault` | :rust[`toggleable`, `toggleable_hidden_by_default`]:go[`Toggleable`, `ToggleableHiddenByDefault`]:php[`toggleable`, `toggleableHiddenByDefault`] |
| `counts` | :rust[`TextColumn::count`]:go[`NewCountTextColumn`]:php[`TextColumn::count`] |
| `getStateUsing`, `state` | :rust[`TextColumn::computed`, `TextColumn::loaded`]:go[`NewComputedTextColumn`, `NewLoadedTextColumn`]:php[`TextColumn::computed`, `TextColumn::loaded`] |
| `color`, `description` | :rust[`color_with`, `description_with`]:go[`ColorFunc`, `DescriptionFunc`]:php[`colorUsing`, `description`, `descriptionUsing`] |
| `IconColumn`, `ImageColumn`, `ColorColumn` | The same names |
| `ToggleColumn`, `CheckboxColumn`, `SelectColumn`, `TextInputColumn` | The same names |
| `recordUrl`, `recordUrl(null)` | :rust[`record_url_with`, `without_record_url`]:go[`RecordURLFunc`, `WithoutRecordURL`]:php[`recordUrlUsing`, `withoutRecordUrl`] |
| `recordClasses`, `striped` | :rust[`record_color_with`, `striped`]:go[`RecordColorFunc`, `Striped`]:php[`recordColorUsing`, `striped`] |
| `stackedOnMobile` | On by default. Turn it off with :rust[`without_stacked_on_mobile`]:go[`WithoutStackedOnMobile`]:php[`withoutStackedOnMobile`]. |
| `summarize` | :rust[`summarize`, `Sum`, `Average`]:go[`Summarize`, `NewSum`, `NewAverage`]:php[`summarize`, `Sum`, `Average`] |
| `ColumnGroup` | :rust[`ColumnGroup`]:go[`NewColumnGroup`]:php[`ColumnGroup`] |
| `Split`, `Stack`, `Panel` | :rust[`Split`, `Stack`, `CollapsiblePanel`]:go[`NewSplit`, `NewStack`, `NewPanel`]:php[`Split`, `Stack`, `Panel`] |

### Searching, sorting and selecting

These methods decide which records a table shows and in which order:

| In Filament | In Halogen |
|---|---|
| `searchable(isIndividual: true)` | :rust[`searchable_individually`]:go[`SearchableIndividually`]:php[`searchableIndividually`], with `search_columns[name]` in the address |
| `searchUsing`, `Scout` | :rust[`search_mode`, `SearchMode::FullText`, `SearchMode::Trigram`, `search_with`, `search_engine`]:go[`SearchMode`, `SearchModeFullText`, `SearchModeTrigram`, `SearchFunc`]:php[`searchMode`, `SearchMode::FullText`, `SearchMode::Trigram`, `searchUsing`, `searchEngine`] |
| `defaultSort` | :rust[`default_sort_by`, `Sort::desc`]:go[`DefaultSort`]:php[`defaultSort`, `defaultSortBy`] |
| `sortable` | :rust[`Sort::named`, `order_with`]:go[`NewNamedSort`, `OrderFunc`, `DefaultSortBy`]:php[`Sort::using`] |
| `groups`, `defaultGroup` | :rust[`groups`, `Group`, `labels`, `default_group`]:go[`Groups`, `NewGroup`, `Labels`, `DefaultGroup`]:php[`groups`, `Group`, `labels`, `defaultGroup`] |
| `getTabs`, `modifyQueryUsing`, `badge` | :rust[`tabs`, `Tab`, `filter`, `scope`, `query_with`, `badge_count`]:go[`Tabs`, `NewTab`, `Filter`, `Scope`, `QueryFunc`, `BadgeCount`]:php[`tabs`, `Tab`, `filter`, `queryUsing`, `badgeCount`] |
| `lazyLoadedBadge`, `badgeColor` | :rust[`badge_count`, `badge_color`]:go[`BadgeCount`, `BadgeColor`]:php[`badgeCount`, `badgeColor`] |
| `paginated`, `paginationMode` | :rust[`paginated`, `cursor_paginate`, `simple_paginate`]:go[`Paginated`, `CursorPaginate`, `SimplePaginate`]:php[`paginated`, `cursorPaginate`, `simplePaginate`] |
| `defaultPaginationPageOption` | :rust[`default_pagination_page_option`]:go[`DefaultPaginationPageOption`]:php[`defaultPaginationPageOption`] |
| `maxSelectableRecords`, `selectCurrentPageOnly` | :rust[`max_selectable_records`, `select_current_page_only`]:go[`MaxSelectableRecords`, `SelectCurrentPageOnly`]:php[`maxSelectableRecords`, `selectCurrentPageOnly`] |
| `poll('10s')` | :rust[`poll(Duration::from_secs(10))`]:go[`Poll(10 * time.Second)`]:php[`poll(10)`] |
| `persistFiltersInSession` | On by default. Turn it off with :rust[`without_query_persistence`]:go[`WithoutQueryPersistence`]:php[`withoutQueryPersistence`]. |
| `records` | :rust[`TableSource`, `halogen::Row`]:go[`NewStoreResource`, `TableSource`]:php[`recordStore`, `TableSource`] |
| `reorderable` | :rust[`reorderable`]:go[`Reorderable`]:php[`reorderable`], which shows the whole list on one page |

### Filters

These filters narrow a table:

| In Filament | In Halogen |
|---|---|
| `TernaryFilter` | :rust[`TernaryFilter::new`]:go[`NewTernaryFilter`]:php[`TernaryFilter::make`] |
| `TernaryFilter`, `queries` | :rust[`TernaryFilter::query`, `query_with`]:go[`NewQueryTernaryFilter`, `QueryFunc`]:php[`TernaryFilter::query`, `queryUsing`] |
| `SelectFilter`, `options` | :rust[`SelectFilter`, `options`]:go[`NewSelectFilter`, `Options`, `EnumOptions`]:php[`SelectFilter`, `options`, `SelectFilter::enum`] |
| `SelectFilter`, `relationship` | :rust[`SelectFilter::relationship`]:go[`NewRelationshipSelectFilter`]:php[`SelectFilter::relationship`] |
| A range of dates | :rust[`DateFilter`]:go[`NewDateFilter`]:php[`DateFilter`] |
| `TrashedFilter` | :rust[`TrashedFilter`]:go[`NewTrashedFilter`]:php[`TrashedFilter`] |
| `Filter`, `query` | :rust[`QueryFilter`, `scope`, `query_with`]:go[`NewQueryFilter`, `Scope`, `QueryFunc`]:php[`QueryFilter`, `queryUsing`] |
| `QueryBuilder`, `constraints` | :rust[`QueryBuilder`, `constraints`, `TextConstraint`, `NumberConstraint`]:go[`NewQueryBuilder`, `Constraints`, `NewTextConstraint`, `NewNumberConstraint`]:php[`QueryBuilder`, `constraints`, `TextConstraint`, `NumberConstraint`] |
| `BooleanConstraint`, `DateConstraint` | :rust[`BooleanConstraint`, `DateConstraint`]:go[`NewBooleanConstraint`, `NewDateConstraint`]:php[`BooleanConstraint`, `DateConstraint`] |
| `indicateUsing` | :rust[`indicators_with`]:go[`IndicatorsFunc`]:php[`indicatorsUsing`] |
| `filtersLayout`, `deferFilters` | :rust[`filters_layout`, `FiltersLayout::AboveContent`, `defer_filters`]:go[`FiltersLayout`, `FiltersLayoutAboveContent`, `DeferFilters`]:php[`filtersLayout`, `FiltersLayout::AboveContent`, `deferFilters`] |

## Infolists

A view page shows these entries:

| In Filament | In Halogen |
|---|---|
| `TextEntry`, `money` | :rust[`TextEntry`, `money`]:go[`NewTextEntry`, `Money`]:php[`TextEntry`, `money`] |
| `IconEntry`, `ImageEntry`, `ColorEntry` | The same names. A [`FileEntry`](../infolists/file-entry.md) lists files, which Filament leaves to plugins |
| `CodeEntry`, `KeyValueEntry`, `RepeatableEntry` | The same names |
| `visible` | :rust[`visible_with`, `visible_for`]:go[`VisibleFunc`, `VisibleFor`]:php[`visibleUsing`, `visibleFor`] |

## Actions

:rust[The built-in actions keep their names.]:go[The built-in actions keep their names, with `New` in front. For example, `EditAction` is `action.NewEditAction`.]:php[The built-in actions keep their names, in the `Halogen\Action` namespace.] The other names are close too:

| In Filament | In Halogen |
|---|---|
| `Action`, `action` | :rust[`Action`]:go[`action.NewRecordAction`, `Definition`, `Authorize`, `Handle`]:php[`Action`, `ability`, `handle`] |
| `schema` | :rust[`Input`, `schema`]:go[`action.Definition`, `Schema`]:php[`Input`, and `schema` in `definition`] |
| `recordActions`, `toolbarActions` | :rust[`record_actions`, `toolbar_actions`]:go[`RecordActions`, `ToolbarActions`]:php[`recordActions`, `toolbarActions`] |
| `groupedBulkActions` | :rust[`toolbar_actions`]:go[`ToolbarActions`]:php[`toolbarActions`] |
| `ActionGroup` | :rust[`ActionGroup`]:go[`NewActionGroup`]:php[`ActionGroup`] |
| `getHeaderActions` | :rust[`index_header_actions`, `create_header_actions`, `edit_header_actions`, `view_header_actions`]:go[`IndexHeaderActions`, `CreateHeaderActions`, `EditHeaderActions`, `ViewHeaderActions`]:php[`indexHeaderActions`, `createHeaderActions`, `editHeaderActions`, `viewHeaderActions`] |
| `BulkAction` | :rust[`BulkAction`, `BulkCollectionAction`]:go[`NewBulkAction`, `NewBulkCollectionAction`]:php[`BulkAction`, `BulkCollectionAction`] |
| A header action without a record | :rust[`ResourceAction`]:go[`NewResourceAction`]:php[`ResourceAction`] |
| `requiresConfirmation`, `modalHeading` | :rust[`requires_confirmation`, `modal_heading`]:go[`RequiresConfirmation`, `ModalHeading`]:php[`requiresConfirmation`, `modalHeading`] |
| `modalDescription`, `modalIcon`, `modalIconColor` | :rust[`modal_description`, `modal_icon`, `modal_icon_color`]:go[`ModalDescription`, `ModalIcon`, `ModalIconColor`]:php[`modalDescription`, `modalIcon`, `modalIconColor`] |
| `modalWidth`, `slideOver`, `modalSubmitActionLabel` | :rust[`modal_width`, `slide_over`, `modal_submit_action_label`]:go[`ModalWidth`, `SlideOver`, `ModalSubmitActionLabel`]:php[`modalWidth`, `slideOver`, `modalSubmitActionLabel`] |
| `extraModalFooterActions` | :rust[`extra_footer_action`]:go[`ExtraFooterAction`]:php[`extraFooterAction`] |
| `fillForm` | :rust[`fill_with`]:go[`FillFunc`]:php[`fillUsing`] |
| Entries in the `schema` of a modal | :rust[`content`]:go[`Content`]:php[`content`] |
| `visible`, `hidden`, `disabled` with a closure | :rust[`visible_with`, `disabled_with`]:go[`VisibleFunc`, `DisabledFunc`]:php[`visibleUsing`, `disabledUsing`] |
| `label`, `icon`, `color`, `tooltip`, `badge` with a closure | :rust[`label_with`, `icon_with`, `color_with`, `tooltip_with`, `badge_with`]:go[`LabelFunc`, `IconFunc`, `ColorFunc`, `TooltipFunc`, `BadgeFunc`]:php[`labelUsing`, `iconUsing`, `colorUsing`, `tooltipUsing`, `countBadgeUsing`] |
| `keyBindings` | :rust[`key_bindings`, `KeyBinding::primary`]:go[`KeyBindings`, `NewKeyBinding`]:php[`keyBindings`, `KeyBinding::make`] |
| `Notification`, `success` | :rust[`ActionResult::success`]:go[`action.Success`]:php[`ActionResult::success`] |
| `sendToDatabase` | :rust[`send_to_database`, `queue_to_database`]:go[`SendToDatabase`, `QueueToDatabase`]:php[`sendToDatabase`, `queueToDatabase`] |
| `successRedirectUrl` | :rust[`redirect`]:go[`Redirect`]:php[`redirect`] |
| `url`, `openUrlInNewTab` | :rust[`UrlAction`, `url_with`, `open_url_in_new_tab`]:go[`NewURLAction`, `URLFunc`, `OpenURLInNewTab`]:php[`UrlAction`, `urlUsing`, `openUrlInNewTab`] |
| `chunkSelectedRecords(100)` | :rust[`queued`]:go[`Queued`]:php[`queued`] |
| `deselectRecordsAfterCompletion` | :rust[`deselect_records_after_completion`]:go[`DeselectRecordsAfterCompletion`]:php[`deselectRecordsAfterCompletion`] |
| `CreateAction`, `ViewAction`, `EditAction`, `ReplicateAction` | The same names |
| `excludeAttributes`, `mutateRecordDataUsing` | :rust[`excluded_attributes`, `mutate_record_data_with`]:go[`ExcludedAttributes`, `MutateRecordDataFunc`]:php[`excludedAttributes`, `mutateRecordDataUsing`] |
| Related records copied in the `after` of `ReplicateAction` | :rust[`copied_items`]:go[`CopiedItems`]:php[`copiedItems`] |
| `DeleteAction`, `RestoreAction`, `ForceDeleteAction` | The same names. For selected records, use `DeleteBulkAction`, `RestoreBulkAction` and `ForceDeleteBulkAction`. |
| `AttachAction`, `DetachAction`, `AssociateAction`, `DissociateAction` | The same names. For selected records, use `DetachBulkAction` and `DissociateBulkAction`. |
| `ExportAction`, `ImportAction`, `ExportBulkAction` | :rust[`export`, `import`, `ExportBulkAction`]:go[`Export`, `Import`, `action.NewExportBulkAction`]:php[`export`, `import`, `ExportBulkAction`] |
| `ImportColumn`, `requiredMapping`, `example`, `resolveRecord` | :rust[`ImportColumn`, `required_mapping`, `example`, `resolve_record`]:go[`imports.NewColumn`, `RequiredMapping`, `Example`, `ResolveRecord`]:php[`ImportColumn`, `requiredMapping`, `example`, `resolveRecord`] |
| `formats` | :rust[`formats`, `ExportFormat`, `Xlsx`, `Csv`]:go[`Formats`, `export.Format`, `xlsx.Workbook`, `export.CSV`]:php[`formats`, `Halogen\Export\Format`, `Xlsx`, `Csv`] |

## Dashboards and widgets

These names belong to a dashboard and what it shows:

| In Filament | In Halogen |
|---|---|
| `Dashboard` | :rust[`dashboard`]:go[`NewDashboard`]:php[`Dashboard`, whose empty `#[Slug('')]` makes it the home page] |
| `Dashboard::getTitle` | :rust[`PanelPage::title`]:go[`Title`]:php[`title`] |
| `HasFiltersForm`, `filtersForm` | :rust[`Filters`, `filters`]:go[`NewDashboard`, `Filters`]:php[`filtersForm`, with a class for `$filters`] |
| `StatsOverviewWidget`, `Stat` | :rust[`StatsOverviewWidget`, `Stat::new`, `Stat::of`, `count`]:go[`NewStatsOverview`, `NewStat`, `NewStatAggregate`, `Count`, `Sum`]:php[`StatsOverviewWidget`, `Stat::make`, `Stat::count`, `Stat::sum`] |
| `description`, `descriptionIcon`, `chart` of a `Stat` | :rust[`description`, `description_icon`, `chart`]:go[`Description`, `DescriptionIcon`, `Chart`]:php[`description`, `descriptionIcon`, `chart`] |
| `InteractsWithPageTable`, `getPageTableQuery` | :rust[`table_query`]:go[`TableQuery`]:php[`tableQuery`], which has the search, the filters and the tab of [the list](../widgets/dashboards.md#resource-widgets) |
| `ChartWidget`, `getData` | :rust[`ChartWidget::line`, `Trend::of`]:go[`NewLineChart`, `NewTrend`]:php[`ChartWidget`, `Chart::line`, `Trend::of`] |
| `TableWidget` | :rust[`TableWidget`]:go[`NewTableWidget`]:php[`TableWidget`] |
| `canView`, `$columnSpan`, `$isLazyLoaded`, `$pollingInterval` | :rust[`visible_for`, `column_span`, `eager`, `poll`]:go[`VisibleFor`, `ColumnSpan`, `Eager`, `Poll`]:php[`Widget::make`, then `visibleFor`, `columnSpan`, `eager`, `poll`] |

## Tests

:rust[Import `InteractsWithHalogen` and `AssertsHalogenPages` from `halogen::testing` to use these methods.]:go[These helpers are in the `halogentest` package.]:php[Use the `Halogen\Testing\InteractsWithPanels` trait in your tests. It works with Pest and with PHPUnit.] [Testing](../testing/index.md) shows them in use:

| In Filament | In Halogen |
|---|---|
| `livewire` | :rust[`app.halogen().index::<OrderResource>()`]:go[`halogentest.ReadList`]:php[`$this->panel()->resource(OrderResource::class)->index()`] |
| `assertCanSeeTableRecords` | :rust[`assert_halogen`, `assert_can_see_table_records`]:go[`AssertCanSeeTableRecords`]:php[`assertCanSeeTableRecords`] |
| `searchTable`, `sortTable`, `filterTable` | :rust[`search`, `sort`, `filter`]:go[`?search=10263`, `?sort=-placed_at`, `?filter[status]=pending`]:php[`search`, `sort`, `filter`] |
| `fillForm`, `call('create')` | :rust[`store`, `FormData`]:go[`halogentest.ResourceAt`, `Store`]:php[`store`] |
| `assertHasFormErrors` | :rust[`assert_has_form_errors`]:go[`AssertHasFormErrors`]:php[`assertInvalid`] |
| `callAction` | :rust[`call_action`]:go[`halogentest.CallAction`]:php[`callAction`] |
| `selectTableRecords` | :rust[`call_bulk_action`]:go[`halogentest.CallBulkAction`]:php[`callBulkAction`] |
| `assertNotified` | :rust[`assert_notified`]:go[`halogentest.AssertNotified`]:php[`assertNotified`] |
| `setCurrentPanel`, `setTenant` | :rust[`panel`, `tenant`]:go[Write both in the address you request]:php[The arguments of `$this->panel()`] |

## What works another way

A few parts of Filament have no counterpart with the same name. This is what to use for them:

| In Filament | In Halogen |
|---|---|
| Livewire and Blade | [Pages](../panels/custom-pages.md#custom-pages) and [components](../customization/custom-components.md) of your own |
| `visibleJs`, `hiddenJs` | :rust[`visible_when`, `hidden_when`]:go[`VisibleWhen`, `HiddenWhen`]:php[`visibleWhen`, `hiddenWhen`], which run in the browser [without JavaScript](../forms/conditional-fields.md) |
| Strict authorization | Always on. Every resource has a [policy](../users/authorization.md). |
| `make:filament-livewire-form`, `make:filament-livewire-table`, `make:filament-livewire-schema` | A resource or a page |
| `make:filament-rich-content-custom-block` | :rust[`CustomBlock`]:go[`form.NewCustomBlock`]:php[`CustomBlock`] |
| The Spatie plugins and Shield | Plugins from the [directory](https://halogenhq.dev/plugins) |

:::php
Three habits change as well:

- **Finding your classes.** One method, `discover`, finds the resources and the pages of a directory. You name the widgets in `widgets` or on their dashboard.
- **Closures.** In Filament, most methods take a closure that sees the record or the form. In Halogen, use the method whose name ends in `Using` or `When` for that.
- **Fields without a column.** A field takes a column of your model. Use `$order->input('notify')` for a [value that you don't save](../forms/fields.md#extra-inputs).
:::

## What Halogen adds

These features of Halogen have no row above. Each has a page or a section of its own:

| To | Use |
|---|---|
| Catch a wrong field type | :rust[The compiler]:go[The compiler]:php[PHPStan and the test of your panel], since a field takes :rust[a typed column]:go[a pointer to a field]:php[the column of the model] |
| Catch a mistake before anyone opens the panel | The [checks at startup](error-messages.md) |
| Check your database and assets | [`halogen:doctor`](commands.md#halogendoctor) |
| Choose what draws the panel | :rust[`renderer::<React>()`, `renderer::<Vue>()`, `renderer::<Svelte>()`]:go[`Renderer(react.New())`, `Renderer(vue.New())`, `Renderer(svelte.New())`]:php[`renderer(React::class)`, `renderer(Vue::class)`, `renderer(Svelte::class)`] |
| Share a component without a framework | [Custom elements](../customization/custom-elements.md) |
| Keep a value away from some users | [Field authorization](../users/authorization.md#field-authorization) |
| Show a change before the server answers | :rust[`optimistic` or `optimistic_with`]:go[`Optimistic` or `OptimisticFunc`]:php[`optimistic` or `optimisticUsing`] on [an action](../actions/results-and-undo.md#optimistic) |
| Take back a change | [Undo](../actions/results-and-undo.md#undo) |
| Notice that someone else saved first | [Stale saves](../resources/editing-records.md#stale-saves) |
| Test every page of a resource at once | [Smoke tests](../testing/index.md#smoke-tests), with :rust[`assert_resource_smoke` and `assert_schema_snapshot`]:go[`AssertResourceSmoke` and `AssertSchemaSnapshot`]:php[`assertWorks` and `assertSchemaSnapshot`] |
| Test that stores can't see each other | :rust[`assert_tenant_isolation`]:go[`AssertTenantIsolation`]:php[`assertTenantIsolation`], in [tests with tenants](../testing/actions-and-accounts.md#tenancy) |
| Work together | [Saved views](../tables/tabs-and-saved-views.md#saved-views), [dashboards that each user arranges](../widgets/dashboards.md#layouts), the [activity log](../resources/activity-log.md) and [discussions](../panels/collaboration.md#discussions) |
| Let AI clients and scripts in | The [MCP server](../ai-and-api/mcp-server.md) and the [HTTP API](../ai-and-api/http-api.md) |
