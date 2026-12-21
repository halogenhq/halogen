---
title: Insert content with render hooks
description: Insert a component at a render hook, with typed props, policy checks, the page's record and filters for resources and pages.
type: how-to
related:
  - extending/asset-modules
  - extending/custom-elements
  - extending/custom-components
  - plugins/build
prerequisites:
  - concepts/schema-and-renderers
filament: Render hooks
---

Insert a typed component in a named panel region, such as help below the login form or a note under the heading of a product's edit page. Choose a place from the shared [render hook places](../../shared/render-hook-places.md). The server declares the component's name and props, and an asset module draws it in the browser.

## Declare the hook's props

Generate the hook's props and its constructor in the panel's package:

```shell
laravel make:halogen-component LoginHelp --hook
```

The command writes `admin/login_help.go` and the props' JSON Schema, `resources/js/halogen/login-help.schema.json`. Give the props the fields that the component draws, with the names that the schema gives them as `json` tags:

::include[../../../go/examples/shop/docs/extending/render-hooks/admin/login_help.go#extending/render-hooks/1]{meta='title="admin/login_help.go"'}

Props hold the data that the browser's component draws. A hook is structured content rather than HTML rendered on the server, and its renderer component or custom element follows the shared component contracts. The panel encodes the props with `encoding/json/v2`, so any value that encodes as JSON will do, and a field's name on the wire is its tag. The constructor names the component as the asset module registers it. The generated constructor gives props of no fields. This one leaves the props to each registration, so the boot check refuses a registration that forgets them.

## Register the hook and module

Register the note at the login form's trailing place with the panel's `RenderHooks`, and the module that draws it with `AssetModules`:

::include[../../../go/examples/shop/docs/extending/render-hooks/admin/panel.go#extending/render-hooks/2]{meta='title="admin/panel.go"'}

The [asset module](asset-modules.md) implements `LoginHelp` and lists it with `Components`. A `halogen.CustomElements{}` module works with every renderer. A module built with the panel's renderer as its target works with that renderer alone. The module's file is a path of the public directory, which the panel reads and hashes as it boots. The shared [custom-element guide](../../shared/custom-elements.md) describes the drawing and the registry call.

The login form's hooks show to guests. Give them only props that their audience may read: a hook adds no policy around its data. A guest sees only the hooks with fixed props and no `VisibleFor`, in the document's places and around the login and password reset forms.

## Limit the pages and resource

Narrow a registration with `Resources` and `Pages`:

::include[../../../go/examples/shop/docs/extending/render-hooks/pages/panel.go#extending/render-hooks/3]{meta='title="admin/panel.go"'}

`Resources(products)` and the typed `schema.PageComponent` values choose where the price note shows. The resource gives the product list and its create, edit and View pages, and the page components narrow them to the create and edit pages. `Resources` matches the resource value that the panel registers, so pass the panel's own value, as `products` is here, rather than another call of `Products()`. The filters limit where the note draws, and grant no access to the resource. A panel without the resource renders the note nowhere.

## Load props for the user

Compute the props on each visit with `PropsFunc`, and show the hook only to the users whom an ability lets see it with `VisibleFor`:

::include[../../../go/examples/shop/docs/extending/render-hooks/user/panel.go#extending/render-hooks/4]{meta='title="admin/panel.go"'}

The function runs on the server once the page that shows the component asks for its props. The registration carries `props: null` and a `propsKey`, and the browser reads the value from the optional shared prop `renderHookProps`. The function takes the request's context first, which its queries take, and returns any value that encodes as JSON, or an error that fails the request. Guests never see a component whose props come from the user. Scope a query to the user and the tenant when its data is restricted: an ability that hides the hook doesn't turn an unscoped count into an authorized one.

## Read the page's record

The function's third argument, a [`halogen.HookPage`](https://pkg.go.dev/halogenhq.dev/halogen#HookPage), names the page that the component renders on. `Resource` is the slug of the resource whose page it is, such as `products`. `RecordKey` is the key of the page's record, as the write events carry it: the value of the model's ID field, an `int64` for Shop's products. A note under the heading of a product's edit page counts the order lines of that product:

::include[../../../go/examples/shop/docs/extending/render-hooks/record/panel.go#extending/render-hooks/5]{meta='title="admin/panel.go"'}

A record's edit and View pages give the key once they have read the record under its policy, so the key is always one that the user may open. A list and a create page give the resource's slug and a nil key. A hook scoped with `Resources` has its props computed on those resources' pages alone, so the product's count runs nowhere else. Its `Pages` filter applies in the browser, which asks for the props only where the component shows.

## Check registration

The panel's boot check refuses a hook with no component, no props, props that don't encode as JSON or a place outside the layout. It refuses a component that none of the panel's asset modules lists, or, for a plugin's hook, none of the plugin's. The application doesn't start, and the boot report names the place and the component:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's render hook topbarEnd's OrdersToShip has no props: give them with Props or PropsFunc
```

Keep the props' `.schema.json`, their Go type and the registry's name aligned. `halogentest.AssertCustomProps` validates props set once with `Props` against the schema, read from the page's `panel` prop, whose `renderHooks` hold them. A feature test reads props computed with `PropsFunc` from the page's partial reload of `renderHookProps`, which Laravel Go's `ReloadOnly("renderHookProps")` sends, at the `propsKey` that the registration in `panel.renderHooks` carries. [Test server extensions and stores](../testing/extensions.md#check-a-custom-components-props) shows the props check.

## See also

- Reference: [Register and serve asset modules](asset-modules.md)
- How-to: [Build a plugin](../plugins/build.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test server extensions and stores](../testing/extensions.md)
