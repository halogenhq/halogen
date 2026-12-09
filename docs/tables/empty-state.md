---
title: Design the empty state
description: Word what an empty list says, offer the action that fills it, or draw the whole empty state with a component of your own.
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

Tell a new shop's team what an empty list is for, and offer the one action that fills it, such as pulling the catalog from the supplier.

Before you start: a resource with a table, as in [Tables](index.md).

## What every empty list shows

A list without records shows an empty state headed after the resource's plural label, as "No products", with a **New product** button for a user who may create. A list that a search or a filter empties says instead that nothing matches, as "No products match" with "Try another search or other filters." under it, and offers **Reset**, which clears the search and the filters. An empty tab shows the list's own empty state. The list shows no pager under an empty result.

## Word it for your list

`empty_state_heading`, `empty_state_description` and `empty_state_icon` replace the heading, add a sentence under it, and set its icon:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

The words are your own, so translate them with your [catalog](../panels/languages.md) where the panel speaks several languages. The "nothing matches" state keeps Halogen's wording.

## Offer the action that fills the list

`empty_state_action::<A>()` offers one of the list page's header actions beside the **New** button, to a user who may run it. A new shop pulls its catalog from its supplier's feed:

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

It runs as it does from the header, under its own `authorize`, so a member of the staff, whom `ProductPolicy::create` denies, sees neither the **New** button nor the action. The action has to be among the resource's `index_header_actions`, or the panel refuses to boot. [Write an action](../actions/write-an-action.md) covers resource actions, and [Import records](../resources/imports.md) the import a list's header offers. A [read-only table](layout.md#make-a-table-read-only-for-some-users) offers no action in its empty state.

## Draw it with your own component

`empty_state::<C>(props)` draws the whole empty state with a component of your asset module, a render hook's component with typed props. The Rust side names the component and types its props:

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

The table passes the props:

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

Then your asset module registers the component under the same name:

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('CatalogEmpty', () =>
    import('./halogen/components/catalog-empty'),
);
```

A list that a search or a filter empties still shows Halogen's "nothing matches" state with **Reset**, not your component. [Insert content with render hooks](../extending/render-hooks.md) shows how such a component is written, and [Asset modules](../extending/asset-modules.md) how the module loads.

## See also

- Guide: [Customize the List page](../resources/list-page.md)
- Guide: [Import records](../resources/imports.md)
- Guide: [Insert content with render hooks](../extending/render-hooks.md)
- Concept: [Tables](index.md)
