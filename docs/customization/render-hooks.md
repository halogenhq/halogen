---
title: Render Hooks
description: Add your own content to a page that Halogen draws, and choose who sees it, on which pages and with what data.
type: reference
api:
  rust: halogen::RenderHook
  go: halogenhq.dev/halogen.RenderHook
  php: Halogen\HookComponent
related:
  - customization/custom-elements
  - customization/custom-components
  - panels/custom-pages
  - plugins/build-a-plugin
---

## Introduction

Sometimes you only want to add one thing to a page that Halogen draws. For example, a new employee can't log in yet, and the login page should say whom to ask. A render hook puts a component of yours at a place that Halogen names, such as the one under the login form.

You write two things:

1. A component, which draws the content in the browser.
2. A line on the panel, which says where the component goes and what data it receives.

If you need a whole page of your own, write a [custom page](../panels/custom-pages.md) instead.

## Writing the component

This command creates a component for a render hook:

:::rust
```shell
laravel make:halogen-component LoginHelp --element --hook
```
:::

:::go
```shell
laravel make:halogen-component LoginHelp --element --hook
```
:::

:::php
```shell
php artisan make:halogen-component LoginHelp --element --hook
```
:::

It writes a [custom element](custom-elements.md), which is plain JavaScript and needs no build step. The panel puts your data in the `props` property, and the element draws it:

```js {title="public/halogen/components/login-help.js"}
class LoginHelp extends HTMLElement {
    #props;

    set props(props) {
        this.#props = props;
        this.#render();
    }

    connectedCallback() {
        this.#render();
    }

    #render() {
        if (!this.isConnected || !this.#props) return;
        this.className = 'text-sm text-muted-foreground';
        this.textContent = `No account yet? Write to ${this.#props.contact}.`;
    }
}

customElements.define('app-login-help', LoginHelp);
```

:rust[On the server, describe what the component receives:]:go[On the server, describe what the component receives:]:php[The command also writes `resources/js/halogen/login-help.schema.json`. Describe there what the component receives, so that a [test can check it](../testing/resources.md#testing-a-render-hook). The server sends the values as an array, so it needs no class.]

::include[../../rust/examples/shop/src/admin/components/login_help.rs#extending/render-hooks/1]{meta='title="src/admin/components/login_help.rs"'}

::include[../../go/examples/shop/docs/extending/render-hooks/admin/login_help.go#extending/render-hooks/1]{meta='title="admin/login_help.go"'}

:::rust
`COMPONENT` is the name that the JavaScript is registered with. `Props` may be any type that Serde can turn into JSON.
:::

:::go
`LoginHelp` is the name that the JavaScript is registered with. The props may be any type that encodes to JSON.
:::

If you would rather write a component for the panel's renderer, [register it](custom-components.md#registering-the-component) under the same name. It receives your data in a prop called `props`, which the `RenderHookProps` type of `@halogenhq/core` describes.

## Adding the component to the panel

Use the :rust[`render_hook`]:go[`RenderHooks`]:php[`renderHooks`] method to say where the component goes:

::include[../../rust/examples/shop/docs/extending/src/render_hooks.rs#extending/render-hooks/2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/render-hooks/admin/panel.go#extending/render-hooks/2]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/RenderHooks/Snippets.php#extending/render-hooks/2]{meta='title="app/Providers/AdminPanelProvider.php"'}

:rust[The last value holds the data.]:go[`panels.NewRenderHook` takes the place and the name of the component, and `Props` gives it its data.]:php[`HookComponent::make` takes the place and the name of the component, and `props` gives it its data.] This data is the same for everyone, and guests receive it too when the place is on a login page. Don't put private data in it.

:rust[`asset_module`]:go[`AssetModules`]:php[`assetModules`] loads your JavaScript and lists the components it has. If the component isn't in a list, :rust[the application doesn't start]:go[the application doesn't start]:php[`assertPanelBoots` fails, and so does the panel while `APP_DEBUG` is on].

You may add several components at the same place. They appear in the order that you add them.

## Choosing the resources and pages

By default, a component appears on every page that has the place. You may limit it to some resources using :rust[`resource`]:go[`Resources`]:php[`resources`], and to some kinds of page using :rust[`pages`]:go[`Pages`]:php[`pages`]. This note only appears while your team creates or edits a product:

::include[../../rust/examples/shop/docs/extending/src/render_hooks.rs#extending/render-hooks/3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/render-hooks/pages/panel.go#extending/render-hooks/3]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/RenderHooks/Snippets.php#extending/render-hooks/3]{meta='title="app/Providers/AdminPanelProvider.php"'}

:::rust
Use `render_hook_with` when you need more than a place and fixed data. Its function receives the hook, and `props` sets the data. To choose several resources, call `resource` once for each.
:::

:::go
`Resources` takes one or more resources. Pass the same values that you add to the panel, because a resource that isn't on the panel has no pages to show the component on.
:::

:::php
`resources` takes the classes of one or more resources. If the panel has none of them, the component doesn't appear.
:::

## Loading data for each user

If the data depends on the user or the page, load it in a function using :rust[`props_with`]:go[`PropsFunc`]:php[`propsUsing`]. This component counts the orders that wait to be shipped:

::include[../../rust/examples/shop/docs/extending/src/render_hooks.rs#extending/render-hooks/4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/render-hooks/user/panel.go#extending/render-hooks/4]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/RenderHooks/Snippets.php#extending/render-hooks/4]{meta='title="app/Providers/AdminPanelProvider.php"'}

The page doesn't wait for this function. The browser asks for the data once the component comes into view, so a slow query doesn't slow the page down.

The browser asks once for the whole page. Halogen then runs the function of every component that the page may show, including those further down. Keep each query fast, because the browser waits for all of them.

The places around the heading are an exception. If a component there uses a function, the browser asks for the data at once. The user sees a gray box in place of the header until it arrives.

:rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`] takes an ability of a policy. If the user doesn't have it, Halogen doesn't call the function, and the browser receives nothing about the component.

Guests have no user to check. On the login and password pages, use fixed data and no ability.

## Reading the current record

The function also receives the page that the user is on. You may read :rust[the key of its record using `record_key`]:go[the key of its record using `RecordKey`]:php[its record from `$page->record`]. This component shows how many order lines contain the product:

::include[../../rust/examples/shop/docs/extending/src/render_hooks.rs#extending/render-hooks/5]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/render-hooks/record/panel.go#extending/render-hooks/5]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/RenderHooks/Snippets.php#extending/render-hooks/5]{meta='title="app/Providers/AdminPanelProvider.php"'}

Pages such as the list have no record, so :rust[handle `None`]:go[check that the key is there]:php[it's `null` there]. If your component appears on several resources, :rust[`resource_slug`]:go[`Resource`]:php[`$page->resource`] tells you which one the page belongs to.

:rust[`pages`]:go[`Pages`]:php[`pages`] only decides where the browser shows the component. The function may run on other pages of the resource. Check the user's permissions inside it.

## Places [#places]

:::rust
For each place, use the corresponding `RenderHook` variant, such as `RenderHook::LoginFormAfter` for `loginFormAfter`.
:::

:::go
For each place, use the corresponding constant of the `schema` package, such as `schema.RenderHookLoginFormAfter` for `loginFormAfter`.
:::

:::php
For each place, use the corresponding case of `Halogen\Schema\RenderHook`, such as `RenderHook::LoginFormAfter` for `loginFormAfter`.
:::

### Every page

| Place | Where |
|---|---|
| `headEnd` | In the document's head. The component may only draw `meta`, `link` and `title` tags. |
| `bodyEnd` | At the end of the document, such as for a support chat |
| `contentBefore`, `contentAfter` | Above the heading of the page, and below everything in it |
| `topbarStart`, `topbarEnd` | At both ends of the bar at the top |
| `globalSearchBefore`, `globalSearchAfter` | Beside the search field |

### Login and password pages

| Place | Where |
|---|---|
| `loginFormBefore`, `loginFormAfter` | Around the login form |
| `requestPasswordResetFormBefore`, `requestPasswordResetFormAfter` | Around the form that sends a reset link |
| `resetPasswordFormBefore`, `resetPasswordFormAfter` | Around the form that sets a new password |

Guests also receive `headEnd` and `bodyEnd`. Every other place is only for users who are logged in.

### Sidebar and menus

| Place | Where |
|---|---|
| `sidebarNavStart`, `sidebarNavEnd` | Above and below the links in the sidebar |
| `userMenuBefore`, `userMenuAfter` | Around the button that opens the user menu |
| `userMenuItemsBefore`, `userMenuItemsAfter` | Inside the user menu, above and below its items |
| `tenantMenuBefore`, `tenantMenuAfter` | Around the button that opens the tenant menu |
| `tenantMenuItemsBefore`, `tenantMenuItemsAfter` | Inside the tenant menu, above and below its items |
| `subNavigationBefore`, `subNavigationAfter` | Around the links of a record or a cluster |

### Page header and widgets

| Place | Where |
|---|---|
| `pageHeaderHeadingBefore`, `pageHeaderHeadingAfter` | Above the heading, and below it and its description |
| `pageHeaderActionsBefore`, `pageHeaderActionsAfter` | Beside the buttons of the header |
| `pageHeaderWidgetsBefore`, `pageHeaderWidgetsAfter` | Around the widgets at the top of the page |
| `pageFooterWidgetsBefore`, `pageFooterWidgetsAfter` | Around the widgets at the bottom |
| `tableWidgetStart`, `tableWidgetEnd` | Inside a table widget, above and below its table |

### Lists and tables

| Place | Where |
|---|---|
| `listRecordsTabsStart`, `listRecordsTabsEnd` | At both ends of the tabs |
| `listRecordsTableBefore`, `listRecordsTableAfter` | Around the table of a list |
| `tableToolbarStart`, `tableToolbarEnd` | Before the search field, and at the end of the toolbar |
| `tableRecordActionsBefore`, `tableRecordActionsAfter` | Beside the buttons of each row |
| `tableEmptyStateEnd` | Under the message of an empty table |
| `relationManagerBefore`, `relationManagerAfter` | Around the relation managers of a record |

A component beside a row's buttons appears once for each row. Every copy receives the same data, and the key of its own row as `recordKey`.

### Forms and dialogs

| Place | Where |
|---|---|
| `formStart`, `formEnd` | Above the fields, and between the fields and the buttons |
| `actionModalContentBefore`, `actionModalContentAfter` | Around the content of an action's dialog |

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Component | `HookComponent`, with `COMPONENT` and `Props` | `NewRenderHook` | `HookComponent::make` | Name the component and what it receives. |
| Panel | `render_hook`, `render_hook_with` | `RenderHooks` | `renderHooks` | Put the component at a place. |
| Fixed data | `props` | `Props` | `props` | Send the same data to everyone. |
| Loaded data | `props_with` | `PropsFunc` | `propsUsing` | Load the data for the user and the page. |
| Permission | `visible_for` | `VisibleFor` | `visibleFor` | Hide the component from users without an ability. |
| Resources | `resource` | `Resources` | `resources` | Only show it on the pages of some resources. |
| Pages | `pages` | `Pages` | `pages` | Only show it on some kinds of page. |
| Current record | `HookPage::record_key` | `HookPage.RecordKey` | `HookPage::$record` | Read the key of the page's record. |
| Current resource | `HookPage::resource_slug` | `HookPage.Resource` | `HookPage::$resource` | Read which resource the page belongs to. |
