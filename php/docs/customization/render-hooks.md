# Render Hooks

Add your own content to a page that Halogen draws, and choose who sees it, on which pages and with what data.

## Introduction

A render hook adds a component of yours to a page that Halogen draws. For example, you may tell people under the login form whom to ask for an account.

You write two things:

1. A component, which draws the content in the browser.
2. A line on the panel, which says where the component goes and what data it receives.

To add a whole page, write a [custom page](../panels/custom-pages.md) instead.

## Writing the component

You may create a component for a render hook using this command:

```shell
php artisan make:halogen-component LoginHelp --element --hook
```

It writes a [custom element](custom-elements.md), which is plain JavaScript without a build step. The panel puts your data in the `props` property, and the element draws it:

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

The command also writes `resources/js/halogen/login-help.schema.json`. Describe the data there, so that a [test can check it](../testing/resources.md#testing-a-render-hook). In PHP, you send the data as an array and don't need a class for it.

You may also write the component for your panel's renderer, and [register it](custom-components.md#registering-the-component) under the same name. It receives your data in a prop called `props`. Its type is `RenderHookProps`, from `@halogenhq/core`.

## Adding the component to the panel

Add the component to a place using the `renderHooks` method:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\AssetModule;
use Halogen\HookComponent;
use Halogen\Schema\RenderHook;

->renderHooks([
    HookComponent::make(RenderHook::LoginFormAfter, 'LoginHelp')->props(['contact' => 'olivia@example.com']),
])
->assetModules([AssetModule::make('/halogen/elements.js')->components(['LoginHelp'])]);
```

`HookComponent::make` takes the place and the name of the component, and `props` sets its data. Everyone receives the same data, and so do guests if the place is on a login page. Don't put anything private in it.

`assetModules` loads your JavaScript file and lists the components in it. If a component isn't in any list, `assertPanelBoots` fails, and so does the panel while `APP_DEBUG` is on.

You may add several components to the same place. They appear in the order that you add them.

## Choosing the resources and pages

By default, a component appears on every page that has its place. You may limit it to some resources using `resources`, and to some kinds of page using `pages`. This note only appears when someone creates or edits a product:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\ProductResource;
use Halogen\AssetModule;
use Halogen\HookComponent;
use Halogen\Schema\PageComponent;
use Halogen\Schema\RenderHook;

->resources([ProductResource::class])
->renderHooks([
    HookComponent::make(RenderHook::PageHeaderHeadingAfter, 'PriceNote')
        ->props(['text' => 'Prices include sales tax.'])
        ->resources([ProductResource::class])
        ->pages([PageComponent::ResourcesCreate, PageComponent::ResourcesEdit]),
])
->assetModules([AssetModule::make('/halogen/elements.js')->components(['PriceNote'])]);
```

`resources` takes the classes of one or more resources. If the panel has none of them, the component doesn't appear.

## Loading data for each user

You may load data that depends on the user or the page in a function, using `propsUsing`. This component counts the orders that wait to be shipped:

```php title="app/Providers/AdminPanelProvider.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use App\Models\User;
use Halogen\AssetModule;
use Halogen\HookComponent;
use Halogen\HookPage;
use Halogen\Schema\RenderHook;

->renderHooks([
    HookComponent::make(RenderHook::TopbarEnd, 'OrdersToShip')
        ->propsUsing(fn (User $user, HookPage $page): array => [
            'count' => Order::query()->whereIn('status', [OrderStatus::Pending, OrderStatus::Processing])->count(),
        ])
        ->visibleFor('viewAny', Order::class),
])
->assetModules([AssetModule::make('/halogen/elements.js')->components(['OrdersToShip'])]);
```

`visibleFor` takes an ability of a policy. If the user doesn't have it, Halogen doesn't call the function, and the browser receives nothing about the component. Without it, every user of the panel gets the data that your function returns.

When your function runs depends on the place:

- **At `contentBefore`, `pageHeaderHeadingBefore`, `pageHeaderHeadingAfter` and `formStart`,** it runs before the page is sent, so the component appears with the page and nothing moves. The page waits for your function, so a slow query delays the whole page, and an error in it fails the page.
- **At any other place,** the browser asks for the data when the component comes into view. The page doesn't wait. The browser asks once for all of these components, and waits for the slowest function.

Guests receive no component that has a function or an ability. On the login and password pages, use fixed data instead.

## Reading the current record

Your function also receives the page that the user is on. You may read its record from `$page->record`. This component counts the order lines that contain the product:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\ProductResource;
use App\Models\Product;
use App\Models\User;
use Halogen\AssetModule;
use Halogen\HookComponent;
use Halogen\HookPage;
use Halogen\Schema\PageComponent;
use Halogen\Schema\RenderHook;

->resources([ProductResource::class])
->renderHooks([
    HookComponent::make(RenderHook::PageHeaderHeadingAfter, 'ProductSales')
        ->propsUsing(fn (User $user, HookPage $page): array => [
            'orderLines' => $page->record instanceof Product ? $page->record->orderItems()->count() : 0,
        ])
        ->resources([ProductResource::class])
        ->pages([PageComponent::ResourcesEdit]),
])
->assetModules([AssetModule::make('/halogen/elements.js')->components(['ProductSales'])]);
```

A page such as the list has no record. There, `$page->record` is `null`. If your component appears on several resources, `$page->resource` tells you which one the page belongs to.

:::warning
The `pages` method decides where the component appears, and not who may see its data. Check the user's permissions with an ability or inside your function.
:::

## Places

Each place is a case of `Halogen\Schema\RenderHook`. For example, `loginFormAfter` is `RenderHook::LoginFormAfter`.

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

Guests receive these places, `headEnd` and `bodyEnd`. All others are only for users who are logged in.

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

A component beside the buttons of a row appears once for each row. Each copy receives the same data, with the key of its row as `recordKey`.

### Forms and dialogs

| Place | Where |
|---|---|
| `formStart`, `formEnd` | Above the fields, and between the fields and the buttons |
| `actionModalContentBefore`, `actionModalContentAfter` | Around the content of an action's dialog |

## Available methods

| Option | Method | Does |
|---|---|---|
| Component | `HookComponent::make` | Name the component and what it receives. |
| Panel | `renderHooks` | Put the component at a place. |
| Fixed data | `props` | Send the same data to everyone. |
| Loaded data | `propsUsing` | Load the data for the user and the page. |
| Permission | `visibleFor` | Hide the component from users without an ability. |
| Resources | `resources` | Only show it on the pages of some resources. |
| Pages | `pages` | Only show it on some kinds of page. |
| Current record | `HookPage::$record` | Read the key of the page's record. |
| Current resource | `HookPage::$resource` | Read which resource the page belongs to. |
