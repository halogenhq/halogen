---
title: Boot and compile errors
description: Read a panel's startup report and correct renderer, navigation, account, plugin, action and type errors.
type: reference
related:
  - reference/boot-resources
  - reference/boot-forms
  - reference/configuration
  - test-and-deploy/set-up-tests
  - test-and-deploy/doctor
---

Match each line to the declaration it names. The tables quote message fragments. Substitute your own names and paths.

| The report names | Look under |
|---|---|
| Route, relationship, widget or tenant | [Resources](boot-resources.md) |
| Field, rule or missing Create value | [Forms](boot-forms.md) |
| Query, source or import | [Tables](boot-forms.md#boot-tables) |
| Renderer, navigation, account or plugin | [Panel and integrations](#boot-configuration) |
| Trigger or shortcut | [Actions](#boot-actions) |
| Model, policy or argument type | [Compile errors](#compile-errors) |

:::rust
Under `the panel at` … `can't boot`, fix each line independently. If two resources `share the slug` `orders`, rename one. If `a create could leave out` `customer_id`, require the customer on Create or supply it on the server.

Run the installer's assertion inside an application test to check configured plugins and public assets. It panics with the combined report.
:::

:::go
`laravel.New` reports the problems joined by `Register`. Give **Storefront** a destination and change the second slug to `labels`.

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the Storefront navigation item leads nowhere: set its URL or URLFunc
halogen: the admin panel's Labels resource: its slug "Labels" isn't in kebab case: set one with Slug, such as "labels"
```

The installer's assertion checks declarations. Start the application too for plugin installation, disks and public assets.
:::

::include[../../rust/examples/shop/tests/panel_boots.rs#reference/boot-errors/2]{meta='title="tests/panel_boots.rs"'}

::include[../../go/examples/shop/docs/reference/boot-errors/tests/panel_test.go#reference/boot-errors/2]{meta='title="admin/panel_test.go"'}

Run the check again after resolving collisions. Check database tables after migration with [the doctor](../test-and-deploy/doctor.md).

## Panel and integrations [#boot-configuration]

### Renderer and assets

| Message | Cause and fix |
|---|---|
| :rust[`no renderer draws its pages`]:go[`has no renderer`] | Register :rust[`.renderer::<halogen_react::React>()`]:go[`Renderer(react.New())`]. |
| `isn't a plain name` | Give the renderer an ID such as `react`. |
| `renderer` … `was built for schema version` | Match the renderer release to Halogen. |
| `version.json` … `isn't` | Rebuild with matching `@halogenhq/core`. |
| `bundle has no` … `app.css` | Embed the entire build, including styles and fonts. |
| `bundle has no` … `ssr.js` | Include the server entry or disable :rust[`ssr`]:go[`SSR`]. |
| `but the panel's renderer is` | Retarget the asset module or use custom elements. |
| :rust[`whose ID isn't a plain name`]:go[`isn't a renderer's ID`] | Replace the module's package name with the renderer ID. |
| `asset module` … `lists schema version` | Rebuild against matching core. |
| `none of the panel's asset modules lists` | Declare the name in :rust[`components` or `pages`]:go[`Components` or `Pages`]. |
| `asset module` … `isn't in the public directory` | Deploy its build directory. |
| `theme` … `isn't in the public directory` | Compile and ship its CSS. |
| `manifest.json` … `with no entry` | Use `extensions.vite.config` in a separate output directory. |
| :rust[`on an origin that the panel's Content Security Policy doesn't allow`]:go[`origin allowed by style-src`] | Serve the stylesheet locally or allow its origin. |

:::go
`bundle has no assets` means the embedded bundle is empty. Build before embedding.
:::

### Navigation and clusters

| Message | Cause and fix |
|---|---|
| `top navigation shows in the topbar` | Restore the top bar. |
| :rust[`top_navigation` and `without_navigation`]:go[`TopNavigation and WithoutNavigation`] | Remove one setting. |
| `leave its user menu no place` | Restore the sidebar or top bar. |
| :rust[`navigation item has no URL`]:go[`navigation item leads nowhere`] | Supply :rust[`url`]:go[`URL` or `URLFunc`]. |
| `navigation item names` … `panel doesn't register` | Register its target. |
| `two navigation items name` | Keep one item per target. |
| `navigation item names` … `joins the cluster` | Target the cluster itself. |
| :rust[`none of the panel's resources and pages joins`]:go[`navigation item names a *halogen.Cluster`] | Register a member. |
| :rust[`is its own parent`]:go[`is under itself`] | Choose another parent. |
| :rust[`isn't a resource or a page`]:go[`item is under` … `panel doesn't register`] | Register the parent. |
| `in another group` | Match the parent's group. |
| `itself under another` | Flatten to one child level. |
| `sub-navigation doesn't nest` | Remove the cluster member's parent. |
| :rust[`parent of the navigation item` … `joins the cluster`]:go[`item is under` … `joins the cluster`] | Choose a parent outside the cluster. |
| `and the navigation group` | Assign the group to the cluster. |
| `sub-navigation keeps its items' icons` | Remove the active icon. |
| `cluster` … `has an empty label` | Give the cluster a title. |
| `clusters` … `share the slug` | Assign distinct paths. |
| `nested under a parent's records and joins` | Cluster the parent instead. |
| :rust[`home dashboard and joins the cluster`]:go[`home dashboard cannot join a cluster`] | Give the dashboard a slug. |
| :rust[`user menu item has no URL`]:go[`user menu item leads nowhere`] | Supply a destination. |
| `user menu has the action` … `twice` | Keep one trigger. |

:::rust
| Message | Cause and fix |
|---|---|
| `leads to the Activity page` | Enable the page before adding `NavigationItem::activity()`. |
| `two navigation items lead to the Activity page` | Remove the duplicate. |
| `whose resources' slugs start with` | Prefix a handwritten slug with the cluster slug. |
:::

:::go
Keep one Activity link. Without `ActivityLogPage`, `ActivityURL` fails when the sidebar requests the route.
:::

### Accounts and services

| Message | Cause and fix |
|---|---|
| `import tells its user` | Register :rust[`database_notifications::<S>()`]:go[`DatabaseNotifications`] for completion notices. |
| `export is queued` | Register the same store for download links. |
| :rust[`multi-factor authentication but no profile`]:go[`needs a Profile`] | Enable the profile for factor management. |
| :rust[`social login has no providers`]:go[`SocialLogin needs at least one provider`] | Supply a provider. |
| :rust[`social login offers the provider` … `twice`]:go[`social login provider` … `listed twice`] | Keep one registration. |
| :rust[`two providers with the ID`]:go[`multi-factor authentication lists` … `twice`] | Use distinct second-factor IDs. |
| `social login and no login page` | Restore the login page. |
| `can't poll more often` | Poll at intervals of at least 1 ms. |
| :rust[`Activity page lists`]:go[`ActivityLogPage needs ActivityLog`] | Configure the log before the page and specify access. |
| :rust[`global search can't wait`]:go[`GlobalSearchDebounce must be`] | Keep the delay within 0–5 seconds. |
| `global search needs a key binding` | Supply a palette shortcut. |
| :rust[`retention prunes the panel's activity log`]:go[`ActivityLogRetention needs ActivityLog`] | Configure the log before setting positive retention. |
| `discussions notify through` | Enable database notifications. |
| :rust[`discussions' mail sends`]:go[`DiscussionMail mails`] | Register discussions before enabling mail. |

:::go
`passkeys need an application URL` requires a domain in `APP_URL`, such as `https://shop.example.com`.

`provider ID` … `isn't one of its own` requires a distinct kebab-case ID outside `app`, `email` and `passkey`.
:::

### Files and languages

| Message | Cause and fix |
|---|---|
| `disk` … `doesn't have` | Configure the named disk. |
| `a public disk` | Use a private disk. :rust[`allow_public_files_disk`]:go[`AllowPublicFilesDisk`] permits downloads by URL. |
| :rust[`config section` … `isn't set`]:go[`STOCK_ALERTS_THRESHOLD is 0`] | :rust[Derive `laravel::config::Section` and register the section.]:go[Set a positive threshold, such as `10`, before installing the plugin.] |
| `locale` … `has no messages` | Add :rust[`Panel::translations`]:go[`Translations`] for that locale. |
| `translations name messages` | Correct unknown core keys. |
| `catalog has no` … `messages` | Supply the missing locale. |
| `messages lack` | Translate each declared key. |
| `messages name keys` | Remove undeclared keys. |
| `isn't a time zone` | Use an IANA name like `Asia/Ho_Chi_Minh`. |
| `isn't a BCP 47 language tag` | Replace `vi_VN` with `vi-VN`. |
| `ISO 4217` | Use `EUR` for euros. |

### Plugins and panels

| Message | Cause and fix |
|---|---|
| `plugin` … `was built for schema version` | Match the plugin release to Halogen. |
| `plugins` … `share the ID` | Assign distinct IDs. |
| `only the host may set` | Remove the setting from plugin registration. |
| `doesn't say which schema version` | Declare the module's build version. |
| `plugin says its bundle was built` | Rebuild and match the plugin and module versions. |
| `none of the plugin's asset modules` | List the component in a compatible plugin module. |
| `domain` … `isn't a host` | Omit scheme and path. |
| `two panels` … `have the ID` | Give each a distinct ID. |
| `are both at` | Separate paths or domains. |

:::rust
`comes right after` `Panel::new` means earlier registrations already bound the ID. Call `id::<Wholesale>()` first.
:::

:::go
`plugin` … `is added twice` means the same type appears twice. Keep one registration.

`panel's ID` … `isn't in kebab case` requires a name such as `shop-admin`.
:::

## Actions and key bindings [#boot-actions]

| Message | Cause and fix |
|---|---|
| `runs on a record, and the page has none` | Use :rust[`record_actions`, `edit_header_actions` or `view_header_actions`]:go[`RecordActions`, `EditHeaderActions` or `ViewHeaderActions`]. |
| `runs on no record` | Use a page header or :rust[`toolbar_actions`]:go[`ToolbarActions`]. |
| `both bind` | Assign distinct shortcuts on that page. |
| `opens the command palette` | Leave `mod+k` to the palette, `?` to help and `mod+s` to form saves. |
| `also presses the focused button` | Combine Enter with Alt or :rust[`KeyBinding::primary(Key::Enter)`]:go[`action.NewKeyBinding(action.KeyEnter).Primary()`]. |
| `key bindings, which no shortcut runs` | Remove shortcuts from :rust[bulk]:go[toolbar] actions. |
| `can't run the form actions` | Use Create, Edit or a submitting schema page. |
| :rust[`acts as another user`]:go[`offers ImpersonateAction`] | Enable :rust[`impersonation()`]:go[`Impersonation()`] on the panel. |

## Compile errors [#compile-errors]

:rust[The toggle below fails because the product name is text.]:go[Giving `form.NewToggle` the product name fails. Bind the boolean flag instead.]

::include[../../rust/examples/shop/tests/compile_fail/reference/boot_errors/component_doesnt_fit_column.rs#reference/boot-errors/compile-errors-2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/admin/products.go#reference/boot-errors/compile-errors-2]{meta='title="admin/products.go"'}

:::rust
```text
error[E0277]: a boolean component can't show a column of type `String`
```

`Toggle`, `Checkbox`, `Radio::boolean`, `ToggleButtons::boolean` and `IconColumn::boolean` require `bool`. Use `Toggle::new(Product::featured)` or `TextInput::new(Product::name)`.

| Message | Cause and fix |
|---|---|
| `Draft: laravel::model::Model` … `is not satisfied` | Apply `#[model]` or choose a model. |
| `lacks a method` … `authorizes with` | The note `a resource's policy has` lists the signatures. Implement public `view_any`, `create`, `update` and `delete`. `view` defaults to `update`. Soft deletes need `restore` and `force_delete`. Check [policy arguments and returns](../users-and-access/policies.md). |
| `isn't an action of` | Implement `halogen::Action<OrderResource>` for `MarkAsShipped` and add it to that resource's `record_actions`. |
| `isn't a column of` | Use the model's own column. For `a relationship's column is a column of its related model`, use `TextColumn::relationship(Product::category, Category::name)`. |
| `a resource's slug is one path segment` | Use `slug = "blog-posts"`. |
:::

:::go
```text
cannot use &p.Name (value of type *string) as *bool value in argument to form.NewToggle
```

Use `form.NewTextInput(&p.Name)` for text. These other type and declaration checks run at boot.

| Message | Cause and fix |
|---|---|
| `has no ID field` | Give `Draft` a model key named `ID`. |
| `its policy leaves out Delete` | Supply `ViewAny`, `Create`, `Update` and `Delete`. `View` defaults to `Update`. |
| `runs on the records of models.Order` | Place `MarkAsShipped` on orders. |
| `isn't a column of Product` | Take `&p.Name` from the form's product probe. |
| `slug "shop_products" isn't in kebab case` | Use `Slug("shop-products")`. |
:::
