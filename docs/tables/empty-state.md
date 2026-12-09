---
title: Design the empty state
description: Customize empty-list wording, offer a header action or replace the empty state with an application component.
type: how-to
related:
  - resources/list-page
  - actions/placing-actions
  - extending/render-hooks
  - resources/imports
prerequisites:
  - tables
filament: emptyState
---

Explain an empty catalog and give the team an action that adds its first records.

Before you start: declare a resource table as described in [Tables](index.md).

## What every empty list shows

An unfiltered empty list displays a heading such as **No products**. Users with create access also get **New product**. Search or filters that return no records display **No products match**, an explanation and **Reset** to clear the searches and filters. An empty tab uses the table's ordinary empty state. Empty results have no pager.

## Word it for your list

Set the table's empty heading, description and icon:

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="An empty product list under its Name header, with a package icon, No products in the catalog and Products show here once an admin adds them."}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::Icon;

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required(),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns((TextColumn::new(Product::name),))
            .empty_state_heading("No products in the catalog")
            .empty_state_description("Products show here once an admin adds them.")
            .empty_state_icon(Icon::PackageOpen)
    }
}
# fn main() {}
```

Translate application wording through your [catalog](../panels/languages.md). These settings affect the ordinary empty state; the no-match state uses Halogen's translated text.

## Offer the action that fills the list

Use `empty_state_action::<A>()` to offer an authorized list header action alongside the create button:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::action::{Actions, ResourceAction};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;

use crate::models::{Product, ProductPolicy, User};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required(),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns((TextColumn::new(Product::name),))
            .empty_state_action::<SyncSupplierCatalog>()
    }

    fn index_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_resource_action::<SyncSupplierCatalog>()
    }
}

/// Pulls the supplier's catalog into the shop's products, as drafts.
#[derive(Action)]
pub struct SyncSupplierCatalog;

impl ResourceAction<ProductResource> for SyncSupplierCatalog {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.label("Sync supplier catalog").icon(Icon::RefreshCw)
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(ProductPolicy::create(user))
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let synced = supplier::sync_catalog().await?;
        Ok(ActionResult::success(format!("{synced} products synced as drafts.")))
    }
}
# mod supplier {
#     pub async fn sync_catalog() -> laravel::Result<usize> { Ok(0) }
# }
# fn main() {}
```

The action runs through its own `authorize` method. It must also appear in `index_header_actions`, or the panel fails its boot check. This example denies catalog imports to staff. A [read-only table](layout.md#make-a-table-read-only-for-some-users) suppresses empty-state actions.

See [Write an action](../actions/write-an-action.md) for the action contract and [Import records](../resources/imports.md) for header imports.

## Draw it with your own component

Use `empty_state::<C>(props)` to replace the ordinary empty state. First declare a render-hook component with typed props:

```rust,standalone_crate {title="src/admin/components/catalog_empty.rs"}
# use app::*;
use halogen::HookComponent;
use serde::Serialize;

/// What `CatalogEmpty` receives as `props`.
#[derive(Serialize, halogen::TS)]
#[ts(crate = "halogen::ts_rs")]
#[serde(rename_all = "camelCase")]
pub struct CatalogEmptyProps {
    /// Where the guide to setting up the catalog lives.
    pub guide_url: String,
}

pub struct CatalogEmpty;

impl HookComponent for CatalogEmpty {
    const COMPONENT: &'static str = "CatalogEmpty";
    type Props = CatalogEmptyProps;
}
# fn main() {}
```

Pass those props from the resource's `table`:

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# use serde::Serialize;
# #[derive(Serialize, halogen::TS)]
# #[ts(crate = "halogen::ts_rs")]
# pub struct CatalogEmptyProps { pub guide_url: String }
# pub struct CatalogEmpty;
# impl halogen::HookComponent for CatalogEmpty {
#     const COMPONENT: &'static str = "CatalogEmpty";
#     type Props = CatalogEmptyProps;
# }
# fn table(table: Table<Product>) -> Table<Product> {
table.empty_state::<CatalogEmpty>(CatalogEmptyProps {
    guide_url: "https://help.example.com/catalog".into(),
})
# }
# fn main() {}
```

Register the matching name in the asset module:

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('CatalogEmpty', () =>
    import('./halogen/components/catalog-empty'),
);
```

Filtered empty results retain the no-match state and **Reset**. See [Insert content with render hooks](../extending/render-hooks.md) for the component contract and [Asset modules](../extending/asset-modules.md) for loading the registration.

## See also

- Guide: [Customize the List page](../resources/list-page.md)
- Guide: [Import records](../resources/imports.md)
- Guide: [Insert content with render hooks](../extending/render-hooks.md)
- Concept: [Tables](index.md)
