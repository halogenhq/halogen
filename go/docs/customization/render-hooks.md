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
laravel make:halogen-component LoginHelp --element --hook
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

On the server, describe the data that the component receives:

```go title="admin/login_help.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// LoginHelpProps is what the note under the login form receives, which
// resources/js/halogen/login-help.schema.json describes.
type LoginHelpProps struct {
	// Contact is where a member of the team asks for an account.
	Contact string `json:"contact"`
}

// LoginHelp returns the render hook in which the LoginHelp component of the
// asset module renders, such as LoginHelp(schema.RenderHookLoginFormAfter).
func LoginHelp(hook schema.RenderHook) *halogen.RenderHook[models.User] {
	return panels.NewRenderHook(hook, "LoginHelp")
}

```

`LoginHelp` is the name that you register the JavaScript with. The props may be any type that encodes to JSON.

You may also write the component for your panel's renderer, and [register it](custom-components.md#registering-the-component) under the same name. It receives your data in a prop called `props`. Its type is `RenderHookProps`, from `@halogenhq/core`.

## Adding the component to the panel

Add the component to a place using the `RenderHooks` method:

```go title="admin/panel.go"
RenderHooks(
	LoginHelp(schema.RenderHookLoginFormAfter).
		Props(LoginHelpProps{Contact: "olivia@example.com"}),
).
AssetModules(
	halogen.NewAssetModule(halogen.CustomElements{}, "/halogen/elements.js").
		Components("LoginHelp"),
)
```

`panels.NewRenderHook` takes the place and the name of the component, and `Props` sets its data. Everyone receives the same data, and so do guests if the place is on a login page. Don't put anything private in it.

`AssetModules` loads your JavaScript file and lists the components in it. If a component isn't in any list, the application doesn't start.

You may add several components to the same place. They appear in the order that you add them.

## Choosing the resources and pages

By default, a component appears on every page that has its place. You may limit it to some resources using `Resources`, and to some kinds of page using `Pages`. This note only appears when someone creates or edits a product:

```go title="admin/panel.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, which notes under the heading of a
// product's create and edit pages that its prices include sales tax.
func Panel() *halogen.Panel[models.User] {
	products := Products()

	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Resources(products).
		RenderHooks(
			PriceNote(schema.RenderHookPageHeaderHeadingAfter).
				Props(PriceNoteProps{Text: "Prices include sales tax."}).
				Resources(products).
				Pages(schema.PageComponentResourcesCreate, schema.PageComponentResourcesEdit),
		).
		AssetModules(
			halogen.NewAssetModule(halogen.CustomElements{}, "/halogen/elements.js").
				Components("PriceNote"),
		)
}

```

`Resources` takes one or more resources. Pass the same values that you add to the panel. If a resource isn't on the panel, the component doesn't appear for it.

## Loading data for each user

You may load data that depends on the user or the page in a function, using `PropsFunc`. This component counts the orders that wait to be shipped:

```go title="admin/panel.go"
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, which counts the orders that wait to ship
// in the topbar of each member who may list the orders.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		RenderHooks(
			OrdersToShip(schema.RenderHookTopbarEnd).
				PropsFunc(ordersToShip).
				VisibleFor(policies.ViewAnyOrders),
		).
		AssetModules(
			halogen.NewAssetModule(halogen.CustomElements{}, "/halogen/elements.js").
				Components("OrdersToShip"),
		)
}

// ordersToShip counts the pending and processing orders.
func ordersToShip(ctx context.Context, _ *models.User, _ halogen.HookPage) (any, error) {
	open := []models.OrderStatus{models.OrderStatusPending, models.OrderStatusProcessing}
	count, err := model.Query[models.Order]().WhereIn("status", open).Count(ctx)
	if err != nil {
		return nil, err
	}

	return OrdersToShipProps{Count: count}, nil
}

```

`VisibleFor` takes an ability of a policy. If the user doesn't have it, Halogen doesn't call the function, and the browser receives nothing about the component. Without it, every user of the panel gets the data that your function returns.

When your function runs depends on the place:

- **At `contentBefore`, `pageHeaderHeadingBefore`, `pageHeaderHeadingAfter` and `formStart`,** it runs before the page is sent, so the component appears with the page and nothing moves. The page waits for your function, so a slow query delays the whole page, and an error in it fails the page.
- **At any other place,** the browser asks for the data when the component comes into view. The page doesn't wait. The browser asks once for all of these components, and waits for the slowest function.

Guests receive no component that has a function or an ability. On the login and password pages, use fixed data instead.

## Reading the current record

Your function also receives the page that the user is on. You may read the key of its record from `RecordKey`. This component counts the order lines that contain the product:

```go title="admin/panel.go"
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, which counts the order lines of the
// product under the heading of its edit page.
func Panel() *halogen.Panel[models.User] {
	products := Products()

	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Resources(products).
		RenderHooks(
			ProductSales(schema.RenderHookPageHeaderHeadingAfter).
				PropsFunc(productSales).
				Resources(products).
				Pages(schema.PageComponentResourcesEdit),
		).
		AssetModules(
			halogen.NewAssetModule(halogen.CustomElements{}, "/halogen/elements.js").
				Components("ProductSales"),
		)
}

// productSales counts the order lines that hold the page's product, and
// none on a page without one.
func productSales(ctx context.Context, _ *models.User, page halogen.HookPage) (any, error) {
	product, ok := page.RecordKey.(int64)
	if !ok {
		return ProductSalesProps{}, nil
	}
	lines, err := model.Query[models.OrderItem]().Where("product_id", "=", product).Count(ctx)
	if err != nil {
		return nil, err
	}

	return ProductSalesProps{OrderLines: lines}, nil
}

```

A page such as the list has no record. There, `RecordKey` is `nil`. If your component appears on several resources, `Resource` tells you which one the page belongs to.

:::warning
The `Pages` method decides where the component appears, and not who may see its data. Check the user's permissions with an ability or inside your function.
:::

## Places

Each place is a constant of the `schema` package. For example, `loginFormAfter` is `schema.RenderHookLoginFormAfter`.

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
| Component | `NewRenderHook` | Name the component and what it receives. |
| Panel | `RenderHooks` | Put the component at a place. |
| Fixed data | `Props` | Send the same data to everyone. |
| Loaded data | `PropsFunc` | Load the data for the user and the page. |
| Permission | `VisibleFor` | Hide the component from users without an ability. |
| Resources | `Resources` | Only show it on the pages of some resources. |
| Pages | `Pages` | Only show it on some kinds of page. |
| Current record | `HookPage.RecordKey` | Read the key of the page's record. |
| Current resource | `HookPage.Resource` | Read which resource the page belongs to. |
